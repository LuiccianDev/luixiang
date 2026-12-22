package com.luixiang.deskdeck.ui.screens

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.ui.res.stringResource
import com.luixiang.deskdeck.R
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.AppThemeMode
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.NetworkTelemetryGraphCard
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.DeskBackground
import com.luixiang.deskdeck.ui.theme.DeskBorder
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLime
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledCtaWhite
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledOnActiveLime
import com.luixiang.deskdeck.ui.theme.OledOnCtaWhite
import com.luixiang.deskdeck.ui.theme.OledTelemetryChampagne
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryOrchid
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel
import java.util.Locale
import kotlin.math.roundToInt

/**
 * Native Jetpack Compose real-time telemetry DashboardScreen displaying
 * interactive CPU and RAM line charts, an inline threshold settings panel,
 * and visual threshold-exceeded alert indicators driven by [HostTelemetryViewModel].
 */
@Composable
fun DashboardScreen(
    hostTelemetryViewModel: HostTelemetryViewModel,
    onToggleMonitorService: () -> Unit,
    modifier: Modifier = Modifier,
    themeMode: AppThemeMode = AppThemeMode.DARK,
    onSetThemeMode: (AppThemeMode) -> Unit = {}
) {
    val hostState by hostTelemetryViewModel.uiState.collectAsStateWithLifecycle()
    DashboardScreenContent(
        hostState = hostState,
        onToggleMonitorService = onToggleMonitorService,
        onRefreshNow = hostTelemetryViewModel::refreshNow,
        onUpdateThresholds = hostTelemetryViewModel::updateThresholds,
        modifier = modifier,
        themeMode = themeMode,
        onSetThemeMode = onSetThemeMode
    )
}

@Composable
fun DashboardScreenContent(
    hostState: HostTelemetryUiState,
    onToggleMonitorService: () -> Unit,
    onRefreshNow: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    modifier: Modifier = Modifier,
    themeMode: AppThemeMode = AppThemeMode.DARK,
    onSetThemeMode: (AppThemeMode) -> Unit = {}
) {
    var showThresholdSettings by remember { mutableStateOf(false) }

    val telemetry = hostState.telemetry
    val space = DeskSpace
    val cpuExceeded = hostState.isCpuOverThreshold
    val ramExceeded = hostState.isRamOverThreshold
    val cpuTempExceeded = hostState.isCpuTempOverThreshold
    val gpuTempExceeded = hostState.isGpuTempOverThreshold
    val gpuExceeded = hostState.thresholds.alertsEnabled && telemetry.gpuPercent >= 85
    val anyExceeded = cpuExceeded || ramExceeded || cpuTempExceeded || gpuTempExceeded || gpuExceeded

    val cpuColor = if (cpuExceeded || cpuTempExceeded) AccentCoral else OledTelemetryPlatinum
    val ramColor = if (ramExceeded) AccentCoral else OledTelemetryLavender
    val gpuColor = if (gpuExceeded || gpuTempExceeded) AccentCoral else OledTelemetryOrchid

    val cpuStats = remember(telemetry.cpuHistory, telemetry.cpuPercent) {
        computeHistoryStats(telemetry.cpuHistory, telemetry.cpuPercent)
    }
    val ramStats = remember(telemetry.ramHistory, hostState.ramUsagePercent) {
        computeHistoryStats(telemetry.ramHistory, hostState.ramUsagePercent)
    }
    val gpuStats = remember(telemetry.gpuHistory, telemetry.gpuPercent) {
        computeHistoryStats(telemetry.gpuHistory, telemetry.gpuPercent)
    }
    val cpuAvg = cpuStats.avg
    val cpuPeak = cpuStats.peak
    val ramAvg = ramStats.avg
    val ramPeak = ramStats.peak
    val gpuAvg = gpuStats.avg
    val gpuPeak = gpuStats.peak
    val ramFreeGb = (telemetry.ramTotalGb - telemetry.ramUsedGb).coerceAtLeast(0f)

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("dashboard_screen")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            val scrollWide = space.isCompactHeight || showThresholdSettings
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .then(if (scrollWide) Modifier.verticalScroll(rememberScrollState()) else Modifier)
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.sectionGap)
            ) {
                DashboardHeaderStrip(
                    hostState = hostState,
                    isSettingsOpen = showThresholdSettings,
                    hasActiveAlert = anyExceeded,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBanner(
                    cpuExceeded = cpuExceeded,
                    cpuPercent = telemetry.cpuPercent,
                    cpuLimit = hostState.thresholds.cpuThresholdPercent,
                    ramExceeded = ramExceeded,
                    ramPercent = hostState.ramUsagePercent,
                    ramLimit = hostState.thresholds.ramThresholdPercent,
                    cpuTempExceeded = cpuTempExceeded,
                    cpuTempC = telemetry.cpuTempC,
                    cpuTempLimit = hostState.thresholds.cpuTempThresholdC,
                    gpuTempExceeded = gpuTempExceeded,
                    gpuTempC = telemetry.gpuTempC,
                    gpuTempLimit = hostState.thresholds.gpuTempThresholdC
                )

                AnimatedVisibility(
                    visible = showThresholdSettings,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut()
                ) {
                    ThresholdSettingsPanel(
                        thresholds = hostState.thresholds,
                        cpuPercent = telemetry.cpuPercent,
                        ramPercent = hostState.ramUsagePercent,
                        cpuTempC = telemetry.cpuTempC,
                        gpuTempC = telemetry.gpuTempC,
                        isWide = true,
                        themeMode = themeMode,
                        onUpdateThresholds = onUpdateThresholds,
                        onSetThemeMode = onSetThemeMode
                    )
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (scrollWide) Modifier.height(196.dp) else Modifier.weight(1f)),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    RealtimeTelemetryLineChartCard(
                        title = stringResource(R.string.chart_cpu_usage),
                        subtitle = telemetry.cpuModel,
                        primaryValue = "${telemetry.cpuPercent}%",
                        badgeText = "${telemetry.cpuTempC}°C",
                        badgeAlert = cpuTempExceeded,
                        values = telemetry.cpuHistory,
                        lineColor = cpuColor,
                        isExceeded = cpuExceeded,
                        thresholdPercent = if (hostState.thresholds.alertsEnabled) {
                            hostState.thresholds.cpuThresholdPercent
                        } else null,
                        statItems = listOf(
                            stringResource(R.string.chart_avg) to "$cpuAvg%",
                            stringResource(R.string.chart_peak) to "$cpuPeak%",
                            stringResource(R.string.chart_limit) to "${hostState.thresholds.cpuThresholdPercent}%"
                        ),
                        chartTestTag = "cpu_realtime_chart",
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )

                    RealtimeTelemetryLineChartCard(
                        title = stringResource(R.string.chart_ram_usage),
                        subtitle = stringResource(
                            R.string.chart_ram_allocated,
                            String.format(Locale.US, "%.1f", telemetry.ramUsedGb),
                            String.format(Locale.US, "%.0f", telemetry.ramTotalGb)
                        ),
                        primaryValue = "${hostState.ramUsagePercent}%",
                        badgeText = stringResource(R.string.chart_ram_free, String.format(Locale.US, "%.1f", ramFreeGb)),
                        values = telemetry.ramHistory,
                        lineColor = ramColor,
                        isExceeded = ramExceeded,
                        thresholdPercent = if (hostState.thresholds.alertsEnabled) {
                            hostState.thresholds.ramThresholdPercent
                        } else null,
                        statItems = listOf(
                            stringResource(R.string.chart_avg) to "$ramAvg%",
                            stringResource(R.string.chart_peak) to "$ramPeak%",
                            stringResource(R.string.chart_limit) to "${hostState.thresholds.ramThresholdPercent}%"
                        ),
                        chartTestTag = "ram_realtime_chart",
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )

                    RealtimeTelemetryLineChartCard(
                        title = stringResource(R.string.chart_gpu_usage),
                        subtitle = telemetry.gpuModel,
                        primaryValue = "${telemetry.gpuPercent}%",
                        badgeText = "${telemetry.gpuTempC}°C · ${telemetry.gpuPowerW} W",
                        badgeAlert = gpuTempExceeded,
                        values = telemetry.gpuHistory,
                        lineColor = gpuColor,
                        isExceeded = gpuExceeded,
                        thresholdPercent = if (hostState.thresholds.alertsEnabled) 85 else null,
                        statItems = listOf(
                            stringResource(R.string.chart_avg) to "$gpuAvg%",
                            stringResource(R.string.chart_peak) to "$gpuPeak%",
                            stringResource(R.string.chart_limit) to "85%"
                        ),
                        chartTestTag = "gpu_realtime_chart",
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                }

                NetworkTelemetryGraphCard(
                    telemetry = telemetry,
                    expanded = true,
                    compactRail = false,
                    chartTestTag = "network_realtime_chart",
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (scrollWide) Modifier.height(192.dp) else Modifier.weight(0.95f))
                )

                if (scrollWide) {
                    Spacer(modifier = Modifier.height(space.bottomScrollPadding))
                }
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                DashboardHeaderStrip(
                    hostState = hostState,
                    isSettingsOpen = showThresholdSettings,
                    hasActiveAlert = anyExceeded,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBanner(
                    cpuExceeded = cpuExceeded,
                    cpuPercent = telemetry.cpuPercent,
                    cpuLimit = hostState.thresholds.cpuThresholdPercent,
                    ramExceeded = ramExceeded,
                    ramPercent = hostState.ramUsagePercent,
                    ramLimit = hostState.thresholds.ramThresholdPercent,
                    cpuTempExceeded = cpuTempExceeded,
                    cpuTempC = telemetry.cpuTempC,
                    cpuTempLimit = hostState.thresholds.cpuTempThresholdC,
                    gpuTempExceeded = gpuTempExceeded,
                    gpuTempC = telemetry.gpuTempC,
                    gpuTempLimit = hostState.thresholds.gpuTempThresholdC
                )

                AnimatedVisibility(
                    visible = showThresholdSettings,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut()
                ) {
                    ThresholdSettingsPanel(
                        thresholds = hostState.thresholds,
                        cpuPercent = telemetry.cpuPercent,
                        ramPercent = hostState.ramUsagePercent,
                        cpuTempC = telemetry.cpuTempC,
                        gpuTempC = telemetry.gpuTempC,
                        isWide = false,
                        themeMode = themeMode,
                        onUpdateThresholds = onUpdateThresholds,
                        onSetThemeMode = onSetThemeMode
                    )
                }

                RealtimeTelemetryLineChartCard(
                    title = stringResource(R.string.chart_cpu_usage),
                    subtitle = telemetry.cpuModel,
                    primaryValue = "${telemetry.cpuPercent}%",
                    badgeText = "${telemetry.cpuTempC}°C",
                    badgeAlert = cpuTempExceeded,
                    values = telemetry.cpuHistory,
                    lineColor = cpuColor,
                    isExceeded = cpuExceeded,
                    thresholdPercent = if (hostState.thresholds.alertsEnabled) {
                        hostState.thresholds.cpuThresholdPercent
                    } else null,
                    statItems = listOf(
                        stringResource(R.string.chart_avg) to "$cpuAvg%",
                        stringResource(R.string.chart_peak) to "$cpuPeak%",
                        stringResource(R.string.chart_limit) to "${hostState.thresholds.cpuThresholdPercent}%"
                    ),
                    chartTestTag = "cpu_realtime_chart",
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(266.dp)
                )

                RealtimeTelemetryLineChartCard(
                    title = stringResource(R.string.chart_ram_usage),
                    subtitle = stringResource(
                        R.string.chart_ram_allocated,
                        String.format(Locale.US, "%.1f", telemetry.ramUsedGb),
                        String.format(Locale.US, "%.0f", telemetry.ramTotalGb)
                    ),
                    primaryValue = "${hostState.ramUsagePercent}%",
                    badgeText = stringResource(R.string.chart_ram_free, String.format(Locale.US, "%.1f", ramFreeGb)),
                    values = telemetry.ramHistory,
                    lineColor = ramColor,
                    isExceeded = ramExceeded,
                    thresholdPercent = if (hostState.thresholds.alertsEnabled) {
                        hostState.thresholds.ramThresholdPercent
                    } else null,
                    statItems = listOf(
                        stringResource(R.string.chart_avg) to "$ramAvg%",
                        stringResource(R.string.chart_peak) to "$ramPeak%",
                        stringResource(R.string.chart_limit) to "${hostState.thresholds.ramThresholdPercent}%"
                    ),
                    chartTestTag = "ram_realtime_chart",
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(250.dp)
                )

                RealtimeTelemetryLineChartCard(
                    title = stringResource(R.string.chart_gpu_usage),
                    subtitle = telemetry.gpuModel,
                    primaryValue = "${telemetry.gpuPercent}%",
                    badgeText = "${telemetry.gpuTempC}°C · ${telemetry.gpuPowerW} W",
                    badgeAlert = gpuTempExceeded,
                    values = telemetry.gpuHistory,
                    lineColor = gpuColor,
                    isExceeded = gpuExceeded,
                    thresholdPercent = if (hostState.thresholds.alertsEnabled) 85 else null,
                    statItems = listOf(
                        stringResource(R.string.chart_avg) to "$gpuAvg%",
                        stringResource(R.string.chart_peak) to "$gpuPeak%",
                        stringResource(R.string.chart_limit) to "85%"
                    ),
                    chartTestTag = "gpu_realtime_chart",
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(250.dp)
                )

                NetworkTelemetryGraphCard(
                    telemetry = telemetry,
                    expanded = true,
                    compactRail = false,
                    chartTestTag = "network_realtime_chart",
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(238.dp)
                )

                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

