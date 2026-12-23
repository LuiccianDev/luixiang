package com.luixiang.deskdeck

import android.app.Application
import android.util.Base64
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.BluetoothRfcommConnector
import com.luixiang.deskdeck.data.bridge.BridgeCommandPayloads
import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.BridgeMessageParser
import com.luixiang.deskdeck.data.bridge.BridgeRestClient
import com.luixiang.deskdeck.data.bridge.BridgeWebSocketConnector
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.preferences.SecureTokenVault
import com.luixiang.deskdeck.data.preferences.TokenCipher
import com.luixiang.deskdeck.viewmodel.DeskBridgeEventHandler
import com.luixiang.deskdeck.viewmodel.DeskUiState
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.charset.StandardCharsets
import java.security.SecureRandom
import java.util.concurrent.CopyOnWriteArrayList
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class PerDeviceTokenProvisioningTest {

    /**
     * Real AES-256-GCM cipher using the exact `AKSv1:` wire format as [SecureTokenVault],
     * backed by an in-memory JCE key so Robolectric JVM tests can verify real authenticated
     * encryption without hardware AndroidKeyStore.
     */
    private class TestAesGcmTokenCipher : TokenCipher {
        private val secretKey: SecretKey = KeyGenerator.getInstance("AES").apply {
            init(256, SecureRandom())
        }.generateKey()

        var lastEncodedCiphertext: String = ""
            private set

        override fun encrypt(plainText: String): String {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, secretKey)
            val iv = cipher.iv
            val encrypted = cipher.doFinal(plainText.toByteArray(Charsets.UTF_8))
            val combined = ByteBuffer.allocate(4 + iv.size + encrypted.size)
                .putInt(iv.size)
                .put(iv)
                .put(encrypted)
                .array()
            val encoded = "AKSv1:" + Base64.encodeToString(combined, Base64.NO_WRAP)
            lastEncodedCiphertext = encoded
            return encoded
        }

        override fun decrypt(stored: String): String {
            if (!stored.startsWith("AKSv1:")) return ""
            val raw = Base64.decode(stored.removePrefix("AKSv1:"), Base64.NO_WRAP)
            val buffer = ByteBuffer.wrap(raw)
            val ivLen = buffer.int
            val iv = ByteArray(ivLen)
            buffer.get(iv)
            val cipherText = ByteArray(buffer.remaining())
            buffer.get(cipherText)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, secretKey, GCMParameterSpec(128, iv))
            return String(cipher.doFinal(cipherText), Charsets.UTF_8)
        }
    }

    @Test
    fun persistProvisionedDeviceCredentials_encryptsInAesGcmVault_andClearsOnRevoke() = runBlocking {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val cipher = TestAesGcmTokenCipher()
        val vault = SecureTokenVault(app, cipher)
        val repo = DeskPreferencesRepository(app, vault)

        val provisionedToken = "lxdev_9f8e7d6c5b4a32109f8e7d6c5b4a3210"
        val provisionedDeviceId = "android-pixel-9-pro-a1b2c3d4"

        // Save initial config with bootstrap pairing session
        repo.saveBridgeConfig(
            BridgeConfig(
                mode = ConnectionMode.USB_ADB,
                host = "127.0.0.1",
                port = 8765,
                authToken = "bootstrap-token-initial",
                pairingSessionId = "pair-session-ephemeral"
            )
        )

        // Persist provisioned per-device token from hello_ack
        repo.persistProvisionedDeviceCredentials(
            deviceId = provisionedDeviceId,
            deviceToken = provisionedToken
        )

        // Vault must store AES-GCM ciphertext prefixed with AKSv1: and never plaintext
        assertTrue(cipher.lastEncodedCiphertext.startsWith("AKSv1:"))
        assertFalse(cipher.lastEncodedCiphertext.contains(provisionedToken))
        assertEquals(provisionedToken, vault.getToken())

        // Combined flow must expose deviceId + decrypted per-device token and clear pairingSessionId
        val loaded = repo.bridgeConfigFlow.first()
        assertEquals(provisionedDeviceId, loaded.deviceId)
        assertEquals(provisionedToken, loaded.authToken)
        assertEquals("", loaded.pairingSessionId)

        // Revocation must wipe both vault token and DataStore deviceId
        repo.clearRevokedCredentials()
        assertEquals("", vault.getToken())
        val cleared = repo.bridgeConfigFlow.first()
        assertEquals("", cleared.deviceId)
        assertEquals("", cleared.authToken)
        assertEquals("", cleared.pairingSessionId)
    }

    @Test
    fun parserAndHandshake_supportDeviceIdDeviceTokenAndSessionRevoked() {
        val ackJson = JSONObject()
            .put("type", "hello_ack")
            .put("protocolVersion", "1.2")
            .put("serverName", "Luixiang Desktop")
            .put("deviceId", "android-pixel-9-11223344")
            .put("deviceToken", "lxdev_provisioned_secret_abc")
            .toString()

        val parsedAck = BridgeMessageParser.parse(ackJson, "1.2")
        assertNotNull(parsedAck)
        val helloAck = parsedAck!!.events.filterIsInstance<BridgeIncomingEvent.HelloAck>().single()
        assertEquals("android-pixel-9-11223344", helloAck.deviceId)
        assertEquals("lxdev_provisioned_secret_abc", helloAck.deviceToken)

        val helloOut = BridgeCommandPayloads.buildHelloHandshake(
            config = BridgeConfig(
                deviceId = "android-pixel-9-11223344",
                pcName = "Pixel 9"
            ),
            protocolVersion = "1.2"
        )
        assertEquals("android-pixel-9-11223344", helloOut.optString("deviceId"))

        val revokedJson = JSONObject()
            .put("type", "session_revoked")
            .put("reason", "device_revoked")
            .toString()
        val parsedRevoked = BridgeMessageParser.parse(revokedJson, "1.2")
        assertNotNull(parsedRevoked)
        val revokedEvent = parsedRevoked!!.events.filterIsInstance<BridgeIncomingEvent.SessionRevoked>().single()
        assertEquals("device_revoked", revokedEvent.reason)
    }

    @Test
    fun deskDeckClient_usesProvisionedTokenOnReconnect_andStopsOnSessionRevoked() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val seenTokens = CopyOnWriteArrayList<String>()
        val seenDeviceIds = CopyOnWriteArrayList<String>()
        var connectionAttempt = 0

        val connector = BridgeWebSocketConnector { config, onConnected, onTextMessage ->
            connectionAttempt++
            seenTokens.add(config.authToken)
            seenDeviceIds.add(config.deviceId)
            onConnected { true }
            when (connectionAttempt) {
                1 -> {
                    // First connection: host provisions per-device token in hello_ack, then drops
                    onTextMessage(
                        JSONObject()
                            .put("type", "hello_ack")
                            .put("protocolVersion", "1.2")
                            .put("deviceId", "dev-pixel-01")
                            .put("deviceToken", "lxdev_unique_device_token_01")
                            .toString()
                    )
                }
                2 -> {
                    // Second connection: host revokes the device
                    onTextMessage(
                        JSONObject()
                            .put("type", "session_revoked")
                            .put("reason", "device_revoked")
                            .toString()
                    )
                }
            }
        }

        val client = DeskDeckClient(
            ioDispatcher = dispatcher,
            delayProvider = { /* instant reconnect in test */ },
            customWsConnector = connector
        )

        client.connect(
            BridgeConfig(
                mode = ConnectionMode.USB_ADB,
                host = "127.0.0.1",
                port = 8765,
                authToken = "bootstrap-shared-token",
                autoReconnect = true
            )
        )
        advanceUntilIdle()

        // Attempt 1 used bootstrap token; attempt 2 automatically reconnected with provisioned per-device token;
        // after session_revoked on attempt 2, reconnect loop stopped immediately (no attempt 3).
        assertEquals(2, connectionAttempt)
        assertEquals(listOf("bootstrap-shared-token", "lxdev_unique_device_token_01"), seenTokens.toList())
        assertEquals(listOf("", "dev-pixel-01"), seenDeviceIds.toList())
        assertEquals(ConnectionStatus.ERROR, client.status.value)
        assertFalse(client.reconnectState.value.isReconnecting)

        client.close()
    }

    @Test
    fun deskBridgeEventHandler_persistsProvisionedCredentials_andClearsOnRevoked() = runBlocking {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val cipher = TestAesGcmTokenCipher()
        val vault = SecureTokenVault(app, cipher)
        val repo = DeskPreferencesRepository(app, vault)
        val uiState = MutableStateFlow(
            DeskUiState(
                config = BridgeConfig(
                    authToken = "bootstrap-token",
                    pairingSessionId = "pair-123"
                )
            )
        )
        val feedback = mutableListOf<String>()

        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = repo,
            previewPromptIds = emptySet(),
            pushNotification = {},
            showFeedback = { feedback.add(it) },
            systemStatsDisabledMessage = { "" }
        )

        handler.handle(
            BridgeIncomingEvent.HelloAck(
                protocolVersion = "1.2",
                serverName = "Luixiang Desktop",
                serverVersion = "1.2.0",
                bindMode = "usb_adb",
                enabledCapabilities = listOf("system_stats"),
                notchStyle = null,
                deviceId = "dev-handler-42",
                deviceToken = "lxdev_handler_token_42"
            )
        )

        // Wait for IO persistence across both DataStore and SecureTokenVault
        val storedAfterAck = kotlinx.coroutines.withTimeout(5_000L) {
            repo.bridgeConfigFlow.first {
                it.deviceId == "dev-handler-42" && it.authToken == "lxdev_handler_token_42"
            }
        }
        assertEquals("lxdev_handler_token_42", storedAfterAck.authToken)
        assertEquals("", storedAfterAck.pairingSessionId)
        assertEquals("lxdev_handler_token_42", uiState.value.config.authToken)
        assertEquals("dev-handler-42", uiState.value.config.deviceId)
        assertEquals("lxdev_handler_token_42", vault.getToken())

        // Now handle SessionRevoked
        handler.handle(BridgeIncomingEvent.SessionRevoked("device_revoked"))
        val storedAfterRevoke = kotlinx.coroutines.withTimeout(5_000L) {
            repo.bridgeConfigFlow.first { it.deviceId.isEmpty() && it.authToken.isEmpty() }
        }
        assertEquals("", storedAfterRevoke.authToken)
        assertEquals("", storedAfterRevoke.deviceId)
        assertEquals("", uiState.value.config.authToken)
        assertTrue(feedback.any { it.contains("revoked", ignoreCase = true) })
    }

    @Test
    fun bridgeRestClient_sendsProvisionedPerDeviceToken_andRejects401WhenRevoked() = runBlocking {
        val capturedAuthHeaders = mutableListOf<String?>()
        var rejectWith401 = false

        val mockEngine = MockEngine { request ->
            capturedAuthHeaders.add(request.headers[HttpHeaders.Authorization])
            if (rejectWith401) {
                respond(
                    content = """{"error":"unauthorized"}""",
                    status = HttpStatusCode.Unauthorized,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = """{"ok":true,"server":"Luixiang Desktop","version":"1.2.0","protocolVersion":"1.2"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val httpClient = HttpClient(mockEngine) { expectSuccess = false }
        val restClient = BridgeRestClient(
            restClientProvider = { httpClient },
            ioDispatcher = Dispatchers.IO
        )

        val deviceConfig = BridgeConfig(
            mode = ConnectionMode.USB_ADB,
            host = "127.0.0.1",
            port = 8765,
            deviceId = "dev-rest-01",
            authToken = "lxdev_rest_device_token_01"
        )

        val okHealth = restClient.testConnection(deviceConfig)
        assertTrue(okHealth.reachable)
        assertEquals("Bearer lxdev_rest_device_token_01", capturedAuthHeaders.last())

        // After host revokes device, REST returns 401
        rejectWith401 = true
        val revokedHealth = restClient.testConnection(deviceConfig)
        assertFalse(revokedHealth.reachable)
        assertTrue(revokedHealth.message.contains("401"))
        assertEquals("Bearer lxdev_rest_device_token_01", capturedAuthHeaders.last())

        httpClient.close()
    }

    @Test
    fun bluetoothRfcommConnector_sendsProvisionedPerDeviceTokenOnReconnect() = runBlocking {
        val serverLines = listOf(
            """{"type":"auth_ack","ok":true,"protocolVersion":"1.2"}""",
            """{"type":"session_revoked","reason":"device_revoked"}"""
        ).joinToString("\n", postfix = "\n")

        val input = ByteArrayInputStream(serverLines.toByteArray(StandardCharsets.UTF_8))
        val output = ByteArrayOutputStream()
        val receivedMessages = mutableListOf<String>()
        var connected = false

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            deviceId = "dev-bt-01",
            authToken = "lxdev_bt_device_token_01"
        )

        BluetoothRfcommConnector.runRfcommStreamSession(
            input = input,
            output = output,
            config = config,
            onConnected = { connected = true },
            onTextMessage = { receivedMessages.add(it) },
            pingIntervalMs = 60_000L,
            ioDispatcher = Dispatchers.IO
        )

        assertTrue(connected)
        val sentLines = output.toString(StandardCharsets.UTF_8.name()).trim().lines()
        assertTrue(sentLines.isNotEmpty())
        val firstFrame = JSONObject(sentLines.first())
        assertEquals("auth", firstFrame.getString("type"))
        assertEquals("lxdev_bt_device_token_01", firstFrame.getString("token"))
        assertTrue(receivedMessages.any { it.contains("session_revoked") })
    }
}
