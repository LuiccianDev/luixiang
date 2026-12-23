package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.BridgeWebSocketConnector
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.bridge.ExponentialBackoffReconnectStrategy
import com.luixiang.deskdeck.data.bridge.QrParseResult
import com.luixiang.deskdeck.data.bridge.QrPairingParser
import com.luixiang.deskdeck.data.bridge.ReconnectPolicy
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.MacroAccent
import com.luixiang.deskdeck.data.model.MacroActionType
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.service.buildHostMonitorHelloJson
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.reconcileAgentPromptsForStatus
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.content.OutgoingContent
import io.ktor.http.headersOf
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import java.io.IOException
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class LuixiangV12ProtocolTest {

    private val validSha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

    @Test
    fun validator_enforcesLanTlsAndSha256PinAndBlocksQueryTokensAndOrigin() {
        val missingPin = BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "192.168.1.42", port = 8765, certSha256 = "")
        assertFalse(BridgeEndpointValidator.validate(missingPin).isAllowed)

        val validLan = BridgeConfig(
            mode = ConnectionMode.WIFI_LAN,
            host = "192.168.1.42",
            port = 8765,
            certSha256 = "01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF"
        )
        assertTrue(BridgeEndpointValidator.validate(validLan).isAllowed)
        assertEquals("https://192.168.1.42:8765", validLan.httpBaseUrl)
        assertEquals("wss://192.168.1.42:8765/ws", validLan.wsUrl)

        val queryTokenCheck = BridgeEndpointValidator.validateOutboundRequest(
            urlString = "wss://192.168.1.42:8765/ws?token=leak",
            mode = ConnectionMode.WIFI_LAN
        )
        assertFalse(queryTokenCheck.isAllowed)
        assertEquals("QueryTokenForbidden", queryTokenCheck.errorCode)

        val insecureLanCheck = BridgeEndpointValidator.validateOutboundRequest(
            urlString = "ws://192.168.1.42:8765/ws",
            mode = ConnectionMode.WIFI_LAN
        )
        assertFalse(insecureLanCheck.isAllowed)
        assertEquals("LanRequiresTls", insecureLanCheck.errorCode)

        val originCheck = BridgeEndpointValidator.validateOutboundRequest(
            urlString = "ws://127.0.0.1:8765/ws",
            mode = ConnectionMode.USB_ADB,
            headers = mapOf("Origin" to "https://evil.example")
        )
        assertFalse(originCheck.isAllowed)
        assertEquals("BrowserOriginBlocked", originCheck.errorCode)
    }

    @Test
    fun qrPairingParser_acceptsValid60sPayloadAndRejectsExpiredOrTokenBearingQr() {
        val nowMs = 1_765_000_000_000L
        val validJson = """
            {
              "v": "1.2",
              "sessionId": "pair-8912",
              "host": "192.168.1.42",
              "port": 8765,
              "service": "_luixiang._tcp.local",
              "certSha256": "$validSha256",
              "vaultSlot": "luixiang/deskdeck_bridge_token",
              "expiresInSec": 60
            }
        """.trimIndent()

        val parsed = QrPairingParser.parse(validJson, nowMs = nowMs)
        assertTrue(parsed is QrParseResult.Success)
        val payload = (parsed as QrParseResult.Success).payload
        assertEquals("192.168.1.42", payload.host)
        assertEquals(8765, payload.port)
        assertEquals("01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF", payload.certSha256)
        assertFalse(payload.isExpired(nowMs + 30_000L))
        assertTrue(payload.isExpired(nowMs + 61_000L))

        val expiredJson = validJson.replace("\"expiresInSec\": 60", "\"expiresInSec\": 0")
        assertTrue(QrPairingParser.parse(expiredJson, nowMs = nowMs) is QrParseResult.Failure)

        val tokenLeakJson = """{"host":"192.168.1.42","port":8765,"certSha256":"$validSha256","token":"secret"}"""
        val tokenLeakResult = QrPairingParser.parse(tokenLeakJson, nowMs = nowMs)
        assertTrue(tokenLeakResult is QrParseResult.Failure)
    }

    @Test
    fun client_negotiatesV12CapabilitiesFromHelloAck() = runBlocking {
        val client = DeskDeckClient()
        try {
            val hello = client.buildHelloHandshakeJson(BridgeConfig())
            assertEquals("1.2", hello.getString("protocolVersion"))
            val caps = hello.getJSONArray("capabilities")
            assertEquals(7, caps.length())

            // When server omits enabledCapabilities, defaults to full v1.2 capability set
            client.parseIncomingJson(
                """{"type":"hello_ack","serverName":"LUIXIANG-DEFAULT","version":"1.2.0","protocolVersion":"1.2","bindMode":"usb"}"""
            )
            assertEquals("1.2", client.negotiatedProtocolVersion.value)
            assertTrue(client.enabledCapabilities.value.contains(BridgeCapabilities.AGENTS_MIRROR))

            // Explicit enabledCapabilities filters capabilities cleanly
            client.parseIncomingJson(
                """{"type":"hello_ack","serverName":"LUIXIANG","version":"1.2.0","protocolVersion":"1.2","bindMode":"lan","enabledCapabilities":["system_stats","media_lyrics","agents_mirror"]}"""
            )
            assertEquals("1.2", client.negotiatedProtocolVersion.value)
            assertTrue(client.enabledCapabilities.value.contains(BridgeCapabilities.AGENTS_MIRROR))
            assertTrue(client.enabledCapabilities.value.contains(BridgeCapabilities.MEDIA_LYRICS))
            assertFalse(client.enabledCapabilities.value.contains(BridgeCapabilities.NOTES_SYNC))

            // Explicit empty enabledCapabilities disables all v1.2 optional capabilities and hides v1.2 pages
            client.parseIncomingJson(
                """{"type":"hello_ack","serverName":"LUIXIANG","version":"1.2.0","protocolVersion":"1.2","bindMode":"usb","enabledCapabilities":[]}"""
            )
            assertTrue(client.enabledCapabilities.value.isEmpty())
            val emptyCapsState = DeskUiState(
                connectionStatus = ConnectionStatus.CONNECTED,
                negotiatedProtocolVersion = client.negotiatedProtocolVersion.value,
                enabledCapabilities = client.enabledCapabilities.value
            )
            assertFalse(emptyCapsState.activePages.contains(DeskPageId.AGENTS_NOTCH))
            assertFalse(emptyCapsState.activePages.contains(DeskPageId.STAY_AWAKE))
            assertFalse(emptyCapsState.activePages.contains(DeskPageId.NOTES))

            // protocolVersion 1.1 disables v1.2 capabilities even if enabledCapabilities is omitted
            client.parseIncomingJson(
                """{"type":"hello_ack","serverName":"LEGACY","version":"1.1.0","protocolVersion":"1.1","bindMode":"usb"}"""
            )
            assertEquals("1.1", client.negotiatedProtocolVersion.value)
            assertTrue(client.enabledCapabilities.value.isEmpty())
        } finally {
            client.close()
        }
    }

    @Test
    fun uiState_filtersV12PagesByNegotiatedCapabilitiesWhenConnected() {
        val previewState = DeskUiState(connectionStatus = ConnectionStatus.PREVIEW)
        assertTrue(previewState.activePages.contains(DeskPageId.AGENTS_NOTCH))
        assertTrue(previewState.activePages.contains(DeskPageId.STAY_AWAKE))
        assertTrue(previewState.activePages.contains(DeskPageId.NOTES))

        val minimalConnected = DeskUiState(
            connectionStatus = ConnectionStatus.CONNECTED,
            negotiatedProtocolVersion = "1.2",
            enabledCapabilities = setOf(BridgeCapabilities.SYSTEM_STATS, BridgeCapabilities.AUDIO_MIXER)
        )
        assertFalse(minimalConnected.activePages.contains(DeskPageId.AGENTS_NOTCH))
        assertFalse(minimalConnected.activePages.contains(DeskPageId.STAY_AWAKE))
        assertFalse(minimalConnected.activePages.contains(DeskPageId.NOTES))
        assertFalse(minimalConnected.hasCapability(BridgeCapabilities.MEDIA_LYRICS))
        assertTrue(minimalConnected.activePages.contains(DeskPageId.HOME))

        val v12Partial = DeskUiState(
            connectionStatus = ConnectionStatus.CONNECTED,
            negotiatedProtocolVersion = "1.2",
            enabledCapabilities = setOf(BridgeCapabilities.SYSTEM_STATS, BridgeCapabilities.NOTES_SYNC)
        )
        assertTrue(v12Partial.activePages.contains(DeskPageId.NOTES))
        assertFalse(v12Partial.activePages.contains(DeskPageId.AGENTS_NOTCH))
        assertFalse(v12Partial.activePages.contains(DeskPageId.STAY_AWAKE))
    }

    @Test
    fun client_parsesV12IncomingEvents_andDispatchesCommandsWithoutOriginOrQueryToken() = runBlocking {
        val capturedPayloads = mutableListOf<Pair<String, String>>()
        val engine = MockEngine { request ->
            assertNull(request.headers[HttpHeaders.Origin])
            assertFalse(request.url.encodedQuery.contains("token"))
            assertEquals("Bearer test-token", request.headers[HttpHeaders.Authorization])
            val bodyText = (request.body as? io.ktor.http.content.TextContent)?.text ?: request.body.toString()
            capturedPayloads += request.url.encodedPath to bodyText
            respond(
                content = """{"type":"ack","requestId":"r1","commandType":"v12","ok":true,"message":"Applied"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }

        val client = DeskDeckClient(restEngine = engine)
        try {
            withTimeout(2_000L) {
                val promptDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.AgentPromptReceived } as BridgeIncomingEvent.AgentPromptReceived
                }
                client.parseIncomingJson(
                    """{"type":"agent_prompt","promptId":"p-42","kind":"permission","clientName":"Claude Code","signerVerified":true,"isScriptRunner":true,"title":"Run cargo check","detail":"Allow workspace check?","commandPreview":"cargo check","remainingSec":120}"""
                )
                val promptEv = promptDeferred.await()
                assertEquals("p-42", promptEv.prompt.promptId)
                assertEquals(AgentPromptKind.PERMISSION, promptEv.prompt.kind)
                assertTrue(promptEv.prompt.isScriptRunner)

                val resolvedDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.AgentPromptResolved } as BridgeIncomingEvent.AgentPromptResolved
                }
                client.parseIncomingJson(
                    """{"type":"agent_prompt_resolved","promptId":"p-42","resolution":"locked_out"}"""
                )
                val resolvedEv = resolvedDeferred.await()
                assertEquals("locked_out", resolvedEv.resolution)

                val mediaDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.MediaUpdate } as BridgeIncomingEvent.MediaUpdate
                }
                client.parseIncomingJson(
                    """{"type":"media","title":"Track","outputDevice":"Headphones","availableOutputDevices":["Speakers","Headphones"],"lyrics":["line 1","line 2"],"activeLyricIndex":1}"""
                )
                val mediaEv = mediaDeferred.await()
                assertEquals("Headphones", mediaEv.outputDevice)
                assertEquals(listOf("line 1", "line 2"), mediaEv.lyrics)
                assertEquals(1, mediaEv.activeLyricIndex)

                val sysDeferred = async(start = CoroutineStart.UNDISPATCHED) {
                    client.incomingEvents.first { it is BridgeIncomingEvent.SystemUpdate } as BridgeIncomingEvent.SystemUpdate
                }
                client.parseIncomingJson(
                    """{"type":"system","cpuPercent":44,"batteryPercent":91,"batteryCharging":true,"devPorts":[]}"""
                )
                val sysEv = sysDeferred.await()
                assertEquals(91, sysEv.hostBatteryPercent)
                assertEquals(true, sysEv.hostBatteryCharging)
            }

            // Force REST dispatch even outside CONNECTED by setting USB config & invoking dispatchCommand via public methods:
            val cfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, authToken = "test-token")
            assertFalse(
                client.dispatchCommand(
                    config = cfg,
                    bodyJson = JSONObject()
                        .put("type", "agent_reply")
                        .put("requestId", "req123456789")
                        .put("promptId", "p-42")
                        .put("decision", AgentPromptDecision.ALLOW.wireValue),
                    allowRestWhenPreview = true
                )
            )
            assertFalse(
                client.dispatchCommand(
                    config = cfg,
                    bodyJson = JSONObject()
                        .put("type", "note_upsert")
                        .put("requestId", "req323456789")
                        .put("noteId", DeskNote("n1", "Title", "Body", true).noteId)
                        .put("pinned", true),
                    allowRestWhenPreview = true
                )
            )
            // SEC-H3: sendShelfPush must NOT leak Bearer tokens via REST fallback while in PREVIEW mode.
            assertFalse(
                client.sendShelfPush(
                    config = cfg,
                    kind = "link",
                    title = "Spec",
                    content = "https://example.local/spec"
                )
            )
            assertTrue(capturedPayloads.isEmpty())

            // Explicit REST fallback (allowRestWhenPreview = true) still enforces no Origin / no query token.
            assertTrue(
                client.dispatchCommand(
                    config = cfg,
                    bodyJson = com.luixiang.deskdeck.data.bridge.BridgeCommandPayloads.shelfPush(
                        "link",
                        "Spec",
                        "https://example.local/spec"
                    ),
                    restFallbackEndpoint = "/api/shelf/push",
                    allowRestWhenPreview = true
                )
            )
            assertEquals(1, capturedPayloads.size)
            assertEquals("/api/shelf/push", capturedPayloads[0].first)
            assertTrue(capturedPayloads[0].second.contains("shelf_push"))

            // SEC-M11: Bluetooth RFCOMM mode must never emit HTTP/TCP fallback requests even when allowed.
            val btCfg = BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
                host = "127.0.0.1",
                port = 8765,
                authToken = "test-token"
            )
            assertFalse(
                client.dispatchCommand(
                    config = btCfg,
                    bodyJson = com.luixiang.deskdeck.data.bridge.BridgeCommandPayloads.shelfPush(
                        "link",
                        "BT",
                        "https://example.local/bt"
                    ),
                    restFallbackEndpoint = "/api/shelf/push",
                    allowRestWhenPreview = true
                )
            )
            assertEquals(1, capturedPayloads.size)
        } finally {
            client.close()
        }
    }

    @Test
    fun client_sendNoteUpsertWithDeletedTrue_sendsOverWsAndDoesNotFallbackToRest404() = runBlocking {
        var capturedRestPath: String? = null
        val sentFrames = mutableListOf<String>()
        val restEngine = MockEngine { request ->
            capturedRestPath = request.url.encodedPath
            respond(
                content = """{"type":"ack","requestId":"r-del","commandType":"note_upsert","ok":true,"message":"Deleted"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val wsConnector = BridgeWebSocketConnector { _, onConnected, _ ->
            onConnected { frame ->
                sentFrames += frame
                true
            }
            kotlinx.coroutines.CompletableDeferred<Unit>().await()
        }
        val client = DeskDeckClient(
            restEngine = restEngine,
            reconnectStrategy = ExponentialBackoffReconnectStrategy(
                policy = ReconnectPolicy(jitterRatio = 0.0)
            ),
            ioDispatcher = Dispatchers.Default,
            customWsConnector = wsConnector
        )
        try {
            val cfg = BridgeConfig(
                mode = ConnectionMode.USB_ADB,
                port = 8765,
                authToken = "usb-token",
                autoReconnect = false
            )
            val note = DeskNote(noteId = "n-del-1", title = "Old Note", body = "Remove me", pinned = false)
            // Disconnected: must return false without hitting nonexistent POST /api/notes/upsert
            assertFalse(client.sendNoteUpsert(cfg, note, deleted = true))
            assertEquals(null, capturedRestPath)

            // Connected over WS: sends deleted=true in the WebSocket payload
            withTimeout(2_000L) {
                client.connect(cfg)
                client.status.first { it == ConnectionStatus.CONNECTED }
            }
            val sent = client.sendNoteUpsert(cfg, note, deleted = true)
            assertTrue(sent)
            assertEquals(null, capturedRestPath)
            val notePayload = sentFrames.map { JSONObject(it) }.last { it.optString("type") == "note_upsert" }
            assertEquals("n-del-1", notePayload.getString("noteId"))
            assertTrue(notePayload.getBoolean("deleted"))
        } finally {
            client.close()
        }
    }

    @Test
    fun agentPrompts_filtersPreviewItemsOnConnectAndDoesNotReinjectWhenReturningToPreview() {
        val livePrompt = AgentPromptItem(
            promptId = "live-claude-99",
            kind = AgentPromptKind.PERMISSION,
            clientName = "Claude Code",
            signerVerified = true,
            isScriptRunner = false,
            title = "Run tests",
            detail = "Allow gradle unit tests?"
        )
        val mixedPrompts = DefaultDeskData.defaultAgentPrompts + livePrompt

        val connectedPrompts = reconcileAgentPromptsForStatus(mixedPrompts, ConnectionStatus.CONNECTED)
        assertEquals(listOf(livePrompt), connectedPrompts)

        val emptyConnectedPrompts = reconcileAgentPromptsForStatus(
            DefaultDeskData.defaultAgentPrompts,
            ConnectionStatus.CONNECTED
        )
        assertTrue(emptyConnectedPrompts.isEmpty())

        val restoredPreviewPrompts = reconcileAgentPromptsForStatus(
            emptyConnectedPrompts,
            ConnectionStatus.PREVIEW
        )
        assertTrue(restoredPreviewPrompts.isEmpty())
    }

    @Test
    fun clearPreviewMocksOnConnect_stripsDefaultMocksWithoutAffectingLiveState() {
        val previewState = DeskUiState()
        val cleaned = com.luixiang.deskdeck.viewmodel.clearPreviewMocksOnConnect(previewState)
        assertTrue(cleaned.agentPrompts.isEmpty())
        assertTrue(cleaned.notifications.isEmpty())
        assertTrue(cleaned.sessions.isEmpty())
        assertTrue(cleaned.audioMixer.channels.isEmpty())
        assertTrue(cleaned.peripheralBatteries.isEmpty())
        assertEquals(0, cleaned.sessionQuotaPercent)
        assertEquals("", cleaned.sessionQuotaLabel)
        assertFalse(cleaned.isOnAir)
    }

    @Test
    fun client_wsOnlyCommandsNeverFallbackToRest_andOnlyShelfPushUsesRestFallback() = runBlocking {
        val restPaths = mutableListOf<String>()
        val sentWsFrames = mutableListOf<String>()
        val restEngine = MockEngine { request ->
            restPaths += request.url.encodedPath
            respond(
                content = """{"type":"ack","requestId":"r-shelf","commandType":"shelf_push","ok":true,"message":"Added to Notch Shelf"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val wsConnector = BridgeWebSocketConnector { _, onConnected, _ ->
            onConnected { frame ->
                sentWsFrames += frame
                true
            }
            kotlinx.coroutines.CompletableDeferred<Unit>().await()
        }
        val client = DeskDeckClient(
            restEngine = restEngine,
            reconnectStrategy = ExponentialBackoffReconnectStrategy(
                policy = ReconnectPolicy(jitterRatio = 0.0)
            ),
            ioDispatcher = Dispatchers.Default,
            customWsConnector = wsConnector
        )
        try {
            val cfg = BridgeConfig(
                mode = ConnectionMode.USB_ADB,
                port = 8765,
                authToken = "usb-token",
                autoReconnect = false
            )
            val obsMacro = MacroButton(
                id = "s1",
                label = "Go Live",
                iconKey = "video",
                accent = MacroAccent.CRIMSON,
                actionType = MacroActionType.OBS,
                payload = "toggle_stream"
            )

            // Disconnected: WS-only commands return false without hitting REST
            assertFalse(client.sendMacroAction(cfg, obsMacro))
            assertFalse(client.sendPowerCommand(cfg, PcPowerAction.SLEEP))
            assertFalse(client.sendKillProcessCommand(cfg, 4242, "Code.exe"))
            assertFalse(client.sendPhoneStatus(cfg, 84, true))
            assertTrue(restPaths.isEmpty())

            // SEC-H3: Disconnected PREVIEW mode never leaks credentials via REST fallback for sendShelfPush.
            assertFalse(client.sendShelfPush(cfg, "link", "Bridge Spec", "https://example.local/bridge"))
            assertTrue(restPaths.isEmpty())

            // Connected: WS-only commands travel over WebSocket with requestId
            withTimeout(2_000L) {
                client.connect(cfg)
                client.status.first { it == ConnectionStatus.CONNECTED }
            }
            assertTrue(client.sendMacroAction(cfg, obsMacro))
            assertTrue(client.sendPowerCommand(cfg, PcPowerAction.SLEEP))
            assertTrue(client.sendPhoneStatus(cfg, 84, true))
            assertTrue(restPaths.isEmpty())

            val parsedFrames = sentWsFrames.map { JSONObject(it) }
            val phoneFrame = parsedFrames.last { it.optString("type") == "phone_status" }
            assertTrue(phoneFrame.optString("requestId").isNotBlank())
            assertEquals(84, phoneFrame.getInt("batteryPercent"))
            assertTrue(phoneFrame.getBoolean("isCharging"))

            val macroFrame = parsedFrames.last { it.optString("type") == "action" }
            assertEquals("OBS", macroFrame.getString("actionType"))
            assertEquals("toggle_stream", macroFrame.getString("payload"))
        } finally {
            client.close()
        }
    }

    @Test
    fun clientIdentity_isUnifiedAsDeskDeckAndroidAcrossClientAndHostMonitorService() {
        val client = DeskDeckClient()
        try {
            val cfg = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765)
            val mainHello = client.buildHelloHandshakeJson(cfg)
            val monitorHello = buildHostMonitorHelloJson(cfg)

            assertEquals("DeskDeck-Android", mainHello.getString("client"))
            assertEquals("DeskDeck-Android", monitorHello.getString("client"))
            assertEquals(mainHello.getString("client"), monitorHello.getString("client"))
            assertEquals("1.2", monitorHello.getString("protocolVersion"))
        } finally {
            client.close()
        }
    }
}
