package com.luixiang.deskdeck.viewmodel

import androidx.compose.runtime.Immutable
import com.luixiang.deskdeck.data.bridge.BridgeCommandAck
import com.luixiang.deskdeck.data.bridge.BridgeHealthResult
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.bridge.ReconnectState
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentSession
import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.AutomationRule
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.CalendarEvent
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.CustomDeckProfile
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.DeskPageId
import com.luixiang.deskdeck.data.model.DeskTask
import com.luixiang.deskdeck.data.model.DevOpsStatus
import com.luixiang.deskdeck.data.model.DeviceBatteryInfo
import com.luixiang.deskdeck.data.model.FocusTimerState
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.data.model.PcAudioMixerState
import com.luixiang.deskdeck.data.model.PcQuickControlState
import com.luixiang.deskdeck.data.model.PeripheralBattery
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.model.QuickTimerState
import com.luixiang.deskdeck.data.model.QuoteItem
import com.luixiang.deskdeck.data.model.StayAwakeState
import com.luixiang.deskdeck.data.model.StopwatchState
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.WeatherInfo

@Immutable
data class AppearanceUiState(
    val splashStyle: AppSplashStyle = AppSplashStyle.EDITORIAL_FULL_BLEED,
    val language: AppLanguage = AppLanguage.SYSTEM,
    val keepScreenOn: Boolean = true,
    val landscapeLock: Boolean = false
)

@Immutable
data class DeckProfilesUiState(
    val activeMacroProfile: MacroProfileId = MacroProfileId.WORK,
    val activeCustomProfileId: String? = null,
    val customDeckProfiles: List<CustomDeckProfile> = emptyList(),
    val macroProfiles: Map<MacroProfileId, List<MacroButton>> = DefaultDeskData.defaultMacrosByProfile
)

@Immutable
data class BridgeSettingsUiState(
    val config: BridgeConfig = BridgeConfig(),
    val connectionStatus: ConnectionStatus = ConnectionStatus.PREVIEW,
    val connectionMessage: String = "Preview mode · Connect PC companion anytime",
    val isTestingHealth: Boolean = false,
    val healthTestResult: BridgeHealthResult? = null,
    val reconnectState: ReconnectState = ReconnectState(),
    val lastCommandAck: BridgeCommandAck? = null,
    val negotiatedProtocolVersion: String = DeskDeckClient.PROTOCOL_VERSION,
    val enabledCapabilities: Set<String> = BridgeCapabilities.allV12.toSet()
) {
    fun hasCapability(capability: String): Boolean {
        if (connectionStatus != ConnectionStatus.CONNECTED) return true
        return enabledCapabilities.contains(capability)
    }

    val activePages: List<DeskPageId>
        get() = computeActivePages(
            enabledPageNames = config.enabledPages,
            connectionStatus = connectionStatus,
            hasCapability = ::hasCapability
        )
}

@Immutable
data class ClockSnapshot(
    val hour24: Int = 20,
    val minute: Int = 31,
    val second: Int = 0,
    val dateFormatted: String = "Saturday 7 November",
    val monthYearLabel: String = "NOVEMBER 2026",
    val weekOfYear: Int = 45,
    val dayOfMonth: Int = 8,
    val year: Int = 2026,
    val monthZeroBased: Int = 10,
    val dayProgress: Float = 0.86f,
    val weekProgress: Float = 0.84f,
    val monthProgress: Float = 0.23f,
    val yearProgress: Float = 0.852f
)

@Immutable
data class DeskUiState(
    val config: BridgeConfig = BridgeConfig(),
    val connectionStatus: ConnectionStatus = ConnectionStatus.PREVIEW,
    val connectionMessage: String = "Preview mode · Connect PC companion anytime",
    val clock: ClockSnapshot = ClockSnapshot(),
    val deviceBattery: DeviceBatteryInfo = DeviceBatteryInfo(),
    val telemetry: SystemTelemetry = SystemTelemetry(),
    val media: MediaState = MediaState(),
    val activeMacroProfile: MacroProfileId = MacroProfileId.WORK,
    val activeCustomProfileId: String? = null,
    val customDeckProfiles: List<CustomDeckProfile> = emptyList(),
    val activePowerProfile: PowerProfilePreset = PowerProfilePreset.PERFORMANCE,
    val macroProfiles: Map<MacroProfileId, List<MacroButton>> = DefaultDeskData.defaultMacrosByProfile,
    val macros: List<MacroButton> = DefaultDeskData.defaultMacros,
    val audioMixer: PcAudioMixerState = PcAudioMixerState(),
    val pcControls: PcQuickControlState = PcQuickControlState(),
    val processSortMode: ProcessSortMode = ProcessSortMode.CPU,
    val devOps: DevOpsStatus = DevOpsStatus(),
    val devOpsTasks: List<DeskTask> = DefaultDeskData.defaultDevOpsTasks,
    val todayTasks: List<DeskTask> = DefaultDeskData.defaultTodayTasks,
    val notifications: List<DeskNotification> = DefaultDeskData.defaultNotifications,
    val activeToastNotification: DeskNotification? = null,
    val sessions: List<AgentSession> = DefaultDeskData.defaultSessions,
    val sessionQuotaPercent: Int = 34,
    val sessionQuotaLabel: String = "Claude · 5-hour session",
    val sessionQuotaReset: String = "resets in 2 h 36 min",
    val rules: List<AutomationRule> = DefaultDeskData.defaultRules,
    val rulesPaused: Boolean = false,
    val isOnAir: Boolean = true,
    val onAirSubtitle: String = "OBS live",
    val peripheralBatteries: List<PeripheralBattery> = DefaultDeskData.defaultBatteries,
    val weather: WeatherInfo = WeatherInfo(),
    val calendarEvents: List<CalendarEvent> = DefaultDeskData.defaultEvents,
    val quotes: List<QuoteItem> = DefaultDeskData.defaultQuotes,
    val currentQuoteIndex: Int = 0,
    val focusTimer: FocusTimerState = FocusTimerState(),
    val quickTimer: QuickTimerState = QuickTimerState(),
    val stopwatch: StopwatchState = StopwatchState(),
    val counterValue: Int = 0,
    val lastFeedbackBanner: String? = null,
    val healthTestResult: BridgeHealthResult? = null,
    val isTestingHealth: Boolean = false,
    val lastCommandAck: BridgeCommandAck? = null,
    val reconnectAttempt: Int = 0,
    val reconnectState: ReconnectState = ReconnectState(),
    val negotiatedProtocolVersion: String = DeskDeckClient.PROTOCOL_VERSION,
    val enabledCapabilities: Set<String> = BridgeCapabilities.allV12.toSet(),
    val notchStyle: String = "pill",
    val agentPrompts: List<AgentPromptItem> = DefaultDeskData.defaultAgentPrompts,
    val notes: List<DeskNote> = DefaultDeskData.defaultNotes,
    val stayAwake: StayAwakeState = StayAwakeState(),
    val pendingShelfDraft: String? = null
) {
    fun hasCapability(capability: String): Boolean {
        if (connectionStatus != ConnectionStatus.CONNECTED) return true
        return enabledCapabilities.contains(capability)
    }

    val activePages: List<DeskPageId>
        get() = computeActivePages(
            enabledPageNames = config.enabledPages,
            connectionStatus = connectionStatus,
            hasCapability = ::hasCapability
        )
}

internal fun DeskUiState.activeDeckLabel(): String =
    activeCustomProfileId?.let { cid ->
        customDeckProfiles.firstOrNull { it.id == cid }?.name
    } ?: activeMacroProfile.label

internal fun sortDeskNotes(notes: List<DeskNote>): List<DeskNote> =
    notes.sortedWith(
        compareByDescending<DeskNote> { it.pinned }.thenByDescending { it.updatedAtMs }
    )
