package com.luixiang.deskdeck.viewmodel

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.BridgeCommandAck
import com.luixiang.deskdeck.data.bridge.BridgeIncomingEvent
import com.luixiang.deskdeck.data.model.AgentPromptItem
import com.luixiang.deskdeck.data.model.AgentPromptKind
import com.luixiang.deskdeck.data.model.AppAudioChannel
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.DefaultDeskData
import com.luixiang.deskdeck.data.model.DeskNote
import com.luixiang.deskdeck.data.model.DeskNotification
import com.luixiang.deskdeck.data.model.PcAudioMixerState
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class DeskBridgeEventHandlerTest {

    private fun prefsRepo(): DeskPreferencesRepository {
        val context = ApplicationProvider.getApplicationContext<Context>()
        return DeskPreferencesRepository.getInstance(context)
    }

    @Test
    fun `HelloAck resolves capabilities, clears preview mocks, and warns when system_stats disabled on v1_2`() = runTest {
        val uiState = MutableStateFlow(DeskUiState())
        val feedback = mutableListOf<String>()
        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            previewPromptIds = PREVIEW_AGENT_PROMPT_IDS,
            pushNotification = {},
            showFeedback = { feedback.add(it) },
            systemStatsDisabledMessage = { "System stats disabled on PC" }
        )

        handler.handle(
            BridgeIncomingEvent.HelloAck(
                serverName = "Studio-PC",
                serverVersion = "1.2.1",
                protocolVersion = "1.2",
                bindMode = "usb",
                notchStyle = "notch",
                enabledCapabilities = listOf(BridgeCapabilities.AUDIO_MIXER)
            )
        )

        val state = uiState.value
        assertEquals("1.2", state.negotiatedProtocolVersion)
        assertEquals(setOf(BridgeCapabilities.AUDIO_MIXER), state.enabledCapabilities)
        assertEquals("notch", state.notchStyle)
        assertTrue(state.connectionMessage.contains("Connected · Studio-PC v1.2.1 (USB · v1.2)"))
        assertTrue(state.agentPrompts.isEmpty())
        assertEquals(listOf("System stats disabled on PC"), feedback)

        // With SYSTEM_STATS enabled, no warning feedback is shown
        feedback.clear()
        handler.handle(
            BridgeIncomingEvent.HelloAck(
                serverName = "Studio-PC",
                serverVersion = null,
                protocolVersion = "1.2",
                bindMode = null,
                notchStyle = null,
                enabledCapabilities = listOf(BridgeCapabilities.SYSTEM_STATS)
            )
        )
        assertTrue(feedback.isEmpty())
        assertEquals(setOf(BridgeCapabilities.SYSTEM_STATS), uiState.value.enabledCapabilities)
    }

    @Test
    fun `CommandAck shows feedback only when ok is false`() = runTest {
        val uiState = MutableStateFlow(DeskUiState())
        val feedback = mutableListOf<String>()
        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            previewPromptIds = PREVIEW_AGENT_PROMPT_IDS,
            pushNotification = {},
            showFeedback = { feedback.add(it) },
            systemStatsDisabledMessage = { "" }
        )

        handler.handle(
            BridgeIncomingEvent.CommandAck(
                BridgeCommandAck(requestId = "r1", commandType = "media", ok = true, message = "OK")
            )
        )
        assertTrue(feedback.isEmpty())

        handler.handle(
            BridgeIncomingEvent.CommandAck(
                BridgeCommandAck(requestId = "r2", commandType = "system_power", ok = false, message = "Permission denied")
            )
        )
        assertEquals(listOf("PC rejected system_power: Permission denied"), feedback)
    }

    @Test
    fun `SystemUpdate publishes telemetry sample to HostTelemetryRepository`() = runTest {
        val uiState = MutableStateFlow(DeskUiState())
        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            previewPromptIds = PREVIEW_AGENT_PROMPT_IDS,
            pushNotification = {},
            showFeedback = {},
            systemStatsDisabledMessage = { "" }
        )

        handler.handle(
            BridgeIncomingEvent.SystemUpdate(
                cpuPercent = 67,
                cpuTempC = 71,
                cpuModel = null,
                gpuPercent = 48,
                gpuTempC = 64,
                gpuPowerW = null,
                gpuModel = null,
                ramUsedGb = 24.0f,
                ramTotalGb = 64.0f,
                vramUsedGb = null,
                vramTotalGb = null,
                netDownKbps = null,
                netUpKbps = null,
                pingMs = 12,
                uptimeText = null
            )
        )

        val telemetry = HostTelemetryRepository.telemetry.value
        assertEquals(67, telemetry.cpuPercent)
        assertEquals(71, telemetry.cpuTempC)
        assertEquals(48, telemetry.gpuPercent)
        assertEquals(24.0f, telemetry.ramUsedGb, 0.01f)
        assertEquals(12, telemetry.pingMs)
    }

    @Test
    fun `AudioMixerUpdate, BrightnessUpdate, and MediaUpdate preserve locally locked slider values`() = runTest {
        var now = 1_000L
        val guard = SliderOptimisticGuard(lockWindowMs = 600L, nowMs = { now })
        val initialChannels = listOf(
            AppAudioChannel("spotify", "Spotify", "music", volumePercent = 80, isMuted = false),
            AppAudioChannel("discord", "Discord", "chat", volumePercent = 40, isMuted = false)
        )
        val uiState = MutableStateFlow(
            DeskUiState(
                audioMixer = PcAudioMixerState(micVolumePercent = 75, isMicMuted = false, channels = initialChannels)
            )
        )
        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            previewPromptIds = PREVIEW_AGENT_PROMPT_IDS,
            pushNotification = {},
            showFeedback = {},
            systemStatsDisabledMessage = { "" },
            sliderGuard = guard
        )

        // Lock mic, spotify channel, brightness, master volume, and media seek
        guard.markLocalChange(SliderOptimisticGuard.KEY_MIC_VOLUME)
        guard.markLocalChange(SliderOptimisticGuard.appKey("spotify"))
        guard.markLocalChange(SliderOptimisticGuard.KEY_BRIGHTNESS)
        guard.markLocalChange(SliderOptimisticGuard.KEY_MASTER_VOLUME)
        guard.markLocalChange(SliderOptimisticGuard.KEY_MEDIA_SEEK)

        handler.handle(
            BridgeIncomingEvent.AudioMixerUpdate(
                micVolumePercent = 10,
                isMicMuted = true,
                channels = listOf(
                    AppAudioChannel("spotify", "Spotify", "music", volumePercent = 15, isMuted = true),
                    AppAudioChannel("discord", "Discord", "chat", volumePercent = 90, isMuted = true)
                )
            )
        )
        assertEquals(75, uiState.value.audioMixer.micVolumePercent)
        assertFalse(uiState.value.audioMixer.isMicMuted)
        assertEquals(80, uiState.value.audioMixer.channels.first { it.id == "spotify" }.volumePercent)
        assertEquals(90, uiState.value.audioMixer.channels.first { it.id == "discord" }.volumePercent)
        assertTrue(uiState.value.audioMixer.channels.first { it.id == "discord" }.isMuted)

        val initialBrightness = uiState.value.pcControls.brightnessPercent
        handler.handle(BridgeIncomingEvent.BrightnessUpdate(25))
        assertEquals(initialBrightness, uiState.value.pcControls.brightnessPercent)

        val initialVol = uiState.value.media.volume
        val initialPos = uiState.value.media.positionSec
        handler.handle(
            BridgeIncomingEvent.MediaUpdate(
                source = null,
                title = "New Track",
                artist = null,
                albumArtUrl = "",
                positionSec = 99,
                durationSec = null,
                isPlaying = null,
                volume = 12,
                isMuted = true
            )
        )
        assertEquals("New Track", uiState.value.media.title)
        assertNull(uiState.value.media.albumArtUrl)
        assertEquals(initialVol, uiState.value.media.volume)
        assertEquals(initialPos, uiState.value.media.positionSec)

        // Advance clock past lockWindowMs -> incoming updates now apply
        now += 700L
        handler.handle(BridgeIncomingEvent.AudioMixerUpdate(micVolumePercent = 20, isMicMuted = true, channels = null))
        assertEquals(20, uiState.value.audioMixer.micVolumePercent)
        assertTrue(uiState.value.audioMixer.isMicMuted)

        handler.handle(BridgeIncomingEvent.BrightnessUpdate(35))
        assertEquals(35, uiState.value.pcControls.brightnessPercent)
    }

    @Test
    fun `handles PowerProfile, OnAir, Build, Notification, AgentPrompts, NotesSynced, StayAwake, and Pomodoro`() = runTest {
        val uiState = MutableStateFlow(DeskUiState(agentPrompts = emptyList(), notes = emptyList()))
        val notifications = mutableListOf<DeskNotification>()
        val feedback = mutableListOf<String>()
        val handler = DeskBridgeEventHandler(
            scope = this,
            uiState = uiState,
            prefsRepo = prefsRepo(),
            previewPromptIds = PREVIEW_AGENT_PROMPT_IDS,
            pushNotification = { notifications.add(it) },
            showFeedback = { feedback.add(it) },
            systemStatsDisabledMessage = { "" }
        )

        handler.handle(BridgeIncomingEvent.PowerProfileUpdate(PowerProfilePreset.SILENT))
        assertEquals(PowerProfilePreset.SILENT, uiState.value.activePowerProfile)

        handler.handle(BridgeIncomingEvent.OnAirUpdate(isOnAir = false, subtitle = null))
        assertFalse(uiState.value.isOnAir)
        assertEquals("Standby", uiState.value.onAirSubtitle)

        handler.handle(
            BridgeIncomingEvent.BuildUpdate(
                buildStatus = "passing",
                buildBranch = "feat/tests",
                deployStatus = null,
                deployEnv = null,
                roomTempC = null,
                progressPercent = 88
            )
        )
        assertEquals("passing", uiState.value.devOps.buildStatus)
        assertEquals("feat/tests", uiState.value.devOps.buildBranch)
        assertEquals(88, uiState.value.devOps.progressPercent)

        val notif = DeskNotification("n1", "Alert", "Body", "now", "green")
        handler.handle(BridgeIncomingEvent.NotificationReceived(notif))
        assertEquals(listOf(notif), notifications)

        val prompt = AgentPromptItem("p1", AgentPromptKind.PERMISSION, "Claude", true, false, "Run", "Detail", null, emptyList(), 120)
        handler.handle(BridgeIncomingEvent.AgentPromptReceived(prompt))
        assertEquals(listOf(prompt), uiState.value.agentPrompts)

        handler.handle(BridgeIncomingEvent.AgentPromptResolved("p1", "locked_out"))
        assertTrue(uiState.value.agentPrompts.isEmpty())
        assertTrue(feedback.last().contains("PC locked"))

        handler.handle(BridgeIncomingEvent.AgentPromptResolved("p2", "expired"))
        assertTrue(feedback.last().contains("timed out"))

        val unpinnedNewer = DeskNote("n2", "Unpinned", "B", pinned = false, updatedAtMs = 9000L)
        val pinnedOlder = DeskNote("n1", "Pinned", "A", pinned = true, updatedAtMs = 1000L)
        handler.handle(BridgeIncomingEvent.NotesSynced(listOf(unpinnedNewer, pinnedOlder)))
        assertEquals(listOf("n1", "n2"), uiState.value.notes.map { it.noteId })

        handler.handle(BridgeIncomingEvent.StayAwakeUpdate(enabled = true, durationMinutes = 500, remainingSeconds = -10))
        assertTrue(uiState.value.stayAwake.enabled)
        assertEquals(240, uiState.value.stayAwake.durationMinutes)
        assertEquals(0, uiState.value.stayAwake.remainingSeconds)

        handler.handle(BridgeIncomingEvent.PomodoroUpdate(isRunning = true, remainingSeconds = 600, totalSeconds = 1500, modeLabel = "Focus"))
        assertTrue(uiState.value.focusTimer.isRunning)
        assertEquals(600, uiState.value.focusTimer.remainingSeconds)

        advanceUntilIdle()
    }
}
