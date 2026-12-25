package com.luixiang.deskdeck.ui.screens

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.DeveloperBoard
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.Wifi
import com.luixiang.deskdeck.ui.components.IosGroupedCard
import com.luixiang.deskdeck.ui.components.IosHairlineDivider
import com.luixiang.deskdeck.ui.components.IosListRow
import com.luixiang.deskdeck.ui.components.IosSegmentedControl
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.HostMonitorStatus
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.components.NetworkTelemetryGraphCard
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryOrchid
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryViewModel
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import java.util.Locale

@Immutable
private data class DashboardHeaderSlice(
    val status: HostMonitorStatus,
    val anyExceeded: Boolean
)

@Immutable
private data class DashboardBreachSlice(
    val cpuExceeded: Boolean,
    val cpuPercent: Int,
    val cpuLimit: Int,
    val ramExceeded: Boolean,
    val ramPercent: Int,
    val ramLimit: Int,
    val cpuTempExceeded: Boolean,
    val cpuTempC: Int,
    val cpuTempLimit: Int,
    val gpuTempExceeded: Boolean,
    val gpuTempC: Int,
    val gpuTempLimit: Int
)

@Immutable
private data class DashboardThresholdPanelSlice(
    val thresholds: AlertThresholds,
    val cpuPercent: Int,
    val ramPercent: Int,
    val cpuTempC: Int,
    val gpuTempC: Int
)

@Immutable
private data class CpuCardSlice(
    val cpuModel: String,
    val cpuPercent: Int,
    val cpuTempC: Int,
    val history: TelemetryChartSeries,
    val isExceeded: Boolean,
    val isTempExceeded: Boolean,
    val alertsEnabled: Boolean,
    val thresholdPercent: Int
)

@Immutable
private data class RamCardSlice(
    val ramUsedGb: Float,
    val ramTotalGb: Float,
    val ramUsagePercent: Int,
    val history: TelemetryChartSeries,
    val isExceeded: Boolean,
    val alertsEnabled: Boolean,
    val thresholdPercent: Int
)

@Immutable
private data class GpuCardSlice(
    val gpuModel: String,
    val gpuPercent: Int,
    val gpuTempC: Int,
    val gpuPowerW: Int,
    val history: TelemetryChartSeries,
    val isExceeded: Boolean,
    val isTempExceeded: Boolean,
    val alertsEnabled: Boolean
)

private fun HostTelemetryUiState.toHeaderSlice(): DashboardHeaderSlice {
    val gpuExceeded = thresholds.alertsEnabled && telemetry.gpuPercent >= 85
    val anyExceeded = isCpuOverThreshold || isRamOverThreshold || isCpuTempOverThreshold || isGpuTempOverThreshold || gpuExceeded
    return DashboardHeaderSlice(
        status = monitorStatus,
        anyExceeded = anyExceeded
    )
}

private fun HostTelemetryUiState.toBreachSlice(): DashboardBreachSlice {
    val cpuExceeded = isCpuOverThreshold
    val ramExceeded = isRamOverThreshold
    val cpuTempExceeded = isCpuTempOverThreshold
    val gpuTempExceeded = isGpuTempOverThreshold
    return DashboardBreachSlice(
        cpuExceeded = cpuExceeded,
        cpuPercent = if (cpuExceeded) telemetry.cpuPercent else 0,
        cpuLimit = if (cpuExceeded) thresholds.cpuThresholdPercent else 0,
        ramExceeded = ramExceeded,
        ramPercent = if (ramExceeded) ramUsagePercent else 0,
        ramLimit = if (ramExceeded) thresholds.ramThresholdPercent else 0,
        cpuTempExceeded = cpuTempExceeded,
        cpuTempC = if (cpuTempExceeded) telemetry.cpuTempC else 0,
        cpuTempLimit = if (cpuTempExceeded) thresholds.cpuTempThresholdC else 0,
        gpuTempExceeded = gpuTempExceeded,
        gpuTempC = if (gpuTempExceeded) telemetry.gpuTempC else 0,
        gpuTempLimit = if (gpuTempExceeded) thresholds.gpuTempThresholdC else 0
    )
}

private fun HostTelemetryUiState.toThresholdPanelSlice(): DashboardThresholdPanelSlice =
    DashboardThresholdPanelSlice(
        thresholds = thresholds,
        cpuPercent = telemetry.cpuPercent,
        ramPercent = ramUsagePercent,
        cpuTempC = telemetry.cpuTempC,
        gpuTempC = telemetry.gpuTempC
    )

private fun HostTelemetryUiState.toCpuCardSlice(): CpuCardSlice = CpuCardSlice(
    cpuModel = telemetry.cpuModel,
    cpuPercent = telemetry.cpuPercent,
    cpuTempC = telemetry.cpuTempC,
    history = TelemetryChartSeries(telemetry.cpuHistory),
    isExceeded = isCpuOverThreshold,
    isTempExceeded = isCpuTempOverThreshold,
    alertsEnabled = thresholds.alertsEnabled,
    thresholdPercent = thresholds.cpuThresholdPercent
)

private fun HostTelemetryUiState.toRamCardSlice(): RamCardSlice = RamCardSlice(
    ramUsedGb = telemetry.ramUsedGb,
    ramTotalGb = telemetry.ramTotalGb,
    ramUsagePercent = ramUsagePercent,
    history = TelemetryChartSeries(telemetry.ramHistory),
    isExceeded = isRamOverThreshold,
    alertsEnabled = thresholds.alertsEnabled,
    thresholdPercent = thresholds.ramThresholdPercent
)

private fun HostTelemetryUiState.toGpuCardSlice(): GpuCardSlice = GpuCardSlice(
    gpuModel = telemetry.gpuModel,
    gpuPercent = telemetry.gpuPercent,
    gpuTempC = telemetry.gpuTempC,
    gpuPowerW = telemetry.gpuPowerW,
    history = TelemetryChartSeries(telemetry.gpuHistory),
    isExceeded = thresholds.alertsEnabled && telemetry.gpuPercent >= 85,
    isTempExceeded = isGpuTempOverThreshold,
    alertsEnabled = thresholds.alertsEnabled
)

private fun isSameNetworkTelemetry(old: SystemTelemetry, new: SystemTelemetry): Boolean =
    old.netDownKbps == new.netDownKbps &&
        old.netUpKbps == new.netUpKbps &&
        old.pingMs == new.pingMs &&
        old.packetLossPercent == new.packetLossPercent &&
        old.netDownHistory == new.netDownHistory &&
        old.netUpHistory == new.netUpHistory &&
        old.pingHistory == new.pingHistory

/**
 * Native Jetpack Compose real-time telemetry DashboardScreen displaying
 * interactive CPU and RAM line charts, an inline threshold settings panel,
 * and visual threshold-exceeded alert indicators driven by [HostTelemetryViewModel].
 *
 * Each metric card collects its own distinct state slice so 1 Hz ticks only recompose
 * the affected leaf cards rather than the entire DashboardScreen hierarchy.
 */
@Composable
fun DashboardScreen(
    hostTelemetryViewModel: HostTelemetryViewModel,
    onToggleMonitorService: () -> Unit,
    modifier: Modifier = Modifier
) {
    var showThresholdSettings by remember { mutableStateOf(false) }
    val space = DeskSpace
    val onRefreshNow = hostTelemetryViewModel::refreshNow
    val onUpdateThresholds = hostTelemetryViewModel::updateThresholds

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
                DashboardHeaderLeaf(
                    hostTelemetryViewModel = hostTelemetryViewModel,
                    isSettingsOpen = showThresholdSettings,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBannerLeaf(hostTelemetryViewModel = hostTelemetryViewModel)

                AnimatedVisibility(
                    visible = showThresholdSettings,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut()
                ) {
                    ThresholdSettingsPanelLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        isWide = true,
                        onUpdateThresholds = onUpdateThresholds
                    )
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (scrollWide) Modifier.height(196.dp) else Modifier.weight(1f)),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    CpuTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                    RamTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                    GpuTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                }

                NetworkTelemetryGraphCardLeaf(
                    hostTelemetryViewModel = hostTelemetryViewModel,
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
                DashboardHeaderLeaf(
                    hostTelemetryViewModel = hostTelemetryViewModel,
                    isSettingsOpen = showThresholdSettings,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBannerLeaf(hostTelemetryViewModel = hostTelemetryViewModel)

                AnimatedVisibility(
                    visible = showThresholdSettings,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut()
                ) {
                    ThresholdSettingsPanelLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        isWide = false,
                        onUpdateThresholds = onUpdateThresholds
                    )
                }

                var selectedMetric by remember { mutableIntStateOf(0) }
                val metricLabels = listOf("CPU", "RAM", "GPU", "NET")

                IosSegmentedControl(
                    options = metricLabels,
                    selectedIndex = selectedMetric,
                    onSelect = { selectedMetric = it },
                    itemTestTags = listOf(
                        "dashboard_metric_CPU",
                        "dashboard_metric_RAM",
                        "dashboard_metric_GPU",
                        "dashboard_metric_NET"
                    ),
                    modifier = Modifier.testTag("dashboard_metric_selector")
                )

                when (selectedMetric) {
                    0 -> CpuTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    1 -> RamTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    2 -> GpuTelemetryChartCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    else -> NetworkTelemetryGraphCardLeaf(
                        hostTelemetryViewModel = hostTelemetryViewModel,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(260.dp)
                    )
                }

                DashboardMetricSummaryCardLeaf(
                    hostTelemetryViewModel = hostTelemetryViewModel,
                    selectedIndex = selectedMetric,
                    onSelect = { selectedMetric = it }
                )

                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
private fun DashboardMetricSummaryCardLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    selectedIndex: Int,
    onSelect: (Int) -> Unit
) {
    val cpu by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState.map { it.telemetry.cpuPercent }.distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.telemetry.cpuPercent)
    val ram by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState.map { it.ramUsagePercent }.distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.ramUsagePercent)
    val gpu by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState.map { it.telemetry.gpuPercent }.distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.telemetry.gpuPercent)
    val ping by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState.map { it.telemetry.pingMs }.distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.telemetry.pingMs)

    IosGroupedCard(modifier = Modifier.fillMaxWidth()) {
        IosListRow(
            title = "CPU",
            leadingIcon = Icons.Rounded.DeveloperBoard,
            leadingTint = if (selectedIndex == 0) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
            trailingText = "$cpu%",
            trailingColor = if (selectedIndex == 0) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
            onClick = { onSelect(0) }
        )
        IosHairlineDivider(startIndent = 47.dp)
        IosListRow(
            title = "RAM",
            leadingIcon = Icons.Rounded.Memory,
            leadingTint = if (selectedIndex == 1) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
            trailingText = "$ram%",
            trailingColor = if (selectedIndex == 1) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
            onClick = { onSelect(1) }
        )
        IosHairlineDivider(startIndent = 47.dp)
        IosListRow(
            title = "GPU",
            leadingIcon = Icons.Rounded.Speed,
            leadingTint = if (selectedIndex == 2) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
            trailingText = "$gpu%",
            trailingColor = if (selectedIndex == 2) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
            onClick = { onSelect(2) }
        )
        IosHairlineDivider(startIndent = 47.dp)
        IosListRow(
            title = stringResource(R.string.core_net_label),
            leadingIcon = Icons.Rounded.Wifi,
            leadingTint = if (selectedIndex == 3) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
            trailingText = "${ping} ms",
            trailingColor = if (selectedIndex == 3) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
            onClick = { onSelect(3) }
        )
    }
}

@Composable
private fun DashboardHeaderLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    isSettingsOpen: Boolean,
    onToggleSettings: () -> Unit,
    onToggleMonitorService: () -> Unit,
    onRefreshNow: () -> Unit
) {
    val headerSlice by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toHeaderSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toHeaderSlice())

    DashboardHeaderStrip(
        status = headerSlice.status,
        isSettingsOpen = isSettingsOpen,
        hasActiveAlert = headerSlice.anyExceeded,
        onToggleSettings = onToggleSettings,
        onToggleMonitorService = onToggleMonitorService,
        onRefreshNow = onRefreshNow
    )
}

@Composable
private fun ThresholdBreachBannerLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel
) {
    val breach by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toBreachSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toBreachSlice())

    ThresholdBreachBanner(
        cpuExceeded = breach.cpuExceeded,
        cpuPercent = breach.cpuPercent,
        cpuLimit = breach.cpuLimit,
        ramExceeded = breach.ramExceeded,
        ramPercent = breach.ramPercent,
        ramLimit = breach.ramLimit,
        cpuTempExceeded = breach.cpuTempExceeded,
        cpuTempC = breach.cpuTempC,
        cpuTempLimit = breach.cpuTempLimit,
        gpuTempExceeded = breach.gpuTempExceeded,
        gpuTempC = breach.gpuTempC,
        gpuTempLimit = breach.gpuTempLimit
    )
}

@Composable
private fun ThresholdSettingsPanelLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    isWide: Boolean,
    onUpdateThresholds: (AlertThresholds) -> Unit
) {
    val panelSlice by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toThresholdPanelSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toThresholdPanelSlice())

    ThresholdSettingsPanel(
        thresholds = panelSlice.thresholds,
        cpuPercent = panelSlice.cpuPercent,
        ramPercent = panelSlice.ramPercent,
        cpuTempC = panelSlice.cpuTempC,
        gpuTempC = panelSlice.gpuTempC,
        isWide = isWide,
        onUpdateThresholds = onUpdateThresholds
    )
}

@Composable
private fun CpuTelemetryChartCardLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    modifier: Modifier = Modifier
) {
    val slice by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toCpuCardSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toCpuCardSlice())

    CpuTelemetryChartCard(slice = slice, modifier = modifier)
}

@Composable
private fun RamTelemetryChartCardLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    modifier: Modifier = Modifier
) {
    val slice by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toRamCardSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toRamCardSlice())

    RamTelemetryChartCard(slice = slice, modifier = modifier)
}

@Composable
private fun GpuTelemetryChartCardLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    modifier: Modifier = Modifier
) {
    val slice by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.toGpuCardSlice() }
            .distinctUntilChanged()
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.toGpuCardSlice())

    GpuTelemetryChartCard(slice = slice, modifier = modifier)
}

@Composable
private fun NetworkTelemetryGraphCardLeaf(
    hostTelemetryViewModel: HostTelemetryViewModel,
    modifier: Modifier = Modifier
) {
    val telemetry by remember(hostTelemetryViewModel) {
        hostTelemetryViewModel.uiState
            .map { it.telemetry }
            .distinctUntilChanged(::isSameNetworkTelemetry)
    }.collectAsStateWithLifecycle(initialValue = hostTelemetryViewModel.uiState.value.telemetry)

    NetworkTelemetryGraphCard(
        telemetry = telemetry,
        expanded = true,
        compactRail = false,
        chartTestTag = "network_realtime_chart",
        modifier = modifier
    )
}

@Composable
private fun CpuTelemetryChartCard(
    slice: CpuCardSlice,
    modifier: Modifier = Modifier
) {
    val cpuStats = remember(slice.history, slice.cpuPercent) {
        computeHistoryStats(slice.history.points, slice.cpuPercent)
    }
    val statSummary = remember(cpuStats, slice.thresholdPercent) {
        ChartStatSummary(
            avgText = "${cpuStats.avg}%",
            peakText = "${cpuStats.peak}%",
            limitText = "${slice.thresholdPercent}%"
        )
    }
    val cpuColor = if (slice.isExceeded || slice.isTempExceeded) AccentCoral else OledTelemetryPlatinum

    RealtimeTelemetryLineChartCard(
        title = stringResource(R.string.chart_cpu_usage),
        subtitle = slice.cpuModel,
        primaryValue = "${slice.cpuPercent}%",
        badgeText = "${slice.cpuTempC}°C",
        badgeAlert = slice.isTempExceeded,
        series = slice.history,
        lineColor = cpuColor,
        isExceeded = slice.isExceeded,
        thresholdPercent = if (slice.alertsEnabled) slice.thresholdPercent else null,
        statSummary = statSummary,
        chartTestTag = "cpu_realtime_chart",
        modifier = modifier
    )
}

@Composable
private fun RamTelemetryChartCard(
    slice: RamCardSlice,
    modifier: Modifier = Modifier
) {
    val ramStats = remember(slice.history, slice.ramUsagePercent) {
        computeHistoryStats(slice.history.points, slice.ramUsagePercent)
    }
    val statSummary = remember(ramStats, slice.thresholdPercent) {
        ChartStatSummary(
            avgText = "${ramStats.avg}%",
            peakText = "${ramStats.peak}%",
            limitText = "${slice.thresholdPercent}%"
        )
    }
    val ramFreeGb = (slice.ramTotalGb - slice.ramUsedGb).coerceAtLeast(0f)
    val ramColor = if (slice.isExceeded) AccentCoral else OledTelemetryLavender

    RealtimeTelemetryLineChartCard(
        title = stringResource(R.string.chart_ram_usage),
        subtitle = stringResource(
            R.string.chart_ram_allocated,
            String.format(Locale.US, "%.1f", slice.ramUsedGb),
            String.format(Locale.US, "%.0f", slice.ramTotalGb)
        ),
        primaryValue = "${slice.ramUsagePercent}%",
        badgeText = stringResource(R.string.chart_ram_free, String.format(Locale.US, "%.1f", ramFreeGb)),
        series = slice.history,
        lineColor = ramColor,
        isExceeded = slice.isExceeded,
        thresholdPercent = if (slice.alertsEnabled) slice.thresholdPercent else null,
        statSummary = statSummary,
        chartTestTag = "ram_realtime_chart",
        modifier = modifier
    )
}

@Composable
private fun GpuTelemetryChartCard(
    slice: GpuCardSlice,
    modifier: Modifier = Modifier
) {
    val gpuStats = remember(slice.history, slice.gpuPercent) {
        computeHistoryStats(slice.history.points, slice.gpuPercent)
    }
    val statSummary = remember(gpuStats) {
        ChartStatSummary(
            avgText = "${gpuStats.avg}%",
            peakText = "${gpuStats.peak}%",
            limitText = "85%"
        )
    }
    val gpuColor = if (slice.isExceeded || slice.isTempExceeded) AccentCoral else OledTelemetryOrchid

    RealtimeTelemetryLineChartCard(
        title = stringResource(R.string.chart_gpu_usage),
        subtitle = slice.gpuModel,
        primaryValue = "${slice.gpuPercent}%",
        badgeText = "${slice.gpuTempC}°C · ${slice.gpuPowerW} W",
        badgeAlert = slice.isTempExceeded,
        series = slice.history,
        lineColor = gpuColor,
        isExceeded = slice.isExceeded,
        thresholdPercent = if (slice.alertsEnabled) 85 else null,
        statSummary = statSummary,
        chartTestTag = "gpu_realtime_chart",
        modifier = modifier
    )
}

@Composable
fun DashboardScreenContent(
    hostState: HostTelemetryUiState,
    onToggleMonitorService: () -> Unit,
    onRefreshNow: () -> Unit,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    modifier: Modifier = Modifier
) {
    var showThresholdSettings by remember { mutableStateOf(false) }

    val telemetry = hostState.telemetry
    val space = DeskSpace
    val headerSlice = hostState.toHeaderSlice()
    val breachSlice = hostState.toBreachSlice()
    val cpuSlice = hostState.toCpuCardSlice()
    val ramSlice = hostState.toRamCardSlice()
    val gpuSlice = hostState.toGpuCardSlice()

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
                    status = headerSlice.status,
                    isSettingsOpen = showThresholdSettings,
                    hasActiveAlert = headerSlice.anyExceeded,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBanner(
                    cpuExceeded = breachSlice.cpuExceeded,
                    cpuPercent = breachSlice.cpuPercent,
                    cpuLimit = breachSlice.cpuLimit,
                    ramExceeded = breachSlice.ramExceeded,
                    ramPercent = breachSlice.ramPercent,
                    ramLimit = breachSlice.ramLimit,
                    cpuTempExceeded = breachSlice.cpuTempExceeded,
                    cpuTempC = breachSlice.cpuTempC,
                    cpuTempLimit = breachSlice.cpuTempLimit,
                    gpuTempExceeded = breachSlice.gpuTempExceeded,
                    gpuTempC = breachSlice.gpuTempC,
                    gpuTempLimit = breachSlice.gpuTempLimit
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
                        onUpdateThresholds = onUpdateThresholds
                    )
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (scrollWide) Modifier.height(196.dp) else Modifier.weight(1f)),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    CpuTelemetryChartCard(
                        slice = cpuSlice,
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                    RamTelemetryChartCard(
                        slice = ramSlice,
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    )
                    GpuTelemetryChartCard(
                        slice = gpuSlice,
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
                    status = headerSlice.status,
                    isSettingsOpen = showThresholdSettings,
                    hasActiveAlert = headerSlice.anyExceeded,
                    onToggleSettings = { showThresholdSettings = !showThresholdSettings },
                    onToggleMonitorService = onToggleMonitorService,
                    onRefreshNow = onRefreshNow
                )

                ThresholdBreachBanner(
                    cpuExceeded = breachSlice.cpuExceeded,
                    cpuPercent = breachSlice.cpuPercent,
                    cpuLimit = breachSlice.cpuLimit,
                    ramExceeded = breachSlice.ramExceeded,
                    ramPercent = breachSlice.ramPercent,
                    ramLimit = breachSlice.ramLimit,
                    cpuTempExceeded = breachSlice.cpuTempExceeded,
                    cpuTempC = breachSlice.cpuTempC,
                    cpuTempLimit = breachSlice.cpuTempLimit,
                    gpuTempExceeded = breachSlice.gpuTempExceeded,
                    gpuTempC = breachSlice.gpuTempC,
                    gpuTempLimit = breachSlice.gpuTempLimit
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
                        onUpdateThresholds = onUpdateThresholds
                    )
                }

                var selectedMetric by remember { mutableIntStateOf(0) }
                val metricLabels = listOf("CPU", "RAM", "GPU", "NET")

                IosSegmentedControl(
                    options = metricLabels,
                    selectedIndex = selectedMetric,
                    onSelect = { selectedMetric = it },
                    itemTestTags = listOf(
                        "dashboard_metric_CPU",
                        "dashboard_metric_RAM",
                        "dashboard_metric_GPU",
                        "dashboard_metric_NET"
                    ),
                    modifier = Modifier.testTag("dashboard_metric_selector")
                )

                when (selectedMetric) {
                    0 -> CpuTelemetryChartCard(
                        slice = cpuSlice,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    1 -> RamTelemetryChartCard(
                        slice = ramSlice,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    2 -> GpuTelemetryChartCard(
                        slice = gpuSlice,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(280.dp)
                    )
                    else -> NetworkTelemetryGraphCard(
                        telemetry = telemetry,
                        expanded = true,
                        compactRail = false,
                        chartTestTag = "network_realtime_chart",
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(260.dp)
                    )
                }

                IosGroupedCard(modifier = Modifier.fillMaxWidth()) {
                    IosListRow(
                        title = "CPU",
                        leadingIcon = Icons.Rounded.DeveloperBoard,
                        leadingTint = if (selectedMetric == 0) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
                        trailingText = "${telemetry.cpuPercent}%",
                        trailingColor = if (selectedMetric == 0) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
                        onClick = { selectedMetric = 0 }
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = "RAM",
                        leadingIcon = Icons.Rounded.Memory,
                        leadingTint = if (selectedMetric == 1) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
                        trailingText = "${hostState.ramUsagePercent}%",
                        trailingColor = if (selectedMetric == 1) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
                        onClick = { selectedMetric = 1 }
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = "GPU",
                        leadingIcon = Icons.Rounded.Speed,
                        leadingTint = if (selectedMetric == 2) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
                        trailingText = "${telemetry.gpuPercent}%",
                        trailingColor = if (selectedMetric == 2) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
                        onClick = { selectedMetric = 2 }
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = stringResource(R.string.core_net_label),
                        leadingIcon = Icons.Rounded.Wifi,
                        leadingTint = if (selectedMetric == 3) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextSecondary,
                        trailingText = "${telemetry.pingMs} ms",
                        trailingColor = if (selectedMetric == 3) OledActiveLimeInk else com.luixiang.deskdeck.ui.theme.DeskTextPrimary,
                        onClick = { selectedMetric = 3 }
                    )
                }

                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

