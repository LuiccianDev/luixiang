package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.StayAwakeState
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.data.telemetry.TelemetrySamplePayload
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.Locale

/**
 * Handles incoming [BridgeIncomingEvent] dispatches for [DeskViewModel],
 * keeping telemetry publishing centralized in [HostTelemetryRepository].
 */
internal class DeskBridgeEventHandler(
    private val scope: CoroutineScope,
    private val uiState: MutableStateFlow<DeskUiState>,
    private val prefsRepo: DeskPreferencesRepository,
    private val previewPromptIds: Set<String>,
    private val pushNotification: (DeskNotification) -> Unit,
    private val showFeedback: (String) -> Unit,
    private val systemStatsDisabledMessage: () -> String,
    private val sliderGuard: SliderOptimisticGuard = SliderOptimisticGuard()
) {
    fun handle(event: BridgeIncomingEvent) {
        when (event) {
            is BridgeIncomingEvent.HelloAck -> {
                val proto = event.protocolVersion ?: DeskDeckClient.PROTOCOL_VERSION
                val versionLabel = event.serverVersion?.let { " v$it" }.orEmpty()
                val hostLabel = event.serverName ?: uiState.value.config.pcName
                val modeLabel = event.bindMode?.uppercase() ?: uiState.value.config.mode.badge
                val resolvedCaps = event.enabledCapabilities.toSet()
                val provisionedToken = event.deviceToken?.trim().orEmpty()
                val provisionedDeviceId = event.deviceId?.trim().orEmpty()
                HostTelemetryRepository.clearPreviewDetails()
                uiState.update { state ->
                    val updatedConfig = if (provisionedToken.isNotEmpty()) {
                        state.config.copy(
                            authToken = provisionedToken,
                            deviceId = provisionedDeviceId.ifEmpty { state.config.deviceId },
                            pairingSessionId = ""
                        )
                    } else if (provisionedDeviceId.isNotEmpty() && state.config.deviceId.isBlank()) {
                        state.config.copy(
                            deviceId = provisionedDeviceId,
                            pairingSessionId = ""
                        )
                    } else if (state.config.pairingSessionId.isNotEmpty()) {
                        state.config.copy(pairingSessionId = "")
                    } else {
                        state.config
                    }
                    clearPreviewMocksOnConnect(state, previewPromptIds).copy(
                        config = updatedConfig,
                        negotiatedProtocolVersion = proto,
                        enabledCapabilities = resolvedCaps,
                        notchStyle = event.notchStyle ?: state.notchStyle,
                        connectionMessage = "Connected · $hostLabel$versionLabel ($modeLabel · v$proto)"
                    )
                }
                if (provisionedToken.isNotEmpty()) {
                    scope.launch {
                        prefsRepo.persistProvisionedDeviceCredentials(
                            deviceId = provisionedDeviceId,
                            deviceToken = provisionedToken
                        )
                    }
                }
                if (proto == DeskDeckClient.PROTOCOL_VERSION &&
                    !resolvedCaps.contains(BridgeCapabilities.SYSTEM_STATS)
                ) {
                    showFeedback(systemStatsDisabledMessage())
                }
            }

            is BridgeIncomingEvent.SessionRevoked -> {
                uiState.update { state ->
                    state.copy(
                        config = state.config.copy(
                            deviceId = "",
                            authToken = "",
                            pairingSessionId = ""
                        ),
                        connectionMessage = "Device revoked by PC (${event.reason}). Re-pair to connect."
                    )
                }
                scope.launch {
                    prefsRepo.clearRevokedCredentials()
                }
                showFeedback("Device access revoked on PC. Pair again to reconnect.")
            }

            is BridgeIncomingEvent.CommandAck -> {
                val ack = event.ack
                if (!ack.ok) {
                    showFeedback("PC rejected ${ack.commandType}: ${ack.message}")
                }
            }

            is BridgeIncomingEvent.SystemUpdate -> {
                HostTelemetryRepository.publishSample(
                    TelemetrySamplePayload(
                        cpuPercent = event.cpuPercent,
                        cpuTempC = event.cpuTempC,
                        cpuModel = event.cpuModel,
                        gpuPercent = event.gpuPercent,
                        gpuTempC = event.gpuTempC,
                        gpuPowerW = event.gpuPowerW,
                        gpuModel = event.gpuModel,
                        ramUsedGb = event.ramUsedGb,
                        ramTotalGb = event.ramTotalGb,
                        vramUsedGb = event.vramUsedGb,
                        vramTotalGb = event.vramTotalGb,
                        netDownKbps = event.netDownKbps,
                        netUpKbps = event.netUpKbps,
                        pingMs = event.pingMs,
                        packetLossPercent = event.packetLossPercent,
                        uptimeText = event.uptimeText,
                        disks = event.disks,
                        processes = event.processes,
                        hostBatteryPercent = event.hostBatteryPercent,
                        hostBatteryCharging = event.hostBatteryCharging
                    )
                )
            }

            is BridgeIncomingEvent.AudioMixerUpdate -> {
                val micLocked = sliderGuard.isLocked(SliderOptimisticGuard.KEY_MIC_VOLUME)
                uiState.update { state ->
                    val cur = state.audioMixer
                    val mergedChannels = event.channels?.takeIf { it.isNotEmpty() }?.map { incoming ->
                        if (sliderGuard.isLocked(SliderOptimisticGuard.appKey(incoming.id))) {
                            val local = cur.channels.firstOrNull { it.id == incoming.id }
                            if (local != null) incoming.copy(volumePercent = local.volumePercent, isMuted = local.isMuted) else incoming
                        } else {
                            incoming
                        }
                    } ?: cur.channels
                    state.copy(
                        audioMixer = cur.copy(
                            micVolumePercent = if (micLocked) cur.micVolumePercent else (event.micVolumePercent ?: cur.micVolumePercent),
                            isMicMuted = if (micLocked) cur.isMicMuted else (event.isMicMuted ?: cur.isMicMuted),
                            channels = mergedChannels
                        )
                    )
                }
            }

            is BridgeIncomingEvent.BrightnessUpdate -> {
                if (!sliderGuard.isLocked(SliderOptimisticGuard.KEY_BRIGHTNESS)) {
                    uiState.update { state ->
                        state.copy(pcControls = state.pcControls.copy(brightnessPercent = event.brightnessPercent))
                    }
                }
            }

            is BridgeIncomingEvent.PowerProfileUpdate -> {
                uiState.update { state ->
                    if (state.activePowerProfile == event.preset) state
                    else state.copy(activePowerProfile = event.preset)
                }
                scope.launch {
                    prefsRepo.saveActivePowerProfile(event.preset)
                }
            }

            is BridgeIncomingEvent.MediaUpdate -> {
                val volLocked = sliderGuard.isLocked(SliderOptimisticGuard.KEY_MASTER_VOLUME)
                val seekLocked = sliderGuard.isLocked(SliderOptimisticGuard.KEY_MEDIA_SEEK)
                uiState.update { state ->
                    val m = state.media
                    val nextAlbumArt = when {
                        event.albumArtUrl == null -> m.albumArtUrl
                        event.albumArtUrl.isBlank() -> null
                        else -> event.albumArtUrl
                    }
                    state.copy(
                        media = m.copy(
                            source = event.source ?: m.source,
                            title = event.title ?: m.title,
                            artist = event.artist ?: m.artist,
                            albumArtUrl = nextAlbumArt,
                            positionSec = if (seekLocked) m.positionSec else (event.positionSec ?: m.positionSec),
                            durationSec = event.durationSec ?: m.durationSec,
                            isPlaying = event.isPlaying ?: m.isPlaying,
                            volume = if (volLocked) m.volume else (event.volume ?: m.volume),
                            isMuted = if (volLocked) m.isMuted else (event.isMuted ?: m.isMuted),
                            outputDevice = event.outputDevice ?: m.outputDevice,
                            availableOutputDevices = event.availableOutputDevices
                                ?.takeIf { it.isNotEmpty() } ?: m.availableOutputDevices,
                            lyrics = event.lyrics ?: m.lyrics,
                            activeLyricIndex = event.activeLyricIndex ?: m.activeLyricIndex
                        )
                    )
                }
            }

            is BridgeIncomingEvent.OnAirUpdate -> {
                uiState.update {
                    it.copy(
                        isOnAir = event.isOnAir,
                        onAirSubtitle = event.subtitle ?: if (event.isOnAir) "OBS live" else "Standby"
                    )
                }
            }

            is BridgeIncomingEvent.BuildUpdate -> {
                uiState.update { state ->
                    val d = state.devOps
                    state.copy(
                        devOps = d.copy(
                            buildStatus = event.buildStatus ?: d.buildStatus,
                            buildBranch = event.buildBranch ?: d.buildBranch,
                            deployStatus = event.deployStatus ?: d.deployStatus,
                            deployEnv = event.deployEnv ?: d.deployEnv,
                            roomTempC = event.roomTempC ?: d.roomTempC,
                            progressPercent = event.progressPercent ?: d.progressPercent
                        )
                    )
                }
            }

            is BridgeIncomingEvent.NotificationReceived -> {
                pushNotification(event.notification)
            }

            is BridgeIncomingEvent.AgentPromptReceived -> {
                uiState.update { state ->
                    val remaining = state.agentPrompts.filterNot { it.promptId == event.prompt.promptId }
                    state.copy(agentPrompts = listOf(event.prompt) + remaining)
                }
            }

            is BridgeIncomingEvent.AgentPromptResolved -> {
                uiState.update { state ->
                    state.copy(
                        agentPrompts = state.agentPrompts.filterNot { it.promptId == event.promptId }
                    )
                }
                val notice = when (event.resolution.lowercase(Locale.ROOT)) {
                    "locked_out" -> "PC locked — agent request auto-denied"
                    "expired" -> "Agent request timed out (120s)"
                    else -> "Agent request resolved (${event.resolution})"
                }
                showFeedback(notice)
            }

            is BridgeIncomingEvent.NotesSynced -> {
                val sorted = event.notes.sortedWith(
                    compareByDescending<DeskNote> { it.pinned }.thenByDescending { it.updatedAtMs }
                )
                uiState.update { it.copy(notes = sorted) }
                scope.launch {
                    prefsRepo.saveNotes(sorted)
                }
            }

            is BridgeIncomingEvent.StayAwakeUpdate -> {
                uiState.update { state ->
                    val dur = (event.durationMinutes ?: state.stayAwake.durationMinutes).coerceIn(15, 240)
                    val rem = (event.remainingSeconds ?: dur * 60).coerceAtLeast(0)
                    state.copy(
                        stayAwake = StayAwakeState(
                            enabled = event.enabled,
                            durationMinutes = dur,
                            remainingSeconds = rem
                        )
                    )
                }
            }

            is BridgeIncomingEvent.PomodoroUpdate -> {
                uiState.update { state ->
                    val cur = state.focusTimer
                    state.copy(
                        focusTimer = cur.copy(
                            isRunning = event.isRunning ?: cur.isRunning,
                            remainingSeconds = event.remainingSeconds ?: cur.remainingSeconds,
                            totalSeconds = event.totalSeconds ?: cur.totalSeconds,
                            modeLabel = event.modeLabel ?: cur.modeLabel
                        )
                    )
                }
            }
        }
    }
}
