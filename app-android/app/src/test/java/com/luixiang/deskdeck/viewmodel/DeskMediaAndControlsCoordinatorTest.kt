package com.luixiang.deskdeck.viewmodel

import com.luixiang.deskdeck.data.bridge.BridgeWebSocketConnector
import com.luixiang.deskdeck.data.bridge.DeskDeckClient
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.ConnectionStatus
import com.luixiang.deskdeck.data.model.PcAudioMixerState
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.data.telemetry.TelemetrySamplePayload
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.util.concurrent.CopyOnWriteArrayList

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DeskMediaAndControlsCoordinatorTest {

    @Test
    fun `per-app volume clamping, mute toggles, brightness clamping, and capability gating work`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 1_000L
        val guard = SliderOptimisticGuard(nowMs = { now })
        val coalescer = CoalescingSliderDispatcher(scope = backgroundScope, throttleMs = 50L, nowMs = { now })
        val channels = listOf(
            AppAudioChannel("spotify", "Spotify", "music", volumePercent = 50, isMuted = false)
        )
        val uiState = MutableStateFlow(
            DeskUiState(
                audioMixer = PcAudioMixerState(micVolumePercent = 60, isMicMuted = false, channels = channels)
            )
        )
        val feedback = mutableListOf<String>()
        val deniedCaps = mutableSetOf<String>()
        val client = DeskDeckClient(ioDispatcher = dispatcher)

        val coordinator = DeskMediaAndControlsCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            bridgeClient = client,
            ensureCapability = { cap, _ -> cap !in deniedCaps },
            showFeedback = { feedback.add(it) },
            sliderGuard = guard,
            sliderDispatcher = coalescer
        )

        // Volume clamping and mute-at-0
        coordinator.setAppChannelVolume("spotify", 150)
        assertEquals(100, uiState.value.audioMixer.channels.single().volumePercent)
        assertFalse(uiState.value.audioMixer.channels.single().isMuted)
        assertTrue(guard.isLocked(SliderOptimisticGuard.appKey("spotify")))

        coordinator.setAppChannelVolume("spotify", -20)
        assertEquals(0, uiState.value.audioMixer.channels.single().volumePercent)
        assertTrue(uiState.value.audioMixer.channels.single().isMuted)

        // Toggle app mute
        coordinator.toggleAppChannelMute("spotify")
        assertFalse(uiState.value.audioMixer.channels.single().isMuted)

        // Mic volume clamping & mute toggle
        coordinator.setMicVolume(0)
        assertEquals(0, uiState.value.audioMixer.micVolumePercent)
        assertTrue(uiState.value.audioMixer.isMicMuted)

        coordinator.toggleMicMute()
        runCurrent()
        assertFalse(uiState.value.audioMixer.isMicMuted)
        assertTrue(feedback.last().contains("PC Microphone live"))

        // Display brightness clamping (10..100)
        coordinator.setDisplayBrightness(2)
        assertEquals(10, uiState.value.pcControls.brightnessPercent)
        coordinator.setDisplayBrightness(180)
        assertEquals(100, uiState.value.pcControls.brightnessPercent)

        // Capability gating blocks mutations when capability is denied
        deniedCaps.add(BridgeCapabilities.AUDIO_MIXER)
        deniedCaps.add(BridgeCapabilities.NOTCH_CONTROLS)

        coordinator.setAppChannelVolume("spotify", 77)
        assertEquals(0, uiState.value.audioMixer.channels.single().volumePercent)

        coordinator.toggleAppChannelMute("spotify")
        assertFalse(uiState.value.audioMixer.channels.single().isMuted)

        coordinator.setMicVolume(88)
        assertEquals(0, uiState.value.audioMixer.micVolumePercent)

        coordinator.setDisplayBrightness(42)
        assertEquals(100, uiState.value.pcControls.brightnessPercent)

        advanceUntilIdle()
        client.close()
    }

    @Test
    fun `rapid slider drags coalesce outgoing bridge commands while flushing final value`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 1_000L
        val sentFrames = CopyOnWriteArrayList<String>()
        val holdSession = CompletableDeferred<Unit>()
        val connected = CompletableDeferred<Unit>()

        val connector = BridgeWebSocketConnector { _, onConnected, _ ->
            onConnected { text ->
                sentFrames.add(text)
                true
            }
            connected.complete(Unit)
            holdSession.await()
        }

        val config = BridgeConfig(mode = ConnectionMode.USB_ADB, host = "127.0.0.1", port = 8765)
        val client = DeskDeckClient(ioDispatcher = dispatcher, customWsConnector = connector)
        client.connect(config)
        runCurrent()
        connected.await()
        sentFrames.clear()

        val uiState = MutableStateFlow(
            DeskUiState(
                config = config,
                connectionStatus = ConnectionStatus.CONNECTED,
                audioMixer = PcAudioMixerState(
                    channels = listOf(AppAudioChannel("spotify", "Spotify", "music", 50, false))
                )
            )
        )
        val coalescer = CoalescingSliderDispatcher(scope = backgroundScope, throttleMs = 50L, nowMs = { now })
        val coordinator = DeskMediaAndControlsCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            bridgeClient = client,
            ensureCapability = { _, _ -> true },
            showFeedback = {},
            sliderGuard = SliderOptimisticGuard(nowMs = { now }),
            sliderDispatcher = coalescer
        )

        // First drag fires immediately; subsequent drags within 50ms coalesce to the last value (95)
        coordinator.setAppChannelVolume("spotify", 60)
        now += 10L
        coordinator.setAppChannelVolume("spotify", 70)
        now += 10L
        coordinator.setAppChannelVolume("spotify", 85)
        now += 10L
        coordinator.setAppChannelVolume("spotify", 95)

        advanceTimeBy(100L)
        runCurrent()

        val appFrames = sentFrames.filter { it.contains("\"target\":\"app\"") }
        assertEquals(2, appFrames.size)
        assertTrue(appFrames[0].contains("\"volume\":60"))
        assertTrue(appFrames[1].contains("\"volume\":95"))

        holdSession.complete(Unit)
        client.close()
    }

    @Test
    fun `media playback, seek, master volume, output device, power action, and process termination work`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val proc = PcProcessInfo(pid = 9001, name = "test.exe", category = "App", cpuPercent = 12f, memoryMb = 256)
        HostTelemetryRepository.publishSample(TelemetrySamplePayload(processes = listOf(proc)))

        val uiState = MutableStateFlow(
            DeskUiState(
                connectionStatus = ConnectionStatus.PREVIEW,
                telemetry = HostTelemetryRepository.telemetry.value
            )
        )
        val feedback = mutableListOf<String>()
        val client = DeskDeckClient(ioDispatcher = dispatcher)
        val coordinator = DeskMediaAndControlsCoordinator(
            scope = backgroundScope,
            uiState = uiState,
            bridgeClient = client,
            ensureCapability = { _, _ -> true },
            showFeedback = { feedback.add(it) }
        )

        val wasPlaying = uiState.value.media.isPlaying
        coordinator.togglePlayPause()
        assertEquals(!wasPlaying, uiState.value.media.isPlaying)

        coordinator.skipNextTrack()
        assertEquals("Glass Horizon", uiState.value.media.title)
        coordinator.skipPrevTrack()
        assertEquals("Midnight Circuit", uiState.value.media.title)

        coordinator.seekMedia(9999)
        assertEquals(uiState.value.media.durationSec, uiState.value.media.positionSec)
        coordinator.seekMedia(-5)
        assertEquals(0, uiState.value.media.positionSec)

        coordinator.setMasterVolume(120)
        assertEquals(100, uiState.value.media.volume)
        assertFalse(uiState.value.media.isMuted)

        coordinator.toggleMute()
        assertTrue(uiState.value.media.isMuted)

        coordinator.selectAudioOutputDevice("Studio Monitors")
        runCurrent()
        assertEquals("Studio Monitors", uiState.value.media.outputDevice)
        assertTrue(feedback.last().contains("Studio Monitors"))

        coordinator.triggerPowerAction(PcPowerAction.LOCK)
        runCurrent()
        assertTrue(feedback.last().contains(PcPowerAction.LOCK.label))

        coordinator.setProcessSortMode(ProcessSortMode.RAM)
        assertEquals(ProcessSortMode.RAM, uiState.value.processSortMode)

        coordinator.terminateProcess(proc)
        runCurrent()
        assertFalse(uiState.value.telemetry.processes.any { it.pid == 9001 })
        assertFalse(HostTelemetryRepository.telemetry.value.processes.any { it.pid == 9001 })
        assertTrue(feedback.last().contains("Ended test.exe"))

        advanceUntilIdle()
        client.close()
    }
}
