package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * Coordinates media playback, per-app WASAPI audio mixer, microphone, display brightness,
 * power actions, and process termination using the parent ViewModel's scope and bridge client.
 */
internal class DeskMediaAndControlsCoordinator(
    private val scope: CoroutineScope,
    private val uiState: MutableStateFlow<DeskUiState>,
    private val bridgeClient: DeskDeckClient,
    private val ensureCapability: (String, String) -> Boolean,
    private val showFeedback: (String) -> Unit,
    private val sliderGuard: SliderOptimisticGuard = SliderOptimisticGuard(),
    private val sliderDispatcher: CoalescingSliderDispatcher = CoalescingSliderDispatcher(scope = scope)
) {
    private val mediaPlaylist = listOf(
        Triple("Midnight Circuit", "Neon Harbor · Low Tide Lights", 214),
        Triple("Glass Horizon", "Kestrel Drive · Night Telemetry", 242),
        Triple("Substation Glow", "Mono Pulse · Analog Tape", 198)
    )
    private var currentTrackIndex = 0

    fun setAppChannelVolume(channelId: String, volume: Int) {
        if (!ensureCapability(BridgeCapabilities.AUDIO_MIXER, "Audio Mixer")) return
        val clamped = volume.coerceIn(0, 100)
        val muted = clamped == 0
        val key = SliderOptimisticGuard.appKey(channelId)
        sliderGuard.markLocalChange(key)
        uiState.update { state ->
            state.copy(
                audioMixer = state.audioMixer.copy(
                    channels = state.audioMixer.channels.map { ch ->
                        if (ch.id == channelId) ch.copy(volumePercent = clamped, isMuted = muted) else ch
                    }
                )
            )
        }
        sliderDispatcher.submit(key) {
            bridgeClient.sendAppAudioCommand(uiState.value.config, channelId, clamped, muted)
        }
    }

    fun toggleAppChannelMute(channelId: String) {
        if (!ensureCapability(BridgeCapabilities.AUDIO_MIXER, "Audio Mixer")) return
        var nextMuted = false
        var volume = 50
        uiState.update { state ->
            val updated = state.audioMixer.channels.map { ch ->
                if (ch.id == channelId) {
                    nextMuted = !ch.isMuted
                    volume = ch.volumePercent
                    ch.copy(isMuted = nextMuted)
                } else ch
            }
            state.copy(audioMixer = state.audioMixer.copy(channels = updated))
        }
        scope.launch {
            bridgeClient.sendAppAudioCommand(uiState.value.config, channelId, volume, nextMuted)
        }
    }

    fun setMicVolume(volume: Int) {
        if (!ensureCapability(BridgeCapabilities.AUDIO_MIXER, "Audio Mixer")) return
        val clamped = volume.coerceIn(0, 100)
        val muted = clamped == 0
        sliderGuard.markLocalChange(SliderOptimisticGuard.KEY_MIC_VOLUME)
        uiState.update { state ->
            state.copy(
                audioMixer = state.audioMixer.copy(
                    micVolumePercent = clamped,
                    isMicMuted = muted
                )
            )
        }
        sliderDispatcher.submit(SliderOptimisticGuard.KEY_MIC_VOLUME) {
            bridgeClient.sendMicCommand(uiState.value.config, clamped, muted)
        }
    }

    fun toggleMicMute() {
        if (!ensureCapability(BridgeCapabilities.AUDIO_MIXER, "Audio Mixer")) return
        val cur = uiState.value.audioMixer
        val nextMuted = !cur.isMicMuted
        uiState.update { state ->
            state.copy(audioMixer = state.audioMixer.copy(isMicMuted = nextMuted))
        }
        scope.launch {
            val sent = bridgeClient.sendMicCommand(uiState.value.config, cur.micVolumePercent, nextMuted)
            val statusText = if (nextMuted) "PC Microphone muted" else "PC Microphone live"
            showFeedback(if (sent) statusText else "$statusText (Preview)")
        }
    }

    fun setDisplayBrightness(percent: Int) {
        if (!ensureCapability(BridgeCapabilities.NOTCH_CONTROLS, "Notch Controls")) return
        val clamped = percent.coerceIn(10, 100)
        sliderGuard.markLocalChange(SliderOptimisticGuard.KEY_BRIGHTNESS)
        uiState.update { state ->
            state.copy(pcControls = state.pcControls.copy(brightnessPercent = clamped))
        }
        sliderDispatcher.submit(SliderOptimisticGuard.KEY_BRIGHTNESS) {
            bridgeClient.sendBrightnessCommand(uiState.value.config, clamped)
        }
    }

    fun triggerPowerAction(action: PcPowerAction) {
        scope.launch {
            val sent = bridgeClient.sendPowerCommand(uiState.value.config, action)
            val note = if (sent) {
                "Sent to ${uiState.value.config.pcName}: ${action.label}"
            } else {
                "${action.label} triggered (Preview)"
            }
            showFeedback(note)
        }
    }

    fun setProcessSortMode(mode: ProcessSortMode) {
        uiState.update { it.copy(processSortMode = mode) }
    }

    fun terminateProcess(process: PcProcessInfo) {
        HostTelemetryRepository.removeProcess(process.pid)
        uiState.update { state ->
            state.copy(
                telemetry = state.telemetry.copy(
                    processes = state.telemetry.processes.filterNot { it.pid == process.pid }
                )
            )
        }
        scope.launch {
            val sent = bridgeClient.sendKillProcessCommand(uiState.value.config, process.pid, process.name)
            val note = if (sent) {
                "Ended ${process.name} (PID ${process.pid})"
            } else {
                "Ended ${process.name} (Preview)"
            }
            showFeedback(note)
        }
    }

    fun togglePlayPause() {
        uiState.update { it.copy(media = it.media.copy(isPlaying = !it.media.isPlaying)) }
        scope.launch {
            bridgeClient.sendMediaCommand(uiState.value.config, "play_pause")
        }
    }

    fun skipNextTrack() {
        if (uiState.value.connectionStatus != ConnectionStatus.CONNECTED) {
            currentTrackIndex = (currentTrackIndex + 1) % mediaPlaylist.size
            val (title, artist, dur) = mediaPlaylist[currentTrackIndex]
            uiState.update {
                it.copy(
                    media = it.media.copy(
                        title = title,
                        artist = artist,
                        positionSec = 0,
                        durationSec = dur,
                        isPlaying = true
                    )
                )
            }
        }
        scope.launch {
            bridgeClient.sendMediaCommand(uiState.value.config, "next")
        }
    }

    fun skipPrevTrack() {
        if (uiState.value.connectionStatus != ConnectionStatus.CONNECTED) {
            currentTrackIndex = if (currentTrackIndex - 1 < 0) mediaPlaylist.lastIndex else currentTrackIndex - 1
            val (title, artist, dur) = mediaPlaylist[currentTrackIndex]
            uiState.update {
                it.copy(
                    media = it.media.copy(
                        title = title,
                        artist = artist,
                        positionSec = 0,
                        durationSec = dur,
                        isPlaying = true
                    )
                )
            }
        }
        scope.launch {
            bridgeClient.sendMediaCommand(uiState.value.config, "previous")
        }
    }

    fun seekMedia(positionSec: Int) {
        val safePos = positionSec.coerceIn(0, uiState.value.media.durationSec.coerceAtLeast(1))
        sliderGuard.markLocalChange(SliderOptimisticGuard.KEY_MEDIA_SEEK)
        uiState.update { it.copy(media = it.media.copy(positionSec = safePos)) }
        sliderDispatcher.submit(SliderOptimisticGuard.KEY_MEDIA_SEEK) {
            bridgeClient.sendMediaCommand(uiState.value.config, "seek", safePos)
        }
    }

    fun setVolume(volume: Int) {
        val clamped = volume.coerceIn(0, 100)
        val muted = clamped == 0
        sliderGuard.markLocalChange(SliderOptimisticGuard.KEY_MASTER_VOLUME)
        uiState.update { it.copy(media = it.media.copy(volume = clamped, isMuted = muted)) }
        sliderDispatcher.submit(SliderOptimisticGuard.KEY_MASTER_VOLUME) {
            bridgeClient.sendMasterAudioCommand(uiState.value.config, clamped, muted)
        }
    }

    fun toggleMute() {
        val nextMuted = !uiState.value.media.isMuted
        val curVol = uiState.value.media.volume
        uiState.update { it.copy(media = it.media.copy(isMuted = nextMuted)) }
        scope.launch {
            bridgeClient.sendMasterAudioCommand(uiState.value.config, curVol, nextMuted)
        }
    }

    fun selectAudioOutputDevice(deviceName: String) {
        uiState.update { it.copy(media = it.media.copy(outputDevice = deviceName)) }
        scope.launch {
            val sent = bridgeClient.sendAudioOutputDevice(uiState.value.config, deviceName)
            showFeedback(if (sent) "Audio output: $deviceName" else "Audio output: $deviceName (Preview)")
        }
    }

    fun setMasterVolume(volume: Int) {
        setVolume(volume)
    }
}
