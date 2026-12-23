package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.BridgeWebSocketConnector
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.bridge.ExponentialBackoffReconnectStrategy
import com.luixiang.deskdeck.data.bridge.ReconnectDecision
import com.luixiang.deskdeck.data.bridge.ReconnectPolicy
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.viewmodel.DeskBridgeEventHandler
import com.luixiang.deskdeck.viewmodel.DeskUiState
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import java.io.IOException
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DeskDeckClientReconnectTest {

    @Test
    fun exponentialBackoffStrategy_scalesUpToCapAndRespectsJitterAndStopConditions() {
        val deterministic = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(
                initialDelayMs = 1_500L,
                maxDelayMs = 30_000L,
                backoffFactor = 2.0,
                jitterRatio = 0.0,
                maxAttempts = 6
            )
        )

        val expected = listOf(1_500L, 3_000L, 6_000L, 12_000L, 24_000L, 30_000L)
        expected.forEachIndexed { idx, ms ->
            val decision = deterministic.nextDecision(attempt = idx + 1)
            assertTrue(decision is ReconnectDecision.Retry)
            assertEquals(ms, (decision as ReconnectDecision.Retry).delayMs)
        }

        // Attempt 7 exceeds maxAttempts = 6
        assertTrue(deterministic.nextDecision(attempt = 7) is ReconnectDecision.Stop)

        // Auth rejection or disabled auto-reconnect stops immediately
        assertTrue(deterministic.nextDecision(attempt = 1, isAuthRejected = true) is ReconnectDecision.Stop)
        assertTrue(deterministic.nextDecision(attempt = 1, autoReconnectEnabled = false) is ReconnectDecision.Stop)

        // Symmetric jitter bounds: random = 0.0 -> -20%, random = 1.0 -> +20%
        val lowJitter = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(initialDelayMs = 1_000L, maxDelayMs = 10_000L, jitterRatio = 0.2),
            randomFraction = { 0.0 }
        )
        val highJitter = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(initialDelayMs = 1_000L, maxDelayMs = 10_000L, jitterRatio = 0.2),
            randomFraction = { 1.0 }
        )
        // Attempt 2 base is 2000ms -> -20% = 1600ms, +20% = 2400ms
        assertEquals(1_600L, (lowJitter.nextDecision(2) as ReconnectDecision.Retry).delayMs)
        assertEquals(2_400L, (highJitter.nextDecision(2) as ReconnectDecision.Retry).delayMs)
    }

    @Test
    fun deskDeckClient_recoversAfterDropsUsingExponentialBackoffAndResetsCounter() = runBlocking {
        val observedDelays = CopyOnWriteArrayList<Long>()
        val sentFrames = CopyOnWriteArrayList<String>()
        val openCalls = AtomicInteger(0)
        val dropRecoveredSession = CompletableDeferred<Unit>()
        val helloSent = CompletableDeferred<Unit>()
        val finalSessionConnected = CompletableDeferred<Unit>()
        val holdFinalSession = CompletableDeferred<Unit>()

        val connector = BridgeWebSocketConnector { _, onConnected, _ ->
            when (openCalls.incrementAndGet()) {
                1 -> throw IOException("USB cable unplugged")
                2 -> throw IOException("Host companion restarting")
                3 -> {
                    onConnected { text ->
                        sentFrames.add(text)
                        if (text.contains("\"type\":\"hello\"")) {
                            helloSent.complete(Unit)
                        }
                        true
                    }
                    // Stay connected until test triggers a second drop
                    dropRecoveredSession.await()
                }
                4 -> throw IOException("Brief transient hiccup")
                else -> {
                    onConnected { text ->
                        sentFrames.add(text)
                        true
                    }
                    finalSessionConnected.complete(Unit)
                    holdFinalSession.await()
                }
            }
        }

        val strategy = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(
                initialDelayMs = 1_500L,
                maxDelayMs = 15_000L,
                backoffFactor = 2.0,
                jitterRatio = 0.0
            )
        )

        val client = DeskDeckClient(
            reconnectStrategy = strategy,
            delayProvider = { delayMs -> observedDelays.add(delayMs) },
            ioDispatcher = Dispatchers.Default,
            customWsConnector = connector
        )

        try {
            withTimeout(4_000L) {
                client.connect(BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765, autoReconnect = true))

                // Wait until attempt #3 succeeds and client is CONNECTED
                client.status.first { it == ConnectionStatus.CONNECTED }
                helloSent.await()

                assertEquals(listOf(1_500L, 3_000L), observedDelays.toList())
                assertEquals(0, client.reconnectAttempt.value)
                assertFalse(client.reconnectState.value.isReconnecting)
                assertTrue(sentFrames.any { it.contains("\"type\":\"hello\"") })

                // Simulate a second drop after recovery -> backoff must restart from 1_500L
                dropRecoveredSession.complete(Unit)
                finalSessionConnected.await()
                client.status.first { it == ConnectionStatus.CONNECTED }

                // Clean exit from session 3 triggers 1_500ms retry (call 4 fails -> 3_000ms -> call 5 connects)
                assertEquals(listOf(1_500L, 3_000L, 1_500L, 3_000L), observedDelays.toList())
                assertEquals(0, client.reconnectAttempt.value)
            }
        } finally {
            holdFinalSession.complete(Unit)
            client.close()
        }
    }

    @Test
    fun deskDeckClient_stopsImmediatelyOn401AuthRejectionWithoutRetrying() = runBlocking {
        val observedDelays = CopyOnWriteArrayList<Long>()
        val openCalls = AtomicInteger(0)

        val connector = BridgeWebSocketConnector { _, _, _ ->
            openCalls.incrementAndGet()
            throw IOException("Expected HTTP 101 response but was '401 Unauthorized'")
        }

        val client = DeskDeckClient(
            reconnectStrategy = ExponentialBackoffReconnectStrategy(
                policy = ReconnectPolicy(jitterRatio = 0.0)
            ),
            delayProvider = { ms -> observedDelays.add(ms) },
            ioDispatcher = Dispatchers.Default,
            customWsConnector = connector
        )

        try {
            withTimeout(3_000L) {
                client.connect(BridgeConfig(mode = ConnectionMode.USB_ADB, authToken = "bad-token", autoReconnect = true))
                client.status.first { it == ConnectionStatus.ERROR }
                // Wait briefly for reconnectState update
                client.reconnectState.first { it.lastFailureReason != null }

                assertEquals(1, openCalls.get())
                assertTrue(observedDelays.isEmpty())
                assertFalse(client.reconnectState.value.isReconnecting)
                assertTrue(client.lastStatusMessage.value.contains("401"))
            }
        } finally {
            client.close()
        }
    }

    @Test
    fun deskDeckClient_retryNowInterruptsBackoffWaitAndRecoversImmediately() = runBlocking {
        val openCalls = AtomicInteger(0)
        val firstBackoffEntered = CompletableDeferred<Unit>()
        val neverEndingWait = CompletableDeferred<Unit>()
        val holdConnected = CompletableDeferred<Unit>()

        val connector = BridgeWebSocketConnector { _, onConnected, _ ->
            if (openCalls.incrementAndGet() == 1) {
                throw IOException("Server offline")
            } else {
                onConnected { true }
                holdConnected.await()
            }
        }

        val client = DeskDeckClient(
            reconnectStrategy = ExponentialBackoffReconnectStrategy(
                policy = ReconnectPolicy(initialDelayMs = 20_000L, maxDelayMs = 30_000L, jitterRatio = 0.0)
            ),
            delayProvider = {
                firstBackoffEntered.complete(Unit)
                neverEndingWait.await()
            },
            ioDispatcher = Dispatchers.Default,
            customWsConnector = connector
        )

        try {
            withTimeout(3_000L) {
                client.connect(BridgeConfig(mode = ConnectionMode.USB_ADB, autoReconnect = true))
                firstBackoffEntered.await()
                assertTrue(client.reconnectState.value.isReconnecting)
                assertEquals(1, client.reconnectState.value.attempt)

                // User taps "Retry Now" during the 20s backoff -> recovers immediately
                client.retryNow()
                client.status.first { it == ConnectionStatus.CONNECTED }
                assertFalse(client.reconnectState.value.isReconnecting)
                assertEquals(2, openCalls.get())
            }
        } finally {
            holdConnected.complete(Unit)
            client.close()
        }
    }

    @Test
    fun deskDeckClient_sendsPairingSessionIdUntilHelloAckAndOmitsOnReconnect() = runBlocking {
        val sentHellos = CopyOnWriteArrayList<JSONObject>()
        val openCalls = AtomicInteger(0)
        val thirdHelloSent = CompletableDeferred<Unit>()
        val holdThirdSession = CompletableDeferred<Unit>()

        val connector = BridgeWebSocketConnector { _, onConnected, onTextMessage ->
            when (openCalls.incrementAndGet()) {
                1 -> {
                    // First connection drops BEFORE hello_ack -> pairingSessionId must be preserved
                    onConnected { text ->
                        sentHellos.add(JSONObject(text))
                        true
                    }
                }
                2 -> {
                    // Second connection receives hello_ack -> pairingSessionId must be consumed
                    onConnected { text ->
                        sentHellos.add(JSONObject(text))
                        true
                    }
                    onTextMessage(
                        """{"type":"hello_ack","serverName":"LUIXIANG-PC","version":"1.2.0","protocolVersion":"1.2","bindMode":"wifi_wss","enabledCapabilities":["system_stats"]}"""
                    )
                }
                else -> {
                    // Reconnect after hello_ack -> must NOT send pairingSessionId
                    onConnected { text ->
                        sentHellos.add(JSONObject(text))
                        thirdHelloSent.complete(Unit)
                        true
                    }
                    holdThirdSession.await()
                }
            }
        }

        val client = DeskDeckClient(
            reconnectStrategy = ExponentialBackoffReconnectStrategy(
                policy = ReconnectPolicy(initialDelayMs = 10L, maxDelayMs = 50L, jitterRatio = 0.0)
            ),
            delayProvider = { /* no-op */ },
            ioDispatcher = Dispatchers.Default,
            customWsConnector = connector
        )

        val validSha256 = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF"
        try {
            withTimeout(4_000L) {
                client.connect(
                    BridgeConfig(
                        mode = ConnectionMode.WIFI_LAN,
                        host = "192.168.1.42",
                        port = 8765,
                        authToken = "lan-secret-token",
                        certSha256 = validSha256,
                        pairingSessionId = "pair-1001",
                        autoReconnect = true
                    )
                )
                thirdHelloSent.await()

                assertEquals(3, sentHellos.size)
                assertEquals("pair-1001", sentHellos[0].optString("pairingSessionId"))
                assertEquals("pair-1001", sentHellos[1].optString("pairingSessionId"))
                assertFalse(
                    "Reconnect hello after hello_ack must omit pairingSessionId",
                    sentHellos[2].has("pairingSessionId")
                )
            }
        } finally {
            holdThirdSession.complete(Unit)
            client.close()
        }
    }

    @Test
    fun deskBridgeEventHandler_clearsPairingSessionIdOnHelloAck() {
        val app = RuntimeEnvironment.getApplication()
        val prefsRepo = DeskPreferencesRepository.getInstance(app)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        val uiState = MutableStateFlow(
            DeskUiState(
                config = BridgeConfig(
                    mode = ConnectionMode.WIFI_LAN,
                    host = "192.168.1.42",
                    port = 8765,
                    pairingSessionId = "pair-1001"
                )
            )
        )
        val handler = DeskBridgeEventHandler(
            scope = scope,
            uiState = uiState,
            prefsRepo = prefsRepo,
            previewPromptIds = emptySet(),
            pushNotification = {},
            showFeedback = {},
            systemStatsDisabledMessage = { "disabled" }
        )

        try {
            handler.handle(
                BridgeIncomingEvent.HelloAck(
                    serverName = "LUIXIANG-PC",
                    serverVersion = "1.2.0",
                    protocolVersion = "1.2",
                    bindMode = "wifi_wss",
                    enabledCapabilities = BridgeCapabilities.allV12
                )
            )
            assertEquals("", uiState.value.config.pairingSessionId)
        } finally {
            scope.cancel()
        }
    }
}
