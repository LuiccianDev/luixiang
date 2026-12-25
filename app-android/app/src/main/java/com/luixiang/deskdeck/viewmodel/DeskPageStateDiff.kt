package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskPageId

internal fun computeActivePages(
    enabledPageNames: List<String>,
    connectionStatus: ConnectionStatus,
    hasCapability: (String) -> Boolean
): List<DeskPageId> {
    val selected = enabledPageNames.mapNotNull { name ->
        DeskPageId.entries.firstOrNull { it.name == name }
    }.filterNot { it == DeskPageId.PRODUCTIVITY }
        .ifEmpty { DeskPageId.entries.filterNot { it == DeskPageId.PRODUCTIVITY } }

    if (connectionStatus != ConnectionStatus.CONNECTED) {
        return selected
    }

    val filtered = selected.filter { page ->
        if (!page.isV12Feature) return@filter true
        when (page) {
            DeskPageId.AGENTS_NOTCH -> hasCapability(BridgeCapabilities.AGENTS_MIRROR)
            DeskPageId.NOTCH_CONTROLS -> hasCapability(BridgeCapabilities.NOTCH_CONTROLS)
            DeskPageId.STAY_AWAKE -> hasCapability(BridgeCapabilities.STAY_AWAKE_POMODORO)
            DeskPageId.NOTES -> hasCapability(BridgeCapabilities.NOTES_SYNC)
            else -> true
        }
    }
    return filtered.ifEmpty { listOf(DeskPageId.HOME) }
}

internal fun areUiStatesEquivalentForPage(
    pageId: DeskPageId,
    old: DeskUiState,
    new: DeskUiState
): Boolean {
    if (old === new) return true
    return when (pageId) {
        DeskPageId.HOME -> {
            // Clock, media, and telemetry ticks are isolated in HomeOverviewPage leaf providers.
            old.config.pcName == new.config.pcName &&
                old.config.mode == new.config.mode &&
                old.connectionStatus == new.connectionStatus &&
                old.deviceBattery == new.deviceBattery &&
                old.sessionQuotaPercent == new.sessionQuotaPercent &&
                old.sessions == new.sessions &&
                old.weather == new.weather &&
                old.negotiatedProtocolVersion == new.negotiatedProtocolVersion &&
                old.enabledCapabilities == new.enabledCapabilities
        }

        DeskPageId.MUSIC -> {
            old.media == new.media &&
                old.connectionStatus == new.connectionStatus &&
                old.enabledCapabilities == new.enabledCapabilities
        }

        DeskPageId.DECK_GAUGES -> {
            // Ignores 1s clock/telemetry ticks and media seek/lyrics progress that Control Deck doesn't render.
            old.config.pcName == new.config.pcName &&
                old.config.mode == new.config.mode &&
                old.connectionStatus == new.connectionStatus &&
                old.reconnectState == new.reconnectState &&
                old.lastCommandAck == new.lastCommandAck &&
                old.activeMacroProfile == new.activeMacroProfile &&
                old.activeCustomProfileId == new.activeCustomProfileId &&
                old.customDeckProfiles == new.customDeckProfiles &&
                old.activePowerProfile == new.activePowerProfile &&
                old.macros == new.macros &&
                old.audioMixer == new.audioMixer &&
                old.isOnAir == new.isOnAir &&
                old.onAirSubtitle == new.onAirSubtitle &&
                old.media.source == new.media.source &&
                old.media.title == new.media.title &&
                old.media.artist == new.media.artist &&
                old.media.isPlaying == new.media.isPlaying &&
                old.media.volume == new.media.volume &&
                old.media.isMuted == new.media.isMuted
        }

        DeskPageId.PC_CONTROLS -> {
            old.audioMixer == new.audioMixer &&
                old.pcControls == new.pcControls &&
                old.media.volume == new.media.volume &&
                old.media.isMuted == new.media.isMuted
        }

        DeskPageId.AGENTS_NOTCH -> {
            old.agentPrompts == new.agentPrompts &&
                old.connectionStatus == new.connectionStatus &&
                old.negotiatedProtocolVersion == new.negotiatedProtocolVersion &&
                old.enabledCapabilities == new.enabledCapabilities &&
                old.sessions == new.sessions
        }

        DeskPageId.NOTCH_CONTROLS -> {
            old.notchStyle == new.notchStyle &&
                old.config.pcName == new.config.pcName &&
                old.connectionStatus == new.connectionStatus &&
                old.negotiatedProtocolVersion == new.negotiatedProtocolVersion &&
                old.enabledCapabilities == new.enabledCapabilities &&
                old.pendingShelfDraft == new.pendingShelfDraft
        }

        DeskPageId.STAY_AWAKE -> {
            old.stayAwake == new.stayAwake &&
                old.focusTimer == new.focusTimer
        }

        DeskPageId.NOTES -> {
            old.notes == new.notes &&
                old.config.pcName == new.config.pcName
        }

        DeskPageId.PRODUCTIVITY -> {
            // Clock, quickTimer, and stopwatch ticks are isolated in leaf providers.
            old.counterValue == new.counterValue
        }

        DeskPageId.TELEMETRY_DASHBOARD -> true
    }
}

internal val PREVIEW_AGENT_PROMPT_IDS: Set<String> =
    DefaultDeskData.defaultAgentPrompts.map { it.promptId }.toSet()

private val PREVIEW_NOTIFICATION_IDS: Set<String> =
    DefaultDeskData.defaultNotifications.map { it.id }.toSet()

private val PREVIEW_SESSION_IDS: Set<String> =
    DefaultDeskData.defaultSessions.map { it.id }.toSet()

private val PREVIEW_AUDIO_CHANNEL_IDS: Set<String> =
    DefaultDeskData.defaultAudioChannels.map { it.id }.toSet()

private val PREVIEW_BATTERY_NAMES: Set<String> =
    DefaultDeskData.defaultBatteries.map { it.name }.toSet()

internal fun stripPreviewAgentPrompts(
    prompts: List<AgentPromptItem>,
    previewIds: Set<String> = PREVIEW_AGENT_PROMPT_IDS
): List<AgentPromptItem> = prompts.filterNot { it.promptId in previewIds }

internal fun clearPreviewMocksOnConnect(
    state: DeskUiState,
    previewIds: Set<String> = PREVIEW_AGENT_PROMPT_IDS
): DeskUiState {
    val cleanedPrompts = stripPreviewAgentPrompts(state.agentPrompts, previewIds)
    val cleanedNotifications = state.notifications.filterNot { it.id in PREVIEW_NOTIFICATION_IDS }
    val cleanedToast = state.activeToastNotification?.takeUnless { it.id in PREVIEW_NOTIFICATION_IDS }
    val cleanedSessions = state.sessions.filterNot { it.id in PREVIEW_SESSION_IDS }
    val cleanedChannels = state.audioMixer.channels.filterNot { it.id in PREVIEW_AUDIO_CHANNEL_IDS }
    val cleanedBatteries = state.peripheralBatteries.filterNot { it.name in PREVIEW_BATTERY_NAMES }
    val hadMockQuota = state.sessionQuotaLabel == "Claude · 5-hour session" && state.sessionQuotaPercent == 34
    val resetOnAir = state.isOnAir && state.onAirSubtitle == "OBS live"
    return state.copy(
        agentPrompts = cleanedPrompts,
        notifications = cleanedNotifications,
        activeToastNotification = cleanedToast,
        sessions = cleanedSessions,
        audioMixer = state.audioMixer.copy(channels = cleanedChannels),
        peripheralBatteries = cleanedBatteries,
        sessionQuotaPercent = if (hadMockQuota) 0 else state.sessionQuotaPercent,
        sessionQuotaLabel = if (hadMockQuota) "" else state.sessionQuotaLabel,
        sessionQuotaReset = if (hadMockQuota) "" else state.sessionQuotaReset,
        isOnAir = if (resetOnAir) false else state.isOnAir,
        onAirSubtitle = if (resetOnAir) "OBS standby" else state.onAirSubtitle
    )
}

internal fun reconcileAgentPromptsForStatus(
    prompts: List<AgentPromptItem>,
    status: ConnectionStatus,
    previewIds: Set<String> = PREVIEW_AGENT_PROMPT_IDS
): List<AgentPromptItem> = when (status) {
    ConnectionStatus.CONNECTED -> stripPreviewAgentPrompts(prompts, previewIds)
    else -> prompts
}
