package com.luixiang.deskdeck.viewmodel

import android.app.Application
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import androidx.core.content.ContextCompat
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.luixiang.deskdeck.data.bridge.BridgeEndpointValidator
import com.luixiang.deskdeck.data.bridge.BluetoothRfcommConnector
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.AgentPromptDecision
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DeckProfilePreset
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.DeviceBatteryInfo
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.data.model.NotchControlAction
import com.luixiang.deskdeck.data.model.PairingQrPayload
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.model.QuickTimerState
import com.luixiang.deskdeck.data.model.StopwatchState
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.ui.theme.LocaleContextHelper
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

class DeskViewModel(application: Application) : AndroidViewModel(application) {

    private val prefsRepo = DeskPreferencesRepository.getInstance(application.applicationContext)
    private val bridgeClient = DeskDeckClient(
        bluetoothConnector = BluetoothRfcommConnector(application.applicationContext)
    )

    private val latestBattery = AtomicReference(DeviceBatteryInfo())
    private var batteryReceiverRegistered = false
    private val batteryReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            val info = extractBatteryInfo(intent) ?: return
            latestBattery.set(info)
            _uiState.update { state ->
                if (state.deviceBattery == info) state else state.copy(deviceBattery = info)
            }
        }
    }

    private val stopwatchRunningFlow = MutableStateFlow(false)
    internal val stopwatchLoopWakeups = AtomicInteger(0)

    private val appForegroundFlow = MutableStateFlow(true)
    internal val clockLoopWakeups = AtomicInteger(0)

    private var toastDismissJob: Job? = null
    private var feedbackDismissJob: Job? = null

    private val previewPromptIds: Set<String> = PREVIEW_AGENT_PROMPT_IDS

    private val _uiState = MutableStateFlow(DeskUiState())
    val uiState: StateFlow<DeskUiState> = _uiState.asStateFlow()

    private val clockAndTimers = DeskClockAndTimersCoordinator(
        scope = viewModelScope,
        uiState = _uiState,
        prefsRepo = prefsRepo,
        bridgeClient = bridgeClient,
        stopwatchRunningFlow = stopwatchRunningFlow,
        appForegroundFlow = appForegroundFlow,
        latestBattery = latestBattery,
        clockLoopWakeups = clockLoopWakeups,
        stopwatchLoopWakeups = stopwatchLoopWakeups,
        localeProvider = {
            LocaleContextHelper.resolveLocale(getApplication(), _uiState.value.config.language)
        }
    )

    private val sliderGuard = SliderOptimisticGuard()

    private val mediaAndControls = DeskMediaAndControlsCoordinator(
        scope = viewModelScope,
        uiState = _uiState,
        bridgeClient = bridgeClient,
        ensureCapability = ::ensureCapability,
        showFeedback = ::showFeedback,
        sliderGuard = sliderGuard
    )

    private val macrosAndNotes = DeskMacrosAndNotesCoordinator(
        scope = viewModelScope,
        uiState = _uiState,
        prefsRepo = prefsRepo,
        bridgeClient = bridgeClient,
        ensureCapability = ::ensureCapability,
        showFeedback = ::showFeedback,
        toggleMute = ::toggleMute,
        toggleMicMute = ::toggleMicMute
    )

    private val bridgeEventHandler = DeskBridgeEventHandler(
        scope = viewModelScope,
        uiState = _uiState,
        prefsRepo = prefsRepo,
        previewPromptIds = previewPromptIds,
        pushNotification = ::pushNotification,
        showFeedback = ::showFeedback,
        systemStatsDisabledMessage = {
            getApplication<Application>().getString(
                com.luixiang.deskdeck.R.string.capability_disabled_feedback,
                "System Stats"
            )
        },
        sliderGuard = sliderGuard
    )

    /**
     * Focused slow-changing appearance & window configuration flow.
     * Observed by [com.luixiang.deskdeck.MainActivity] so 1s clock/telemetry ticks never recompose [com.luixiang.deskdeck.ui.theme.DeskDeckTheme].
     */
    val appearanceState: StateFlow<AppearanceUiState> = _uiState
        .map { state ->
            AppearanceUiState(
                splashStyle = state.config.splashStyle,
                language = state.config.language,
                keepScreenOn = state.config.keepScreenOn,
                landscapeLock = state.config.landscapeLock
            )
        }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = AppearanceUiState()
        )

    val deckProfilesState: StateFlow<DeckProfilesUiState> = _uiState
        .map { state ->
            DeckProfilesUiState(
                activeMacroProfile = state.activeMacroProfile,
                activeCustomProfileId = state.activeCustomProfileId,
                customDeckProfiles = state.customDeckProfiles,
                macroProfiles = state.macroProfiles
            )
        }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = DeckProfilesUiState()
        )

    /**
     * Focused slow-changing bridge settings flow so opening or editing BridgeSettingsDialog
     * is completely isolated from 1s clock, lyrics, stopwatch, and telemetry ticks.
     */
    val bridgeSettingsState: StateFlow<BridgeSettingsUiState> = _uiState
        .map { state ->
            BridgeSettingsUiState(
                config = state.config,
                connectionStatus = state.connectionStatus,
                connectionMessage = state.connectionMessage,
                isTestingHealth = state.isTestingHealth,
                healthTestResult = state.healthTestResult,
                reconnectState = state.reconnectState,
                lastCommandAck = state.lastCommandAck,
                negotiatedProtocolVersion = state.negotiatedProtocolVersion,
                enabledCapabilities = state.enabledCapabilities
            )
        }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = BridgeSettingsUiState()
        )

    /**
     * Focused slow-changing feedback banner flow so transient toasts never recompose the pager shell.
     */
    val feedbackBannerState: StateFlow<String?> = _uiState
        .map { it.lastFeedbackBanner }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = null
        )

    /**
     * Isolated high-frequency / leaf sub-flows so 1s clock ticks, 100ms stopwatch ticks,
     * and timers only recompose the specific leaf widgets that display them.
     */
    val clockState: StateFlow<ClockSnapshot> = _uiState
        .map { it.clock }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.clock
        )

    val mediaState: StateFlow<MediaState> = _uiState
        .map { it.media }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.media
        )

    val telemetryState: StateFlow<SystemTelemetry> = _uiState
        .map { it.telemetry }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.telemetry
        )

    val stopwatchState: StateFlow<StopwatchState> = _uiState
        .map { it.stopwatch }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.stopwatch
        )

    val quickTimerState: StateFlow<QuickTimerState> = _uiState
        .map { it.quickTimer }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.quickTimer
        )

    val processSortModeState: StateFlow<ProcessSortMode> = _uiState
        .map { it.processSortMode }
        .distinctUntilChanged()
        .stateIn(
            scope = viewModelScope,
            started = SharingStarted.WhileSubscribed(5_000L),
            initialValue = _uiState.value.processSortMode
        )

    fun setAppForeground(isForeground: Boolean) {
        appForegroundFlow.value = isForeground
    }

    internal fun isClockLoopActive(): Boolean {
        val state = _uiState.value
        return appForegroundFlow.value ||
            state.connectionStatus == ConnectionStatus.CONNECTED ||
            state.focusTimer.isRunning ||
            state.quickTimer.isRunning ||
            state.stayAwake.enabled
    }

    /**
     * Returns a page-scoped [Flow] of [DeskUiState] that suppresses emissions when only fields
     * irrelevant to [pageId] (such as 1s clock ticks or background timers) change.
     */
    fun observePageState(pageId: DeskPageId): Flow<DeskUiState> =
        _uiState.distinctUntilChanged { old, new ->
            areUiStatesEquivalentForPage(pageId, old, new)
        }

    init {
        _uiState.update { it.copy(clock = clockAndTimers.readCurrentClock()) }
        registerBatteryObserver()
        observePreferences()
        observeBridge()
        observeSharedHostTelemetry()
        clockAndTimers.startClockAndBatteryLoop()
        clockAndTimers.startStopwatchLoop()
    }

    private fun registerBatteryObserver() {
        runCatching {
            val stickyIntent = ContextCompat.registerReceiver(
                getApplication(),
                batteryReceiver,
                IntentFilter(Intent.ACTION_BATTERY_CHANGED),
                ContextCompat.RECEIVER_NOT_EXPORTED
            )
            batteryReceiverRegistered = true
            extractBatteryInfo(stickyIntent)?.let { info ->
                latestBattery.set(info)
                _uiState.update { it.copy(deviceBattery = info) }
            }
        }
    }

    private fun extractBatteryInfo(intent: Intent?): DeviceBatteryInfo? {
        if (intent == null) return null
        val level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
        val scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
        val status = intent.getIntExtra(BatteryManager.EXTRA_STATUS, -1)
        val pct = if (level >= 0 && scale > 0) (level * 100) / scale else return null
        val charging = status == BatteryManager.BATTERY_STATUS_CHARGING ||
            status == BatteryManager.BATTERY_STATUS_FULL
        return DeviceBatteryInfo(percent = pct, isCharging = charging)
    }

    private fun observeSharedHostTelemetry() {
        viewModelScope.launch {
            HostTelemetryRepository.telemetry.collect { liveTelemetry ->
                _uiState.update { it.copy(telemetry = liveTelemetry) }
            }
        }
        viewModelScope.launch {
            HostTelemetryRepository.monitorStatus.collect { monitor ->
                val isMonitorLive = monitor.transportMode == TelemetryTransportMode.WEBSOCKET ||
                    monitor.transportMode == TelemetryTransportMode.HTTP_POLL
                if (isMonitorLive) {
                    _uiState.update { state ->
                        val filtered = stripPreviewAgentPrompts(state.agentPrompts, previewPromptIds)
                        if (filtered.size == state.agentPrompts.size) state else state.copy(agentPrompts = filtered)
                    }
                }
            }
        }
        viewModelScope.launch {
            HostTelemetryRepository.alertEvents.collect { alert ->
                pushNotification(
                    DeskNotification(
                        id = alert.id,
                        title = alert.title,
                        body = alert.message,
                        timestamp = "just now",
                        accentKey = "red"
                    )
                )
            }
        }
    }

    private fun observePreferences() {
        viewModelScope.launch {
            prefsRepo.bridgeConfigFlow.collectLatest { cfg ->
                _uiState.update { state ->
                    state.copy(
                        config = cfg,
                        weather = state.weather.copy(city = cfg.cityName.ifBlank { "Tallinn" })
                    )
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.activeMacroProfileFlow.collectLatest { profileId ->
                _uiState.update { state ->
                    if (state.activeCustomProfileId != null) {
                        state.copy(activeMacroProfile = profileId)
                    } else {
                        val deck = state.macroProfiles[profileId]
                            ?: DefaultDeskData.defaultMacrosByProfile[profileId]
                            ?: DefaultDeskData.defaultMacros
                        state.copy(activeMacroProfile = profileId, macros = deck)
                    }
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.activePowerProfileFlow.collectLatest { preset ->
                _uiState.update { state ->
                    if (state.activePowerProfile == preset) state else state.copy(activePowerProfile = preset)
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.macroProfilesFlow.collectLatest { profiles ->
                _uiState.update { state ->
                    if (state.activeCustomProfileId != null) {
                        state.copy(macroProfiles = profiles)
                    } else {
                        val deck = profiles[state.activeMacroProfile]
                            ?: DefaultDeskData.defaultMacrosByProfile[state.activeMacroProfile]
                            ?: DefaultDeskData.defaultMacros
                        state.copy(macroProfiles = profiles, macros = deck)
                    }
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.customDeckProfilesFlow.collectLatest { customProfiles ->
                _uiState.update { state ->
                    val activeCustom = state.activeCustomProfileId?.let { id ->
                        customProfiles.firstOrNull { it.id == id }
                    }
                    when {
                        activeCustom != null -> state.copy(
                            customDeckProfiles = customProfiles,
                            macros = activeCustom.macros
                        )
                        state.activeCustomProfileId != null -> {
                            val fallback = state.macroProfiles[state.activeMacroProfile]
                                ?: DefaultDeskData.defaultMacrosByProfile[state.activeMacroProfile]
                                ?: DefaultDeskData.defaultMacros
                            state.copy(
                                customDeckProfiles = customProfiles,
                                activeCustomProfileId = null,
                                macros = fallback
                            )
                        }
                        else -> state.copy(customDeckProfiles = customProfiles)
                    }
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.activeCustomProfileIdFlow.collectLatest { customId ->
                _uiState.update { state ->
                    if (customId == null) {
                        val fallback = state.macroProfiles[state.activeMacroProfile]
                            ?: DefaultDeskData.defaultMacrosByProfile[state.activeMacroProfile]
                            ?: DefaultDeskData.defaultMacros
                        state.copy(activeCustomProfileId = null, macros = fallback)
                    } else {
                        val match = state.customDeckProfiles.firstOrNull { it.id == customId }
                        if (match != null) {
                            state.copy(activeCustomProfileId = customId, macros = match.macros)
                        } else {
                            state.copy(activeCustomProfileId = customId)
                        }
                    }
                }
            }
        }
        viewModelScope.launch {
            prefsRepo.todayTasksFlow.collectLatest { tasks ->
                _uiState.update { it.copy(todayTasks = tasks) }
            }
        }
        viewModelScope.launch {
            prefsRepo.devOpsTasksFlow.collectLatest { tasks ->
                _uiState.update { it.copy(devOpsTasks = tasks) }
            }
        }
        viewModelScope.launch {
            prefsRepo.rulesFlow.collectLatest { rules ->
                _uiState.update { it.copy(rules = rules) }
            }
        }
        viewModelScope.launch {
            prefsRepo.counterFlow.collectLatest { counter ->
                _uiState.update { it.copy(counterValue = counter) }
            }
        }
        viewModelScope.launch {
            prefsRepo.notesFlow.collectLatest { notes ->
                _uiState.update { it.copy(notes = sortDeskNotes(notes)) }
            }
        }
        viewModelScope.launch {
            prefsRepo.stayAwakeMinutesFlow.collectLatest { mins ->
                _uiState.update { state ->
                    val current = state.stayAwake
                    state.copy(
                        stayAwake = current.copy(
                            durationMinutes = mins,
                            remainingSeconds = if (current.enabled) current.remainingSeconds else mins * 60
                        )
                    )
                }
            }
        }
    }

    private fun observeBridge() {
        viewModelScope.launch {
            bridgeClient.status.collect { status ->
                _uiState.update { state ->
                    val reconciledPrompts = reconcileAgentPromptsForStatus(
                        prompts = state.agentPrompts,
                        status = status,
                        previewIds = previewPromptIds
                    )
                    if (status == ConnectionStatus.PREVIEW) {
                        state.copy(
                            connectionStatus = status,
                            negotiatedProtocolVersion = DeskDeckClient.PROTOCOL_VERSION,
                            enabledCapabilities = BridgeCapabilities.allV12.toSet(),
                            agentPrompts = reconciledPrompts
                        )
                    } else if (status == ConnectionStatus.CONNECTED) {
                        HostTelemetryRepository.clearPreviewDetails()
                        clearPreviewMocksOnConnect(state, previewPromptIds).copy(
                            connectionStatus = status
                        )
                    } else {
                        state.copy(
                            connectionStatus = status,
                            agentPrompts = reconciledPrompts
                        )
                    }
                }
            }
        }
        viewModelScope.launch {
            bridgeClient.lastStatusMessage.collect { msg ->
                _uiState.update { it.copy(connectionMessage = msg) }
            }
        }
        viewModelScope.launch {
            bridgeClient.lastCommandAck.collect { ack ->
                _uiState.update { it.copy(lastCommandAck = ack) }
            }
        }
        viewModelScope.launch {
            bridgeClient.reconnectAttempt.collect { attempt ->
                _uiState.update { it.copy(reconnectAttempt = attempt) }
            }
        }
        viewModelScope.launch {
            bridgeClient.reconnectState.collect { reconnect ->
                _uiState.update { it.copy(reconnectState = reconnect) }
            }
        }
        viewModelScope.launch {
            bridgeClient.negotiatedProtocolVersion.collect { version ->
                _uiState.update { it.copy(negotiatedProtocolVersion = version) }
            }
        }
        viewModelScope.launch {
            bridgeClient.enabledCapabilities.collect { caps ->
                _uiState.update { it.copy(enabledCapabilities = caps) }
            }
        }
        viewModelScope.launch {
            bridgeClient.incomingEvents.collect { event ->
                bridgeEventHandler.handle(event)
            }
        }
    }

    // --- PC Bridge Controls ---

    fun saveBridgeConfig(config: BridgeConfig, connectNow: Boolean = false) {
        viewModelScope.launch {
            val saved = runCatching { prefsRepo.saveBridgeConfig(config) }
            if (saved.isFailure) {
                val msg = saved.exceptionOrNull()?.message
                    ?: "Secure credential vault unavailable on this device."
                showFeedback(msg)
                return@launch
            }
            if (connectNow) {
                bridgeClient.connect(config)
            }
        }
    }

    fun setSplashStyle(splashStyle: com.luixiang.deskdeck.data.model.AppSplashStyle) {
        val updated = _uiState.value.config.copy(splashStyle = splashStyle)
        _uiState.update { it.copy(config = updated) }
        viewModelScope.launch {
            prefsRepo.saveBridgeDisplayPrefs(updated)
        }
    }

    fun setAppLanguage(language: AppLanguage) {
        val updated = _uiState.value.config.copy(language = language)
        _uiState.update { it.copy(config = updated) }
        clockAndTimers.refreshClockNow()
        viewModelScope.launch {
            prefsRepo.saveBridgeDisplayPrefs(updated)
        }
    }

    fun setAmbientMotionEnabled(enabled: Boolean) {
        val updated = _uiState.value.config.copy(ambientMotionEnabled = enabled)
        _uiState.update { it.copy(config = updated) }
        viewModelScope.launch {
            prefsRepo.saveBridgeDisplayPrefs(updated)
        }
    }

    fun setShowBottomQuickControls(enabled: Boolean) {
        val updated = _uiState.value.config.copy(showBottomQuickControls = enabled)
        _uiState.update { it.copy(config = updated) }
        viewModelScope.launch {
            prefsRepo.saveBridgeDisplayPrefs(updated)
        }
    }

    fun retryBridgeNow() {
        bridgeClient.retryNow()
    }

    fun disconnectToPreview() {
        bridgeClient.disconnect(toPreview = true)
    }

    fun testBridgeHealth(config: BridgeConfig) {
        viewModelScope.launch {
            _uiState.update { it.copy(isTestingHealth = true, healthTestResult = null) }
            val result = bridgeClient.testConnection(config)
            _uiState.update { it.copy(isTestingHealth = false, healthTestResult = result) }
        }
    }

    fun applyPairingQr(payload: PairingQrPayload, connectNow: Boolean = false) {
        val updated = _uiState.value.config.copy(
            mode = ConnectionMode.WIFI_LAN,
            host = payload.host,
            port = payload.port,
            certSha256 = BridgeEndpointValidator.normalizeSha256(payload.certSha256) ?: payload.certSha256,
            pairingSessionId = payload.sessionId
        )
        saveBridgeConfig(updated, connectNow = connectNow)
        showFeedback("Applied LAN TLS pin for ${payload.host}:${payload.port}")
    }

    // --- Stream Deck Macro Profiles & Power Profile ---

    fun selectMacroProfile(profileId: MacroProfileId) = macrosAndNotes.selectMacroProfile(profileId)

    fun selectCustomDeckProfile(profileId: String) = macrosAndNotes.selectCustomDeckProfile(profileId)

    fun createCustomDeckProfile(
        name: String,
        preset: DeckProfilePreset,
        macros: List<MacroButton>
    ) = macrosAndNotes.createCustomDeckProfile(name, preset, macros)

    fun deleteCustomDeckProfile(profileId: String) = macrosAndNotes.deleteCustomDeckProfile(profileId)

    fun selectPowerProfile(preset: PowerProfilePreset) = macrosAndNotes.selectPowerProfile(preset)

    fun triggerMacro(macro: MacroButton, onOpenSettings: () -> Unit) =
        macrosAndNotes.triggerMacro(macro, onOpenSettings)

    fun saveMacro(macro: MacroButton) = macrosAndNotes.saveMacro(macro)

    fun deleteMacro(macroId: String) = macrosAndNotes.deleteMacro(macroId)

    fun resetDefaultMacros() = macrosAndNotes.resetDefaultMacros()

    fun focusSession(session: AgentSession) = macrosAndNotes.focusSession(session)

    // --- Per-App Audio Mixer, PC Microphone, Display Brightness & Power ---

    fun setAppChannelVolume(channelId: String, volume: Int) =
        mediaAndControls.setAppChannelVolume(channelId, volume)

    fun toggleAppChannelMute(channelId: String) =
        mediaAndControls.toggleAppChannelMute(channelId)

    fun setMicVolume(volume: Int) = mediaAndControls.setMicVolume(volume)

    fun toggleMicMute() = mediaAndControls.toggleMicMute()

    fun setDisplayBrightness(percent: Int) = mediaAndControls.setDisplayBrightness(percent)

    fun triggerPowerAction(action: PcPowerAction) = mediaAndControls.triggerPowerAction(action)

    fun setProcessSortMode(mode: ProcessSortMode) = mediaAndControls.setProcessSortMode(mode)

    fun terminateProcess(process: PcProcessInfo) = mediaAndControls.terminateProcess(process)

    // --- Media Controls ---

    fun togglePlayPause() = mediaAndControls.togglePlayPause()

    fun skipNextTrack() = mediaAndControls.skipNextTrack()

    fun skipPrevTrack() = mediaAndControls.skipPrevTrack()

    fun seekMedia(positionSec: Int) = mediaAndControls.seekMedia(positionSec)

    fun setVolume(volume: Int) = mediaAndControls.setVolume(volume)

    fun toggleMute() = mediaAndControls.toggleMute()

    fun selectAudioOutputDevice(device: String) = mediaAndControls.selectAudioOutputDevice(device)

    fun setMasterVolume(volume: Int) = mediaAndControls.setMasterVolume(volume)

    // --- Focus Timer, Quick Timer, Stopwatch, Counter ---

    fun toggleFocusTimer() = clockAndTimers.toggleFocusTimer()

    fun resetFocusTimer() = clockAndTimers.resetFocusTimer()

    fun skipFocusTimer() = clockAndTimers.skipFocusTimer()

    fun startQuickTimerMinutes(minutes: Int) = clockAndTimers.startQuickTimerMinutes(minutes)

    fun toggleQuickTimer() = clockAndTimers.toggleQuickTimer()

    fun toggleStopwatch() = clockAndTimers.toggleStopwatch()

    fun resetStopwatch() = clockAndTimers.resetStopwatch()

    fun adjustCounter(delta: Int) = clockAndTimers.adjustCounter(delta)

    fun resetCounter() = clockAndTimers.resetCounter()

    // --- Luixiang Desktop v1.2 Features: Agents, Stay Awake, Notes, Notch & Shelf ---

    fun replyToAgentPrompt(
        promptId: String,
        decision: AgentPromptDecision,
        choiceLabel: String? = null
    ) = macrosAndNotes.replyToAgentPrompt(promptId, decision, choiceLabel)

    fun setStayAwakeDuration(minutes: Int) = macrosAndNotes.setStayAwakeDuration(minutes)

    fun toggleStayAwake() = macrosAndNotes.toggleStayAwake()

    fun upsertNote(noteId: String?, title: String, body: String, pinned: Boolean) =
        macrosAndNotes.upsertNote(noteId, title, body, pinned)

    fun toggleNotePin(noteId: String) = macrosAndNotes.toggleNotePin(noteId)

    fun deleteNote(noteId: String) = macrosAndNotes.deleteNote(noteId)

    fun triggerNotchControl(action: NotchControlAction, viewId: String? = null) =
        macrosAndNotes.triggerNotchControl(action, viewId)

    fun pushQuickShelfItem(kind: String, title: String, content: String) =
        macrosAndNotes.pushQuickShelfItem(kind, title, content)

    fun handleSharedText(subject: String?, content: String?) =
        macrosAndNotes.handleSharedText(subject, content)

    fun clearPendingShelfDraft() = macrosAndNotes.clearPendingShelfDraft()

    // --- Tasks, Rules, Studio, Notifications, Quotes ---

    fun toggleTodayTask(taskId: String) = macrosAndNotes.toggleTodayTask(taskId)

    fun addTodayTask(title: String) = macrosAndNotes.addTodayTask(title)

    fun toggleDevOpsTask(taskId: String) = macrosAndNotes.toggleDevOpsTask(taskId)

    fun toggleRule(ruleId: String) = macrosAndNotes.toggleRule(ruleId)

    fun toggleRulesPaused() = macrosAndNotes.toggleRulesPaused()

    fun toggleOnAir() = macrosAndNotes.toggleOnAir()

    fun clearNotifications() {
        toastDismissJob?.cancel()
        toastDismissJob = null
        _uiState.update { it.copy(notifications = emptyList(), activeToastNotification = null) }
    }

    fun triggerSampleWebhookNotification() {
        pushNotification(
            DeskNotification(
                id = UUID.randomUUID().toString(),
                title = "Deploy",
                body = "Production is live",
                timestamp = "just now",
                accentKey = "green"
            )
        )
    }

    private fun pushNotification(notification: DeskNotification) {
        _uiState.update { state ->
            state.copy(
                notifications = (listOf(notification) + state.notifications).take(12),
                activeToastNotification = notification
            )
        }
        toastDismissJob?.cancel()
        toastDismissJob = viewModelScope.launch {
            delay(4500L)
            _uiState.update { state ->
                if (state.activeToastNotification?.id == notification.id) {
                    state.copy(activeToastNotification = null)
                } else state
            }
        }
    }

    fun cycleQuote() {
        _uiState.update { state ->
            if (state.quotes.isEmpty()) state
            else state.copy(currentQuoteIndex = (state.currentQuoteIndex + 1) % state.quotes.size)
        }
    }

    private fun ensureCapability(capability: String, label: String): Boolean {
        val state = _uiState.value
        if (state.connectionStatus == ConnectionStatus.CONNECTED && !state.hasCapability(capability)) {
            showFeedback(
                getApplication<Application>().getString(
                    com.luixiang.deskdeck.R.string.capability_disabled_feedback,
                    label
                )
            )
            return false
        }
        return true
    }

    private fun showFeedback(message: String) {
        _uiState.update { it.copy(lastFeedbackBanner = message) }
        feedbackDismissJob?.cancel()
        feedbackDismissJob = viewModelScope.launch {
            delay(2400L)
            _uiState.update { state ->
                if (state.lastFeedbackBanner == message) state.copy(lastFeedbackBanner = null) else state
            }
        }
    }

    override fun onCleared() {
        toastDismissJob?.cancel()
        feedbackDismissJob?.cancel()
        if (batteryReceiverRegistered) {
            runCatching { getApplication<Application>().unregisterReceiver(batteryReceiver) }
            batteryReceiverRegistered = false
        }
        bridgeClient.close()
        super.onCleared()
    }
}
