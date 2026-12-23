package com.luixiang.deskdeck

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import com.luixiang.deskdeck.data.telemetry.TelemetrySamplePayload
import com.luixiang.deskdeck.ui.DeskDeckApp
import com.luixiang.deskdeck.ui.components.AmbientFrameThrottle
import com.luixiang.deskdeck.ui.components.livingAmbientDuotoneBackground
import com.luixiang.deskdeck.ui.pages.HomeOverviewPage
import com.luixiang.deskdeck.ui.screens.DashboardScreen
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.ui.theme.LocalDeskSpacing
import com.luixiang.deskdeck.ui.theme.deskSpacingForHeight
import com.luixiang.deskdeck.viewmodel.ClockSnapshot
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.DeskViewModel
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.util.concurrent.atomic.AtomicInteger

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class AmbientShaderAndStateSliceTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun ambientFrameThrottle_capsCadenceBetween20And30FpsAcrossRefreshRates() {
        val refreshRatesHz = listOf(60, 90, 120)
        for (hz in refreshRatesHz) {
            val throttle = AmbientFrameThrottle()
            val frameStepNanos = 1_000_000_000L / hz
            var emittedCount = 0
            // Simulate 2 seconds of vsync ticks
            val totalFrames = hz * 2
            var nowNanos = 1_000_000_000L
            for (i in 0..totalFrames) {
                if (throttle.step(nowNanos) != null) {
                    emittedCount++
                }
                nowNanos += frameStepNanos
            }
            val fps = emittedCount / 2.0
            assertTrue(
                "Expected 20..30 fps at ${hz}Hz, got $fps fps ($emittedCount emits in 2s)",
                fps in 20.0..30.0
            )
        }
    }

    @Test
    fun livingAmbientDuotoneBackground_haltsFrameEmissionsWhilePaused_andResumesWhenUnpaused() {
        var isPaused by mutableStateOf(false)
        val emittedFrames = AtomicInteger(0)
        var lastTimeSec = 0f

        composeRule.mainClock.autoAdvance = false
        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(
                    modifier = Modifier
                        .size(width = 360.dp, height = 640.dp)
                        .livingAmbientDuotoneBackground(
                            isDark = true,
                            motionEnabled = true,
                            isPaused = isPaused,
                            onFrameEmitted = { t ->
                                emittedFrames.incrementAndGet()
                                lastTimeSec = t
                            }
                        )
                        .testTag("ambient_probe")
                )
            }
        }

        // Advance 1 second in 16ms frames while unpaused -> should emit 20..30 frames
        repeat(62) {
            composeRule.mainClock.advanceTimeByFrame()
        }
        val countBeforePause = emittedFrames.get()
        val timeBeforePause = lastTimeSec
        assertTrue(
            "Expected throttled 20..30 fps while active, got $countBeforePause emits",
            countBeforePause in 18..31
        )
        assertTrue("Expected timeSec to advance while active", timeBeforePause > 0.5f)

        // Pause (simulating pagerState.isScrollInProgress == true)
        composeRule.runOnUiThread {
            isPaused = true
        }
        androidx.compose.runtime.snapshots.Snapshot.sendApplyNotifications()
        composeRule.mainClock.advanceTimeByFrame()
        val countAtPause = emittedFrames.get()
        val timeAtPause = lastTimeSec

        repeat(40) {
            composeRule.mainClock.advanceTimeByFrame()
        }
        assertEquals(
            "Expected zero ambient timeSec updates while paused",
            countAtPause,
            emittedFrames.get()
        )
        assertEquals(timeAtPause, lastTimeSec, 0.0001f)

        // Resume -> should continue advancing from paused timeSec
        composeRule.runOnUiThread {
            isPaused = false
        }
        androidx.compose.runtime.snapshots.Snapshot.sendApplyNotifications()
        repeat(30) {
            composeRule.mainClock.advanceTimeByFrame()
        }
        assertTrue(
            "Expected ambient animation to resume after unpausing (beforePause=$countBeforePause/$timeBeforePause, atPause=$countAtPause/$timeAtPause, afterResume=${emittedFrames.get()}/$lastTimeSec)",
            emittedFrames.get() > countAtPause && lastTimeSec > timeAtPause
        )
    }

    @Test
    fun deskDeckApp_rendersIsolatedAmbientBackdropLayerBehindPager() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val deskVm = DeskViewModel(app)
        val telemetryVm = HostTelemetryViewModel(app)

        composeRule.mainClock.autoAdvance = false
        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                DeskDeckApp(
                    viewModel = deskVm,
                    hostTelemetryViewModel = telemetryVm
                )
            }
        }
        repeat(4) { composeRule.mainClock.advanceTimeByFrame() }
        composeRule.onNode(hasTestTag("ambient_backdrop_layer")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("desk_pager")).assertIsDisplayed()
    }

    @Test
    fun homeOverviewPage_1HzMediaAndTelemetryTicksDoNotRecomposeContainerOrClockLeaf() {
        val baseState = DeskUiState(
            clock = ClockSnapshot(hour24 = 14, minute = 25, second = 0),
            media = MediaState(title = "Track One", artist = "Artist", positionSec = 12, durationSec = 240),
            telemetry = SystemTelemetry(cpuPercent = 25, gpuPercent = 30, ramUsedGb = 12.0f, pingMs = 14)
        )
        var liveMedia by mutableStateOf(baseState.media)
        var liveTelemetry by mutableStateOf(baseState.telemetry)

        val containerRecompositions = AtomicInteger(0)
        val clockLeafRecompositions = AtomicInteger(0)
        val mediaLeafRecompositions = AtomicInteger(0)
        val telemetryLeafRecompositions = AtomicInteger(0)

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                CompositionLocalProvider(LocalDeskSpacing provides deskSpacingForHeight(820.dp)) {
                    Box(modifier = Modifier.size(width = 412.dp, height = 820.dp)) {
                        SideEffect { containerRecompositions.incrementAndGet() }
                        HomeOverviewPage(
                            state = baseState,
                            onPlayPause = {},
                            onNext = {},
                            onPrevious = {},
                            onSeek = {},
                            onVolumeChange = {},
                            onToggleMute = {},
                            onOpenSettings = {},
                            clockProvider = {
                                clockLeafRecompositions.incrementAndGet()
                                baseState.clock
                            },
                            mediaProvider = {
                                mediaLeafRecompositions.incrementAndGet()
                                liveMedia
                            },
                            telemetryProvider = {
                                telemetryLeafRecompositions.incrementAndGet()
                                liveTelemetry
                            }
                        )
                    }
                }
            }
        }
        composeRule.waitForIdle()

        val initialContainer = containerRecompositions.get()
        val initialClock = clockLeafRecompositions.get()
        val initialMedia = mediaLeafRecompositions.get()
        val initialTelemetry = telemetryLeafRecompositions.get()

        // 1 Hz media position tick
        liveMedia = liveMedia.copy(positionSec = 13)
        composeRule.waitForIdle()

        assertEquals("Container must not recompose on 1 Hz media tick", initialContainer, containerRecompositions.get())
        assertEquals("Clock leaf must not recompose on 1 Hz media tick", initialClock, clockLeafRecompositions.get())
        assertEquals("Telemetry leaf must not recompose on 1 Hz media tick", initialTelemetry, telemetryLeafRecompositions.get())
        assertTrue("Media leaf should recompose on media tick", mediaLeafRecompositions.get() > initialMedia)

        val mediaCountAfterMediaTick = mediaLeafRecompositions.get()

        // 1 Hz telemetry tick
        liveTelemetry = liveTelemetry.copy(cpuPercent = 41, pingMs = 19)
        composeRule.waitForIdle()

        assertEquals("Container must not recompose on 1 Hz telemetry tick", initialContainer, containerRecompositions.get())
        assertEquals("Clock leaf must not recompose on 1 Hz telemetry tick", initialClock, clockLeafRecompositions.get())
        assertEquals("Media leaf must not recompose on 1 Hz telemetry tick", mediaCountAfterMediaTick, mediaLeafRecompositions.get())
        assertTrue("Telemetry leaf should recompose on telemetry tick", telemetryLeafRecompositions.get() > initialTelemetry)
        composeRule.onNodeWithText("41%").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun dashboardScreen_1HzTelemetryTickDoesNotRecomposeScreenShellAndUpdatesAffectedLeaf() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val telemetryVm = HostTelemetryViewModel(app)
        HostTelemetryRepository.publishSample(
            TelemetrySamplePayload(
                cpuPercent = 32,
                ramUsedGb = 12.0f,
                ramTotalGb = 32.0f,
                gpuPercent = 24
            )
        )

        val shellRecompositions = AtomicInteger(0)

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                CompositionLocalProvider(LocalDeskSpacing provides deskSpacingForHeight(820.dp)) {
                    Box(modifier = Modifier.size(width = 880.dp, height = 520.dp)) {
                        SideEffect { shellRecompositions.incrementAndGet() }
                        DashboardScreen(
                            hostTelemetryViewModel = telemetryVm,
                            onToggleMonitorService = {}
                        )
                    }
                }
            }
        }
        composeRule.waitForIdle()
        val initialShellCount = shellRecompositions.get()
        composeRule.onNode(hasTestTag("cpu_realtime_chart")).assertIsDisplayed()
        composeRule.onNodeWithText("32%").assertIsDisplayed()

        // Publish a 1 Hz telemetry update changing CPU to 57%
        HostTelemetryRepository.publishSample(
            TelemetrySamplePayload(
                cpuPercent = 57,
                ramUsedGb = 12.0f,
                ramTotalGb = 32.0f,
                gpuPercent = 24
            )
        )
        composeRule.waitForIdle()

        assertEquals(
            "DashboardScreen shell should not recompose on 1 Hz telemetry tick",
            initialShellCount,
            shellRecompositions.get()
        )
        composeRule.onAllNodesWithText("57%").onFirst().assertIsDisplayed()
    }
}
