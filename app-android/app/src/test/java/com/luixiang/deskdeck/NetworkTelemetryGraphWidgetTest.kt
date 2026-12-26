package com.luixiang.deskdeck

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.components.DeskCommandTrigger
import com.luixiang.deskdeck.ui.components.NetworkTelemetryGraphCard
import com.luixiang.deskdeck.ui.components.PingHealthLevel
import com.luixiang.deskdeck.ui.components.computeNetworkGraphSummary
import com.luixiang.deskdeck.ui.components.formatNetworkThroughput
import com.luixiang.deskdeck.ui.components.resolvePingHealthLevel
import com.luixiang.deskdeck.ui.screens.DashboardScreenContent
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36], qualifiers = "w412dp-h920dp")
class NetworkTelemetryGraphWidgetTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun networkSummaryAndHealthHelpers_classifyPingTiersAndFormatThroughput() {
        assertEquals(PingHealthLevel.OPTIMAL, resolvePingHealthLevel(pingMs = 14, packetLossPercent = 0))
        assertEquals(PingHealthLevel.FAIR, resolvePingHealthLevel(pingMs = 52, packetLossPercent = 0))
        assertEquals(PingHealthLevel.DEGRADED, resolvePingHealthLevel(pingMs = 96, packetLossPercent = 0))
        assertEquals(PingHealthLevel.DEGRADED, resolvePingHealthLevel(pingMs = 12, packetLossPercent = 1))

        assertEquals("420 KB/s", formatNetworkThroughput(420f))
        assertEquals("1.5 MB/s", formatNetworkThroughput(1536f))

        val telemetry = SystemTelemetry(
            netDownKbps = 1536f,
            netUpKbps = 240f,
            pingMs = 48,
            packetLossPercent = 0,
            netDownHistory = listOf(400f, 800f, 1536f),
            netUpHistory = listOf(100f, 180f, 240f),
            pingHistory = listOf(20f, 40f, 48f)
        )
        val summary = computeNetworkGraphSummary(telemetry)
        assertEquals(PingHealthLevel.FAIR, summary.healthLevel)
        assertEquals(1536f, summary.peakDownKbps, 0.1f)
        assertTrue(summary.scaleMaxKbps >= 1536f)
        assertEquals(36, summary.avgPingMs)
        assertEquals(14, summary.jitterMs)
    }

    @Test
    fun controlDeck_rendersNetworkWidgetAlongsideCpuRamGpu_updatesHealthAndNavigates() {
        val triggers = mutableListOf<DeskCommandTrigger>()
        var telemetry by mutableStateOf(
            SystemTelemetry(
                netDownKbps = 420f,
                netUpKbps = 110f,
                pingMs = 13,
                packetLossPercent = 0
            )
        )

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 412.dp, height = 220.dp)) {
                    NetworkTelemetryGraphCard(
                        telemetry = telemetry,
                        expanded = false,
                        compactRail = false,
                        chartTestTag = "control_deck_network_widget",
                        onOpenLiveCharts = { triggers.add(DeskCommandTrigger.OpenTelemetryDashboard) }
                    )
                }
            }
        }
        composeRule.waitForIdle()

        // Network widget renders ping + bandwidth and opens Live Charts on tap
        composeRule.onNode(hasTestTag("control_deck_network_widget")).assertIsDisplayed()
        composeRule.onNode(hasTestTag("control_deck_network_widget_ping_badge"))
            .assertIsDisplayed()
            .assertTextContains("13 ms · OPTIMAL", substring = true)
        composeRule.onNode(hasTestTag("control_deck_network_widget_down_value"))
            .assertTextContains("420 KB/s", substring = true)
        composeRule.onNode(hasTestTag("control_deck_network_widget_up_value"))
            .assertTextContains("110 KB/s", substring = true)

        // Shift ping into FAIR then HIGH/DEGRADED and burst download above 1 MB/s
        telemetry = telemetry.copy(
            netDownKbps = 2048f,
            netUpKbps = 512f,
            pingMs = 64,
            packetLossPercent = 0
        )
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("control_deck_network_widget_ping_badge"))
            .assertTextContains("64 ms · FAIR", substring = true)
        composeRule.onNode(hasTestTag("control_deck_network_widget_down_value"))
            .assertTextContains("2.0 MB/s", substring = true)

        telemetry = telemetry.copy(pingMs = 112, packetLossPercent = 2)
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("control_deck_network_widget_ping_badge"))
            .assertTextContains("112 ms · HIGH", substring = true)

        // Tapping open-charts button navigates to Live Charts
        composeRule.onNode(hasTestTag("control_deck_network_widget_open_charts_btn")).performClick()
        composeRule.waitForIdle()
        assertEquals(listOf(DeskCommandTrigger.OpenTelemetryDashboard), triggers)
    }

    @Test
    fun liveChartsDashboard_rendersExpandedNetworkGraph_andSupportsTouchScrub() {
        val telemetry = SystemTelemetry(
            netDownKbps = 640f,
            netUpKbps = 180f,
            pingMs = 19,
            netDownHistory = listOf(120f, 340f, 520f, 780f, 640f),
            netUpHistory = listOf(40f, 90f, 140f, 210f, 180f),
            pingHistory = listOf(11f, 14f, 22f, 28f, 19f)
        )

        composeRule.setContent {
            DeskDeckTheme {
                Box(modifier = Modifier.size(width = 412.dp, height = 900.dp)) {
                    DashboardScreenContent(
                        hostState = HostTelemetryUiState(telemetry = telemetry),
                        onToggleMonitorService = {},
                        onRefreshNow = {},
                        onUpdateThresholds = {}
                    )
                }
            }
        }
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("dashboard_metric_NET"))
            .performScrollTo()
            .performClick()
        composeRule.waitForIdle()

        composeRule.onNode(hasTestTag("network_realtime_chart"))
            .performScrollTo()
            .assertIsDisplayed()
        composeRule.onNode(hasTestTag("network_realtime_chart_ping_badge"))
            .assertTextContains("19 ms · OPTIMAL", substring = true)
        composeRule.onNode(hasTestTag("network_realtime_chart_scrub_tooltip"), useUnmergedTree = true)
            .assertDoesNotExist()

        // Press and hold / drag horizontally across the graph canvas to inspect historical sample
        composeRule.onNode(hasTestTag("network_realtime_chart_canvas")).performTouchInput {
            down(Offset(width * 0.25f, height * 0.5f))
            moveTo(Offset(width * 0.50f, height * 0.5f))
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("network_realtime_chart_scrub_tooltip"), useUnmergedTree = true)
            .assertIsDisplayed()

        // Release finger -> scrub tooltip dismisses cleanly
        composeRule.onNode(hasTestTag("network_realtime_chart_canvas")).performTouchInput {
            up()
        }
        composeRule.waitForIdle()
        composeRule.onNode(hasTestTag("network_realtime_chart_scrub_tooltip"), useUnmergedTree = true)
            .assertDoesNotExist()
    }
}
