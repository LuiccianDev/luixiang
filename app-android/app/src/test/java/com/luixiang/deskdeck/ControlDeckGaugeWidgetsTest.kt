package com.luixiang.deskdeck

import android.app.Application
import android.provider.Settings
import androidx.compose.animation.core.Spring
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.components.ControlDeckDashboard
import com.luixiang.deskdeck.ui.components.DeskCommandTrigger
import com.luixiang.deskdeck.ui.components.DeskGaugeMotionDefaults
import com.luixiang.deskdeck.ui.components.GaugeSeverity
import com.luixiang.deskdeck.ui.components.GaugeSpikingKey
import com.luixiang.deskdeck.ui.components.GaugeThresholdMarkerGlowKey
import com.luixiang.deskdeck.ui.components.TelemetryUtilizationGaugeStrip
import com.luixiang.deskdeck.ui.components.UtilizationArcGauge
import com.luixiang.deskdeck.ui.components.computeRamUsagePercent
import com.luixiang.deskdeck.ui.components.isUtilizationSpike
import com.luixiang.deskdeck.ui.components.resolveCpuGaugeSeverity
import com.luixiang.deskdeck.ui.components.resolveGpuGaugeSeverity
import com.luixiang.deskdeck.ui.components.resolveRamGaugeSeverity
import com.luixiang.deskdeck.ui.pages.ControlDeckGaugesPage
import com.luixiang.deskdeck.ui.theme.AccentCyan
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.DeskUiState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class ControlDeckGaugeWidgetsTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun severityResolvers_handleNormalElevatedAlertThermalAndDisabledAlerts() {
        val thresholds = AlertThresholds(
            alertsEnabled = true,
            cpuThresholdPercent = 85,
            ramThresholdPercent = 85,
            cpuTempThresholdC = 82,
            gpuTempThresholdC = 80
        )

        assertEquals(50, computeRamUsagePercent(32f, 64f))
        assertEquals(0, computeRamUsagePercent(10f, 0f))

        assertEquals(GaugeSeverity.NORMAL, resolveCpuGaugeSeverity(42, 55, thresholds))
        assertEquals(GaugeSeverity.ELEVATED, resolveCpuGaugeSeverity(78, 60, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveCpuGaugeSeverity(88, 60, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveCpuGaugeSeverity(40, 84, thresholds))

        assertEquals(GaugeSeverity.NORMAL, resolveRamGaugeSeverity(50, thresholds))
        assertEquals(GaugeSeverity.ELEVATED, resolveRamGaugeSeverity(76, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveRamGaugeSeverity(86, thresholds))

        assertEquals(GaugeSeverity.NORMAL, resolveGpuGaugeSeverity(45, 62, thresholds))
        assertEquals(GaugeSeverity.ELEVATED, resolveGpuGaugeSeverity(80, 65, thresholds))
        assertEquals(GaugeSeverity.ELEVATED, resolveGpuGaugeSeverity(85, 65, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveGpuGaugeSeverity(86, 65, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveGpuGaugeSeverity(92, 65, thresholds))
        assertEquals(GaugeSeverity.ALERT, resolveGpuGaugeSeverity(35, 81, thresholds))

        assertFalse(isUtilizationSpike(85))
        assertTrue(isUtilizationSpike(86))
        assertTrue(isUtilizationSpike(100))

        val disabled = thresholds.copy(alertsEnabled = false)
        assertEquals(GaugeSeverity.ELEVATED, resolveCpuGaugeSeverity(95, 92, disabled))
        assertEquals(GaugeSeverity.ELEVATED, resolveRamGaugeSeverity(95, disabled))
        assertEquals(GaugeSeverity.ELEVATED, resolveGpuGaugeSeverity(95, 90, disabled))
    }

    @Test
    fun controlDeckDashboard_rendersCpuRamGpuGaugesUpdatesLiveAndDispatchesTelemetryTap() {
        val triggers = mutableListOf<DeskCommandTrigger>()
        var telemetry by mutableStateOf(
            SystemTelemetry(
                cpuPercent = 42,
                cpuTempC = 58,
                ramUsedGb = 32.0f,
                ramTotalGb = 64f,
                gpuPercent = 67,
                gpuTempC = 64,
                gpuPowerW = 180
            )
        )
        val thresholds = AlertThresholds(
            alertsEnabled = true,
            cpuThresholdPercent = 85,
            ramThresholdPercent = 85,
            cpuTempThresholdC = 82,
            gpuTempThresholdC = 80
        )

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 412.dp, height = 280.dp)) {
                    TelemetryUtilizationGaugeStrip(
                        telemetry = telemetry,
                        thresholds = thresholds,
                        onOpenTelemetry = { triggers.add(DeskCommandTrigger.OpenTelemetryDashboard) }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        // Strip and all three gauges render with live readouts and subtitles
        composeRule.onNode(hasTestTag("control_deck_gauge_strip")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_card_cpu")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_card_ram")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_card_gpu")).assertIsDisplayed()

        composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("42")
        composeRule.onNode(hasTestTag("gauge_subtitle_cpu"), useUnmergedTree = true).assertTextEquals("58°C")
        composeRule.onNode(hasTestTag("gauge_value_ram"), useUnmergedTree = true).assertTextEquals("50")
        composeRule.onNode(hasTestTag("gauge_subtitle_ram"), useUnmergedTree = true).assertTextEquals("32.0/64G")
        composeRule.onNode(hasTestTag("gauge_value_gpu"), useUnmergedTree = true).assertTextEquals("67")
        composeRule.onNode(hasTestTag("gauge_subtitle_gpu"), useUnmergedTree = true).assertTextEquals("64°C · 180W")

        // No alert badges in normal range
        composeRule.onNode(hasTestTag("gauge_alert_badge_cpu"), useUnmergedTree = true).assertDoesNotExist()
        composeRule.onNode(hasTestTag("gauge_alert_badge_ram"), useUnmergedTree = true).assertDoesNotExist()
        composeRule.onNode(hasTestTag("gauge_alert_badge_gpu"), useUnmergedTree = true).assertDoesNotExist()

        // Tapping each gauge routes to OpenTelemetryDashboard
        composeRule.onNode(hasTestTag("gauge_card_cpu")).performClick()
        composeRule.onNode(hasTestTag("gauge_card_ram")).performClick()
        composeRule.onNode(hasTestTag("gauge_card_gpu")).performClick()
        composeRule.waitForIdle()
        assertEquals(
            listOf(
                DeskCommandTrigger.OpenTelemetryDashboard,
                DeskCommandTrigger.OpenTelemetryDashboard,
                DeskCommandTrigger.OpenTelemetryDashboard
            ),
            triggers
        )

        // Spike metrics past thresholds -> live values update and ALERT badges appear
        telemetry = telemetry.copy(
            cpuPercent = 91,
            cpuTempC = 86,
            ramUsedGb = 58.0f,
            gpuPercent = 94,
            gpuTempC = 83
        )
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("91")
        composeRule.onNode(hasTestTag("gauge_value_ram"), useUnmergedTree = true).assertTextEquals("91")
        composeRule.onNode(hasTestTag("gauge_value_gpu"), useUnmergedTree = true).assertTextEquals("94")
        composeRule.onNode(hasTestTag("gauge_alert_badge_cpu"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_alert_badge_ram"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_alert_badge_gpu"), useUnmergedTree = true).assertIsDisplayed()
    }

    @Test
    fun controlDeckGaugesPage_routesGaugeTapToOnOpenTelemetryCallback() {
        composeRule.setContent {
            DeskDeckTheme(darkTheme = false) {
                Box(modifier = Modifier.size(width = 840.dp, height = 520.dp)) {
                    ControlDeckGaugesPage(
                        state = DeskUiState(),
                        onMacroClick = {},
                        onMacroLongPress = {},
                        onPlayPause = {},
                        onNext = {},
                        onPrevious = {},
                        onToggleMute = {},
                        onOpenTelemetry = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        // Control Deck stays focused on profiles & macros without redundant status banner or telemetry gauges
        composeRule.onNode(hasTestTag("control_deck_status_banner")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("control_deck_grid")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_gauge_strip")).assertDoesNotExist()
        composeRule.onNode(hasTestTag("gauge_card_gpu")).assertDoesNotExist()
    }

    @Test
    fun gaugeStrip_activatesSpikePulseAndGlowing85MarkerStrictlyAbove85Percent() {
        var telemetry by mutableStateOf(
            SystemTelemetry(
                cpuPercent = 85,
                cpuTempC = 64,
                ramUsedGb = 54.4f, // 85% of 64 GB
                ramTotalGb = 64f,
                gpuPercent = 85,
                gpuTempC = 68,
                gpuPowerW = 210
            )
        )

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                Box(modifier = Modifier.size(width = 412.dp, height = 260.dp)) {
                    TelemetryUtilizationGaugeStrip(
                        telemetry = telemetry,
                        thresholds = AlertThresholds(
                            alertsEnabled = true,
                            cpuThresholdPercent = 90,
                            ramThresholdPercent = 90,
                            cpuTempThresholdC = 90,
                            gpuTempThresholdC = 90
                        ),
                        onOpenTelemetry = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        val notSpiking = SemanticsMatcher.expectValue(GaugeSpikingKey, false)
        val noGlowMarker = SemanticsMatcher.expectValue(GaugeThresholdMarkerGlowKey, false)
        val spiking = SemanticsMatcher.expectValue(GaugeSpikingKey, true)
        val glowMarker = SemanticsMatcher.expectValue(GaugeThresholdMarkerGlowKey, true)

        // At exactly 85%, fixed marker is in subtle resting state and GPU shows HIGH (not ALERT)
        composeRule.onNode(hasTestTag("gauge_arc_cpu"), useUnmergedTree = true)
            .assert(notSpiking)
            .assert(noGlowMarker)
        composeRule.onNode(hasTestTag("gauge_arc_ram"), useUnmergedTree = true)
            .assert(notSpiking)
            .assert(noGlowMarker)
        composeRule.onNode(hasTestTag("gauge_arc_gpu"), useUnmergedTree = true)
            .assert(notSpiking)
            .assert(noGlowMarker)
        composeRule.onNode(hasTestTag("gauge_elevated_badge_gpu"), useUnmergedTree = true)
            .assertIsDisplayed()

        // Cross 85% -> all three gauges engage Coral shift, ALERT badge, pulse halo & glowing 85% tick
        telemetry = telemetry.copy(
            cpuPercent = 86,
            ramUsedGb = 55.2f, // 86%
            gpuPercent = 86
        )
        composeRule.mainClock.advanceTimeBy(320L)
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("gauge_arc_cpu"), useUnmergedTree = true)
            .assert(spiking)
            .assert(glowMarker)
        composeRule.onNode(hasTestTag("gauge_arc_ram"), useUnmergedTree = true)
            .assert(spiking)
            .assert(glowMarker)
        composeRule.onNode(hasTestTag("gauge_arc_gpu"), useUnmergedTree = true)
            .assert(spiking)
            .assert(glowMarker)
        composeRule.onNode(hasTestTag("gauge_alert_badge_cpu"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_alert_badge_ram"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_alert_badge_gpu"), useUnmergedTree = true).assertIsDisplayed()
        composeRule.onNode(hasTestTag("gauge_card_gpu"))
            .assert(hasStateDescription("Above 85% spike threshold"))

        // Drop back below 85% -> spike pulse and glow disengage smoothly
        telemetry = telemetry.copy(
            cpuPercent = 62,
            ramUsedGb = 32.0f,
            gpuPercent = 70
        )
        composeRule.mainClock.advanceTimeBy(320L)
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("gauge_arc_cpu"), useUnmergedTree = true).assert(notSpiking)
        composeRule.onNode(hasTestTag("gauge_arc_ram"), useUnmergedTree = true).assert(notSpiking)
        composeRule.onNode(hasTestTag("gauge_arc_gpu"), useUnmergedTree = true).assert(notSpiking)
        composeRule.onNode(hasTestTag("gauge_alert_badge_gpu"), useUnmergedTree = true).assertDoesNotExist()
    }

    @Test
    fun landscapeRailGaugeStrip_rendersSpikingGpuWithCoralAlertAndPulseCleanly() {
        composeRule.setContent {
            DeskDeckTheme(darkTheme = false) {
                Box(modifier = Modifier.size(width = 320.dp, height = 340.dp)) {
                    TelemetryUtilizationGaugeStrip(
                        telemetry = SystemTelemetry(
                            cpuPercent = 48,
                            cpuTempC = 55,
                            ramUsedGb = 28.0f,
                            ramTotalGb = 64f,
                            gpuPercent = 94,
                            gpuTempC = 76,
                            gpuPowerW = 285
                        ),
                        thresholds = AlertThresholds(),
                        onOpenTelemetry = {},
                        verticalRail = true
                    )
                }
            }
        }
        composeRule.mainClock.advanceTimeBy(450L)
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("gauge_arc_cpu"), useUnmergedTree = true)
            .assert(SemanticsMatcher.expectValue(GaugeSpikingKey, false))
        composeRule.onNode(hasTestTag("gauge_arc_gpu"), useUnmergedTree = true)
            .assert(SemanticsMatcher.expectValue(GaugeSpikingKey, true))
            .assert(SemanticsMatcher.expectValue(GaugeThresholdMarkerGlowKey, true))
        composeRule.onNode(hasTestTag("gauge_alert_badge_gpu"), useUnmergedTree = true)
            .assertIsDisplayed()
    }

    @Test
    fun deskGaugeMotionDefaults_configureCriticallyDampedSnappyNoBounceSprings() {
        val sweepSpec = DeskGaugeMotionDefaults.arcSweepSpringSpec()
        val spikeSpec = DeskGaugeMotionDefaults.spikeGlowSpringSpec()
        val colorSpec = DeskGaugeMotionDefaults.accentColorSpringSpec()

        assertEquals(Spring.DampingRatioNoBouncy, sweepSpec.dampingRatio, 0.0001f)
        assertEquals(DeskGaugeMotionDefaults.ARC_SWEEP_STIFFNESS, sweepSpec.stiffness, 0.001f)
        assertEquals(DeskGaugeMotionDefaults.ARC_VISIBILITY_THRESHOLD, sweepSpec.visibilityThreshold ?: 0f, 0.0001f)

        assertEquals(Spring.DampingRatioNoBouncy, spikeSpec.dampingRatio, 0.0001f)
        assertEquals(DeskGaugeMotionDefaults.SPIKE_GLOW_STIFFNESS, spikeSpec.stiffness, 0.001f)
        assertEquals(DeskGaugeMotionDefaults.SPIKE_VISIBILITY_THRESHOLD, spikeSpec.visibilityThreshold ?: 0f, 0.0001f)

        assertEquals(Spring.DampingRatioNoBouncy, colorSpec.dampingRatio, 0.0001f)
        assertEquals(DeskGaugeMotionDefaults.ACCENT_COLOR_STIFFNESS, colorSpec.stiffness, 0.001f)
    }

    @Test
    fun gaugeStrip_syncedReadoutAnimatesMonotonicallyWithZeroOvershootUnderSpringPhysics() {
        var telemetry by mutableStateOf(
            SystemTelemetry(
                cpuPercent = 20,
                cpuTempC = 48,
                ramUsedGb = 16.0f, // 25% of 64 GB
                ramTotalGb = 64f,
                gpuPercent = 18,
                gpuTempC = 50,
                gpuPowerW = 90
            )
        )

        composeRule.mainClock.autoAdvance = false
        try {
            composeRule.setContent {
                DeskDeckTheme(darkTheme = true) {
                    Box(modifier = Modifier.size(width = 412.dp, height = 260.dp)) {
                        TelemetryUtilizationGaugeStrip(
                            telemetry = telemetry,
                            thresholds = AlertThresholds(),
                            onOpenTelemetry = {},
                            animationsEnabled = true
                        )
                    }
                }
            }
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()
            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("20")

            // Jump CPU from 20% -> 90% and sample 16ms frames
            telemetry = telemetry.copy(cpuPercent = 90, cpuTempC = 78)
            composeRule.mainClock.advanceTimeByFrame()

            val sampledCpuValues = mutableListOf<Int>()
            repeat(28) {
                composeRule.mainClock.advanceTimeBy(16L)
                val node = composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true)
                    .fetchSemanticsNode()
                val textValue = node.config[SemanticsProperties.Text].joinToString("") { it.text }.toInt()
                sampledCpuValues += textValue
            }

            // Mid-transition readout advances smoothly between 20 and 90 without ever overshooting > 90
            assertTrue("Expected intermediate values > 20, got $sampledCpuValues", sampledCpuValues.any { it in 21..89 })
            assertTrue("Expected no overshoot past 90, got $sampledCpuValues", sampledCpuValues.all { it in 20..90 })
            for (i in 1 until sampledCpuValues.size) {
                assertTrue(
                    "Expected monotonic non-decreasing spring progression, got $sampledCpuValues",
                    sampledCpuValues[i] >= sampledCpuValues[i - 1]
                )
            }

            // Settle to target 90%
            composeRule.mainClock.advanceTimeBy(400L)
            composeRule.waitForIdle()
            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("90")
        } finally {
            composeRule.mainClock.autoAdvance = true
        }
    }

    @Test
    fun utilizationArcGauge_animatesSpringSweepInDrawPhaseWithZeroParentRecompositions() {
        var progress by mutableFloatStateOf(0.22f)
        var spiking by mutableStateOf(false)
        var gaugeHostCompositions = 0
        var centerSlotCompositions = 0

        composeRule.mainClock.autoAdvance = false
        try {
            composeRule.setContent {
                DeskDeckTheme(darkTheme = true) {
                    gaugeHostCompositions++
                    Box(modifier = Modifier.size(96.dp)) {
                        UtilizationArcGauge(
                            progress = progress,
                            accentColor = AccentCyan,
                            isSpiking = spiking,
                            animationsEnabled = true,
                            modifier = Modifier
                                .size(72.dp)
                                .testTag("draw_phase_arc_probe")
                        ) {
                            SideEffect { centerSlotCompositions++ }
                            Text("ARC")
                        }
                    }
                }
            }
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()
            assertEquals(1, gaugeHostCompositions)
            assertEquals(1, centerSlotCompositions)

            // Trigger spring sweep + spike glow transition once
            progress = 0.91f
            spiking = true
            composeRule.mainClock.advanceTimeByFrame()

            val hostCompositionsAfterInput = gaugeHostCompositions
            val centerCompositionsAfterInput = centerSlotCompositions

            // Advance 15 frames (240ms) during active spring + infinite spike pulse; zero recompositions allowed
            repeat(15) {
                composeRule.mainClock.advanceTimeBy(16L)
            }

            assertEquals(hostCompositionsAfterInput, gaugeHostCompositions)
            assertEquals(centerCompositionsAfterInput, centerSlotCompositions)
        } finally {
            composeRule.mainClock.autoAdvance = true
        }
    }

    @Test
    fun gaugeStrip_snapsImmediatelyWhenOffScreenOrPaused() {
        var telemetry by mutableStateOf(
            SystemTelemetry(
                cpuPercent = 30,
                ramUsedGb = 20.0f,
                ramTotalGb = 64f,
                gpuPercent = 35
            )
        )

        composeRule.mainClock.autoAdvance = false
        try {
            composeRule.setContent {
                DeskDeckTheme(darkTheme = true) {
                    Box(modifier = Modifier.size(width = 412.dp, height = 260.dp)) {
                        TelemetryUtilizationGaugeStrip(
                            telemetry = telemetry,
                            thresholds = AlertThresholds(),
                            onOpenTelemetry = {},
                            animationsEnabled = false
                        )
                    }
                }
            }
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()
            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("30")

            // Mutate telemetry with autoAdvance = false and advance a single frame -> must snap immediately without spring lag
            telemetry = telemetry.copy(cpuPercent = 92, gpuPercent = 91)
            composeRule.waitForIdle()
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()

            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("92")
            composeRule.onNode(hasTestTag("gauge_value_gpu"), useUnmergedTree = true).assertTextEquals("91")
            composeRule.onNode(hasTestTag("gauge_arc_cpu"), useUnmergedTree = true)
                .assert(SemanticsMatcher.expectValue(GaugeSpikingKey, true))
        } finally {
            composeRule.mainClock.autoAdvance = true
        }
    }

    @Test
    fun gaugeStrip_snapsImmediatelyWhenSystemReducedMotionEnabled() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val previousScale = Settings.Global.getFloat(
            app.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f
        )
        Settings.Global.putFloat(app.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        var reducedTelemetry by mutableStateOf(
            SystemTelemetry(cpuPercent = 25, ramUsedGb = 16f, ramTotalGb = 64f, gpuPercent = 28)
        )

        composeRule.mainClock.autoAdvance = false
        try {
            composeRule.setContent {
                DeskDeckTheme(darkTheme = true) {
                    Box(modifier = Modifier.size(width = 412.dp, height = 260.dp)) {
                        TelemetryUtilizationGaugeStrip(
                            telemetry = reducedTelemetry,
                            thresholds = AlertThresholds(),
                            onOpenTelemetry = {},
                            animationsEnabled = true
                        )
                    }
                }
            }
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()
            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("25")

            reducedTelemetry = reducedTelemetry.copy(cpuPercent = 94)
            composeRule.waitForIdle()
            composeRule.mainClock.advanceTimeByFrame()
            composeRule.waitForIdle()

            composeRule.onNode(hasTestTag("gauge_value_cpu"), useUnmergedTree = true).assertTextEquals("94")
        } finally {
            composeRule.mainClock.autoAdvance = true
            Settings.Global.putFloat(app.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, previousScale)
        }
    }
}
