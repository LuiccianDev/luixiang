package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import io.ktor.client.HttpClient
import io.ktor.client.engine.HttpClientEngine
import io.ktor.client.engine.okhttp.OkHttp
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.plugins.websocket.DefaultClientWebSocketSession
import io.ktor.client.plugins.websocket.WebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.websocket.CloseReason
import io.ktor.websocket.Frame
import io.ktor.websocket.close
import io.ktor.websocket.readText
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import org.json.JSONObject
import java.util.Locale
import kotlin.math.min

/**
 * Ktor-based WebSocket and HTTP REST client connecting DeskDeck Android to
 * Luixiang Desktop Notch Studio (protocol v1.2) and DeskDeck Companion v1.1 servers
 * over USB (`adb reverse` 127.0.0.1:8765) or TLS 1.3 Wi-Fi LAN (`wss://` + SHA-256 pinning).
 */
class DeskDeckClient internal constructor(
    private val wsEngine: HttpClientEngine? = null,
    private val restEngine: HttpClientEngine? = null,
    private val reconnectStrategy: ReconnectStrategy = ExponentialBackoffReconnectStrategy(),
    private val delayProvider: suspend (Long) -> Unit = { delay(it) },
    private val ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
    customWsConnector: BridgeWebSocketConnector? = null,
    private val bluetoothConnector: BridgeWebSocketConnector? = null
) {

    constructor(
        wsEngine: HttpClientEngine? = null,
        restEngine: HttpClientEngine? = null,
        reconnectStrategy: ReconnectStrategy = ExponentialBackoffReconnectStrategy(),
        bluetoothConnector: BridgeWebSocketConnector? = null
    ) : this(
        wsEngine = wsEngine,
        restEngine = restEngine,
        reconnectStrategy = reconnectStrategy,
        delayProvider = { delay(it) },
        ioDispatcher = Dispatchers.IO,
        customWsConnector = null,
        bluetoothConnector = bluetoothConnector
    )

    companion object {
        const val PROTOCOL_VERSION = "1.2"
        const val WS_CLOSE_DEVICE_REVOKED: Short = 4001
        private const val INITIAL_BACKOFF_MS = 1_500L
        private const val MAX_BACKOFF_MS = 15_000L
        private const val WS_PING_INTERVAL_MS = 15_000L
        internal const val REST_SHELF_PUSH_ENDPOINT = "/api/shelf/push"

        internal fun computeReconnectDelayMs(attempt: Int): Long {
            val safeAttempt = attempt.coerceAtLeast(1)
            val multiplier = 1L shl min(safeAttempt - 1, 4) // 1, 2, 4, 8, 16 (capped at 15s)
            return min(INITIAL_BACKOFF_MS * multiplier, MAX_BACKOFF_MS)
        }
    }

    private val scope = CoroutineScope(SupervisorJob() + ioDispatcher)
    private val sendMutex = Mutex()
    private val clientLock = Any()

    @Volatile
    private var activeConfigFingerprintKey: String = ""

    private var cachedWsClient: HttpClient? = null
    private var cachedRestClient: HttpClient? = null

    private val restClient = BridgeRestClient(
        restClientProvider = ::getRestClientFor,
        ioDispatcher = ioDispatcher
    )

    private fun buildWsClient(config: BridgeConfig): HttpClient {
        if (wsEngine != null) {
            return cachedWsClient ?: HttpClient(wsEngine) {
                install(WebSockets) {
                    pingIntervalMillis = WS_PING_INTERVAL_MS
                }
                install(HttpTimeout) {
                    connectTimeoutMillis = 3_000L
                }
            }.also { cachedWsClient = it }
        }
        return HttpClient(OkHttp) {
            engine {
                preconfigured = BridgeOkHttpFactory.createClient(
                    configProvider = { config },
                    connectTimeoutMs = 3_000L,
                    readTimeoutMs = 0L,
                    pingIntervalMs = WS_PING_INTERVAL_MS
                )
            }
            install(WebSockets)
            install(HttpTimeout) {
                connectTimeoutMillis = 3_000L
            }
        }
    }

    private fun buildRestClient(config: BridgeConfig): HttpClient {
        if (restEngine != null) {
            return cachedRestClient ?: HttpClient(restEngine) {
                expectSuccess = false
                install(HttpTimeout) {
                    connectTimeoutMillis = 3_000L
                    requestTimeoutMillis = 4_000L
                    socketTimeoutMillis = 4_000L
                }
            }.also { cachedRestClient = it }
        }
        return HttpClient(OkHttp) {
            expectSuccess = false
            engine {
                preconfigured = BridgeOkHttpFactory.createClient(
                    configProvider = { config },
                    connectTimeoutMs = 3_000L,
                    readTimeoutMs = 4_000L
                )
            }
            install(HttpTimeout) {
                connectTimeoutMillis = 3_000L
                requestTimeoutMillis = 4_000L
                socketTimeoutMillis = 4_000L
            }
        }
    }

    private fun getWsClientFor(config: BridgeConfig): HttpClient {
        if (wsEngine != null) return buildWsClient(config)
        val key = "${config.mode.name}|${config.effectiveHost}|${config.certSha256}"
        synchronized(clientLock) {
            if (cachedWsClient == null || activeConfigFingerprintKey != key) {
                cachedWsClient?.close()
                cachedWsClient = buildWsClient(config)
                cachedRestClient?.close()
                cachedRestClient = buildRestClient(config)
                activeConfigFingerprintKey = key
            }
            return cachedWsClient!!
        }
    }

    private fun getRestClientFor(config: BridgeConfig): HttpClient {
        if (restEngine != null) return buildRestClient(config)
        val key = "${config.mode.name}|${config.effectiveHost}|${config.certSha256}"
        synchronized(clientLock) {
            if (cachedRestClient == null || activeConfigFingerprintKey != key) {
                cachedWsClient?.close()
                cachedWsClient = buildWsClient(config)
                cachedRestClient?.close()
                cachedRestClient = buildRestClient(config)
                activeConfigFingerprintKey = key
            }
            return cachedRestClient!!
        }
    }

    private val wsConnector: BridgeWebSocketConnector = customWsConnector ?: BridgeWebSocketConnector { cfg, onConnected, onTextMessage ->
        getWsClientFor(cfg).webSocket(
            urlString = cfg.wsUrl,
            request = { applyBearerAuth(cfg) }
        ) {
            activeSession = this
            try {
                onConnected { text ->
                    sendMutex.withLock {
                        send(Frame.Text(text))
                    }
                    true
                }
                for (frame in incoming) {
                    if (frame is Frame.Text) {
                        onTextMessage(frame.readText())
                    }
                }
                val reason = runCatching { closeReason.await() }.getOrNull()
                if (reason != null &&
                    (reason.code == WS_CLOSE_DEVICE_REVOKED ||
                        reason.message.equals("device_revoked", ignoreCase = true))
                ) {
                    val revokedReason = reason.message.ifBlank { "device_revoked" }
                    if (sessionRevokedReason == null) {
                        sessionRevokedReason = revokedReason
                        _incomingEvents.tryEmit(BridgeIncomingEvent.SessionRevoked(revokedReason))
                    }
                }
            } finally {
                if (activeSession === this) {
                    activeSession = null
                }
            }
        }
    }

    @Volatile
    private var activeSession: DefaultClientWebSocketSession? = null

    @Volatile
    private var activeTextSender: (suspend (String) -> Boolean)? = null

    @Volatile
    private var currentConfig: BridgeConfig = BridgeConfig()

    @Volatile
    private var userRequestedDisconnect: Boolean = true

    @Volatile
    private var connectionGeneration: Long = 0L

    @Volatile
    private var sessionRevokedReason: String? = null

    private var connectionLoopJob: Job? = null

    private val _status = MutableStateFlow(ConnectionStatus.PREVIEW)
    val status: StateFlow<ConnectionStatus> = _status.asStateFlow()

    private val _lastStatusMessage = MutableStateFlow("Preview mode · Connect PC companion anytime")
    val lastStatusMessage: StateFlow<String> = _lastStatusMessage.asStateFlow()

    private val _lastCommandAck = MutableStateFlow<BridgeCommandAck?>(null)
    val lastCommandAck: StateFlow<BridgeCommandAck?> = _lastCommandAck.asStateFlow()

    private val _reconnectState = MutableStateFlow(ReconnectState())
    val reconnectState: StateFlow<ReconnectState> = _reconnectState.asStateFlow()

    private val _reconnectAttempt = MutableStateFlow(0)
    val reconnectAttempt: StateFlow<Int> = _reconnectAttempt.asStateFlow()

    private val _negotiatedProtocolVersion = MutableStateFlow(PROTOCOL_VERSION)
    val negotiatedProtocolVersion: StateFlow<String> = _negotiatedProtocolVersion.asStateFlow()

    private val _enabledCapabilities = MutableStateFlow(BridgeCapabilities.allV12.toSet())
    val enabledCapabilities: StateFlow<Set<String>> = _enabledCapabilities.asStateFlow()

    private val _incomingEvents = MutableSharedFlow<BridgeIncomingEvent>(
        extraBufferCapacity = 64,
        onBufferOverflow = BufferOverflow.DROP_OLDEST
    )
    val incomingEvents: SharedFlow<BridgeIncomingEvent> = _incomingEvents.asSharedFlow()

    fun connect(config: BridgeConfig) {
        val validation = BridgeEndpointValidator.validate(config)
        if (!validation.isAllowed) {
            disconnect(toPreview = false)
            _status.value = ConnectionStatus.ERROR
            _lastStatusMessage.value = validation.reason
            return
        }

        val generation = ++connectionGeneration
        connectionLoopJob?.cancel()
        connectionLoopJob = null
        closeActiveSessionAsync()

        userRequestedDisconnect = false
        sessionRevokedReason = null
        currentConfig = config
        reconnectStrategy.reset()
        _reconnectAttempt.value = 0
        _reconnectState.value = ReconnectState()

        connectionLoopJob = scope.launch {
            runConnectionLoop(generation)
        }
    }

    fun retryNow() {
        if (userRequestedDisconnect) return
        connect(currentConfig)
    }

    private suspend fun runConnectionLoop(generation: Long) {
        var attempt = 0
        while (scope.isActive && !userRequestedDisconnect && generation == connectionGeneration) {
            val cfg = currentConfig
            sessionRevokedReason = null
            val isBt = cfg.mode == ConnectionMode.BLUETOOTH_RFCOMM
            val endpointLabel = if (isBt) {
                cfg.bluetoothDeviceName.trim().ifEmpty { cfg.bluetoothDeviceAddress.trim() }
            } else {
                "${cfg.effectiveHost}:${cfg.port}"
            }
            _status.value = ConnectionStatus.CONNECTING
            _lastStatusMessage.value = if (attempt == 0) {
                if (isBt) "Connecting Bluetooth RFCOMM to $endpointLabel..."
                else "Connecting Ktor WS to $endpointLabel (${cfg.mode.badge})..."
            } else {
                "Reconnecting (#$attempt) to $endpointLabel..."
            }

            var authRejected = false
            var failureSummary: String? = null

            try {
                val activeConnector = if (isBt) {
                    bluetoothConnector ?: throw IllegalStateException("Bluetooth RFCOMM connector is not configured.")
                } else {
                    wsConnector
                }
                activeConnector.openAndListen(
                    config = cfg,
                    onConnected = { sender ->
                        if (generation != connectionGeneration || userRequestedDisconnect) return@openAndListen
                        val activeConfig = currentConfig
                        activeTextSender = sender
                        attempt = 0
                        reconnectStrategy.reset()
                        _reconnectAttempt.value = 0
                        _reconnectState.value = ReconnectState()
                        _status.value = ConnectionStatus.CONNECTED
                        _lastStatusMessage.value = "Connected to ${activeConfig.pcName} (${activeConfig.mode.badge})"

                        // Protocol v1.2 handshake with capability negotiation
                        val hello = buildHelloHandshakeJson(activeConfig)
                        sender(hello.toString())
                    },
                    onTextMessage = { raw ->
                        if (generation == connectionGeneration && !userRequestedDisconnect) {
                            parseIncomingJson(raw)
                        }
                    }
                )

                activeTextSender = null
                if (userRequestedDisconnect || generation != connectionGeneration) {
                    break
                }
                val revoked = sessionRevokedReason
                if (revoked != null) {
                    authRejected = true
                    failureSummary = "Device access revoked by PC ($revoked). Pair again to reconnect."
                } else {
                    failureSummary = "Connection closed by host"
                }
                _status.value = ConnectionStatus.ERROR
                _lastStatusMessage.value = failureSummary
            } catch (ce: CancellationException) {
                activeTextSender = null
                throw ce
            } catch (t: Throwable) {
                activeTextSender = null
                if (userRequestedDisconnect || generation != connectionGeneration) {
                    break
                }

                val authCode = extractAuthRejectionCode(t)
                if (t is BluetoothAuthRejectedException) {
                    authRejected = true
                    failureSummary = t.message ?: "Bluetooth authentication rejected. Check Bearer token."
                } else if (authCode != null) {
                    authRejected = true
                    failureSummary = "Authentication rejected (HTTP $authCode). Check Bearer token."
                } else {
                    failureSummary = t.localizedMessage
                        ?: "Unable to reach $endpointLabel"
                }
                _status.value = ConnectionStatus.ERROR
                _lastStatusMessage.value = failureSummary
            }

            if (userRequestedDisconnect || generation != connectionGeneration) {
                break
            }

            val nextAttempt = attempt + 1
            when (
                val decision = reconnectStrategy.nextDecision(
                    attempt = nextAttempt,
                    isAuthRejected = authRejected,
                    autoReconnectEnabled = currentConfig.autoReconnect
                )
            ) {
                is ReconnectDecision.Stop -> {
                    _reconnectAttempt.value = 0
                    _reconnectState.value = ReconnectState(
                        isReconnecting = false,
                        attempt = 0,
                        nextDelayMs = 0L,
                        nextRetryAtMs = null,
                        lastFailureReason = failureSummary.takeIf { it.isNotBlank() } ?: decision.reason
                    )
                    break
                }

                is ReconnectDecision.Retry -> {
                    attempt = decision.attempt
                    _reconnectAttempt.value = attempt
                    val delaySeconds = String.format(Locale.US, "%.1f", decision.delayMs / 1000.0)
                    _reconnectState.value = ReconnectState(
                        isReconnecting = true,
                        attempt = attempt,
                        nextDelayMs = decision.delayMs,
                        nextRetryAtMs = System.currentTimeMillis() + decision.delayMs,
                        lastFailureReason = failureSummary
                    )
                    _lastStatusMessage.value = "Link lost · retrying in ${delaySeconds}s (attempt #$attempt)"
                    delayProvider(decision.delayMs)
                }
            }
        }
    }

    fun disconnect(toPreview: Boolean = true) {
        userRequestedDisconnect = true
        connectionGeneration++
        connectionLoopJob?.cancel()
        connectionLoopJob = null
        activeTextSender = null
        reconnectStrategy.reset()
        _reconnectAttempt.value = 0
        _reconnectState.value = ReconnectState()
        _negotiatedProtocolVersion.value = PROTOCOL_VERSION
        _enabledCapabilities.value = BridgeCapabilities.allV12.toSet()
        closeActiveSessionAsync()

        if (toPreview) {
            _status.value = ConnectionStatus.PREVIEW
            _lastStatusMessage.value = "Preview mode · Connect PC companion anytime"
        }
    }

    fun close() {
        disconnect(toPreview = false)
        val wsToClose: HttpClient?
        val restToClose: HttpClient?
        synchronized(clientLock) {
            wsToClose = cachedWsClient
            cachedWsClient = null
            restToClose = cachedRestClient
            cachedRestClient = null
        }
        scope.cancel()
        if (wsToClose != null || restToClose != null) {
            CoroutineScope(SupervisorJob() + ioDispatcher).launch {
                runCatching { wsToClose?.close() }
                runCatching { restToClose?.close() }
            }
        }
    }

    private fun closeActiveSessionAsync() {
        val session = activeSession
        activeSession = null
        if (session != null) {
            scope.launch {
                runCatching {
                    session.close(CloseReason(CloseReason.Codes.NORMAL, "User disconnected"))
                }
            }
        }
    }

    suspend fun testConnection(config: BridgeConfig): BridgeHealthResult {
        if (config.mode == ConnectionMode.BLUETOOTH_RFCOMM) {
            val validation = BridgeEndpointValidator.validate(config)
            return BridgeHealthResult(
                reachable = validation.isAllowed,
                latencyMs = 0L,
                message = if (validation.isAllowed) {
                    "Bluetooth RFCOMM ready (${validation.scopeLabel}). Tap Save & Connect to open tunnel."
                } else {
                    validation.reason
                },
                protocolVersion = PROTOCOL_VERSION
            )
        }
        return restClient.testConnection(config)
    }

    suspend fun sendMacroAction(config: BridgeConfig, macro: MacroButton): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.macroAction(macro))

    suspend fun sendMediaCommand(config: BridgeConfig, command: String, value: Int? = null): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.mediaCommand(command, value))

    suspend fun sendObsToggle(config: BridgeConfig, onAir: Boolean): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.obsToggle(onAir))

    suspend fun sendRuleToggle(config: BridgeConfig, ruleId: String, active: Boolean): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.ruleToggle(ruleId, active))

    suspend fun sendMasterAudioCommand(
        config: BridgeConfig,
        volumePercent: Int,
        isMuted: Boolean
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.masterAudio(volumePercent, isMuted)
    )

    suspend fun sendAudioOutputDevice(
        config: BridgeConfig,
        outputDevice: String
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.audioOutputDevice(outputDevice)
    )

    suspend fun sendAppAudioCommand(
        config: BridgeConfig,
        channelId: String,
        volumePercent: Int,
        isMuted: Boolean
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.appAudio(channelId, volumePercent, isMuted)
    )

    suspend fun sendMicCommand(
        config: BridgeConfig,
        volumePercent: Int,
        isMuted: Boolean
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.micAudio(volumePercent, isMuted)
    )

    suspend fun sendBrightnessCommand(config: BridgeConfig, brightnessPercent: Int): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.brightness(brightnessPercent))

    suspend fun sendPowerCommand(config: BridgeConfig, action: PcPowerAction): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.power(action))

    suspend fun sendPowerProfileCommand(config: BridgeConfig, preset: PowerProfilePreset): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.powerProfile(preset))

    suspend fun sendKillProcessCommand(config: BridgeConfig, pid: Int, name: String): Boolean =
        dispatchCommand(config, BridgeCommandPayloads.killProcess(pid, name))

    // --- Luixiang Desktop v1.2 Commands ---

    suspend fun sendAgentReply(
        config: BridgeConfig,
        promptId: String,
        decision: AgentPromptDecision,
        choiceLabel: String? = null
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.agentReply(promptId, decision, choiceLabel)
    )

    suspend fun sendNoteUpsert(
        config: BridgeConfig,
        note: DeskNote,
        deleted: Boolean = false
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.noteUpsert(note, deleted)
    )

    suspend fun sendStayAwakeSet(
        config: BridgeConfig,
        enabled: Boolean,
        durationMinutes: Int
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.stayAwakeSet(enabled, durationMinutes)
    )

    suspend fun sendPomodoroControl(
        config: BridgeConfig,
        command: String,
        durationMinutes: Int = 25
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.pomodoroControl(command, durationMinutes)
    )

    suspend fun sendNotchControl(
        config: BridgeConfig,
        action: NotchControlAction,
        viewId: String? = null
    ): Boolean = dispatchCommand(
        config,
        BridgeCommandPayloads.notchControl(action, viewId)
    )

    suspend fun sendShelfPush(
        config: BridgeConfig,
        kind: String,
        title: String,
        content: String
    ): Boolean = dispatchCommand(
        config = config,
        bodyJson = BridgeCommandPayloads.shelfPush(kind, title, content),
        restFallbackEndpoint = REST_SHELF_PUSH_ENDPOINT,
        allowRestWhenPreview = false
    )

    suspend fun sendPhoneStatus(
        config: BridgeConfig,
        batteryPercent: Int,
        isCharging: Boolean
    ): Boolean {
        if (_status.value != ConnectionStatus.CONNECTED) return false
        return dispatchCommand(
            config,
            BridgeCommandPayloads.phoneStatus(batteryPercent, isCharging)
        )
    }

    internal fun buildHelloHandshakeJson(config: BridgeConfig): JSONObject =
        BridgeCommandPayloads.buildHelloHandshake(config, PROTOCOL_VERSION)

    internal suspend fun dispatchCommand(
        config: BridgeConfig,
        bodyJson: JSONObject,
        restFallbackEndpoint: String? = null,
        allowRestWhenPreview: Boolean = false
    ): Boolean {
        val validation = BridgeEndpointValidator.validate(config)
        if (!validation.isAllowed) {
            return false
        }

        val sender = activeTextSender
        if (sender != null && _status.value == ConnectionStatus.CONNECTED) {
            return runCatching {
                sender(bodyJson.toString())
            }.getOrDefault(false)
        }

        if (config.mode == ConnectionMode.BLUETOOTH_RFCOMM) {
            return false
        }

        val fallbackEndpoint = restFallbackEndpoint?.takeIf { it == REST_SHELF_PUSH_ENDPOINT }
        if (fallbackEndpoint == null) {
            if (_status.value != ConnectionStatus.PREVIEW) {
                val disconnectedAck = BridgeCommandAck(
                    requestId = bodyJson.optString("requestId", ""),
                    commandType = bodyJson.optString("type", ""),
                    ok = false,
                    message = "Requires active WebSocket connection"
                )
                _lastCommandAck.value = disconnectedAck
                _incomingEvents.tryEmit(BridgeIncomingEvent.CommandAck(disconnectedAck))
            }
            return false
        }

        if (_status.value == ConnectionStatus.PREVIEW && !allowRestWhenPreview) {
            return false
        }

        return restClient.postFallbackCommand(
            config = config,
            endpoint = fallbackEndpoint,
            bodyJson = bodyJson,
            onResponseBody = ::parseIncomingJson,
            onFallbackAck = { ack ->
                _lastCommandAck.value = ack
                _incomingEvents.tryEmit(BridgeIncomingEvent.CommandAck(ack))
            }
        )
    }

    internal fun parseIncomingJson(raw: String) {
        val parsed = BridgeMessageParser.parse(raw, PROTOCOL_VERSION) ?: return
        parsed.negotiatedProtocolVersion?.let { _negotiatedProtocolVersion.value = it }
        parsed.resolvedCapabilities?.let { _enabledCapabilities.value = it }
        parsed.lastCommandAck?.let { _lastCommandAck.value = it }
        parsed.events.forEach { event ->
            when (event) {
                is BridgeIncomingEvent.HelloAck -> {
                    val provisionedToken = event.deviceToken?.trim().orEmpty()
                    if (provisionedToken.isNotEmpty()) {
                        val provisionedId = event.deviceId?.trim().orEmpty()
                        currentConfig = currentConfig.copy(
                            authToken = provisionedToken,
                            deviceId = provisionedId.ifEmpty { currentConfig.deviceId },
                            pairingSessionId = ""
                        )
                    } else if (currentConfig.pairingSessionId.isNotEmpty()) {
                        currentConfig = currentConfig.copy(pairingSessionId = "")
                    }
                }

                is BridgeIncomingEvent.SessionRevoked -> {
                    sessionRevokedReason = event.reason.ifBlank { "device_revoked" }
                }

                else -> Unit
            }
            _incomingEvents.tryEmit(event)
        }
    }
}
