package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.content.OutgoingContent
import io.ktor.http.headersOf
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BridgeProtocolUnitTest {

    @Test
    fun validator_allowsUsbLoopbackAndPrivateLanHosts() {
        assertTrue(BridgeEndpointValidator.validate(BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765)).isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("127.0.0.1").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("localhost").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("192.168.1.42").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("10.0.0.15").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("172.16.0.10").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("172.31.255.254").isAllowed)
        assertTrue(BridgeEndpointValidator.validateHost("workstation.local").isAllowed)
    }

    @Test
    fun validator_blocksPublicIpsExternalDomainsAndMalformedHosts() {
        assertFalse(BridgeEndpointValidator.validateHost("8.8.8.8").isAllowed)
        assertFalse(BridgeEndpointValidator.validateHost("172.32.0.1").isAllowed)
        assertFalse(BridgeEndpointValidator.validateHost("192.169.1.10").isAllowed)
        assertFalse(BridgeEndpointValidator.validateHost("example.com").isAllowed)
        assertFalse(BridgeEndpointValidator.validateHost("http://192.168.1.42").isAllowed)
        assertFalse(BridgeEndpointValidator.validateHost("user@192.168.1.42").isAllowed)
        assertFalse(BridgeEndpointValidator.validate(BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "8.8.8.8", port = 8765)).isAllowed)
        assertFalse(BridgeEndpointValidator.validate(BridgeConfig(mode = ConnectionMode.USB_ADB, port = 0)).isAllowed)
    }

    @Test
    fun bridgeClient_parsesHelloAckCommandAckAndAudioAliases() = runBlocking {
        val client = DeskDeckClient()
        try {
            withTimeout(2_000L) {
                val helloDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.HelloAck } as BridgeIncomingEvent.HelloAck
                }
                client.parseIncomingJson(
                    """{"type":"hello_ack","serverName":"STUDIO-PC","version":"1.2.0","protocolVersion":"1.2","bindMode":"usb"}"""
                )
                val helloAck = helloDeferred.await()
                assertEquals("STUDIO-PC", helloAck.serverName)
                assertEquals("1.2.0", helloAck.serverVersion)
                assertEquals("usb", helloAck.bindMode)

                client.parseIncomingJson(
                    """{"type":"ack","requestId":"req-123","commandType":"audio","ok":true,"message":"Spotify: 72%"}"""
                )
                val ack = client.lastCommandAck.value
                assertNotNull(ack)
                assertEquals("req-123", ack?.requestId)
                assertEquals("audio", ack?.commandType)
                assertTrue(ack?.ok == true)
                assertEquals("Spotify: 72%", ack?.message)

                val audioDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.AudioMixerUpdate } as BridgeIncomingEvent.AudioMixerUpdate
                }
                client.parseIncomingJson(
                    """{"type":"audio","micVolume":65,"micMuted":true,"channels":[{"id":"spotify","name":"Spotify","volume":55,"muted":true}]}"""
                )
                val audio = audioDeferred.await()
                assertEquals(65, audio.micVolumePercent)
                assertEquals(true, audio.isMicMuted)
                assertEquals("Spotify", audio.channels?.firstOrNull()?.appName)
                assertEquals(true, audio.channels?.firstOrNull()?.isMuted)
            }
        } finally {
            client.close()
        }
    }

    @Test
    fun ktorClient_testConnection_sendsBearerHeaderAndParsesHealthAnd401() = runBlocking {
        var capturedAuthHeader: String? = null
        var capturedPath: String? = null

        val okEngine = MockEngine { request ->
            capturedAuthHeader = request.headers[HttpHeaders.Authorization]
            capturedPath = request.url.encodedPath
            respond(
                content = """{"ok":true,"server":"DeskDeck.Companion","version":"1.2.0","protocolVersion":"1.2","bindMode":"usb"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val okClient = DeskDeckClient(restEngine = okEngine)
        try {
            val cfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "secret-usb-token")
            val result = okClient.testConnection(cfg)
            assertTrue(result.reachable)
            assertEquals("1.2.0", result.serverVersion)
            assertEquals("Bearer secret-usb-token", capturedAuthHeader)
            assertEquals("/api/health", capturedPath)
        } finally {
            okClient.close()
        }

        val unauthEngine = MockEngine {
            respond(
                content = """{"ok":false,"error":"Unauthorized"}""",
                status = HttpStatusCode.Unauthorized,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val unauthClient = DeskDeckClient(restEngine = unauthEngine)
        try {
            val cfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "wrong-token")
            val result = unauthClient.testConnection(cfg)
            assertFalse(result.reachable)
            assertTrue(result.message.contains("401"))
        } finally {
            unauthClient.close()
        }

        val studioEngine = MockEngine {
            respond(
                content = """{"ok":true,"serverName":"LUIXIANG-PC","version":"1.2.1","protocolVersion":"1.2","bindMode":"usb"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val studioClient = DeskDeckClient(restEngine = studioEngine)
        try {
            val cfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "usb-token")
            val result = studioClient.testConnection(cfg)
            assertTrue(result.reachable)
            assertTrue(result.message.startsWith("LUIXIANG-PC"))
            assertEquals("1.2.1", result.serverVersion)
            assertEquals("1.2", result.protocolVersion)
        } finally {
            studioClient.close()
        }
    }

    @Test
    fun ktorClient_dispatchCommand_sendsBearerAndParsesAck_andBlocksPublicHost() = runBlocking {
        var requestCount = 0
        var lastAuth: String? = null
        val mockEngine = MockEngine { request ->
            requestCount++
            lastAuth = request.headers[HttpHeaders.Authorization]
            respond(
                content = """{"type":"ack","requestId":"cmd-77","commandType":"audio","ok":true,"message":"Mic muted"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val client = DeskDeckClient(restEngine = mockEngine)
        try {
            // Public IP must be blocked before Ktor ever invokes the network engine
            val publicCfg = BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "8.8.8.8", port = 8765, authToken = "top-secret")
            val publicSent = client.dispatchCommand(
                config = publicCfg,
                endpoint = "/api/audio",
                bodyJson = JSONObject().put("type", "audio").put("requestId", "blocked-1"),
                allowRestWhenPreview = true
            )
            assertFalse(publicSent)
            assertEquals(0, requestCount)

            // Only /api/shelf/push supports REST fallback when WebSocket is disconnected
            val usbCfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "top-secret")
            val wsOnlyBlocked = client.dispatchCommand(
                config = usbCfg,
                endpoint = "/api/audio",
                bodyJson = JSONObject().put("type", "audio").put("requestId", "ws-only-1"),
                allowRestWhenPreview = true
            )
            assertFalse(wsOnlyBlocked)
            assertEquals(0, requestCount)

            // USB loopback request for /api/shelf/push succeeds with Bearer header and updates lastCommandAck
            val usbSent = client.dispatchCommand(
                config = usbCfg,
                endpoint = "/api/shelf/push",
                bodyJson = JSONObject().put("type", "shelf_push").put("requestId", "cmd-77"),
                allowRestWhenPreview = true
            )
            assertTrue(usbSent)
            assertEquals(1, requestCount)
            assertEquals("Bearer top-secret", lastAuth)
            assertEquals("cmd-77", client.lastCommandAck.value?.requestId)
            assertEquals("Mic muted", client.lastCommandAck.value?.message)
        } finally {
            client.close()
        }
    }

    @Test
    fun ktorClient_buildsHelloHandshakeAndExponentialBackoffSchedule() {
        val client = DeskDeckClient()
        try {
            val hello = client.buildHelloHandshakeJson(BridgeConfig(mode = ConnectionMode.USB_ADB))
            assertEquals("hello", hello.getString("type"))
            assertEquals("DeskDeck-Android", hello.getString("client"))
            assertEquals(DeskDeckClient.PROTOCOL_VERSION, hello.getString("protocolVersion"))
            assertEquals("USB_ADB", hello.getString("mode"))
            assertTrue(hello.getString("requestId").isNotBlank())
            assertFalse(hello.has("pairingSessionId"))

            val pairedHello = client.buildHelloHandshakeJson(
                BridgeConfig(mode = ConnectionMode.WIFI_LAN, pairingSessionId = "pair-900")
            )
            assertEquals("pair-900", pairedHello.getString("pairingSessionId"))

            assertEquals(1_500L, DeskDeckClient.computeReconnectDelayMs(1))
            assertEquals(3_000L, DeskDeckClient.computeReconnectDelayMs(2))
            assertEquals(6_000L, DeskDeckClient.computeReconnectDelayMs(3))
            assertEquals(12_000L, DeskDeckClient.computeReconnectDelayMs(4))
            assertEquals(15_000L, DeskDeckClient.computeReconnectDelayMs(5))
            assertEquals(15_000L, DeskDeckClient.computeReconnectDelayMs(10))
        } finally {
            client.close()
        }
    }

    @Test
    fun bridgeClient_sendsPowerProfileCommand_andParsesIncomingPowerProfileUpdate() = runBlocking {
        var capturedPath: String? = null
        var capturedAuth: String? = null
        var capturedBodyText: String? = null

        val mockEngine = MockEngine { request ->
            capturedPath = request.url.encodedPath
            capturedAuth = request.headers[HttpHeaders.Authorization]
            capturedBodyText = (request.body as? OutgoingContent.ByteArrayContent)?.bytes()?.decodeToString()
                ?: (request.body as? io.ktor.http.content.TextContent)?.text
            respond(
                content = """{"type":"ack","requestId":"cmd-pp-1","commandType":"power_profile","ok":true,"message":"Power profile: Gaming"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val client = DeskDeckClient(restEngine = mockEngine)
        try {
            val connectedCfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "power-secret")
            val bodyJson = JSONObject()
                .put("type", "power_profile")
                .put("profile", PowerProfilePreset.GAMING.wireValue)
                .put("requestId", "cmd-pp-1")
            val sent = client.dispatchCommand(
                config = connectedCfg,
                endpoint = "/api/system/power-profile",
                bodyJson = bodyJson,
                allowRestWhenPreview = true
            )
            // power_profile is WebSocket-only in Rust v1.2, so disconnected REST fallback must not fire
            assertFalse(sent)
            assertEquals(null, capturedPath)

            withTimeout(2_000L) {
                val silentDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.PowerProfileUpdate } as BridgeIncomingEvent.PowerProfileUpdate
                }
                client.parseIncomingJson("""{"type":"power_profile","data":{"profile":"silent"}}""")
                assertEquals(PowerProfilePreset.SILENT, silentDeferred.await().preset)

                val systemDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.PowerProfileUpdate } as BridgeIncomingEvent.PowerProfileUpdate
                }
                client.parseIncomingJson("""{"type":"system","data":{"cpuPercent":44,"powerProfile":"performance"}}""")
                assertEquals(PowerProfilePreset.PERFORMANCE, systemDeferred.await().preset)
            }

            assertEquals(PowerProfilePreset.GAMING, PowerProfilePreset.fromWire("GAMING"))
            assertEquals(PowerProfilePreset.SILENT, PowerProfilePreset.fromWire(" silent "))
            assertEquals(PowerProfilePreset.PERFORMANCE, PowerProfilePreset.fromWire("Performance"))
            assertEquals(null, PowerProfilePreset.fromWire("unknown_mode"))
        } finally {
            client.close()
        }
    }
}
