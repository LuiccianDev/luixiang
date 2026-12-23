package com.luixiang.deskdeck.data.bridge

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.compose.runtime.Immutable
import androidx.core.content.ContextCompat
import com.luixiang.deskdeck.data.model.BridgeConfig
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.nio.charset.StandardCharsets
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

const val LUIXIANG_BT_SERVICE_UUID = "94f39d29-7d6d-437d-973b-fba39e49d4ee"

@Immutable
data class PairedBluetoothHost(
    val name: String,
    val address: String
)

class BluetoothAuthRejectedException(
    val errorCode: String
) : IOException("Bluetooth RFCOMM authentication rejected ($errorCode). Check Bearer token.")

fun hasBluetoothConnectPermission(context: Context): Boolean {
    return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.BLUETOOTH_CONNECT
        ) == PackageManager.PERMISSION_GRANTED
    } else {
        true
    }
}

@SuppressLint("MissingPermission")
fun listBondedBluetoothDevices(context: Context): List<PairedBluetoothHost> {
    if (!hasBluetoothConnectPermission(context)) return emptyList()
    val manager = context.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager
    val adapter = manager?.adapter ?: return emptyList()
    if (!adapter.isEnabled) return emptyList()
    return runCatching {
        adapter.bondedDevices
            .orEmpty()
            .map { dev ->
                PairedBluetoothHost(
                    name = dev.name?.trim().orEmpty().ifEmpty { dev.address },
                    address = dev.address
                )
            }
            .sortedBy { it.name.lowercase() }
    }.getOrDefault(emptyList())
}

internal interface RfcommSocketHandle {
    fun connect()
    val inputStream: InputStream
    val outputStream: OutputStream
    fun close()
}

private class AndroidBluetoothSocketHandle(
    private val socket: BluetoothSocket
) : RfcommSocketHandle {
    override fun connect() = socket.connect()
    override val inputStream: InputStream get() = socket.inputStream
    override val outputStream: OutputStream get() = socket.outputStream
    override fun close() = socket.close()
}

/**
 * Native Android Bluetooth Classic RFCOMM (SPP) connector implementing [BridgeWebSocketConnector].
 *
 * Uses NDJSON framing over [BluetoothSocket] with mandatory first-frame Bearer token auth
 * matching `rust-windows/src/bridge_server/bt_rfcomm.rs`.
 */
internal class BluetoothRfcommConnector(
    private val context: Context,
    private val ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
    private val socketFactory: ((BridgeConfig) -> RfcommSocketHandle)? = null
) : BridgeWebSocketConnector {

    companion object {
        private const val BT_PING_INTERVAL_MS = 15_000L

        /**
         * Executes blocking I/O inside [suspendCancellableCoroutine] and invokes [onCancel]
         * (e.g. `runCatching { socket.close() }`) via `invokeOnCancellation` so cancelling the
         * coroutine immediately unblocks `socket.connect()` or `reader.readLine()`.
         */
        internal suspend fun <T> runCancellableBlockingIo(
            onCancel: () -> Unit,
            block: () -> T
        ): T = suspendCancellableCoroutine { cont ->
            val cancelTriggered = AtomicBoolean(false)
            cont.invokeOnCancellation {
                if (cancelTriggered.compareAndSet(false, true)) {
                    runCatching { onCancel() }
                }
            }
            if (cont.isCancelled) {
                if (cancelTriggered.compareAndSet(false, true)) {
                    runCatching { onCancel() }
                }
                return@suspendCancellableCoroutine
            }
            try {
                val result = block()
                if (cont.isActive) {
                    cont.resume(result)
                }
            } catch (t: Throwable) {
                if (cont.isActive) {
                    cont.resumeWithException(t)
                }
            }
        }

        /**
         * Pure NDJSON + mandatory `auth` handshake session runner over arbitrary [InputStream]/[OutputStream],
         * shared by live [BluetoothSocket] connections and deterministic JVM unit tests.
         */
        /**
         * Reads a single UTF-8 NDJSON line up to [maxBytes] (default 512 KiB so 192 KiB max encoded
         * album artwork in Base64 ~256 KiB + lyrics + full notes_sync frames never truncate, while
         * preventing unbounded OOM reads from malicious peers — SEC-L6).
         */
        internal fun readBoundedLine(
            input: InputStream,
            maxBytes: Int = MAX_RFCOMM_LINE_BYTES
        ): String? {
            val buffer = ByteArrayOutputStream(minOf(4096, maxBytes))
            var sawByte = false
            while (true) {
                val b = input.read()
                if (b == -1) {
                    return if (!sawByte) null else buffer.toString(StandardCharsets.UTF_8.name())
                }
                sawByte = true
                if (b == '\n'.code) {
                    return buffer.toString(StandardCharsets.UTF_8.name())
                }
                if (b == '\r'.code) {
                    continue
                }
                if (buffer.size() >= maxBytes) {
                    throw IOException("Bluetooth RFCOMM NDJSON frame exceeded $maxBytes bytes limit.")
                }
                buffer.write(b)
            }
        }

        private const val MAX_RFCOMM_LINE_BYTES = 512 * 1024
        private const val BT_AUTH_TIMEOUT_MS = 5_000L

        internal suspend fun runRfcommStreamSession(
            input: InputStream,
            output: OutputStream,
            config: BridgeConfig,
            onConnected: suspend (sendText: suspend (String) -> Boolean) -> Unit,
            onTextMessage: (String) -> Unit,
            pingIntervalMs: Long = BT_PING_INTERVAL_MS,
            ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
            onCancelClose: () -> Unit = {
                runCatching { input.close() }
                runCatching { output.close() }
            }
        ) = withContext(ioDispatcher) {
            val writeMutex = Mutex()
            val bufferedInput = input.buffered()

            suspend fun sendLine(rawJson: String): Boolean {
                val sanitized = rawJson.replace("\r", " ").replace("\n", " ").trim()
                if (sanitized.isEmpty()) return true
                return writeMutex.withLock {
                    runCatching {
                        output.write((sanitized + "\n").toByteArray(StandardCharsets.UTF_8))
                        output.flush()
                        true
                    }.getOrDefault(false)
                }
            }

            // 1. Mandatory first-frame Bearer token handshake (with 5s timeout matching Rust host)
            val authPayload = JSONObject()
                .put("type", "auth")
                .put("token", config.authToken.trim())
            if (!sendLine(authPayload.toString())) {
                throw IOException("Failed to send Bluetooth RFCOMM auth frame.")
            }

            val authReplyRaw = withTimeout(BT_AUTH_TIMEOUT_MS) {
                runCancellableBlockingIo(onCancel = onCancelClose) {
                    readBoundedLine(bufferedInput)
                }
            } ?: throw IOException("Host closed Bluetooth RFCOMM channel during authentication.")
            val authReply = runCatching { JSONObject(authReplyRaw) }.getOrElse {
                throw IOException("Malformed Bluetooth RFCOMM auth_ack JSON.")
            }
            if (authReply.optString("type") != "auth_ack" || !authReply.optBoolean("ok", false)) {
                val err = authReply.optString("error", "UNAUTHORIZED")
                throw BluetoothAuthRejectedException(err)
            }

            // 2. Notify DeskDeckClient (triggers v1.2 hello handshake)
            onConnected { text -> sendLine(text) }

            // 3. Background heartbeat ping loop
            val pingScope = CoroutineScope(ioDispatcher + Job())
            val pingJob = pingScope.launch {
                while (isActive) {
                    delay(pingIntervalMs)
                    val ok = sendLine("""{"type":"ping"}""")
                    if (!ok) break
                }
            }

            try {
                while (isActive) {
                    val line = runCancellableBlockingIo(onCancel = onCancelClose) {
                        readBoundedLine(bufferedInput)
                    } ?: break
                    val trimmed = line.trim()
                    if (trimmed.isEmpty()) continue
                    val type = runCatching { JSONObject(trimmed).optString("type") }.getOrNull()
                    if (type == "pong") continue
                    onTextMessage(trimmed)
                }
            } finally {
                pingJob.cancel()
                pingScope.cancel()
            }
        }
    }

    @SuppressLint("MissingPermission")
    private fun createAndroidSocketHandle(config: BridgeConfig): RfcommSocketHandle {
        if (!hasBluetoothConnectPermission(context)) {
            throw IOException("Bluetooth permission (BLUETOOTH_CONNECT) is required.")
        }

        val manager = context.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager
        val adapter: BluetoothAdapter = manager?.adapter
            ?: throw IOException("Bluetooth adapter is unavailable on this device.")
        if (!adapter.isEnabled) {
            throw IOException("Bluetooth is turned off. Enable Bluetooth on your phone.")
        }

        val mac = BridgeEndpointValidator.normalizeBluetoothMac(config.bluetoothDeviceAddress)
            ?: throw IOException("Invalid or missing PC Bluetooth MAC address.")

        val device = adapter.getRemoteDevice(mac)
        val uuid = UUID.fromString(LUIXIANG_BT_SERVICE_UUID)
        val socket: BluetoothSocket = device.createRfcommSocketToServiceRecord(uuid)
        return AndroidBluetoothSocketHandle(socket)
    }

    @SuppressLint("MissingPermission")
    override suspend fun openAndListen(
        config: BridgeConfig,
        onConnected: suspend (sendText: suspend (String) -> Boolean) -> Unit,
        onTextMessage: (String) -> Unit
    ) = withContext(ioDispatcher) {
        val socketHandle = socketFactory?.invoke(config) ?: createAndroidSocketHandle(config)
        val closeSocket = { runCatching { socketHandle.close() }; Unit }

        try {
            runCancellableBlockingIo(onCancel = closeSocket) {
                socketHandle.connect()
            }
            runRfcommStreamSession(
                input = socketHandle.inputStream,
                output = socketHandle.outputStream,
                config = config,
                onConnected = onConnected,
                onTextMessage = onTextMessage,
                ioDispatcher = ioDispatcher,
                onCancelClose = closeSocket
            )
        } finally {
            runCatching { socketHandle.close() }
        }
    }
}
