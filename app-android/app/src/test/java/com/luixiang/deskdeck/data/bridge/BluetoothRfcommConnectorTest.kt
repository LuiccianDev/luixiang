package com.luixiang.deskdeck.data.bridge

import android.app.Application
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.nio.charset.StandardCharsets
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BluetoothRfcommConnectorTest {

    @Test(timeout = 5_000L)
    fun validator_accepts_valid_bluetooth_mac_and_rejects_invalid() {
        val valid = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = "aa:bb:cc:dd:ee:ff",
                bluetoothDeviceName = "LUIXIANG-LAPTOP"
            )
        )
        assertTrue(valid.isAllowed)
        assertTrue(valid.scopeLabel.contains("Bluetooth RFCOMM"))

        val missing = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = ""
            )
        )
        assertFalse(missing.isAllowed)
        assertEquals("MissingBluetoothDevice", missing.errorCode)

        val malformed = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = "not-a-mac"
            )
        )
        assertFalse(malformed.isAllowed)
        assertEquals("InvalidBluetoothMac", malformed.errorCode)
    }

    @Test(timeout = 5_000L)
    fun rfcomm_stream_session_completes_auth_and_forwards_messages() = runBlocking {
        val serverScript = buildString {
            appendLine("""{"type":"auth_ack","ok":true,"protocolVersion":"1.2","bindMode":"bluetooth_rfcomm"}""")
            appendLine("""{"type":"hello_ack","serverName":"LUIXIANG-PC","protocolVersion":"1.2","bindMode":"bluetooth_rfcomm"}""")
            appendLine("""{"type":"pong","timestampMs":123}""")
        }
        val clientIn = ByteArrayInputStream(serverScript.toByteArray(StandardCharsets.UTF_8))
        val clientOut = ByteArrayOutputStream()
        val receivedByClient = mutableListOf<String>()

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "secret-bt-token"
        )

        BluetoothRfcommConnector.runRfcommStreamSession(
            input = clientIn,
            output = clientOut,
            config = config,
            onConnected = { send ->
                send("""{"type":"hello","client":"DeskDeck-Android","protocolVersion":"1.2"}""")
            },
            onTextMessage = { msg -> receivedByClient.add(msg) },
            pingIntervalMs = 60_000L,
            ioDispatcher = Dispatchers.IO
        )

        val sentLines = clientOut
            .toString(StandardCharsets.UTF_8.name())
            .lines()
            .filter { it.isNotBlank() }

        assertEquals(2, sentLines.size)
        val authJson = JSONObject(sentLines[0])
        assertEquals("auth", authJson.optString("type"))
        assertEquals("secret-bt-token", authJson.optString("token"))
        assertTrue(sentLines[1].contains("hello"))

        assertEquals(1, receivedByClient.size)
        assertTrue(receivedByClient.first().contains("hello_ack"))
    }

    @Test(timeout = 5_000L)
    fun rfcomm_stream_session_throws_on_auth_rejection() = runBlocking {
        val serverScript = """{"type":"auth_ack","ok":false,"error":"UNAUTHORIZED"}""" + "\n"
        val clientIn = ByteArrayInputStream(serverScript.toByteArray(StandardCharsets.UTF_8))
        val clientOut = ByteArrayOutputStream()

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "bad-token"
        )

        var rejected = false
        try {
            BluetoothRfcommConnector.runRfcommStreamSession(
                input = clientIn,
                output = clientOut,
                config = config,
                onConnected = {},
                onTextMessage = {},
                pingIntervalMs = 60_000L,
                ioDispatcher = Dispatchers.IO
            )
        } catch (e: BluetoothAuthRejectedException) {
            rejected = true
            assertEquals("UNAUTHORIZED", e.errorCode)
        }

        assertTrue(rejected)
    }

    @Test(timeout = 5_000L)
    fun cancelling_openAndListen_duringSocketConnect_closesSocketAndTerminatesPromptly() = runBlocking {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val connectEntered = CountDownLatch(1)
        val closeGate = CountDownLatch(1)
        val socketClosed = AtomicBoolean(false)

        val blockingHandle = object : RfcommSocketHandle {
            override fun connect() {
                connectEntered.countDown()
                closeGate.await(5, TimeUnit.SECONDS)
                throw IOException("Socket closed")
            }

            override val inputStream: InputStream = ByteArrayInputStream(ByteArray(0))
            override val outputStream: OutputStream = ByteArrayOutputStream()

            override fun close() {
                socketClosed.set(true)
                closeGate.countDown()
            }
        }

        val connector = BluetoothRfcommConnector(
            context = app,
            ioDispatcher = Dispatchers.IO,
            socketFactory = { blockingHandle }
        )

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "secret-bt-token"
        )

        var caughtCancellation = false
        val job = launch(Dispatchers.Default) {
            try {
                connector.openAndListen(
                    config = config,
                    onConnected = {},
                    onTextMessage = {}
                )
            } catch (_: CancellationException) {
                caughtCancellation = true
            }
        }

        assertTrue("connect() should have started", connectEntered.await(2, TimeUnit.SECONDS))
        job.cancel()
        withTimeout(2_000L) {
            job.join()
        }

        assertTrue("socket.close() must be invoked on cancellation", socketClosed.get())
        assertTrue("Cancelled openAndListen should complete with CancellationException", caughtCancellation)
    }

    @Test(timeout = 5_000L)
    fun cancelling_runRfcommStreamSession_duringReadLine_closesStreamAndTerminatesPromptly() = runBlocking {
        val readEntered = CountDownLatch(1)
        val closeGate = CountDownLatch(1)
        val streamClosed = AtomicBoolean(false)
        val authAckBytes = ("""{"type":"auth_ack","ok":true}""" + "\n").toByteArray(StandardCharsets.UTF_8)
        var offset = 0

        val blockingInput = object : InputStream() {
            override fun read(): Int {
                if (offset < authAckBytes.size) {
                    return authAckBytes[offset++].toInt() and 0xFF
                }
                readEntered.countDown()
                closeGate.await(5, TimeUnit.SECONDS)
                throw IOException("Stream closed")
            }

            override fun close() {
                streamClosed.set(true)
                closeGate.countDown()
            }
        }
        val clientOut = ByteArrayOutputStream()
        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "secret-bt-token"
        )

        val job = launch(Dispatchers.Default) {
            BluetoothRfcommConnector.runRfcommStreamSession(
                input = blockingInput,
                output = clientOut,
                config = config,
                onConnected = {},
                onTextMessage = {},
                pingIntervalMs = 60_000L,
                ioDispatcher = Dispatchers.IO,
                onCancelClose = { blockingInput.close() }
            )
        }

        assertTrue("reader.readLine() should have entered blocking wait", readEntered.await(2, TimeUnit.SECONDS))
        job.cancel()
        withTimeout(2_000L) {
            job.join()
        }

        assertTrue("onCancelClose must close the blocking stream", streamClosed.get())
    }

    @Test
    fun readBoundedLine_allows260KiBArtworkFrame_andRejectsOver512KiB() {
        val artworkFrame = "a".repeat(260 * 1024) + "\n"
        val parsed = BluetoothRfcommConnector.readBoundedLine(
            artworkFrame.byteInputStream(StandardCharsets.UTF_8)
        )
        assertEquals(260 * 1024, parsed?.length)

        val oversized = ("x".repeat(512 * 1024 + 1) + "\n").byteInputStream(StandardCharsets.UTF_8)
        var threw = false
        try {
            BluetoothRfcommConnector.readBoundedLine(oversized)
        } catch (_: IOException) {
            threw = true
        }
        assertTrue("Oversized >512 KiB RFCOMM line must throw IOException", threw)
    }
}
