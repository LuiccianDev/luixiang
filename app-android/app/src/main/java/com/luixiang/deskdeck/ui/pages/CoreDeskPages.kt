package com.luixiang.deskdeck.ui.pages

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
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
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.BatteryStd
import androidx.compose.material.icons.rounded.DeveloperBoard
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.Thermostat
import androidx.compose.material.icons.rounded.Wifi
import com.luixiang.deskdeck.ui.components.IosGroupedCard
import com.luixiang.deskdeck.ui.components.IosHairlineDivider
import com.luixiang.deskdeck.ui.components.IosListRow
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.BridgeCapabilities
import com.luixiang.deskdeck.data.model.MacroButton
import com.luixiang.deskdeck.data.model.MacroProfileId
import com.luixiang.deskdeck.data.model.MediaState
import com.luixiang.deskdeck.data.model.PcPowerAction
import com.luixiang.deskdeck.data.model.PcProcessInfo
import com.luixiang.deskdeck.data.model.PowerProfilePreset
import com.luixiang.deskdeck.data.model.ProcessSortMode
import com.luixiang.deskdeck.data.model.SessionState
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.data.model.WeatherInfo
import com.luixiang.deskdeck.ui.components.ActiveProcessesCard
import com.luixiang.deskdeck.ui.components.CardHeaderRow
import com.luixiang.deskdeck.ui.components.ControlDeckDashboard
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.components.DeskCommandTrigger
import com.luixiang.deskdeck.ui.components.DeskStatusStrip
import com.luixiang.deskdeck.ui.components.DigitalClockWeatherBlock
import com.luixiang.deskdeck.ui.components.MediaControllerCard
import com.luixiang.deskdeck.ui.components.SlimProgressBar
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurfaceElevated
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledActiveLimeInk
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledTelemetryChampagne
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryOrchid
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import com.luixiang.deskdeck.viewmodel.ClockSnapshot
import com.luixiang.deskdeck.viewmodel.DeskUiState
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
import java.util.Locale

@Composable
fun HomeOverviewPage(
    state: DeskUiState,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenCharts: () -> Unit = {},
    onSelectOutputDevice: (String) -> Unit = {},
    onOpenMusicFocus: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
    clockProvider: (@Composable () -> ClockSnapshot)? = null,
    mediaProvider: (@Composable () -> MediaState)? = null,
    telemetryProvider: (@Composable () -> SystemTelemetry)? = null
) {
    val waitingCount = remember(state.sessions) {
        state.sessions.count { it.state == SessionState.WAITING }
    }
    val space = DeskSpace

    BoxWithConstraints(modifier = modifier.fillMaxSize()) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)

        if (isWide) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    horizontalArrangement = Arrangement.spacedBy(space.cardGap)
                ) {
                    Column(
                        modifier = Modifier
                            .weight(if (space.isCompactHeight) 0.90f else 0.96f)
                            .fillMaxHeight(),
                        verticalArrangement = Arrangement.SpaceBetween
                    ) {
                        DeskStatusStrip(
                            pcName = state.config.pcName,
                            transportBadge = state.config.mode.badge,
                            connectionStatus = state.connectionStatus,
                            battery = state.deviceBattery,
                            waitingSessions = waitingCount,
                            onOpenBridgeSettings = onOpenSettings
                        )
                        HomeClockWeatherLeaf(
                            fallbackClock = state.clock,
                            weather = state.weather,
                            compact = space.isCompactHeight,
                            clockProvider = clockProvider,
                            modifier = Modifier.padding(start = 4.dp, bottom = if (space.isCompactHeight) 2.dp else 6.dp)
                        )
                    }

                    HomeMediaControllerLeaf(
                        fallbackMedia = state.media,
                        mediaProvider = mediaProvider,
                        onPlayPause = onPlayPause,
                        onNext = onNext,
                        onPrevious = onPrevious,
                        onSeek = onSeek,
                        onVolumeChange = onVolumeChange,
                        onToggleMute = onToggleMute,
                        showV12Extras = state.hasCapability(BridgeCapabilities.MEDIA_LYRICS),
                        twoPaneLyrics = true,
                        onSelectOutputDevice = onSelectOutputDevice,
                        onExpandMusic = onOpenMusicFocus,
                        modifier = Modifier
                            .weight(if (space.isCompactHeight) 1.10f else 1.04f)
                            .fillMaxHeight()
                    )
                }

                HomeHardwareHealthLeaf(
                    fallbackTelemetry = state.telemetry,
                    telemetryProvider = telemetryProvider,
                    onOpenCharts = onOpenCharts,
                    singleRow = true,
                    modifier = Modifier.fillMaxWidth()
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
                verticalArrangement = Arrangement.spacedBy(space.cardGap)
            ) {
                DeskStatusStrip(
                    pcName = state.config.pcName,
                    transportBadge = state.config.mode.badge,
                    connectionStatus = state.connectionStatus,
                    battery = state.deviceBattery,
                    waitingSessions = waitingCount,
                    onOpenBridgeSettings = onOpenSettings
                )
                HomeClockWeatherLeaf(
                    fallbackClock = state.clock,
                    weather = state.weather,
                    compact = false,
                    centered = true,
                    clockProvider = clockProvider,
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 22.dp)
                )
                HomeMediaControllerLeaf(
                    fallbackMedia = state.media,
                    mediaProvider = mediaProvider,
                    onPlayPause = onPlayPause,
                    onNext = onNext,
                    onPrevious = onPrevious,
                    onSeek = onSeek,
                    onVolumeChange = onVolumeChange,
                    onToggleMute = onToggleMute,
                    showV12Extras = state.hasCapability(BridgeCapabilities.MEDIA_LYRICS),
                    twoPaneLyrics = false,
                    showInlineLyrics = false,
                    onSelectOutputDevice = onSelectOutputDevice,
                    onExpandMusic = onOpenMusicFocus,
                    modifier = Modifier.fillMaxWidth()
                )
                HomeHardwareHealthLeaf(
                    fallbackTelemetry = state.telemetry,
                    telemetryProvider = telemetryProvider,
                    onOpenCharts = onOpenCharts,
                    singleRow = false,
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(modifier = Modifier.height(space.bottomScrollPadding))
            }
        }
    }
}

@Composable
private fun HomeClockWeatherLeaf(
    fallbackClock: ClockSnapshot,
    weather: WeatherInfo,
    compact: Boolean,
    clockProvider: (@Composable () -> ClockSnapshot)?,
    centered: Boolean = false,
    modifier: Modifier = Modifier
) {
    val activeClock = clockProvider?.invoke() ?: fallbackClock
    DigitalClockWeatherBlock(
        clock = activeClock,
        weather = weather,
        compact = compact,
        centered = centered,
        modifier = modifier
    )
}

@Composable
private fun HomeMediaControllerLeaf(
    fallbackMedia: MediaState,
    mediaProvider: (@Composable () -> MediaState)?,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onSeek: (Int) -> Unit,
    onVolumeChange: (Int) -> Unit,
    onToggleMute: () -> Unit,
    showV12Extras: Boolean,
    twoPaneLyrics: Boolean,
    showInlineLyrics: Boolean = true,
    onSelectOutputDevice: (String) -> Unit,
    onExpandMusic: (() -> Unit)?,
    modifier: Modifier = Modifier
) {
    val activeMedia = mediaProvider?.invoke() ?: fallbackMedia
    MediaControllerCard(
        media = activeMedia,
        showSeekBar = true,
        onPlayPause = onPlayPause,
        onNext = onNext,
        onPrevious = onPrevious,
        onSeek = onSeek,
        onVolumeChange = onVolumeChange,
        onToggleMute = onToggleMute,
        showV12Extras = showV12Extras,
        twoPaneLyrics = twoPaneLyrics,
        showInlineLyrics = showInlineLyrics,
        onSelectOutputDevice = onSelectOutputDevice,
        onExpandMusic = onExpandMusic,
        modifier = modifier
    )
}

@Composable
private fun HomeHardwareHealthLeaf(
    fallbackTelemetry: SystemTelemetry,
    telemetryProvider: (@Composable () -> SystemTelemetry)?,
    onOpenCharts: () -> Unit,
    singleRow: Boolean,
    modifier: Modifier = Modifier
) {
    val activeTelemetry = telemetryProvider?.invoke() ?: fallbackTelemetry
    HomeHardwareHealthStrip(
        telemetry = activeTelemetry,
        onOpenCharts = onOpenCharts,
        singleRow = singleRow,
        modifier = modifier
    )
}

@Composable
private fun HomeHardwareHealthStrip(
    telemetry: SystemTelemetry,
    onOpenCharts: () -> Unit,
    singleRow: Boolean,
    modifier: Modifier = Modifier
) {
    val space = DeskSpace
    val compactHeight = space.isCompactHeight
    DeskCard(
        modifier = modifier
            .minimumInteractiveComponentSize()
            .testTag("home_hardware_health_strip"),
        cornerRadius = 18.dp,
        elevation = DeskCardElevation.SUBTLE,
        onClick = onOpenCharts
    ) {
        if (singleRow) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(
                        horizontal = if (compactHeight) 12.dp else space.cardPadding,
                        vertical = if (compactHeight) 8.dp else 11.dp
                    ),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                HomeHealthMetricsRow(
                    telemetry = telemetry,
                    modifier = Modifier.weight(1f)
                )
                HomeOpenChartsPill(onOpenCharts = onOpenCharts)
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 14.dp, bottom = 4.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = stringResource(R.string.home_health_strip_title),
                        style = MaterialTheme.typography.titleMedium.copy(
                            fontSize = 15.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary
                    )
                    HomeOpenChartsPill(onOpenCharts = onOpenCharts)
                }
                Column(modifier = Modifier.fillMaxWidth()) {
                    IosHairlineDivider(startIndent = 16.dp)
                    IosListRow(
                        title = "CPU",
                        leadingIcon = Icons.Rounded.DeveloperBoard,
                        trailingText = "${telemetry.cpuPercent}%",
                        trailingColor = if (telemetry.cpuPercent >= 85) AccentCoral else DeskTextPrimary,
                        onClick = onOpenCharts
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = "GPU",
                        leadingIcon = Icons.Rounded.Speed,
                        trailingText = "${telemetry.gpuPercent}%",
                        trailingColor = if (telemetry.gpuPercent >= 85) AccentCoral else DeskTextPrimary,
                        onClick = onOpenCharts
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = "RAM",
                        leadingIcon = Icons.Rounded.Memory,
                        trailingText = String.format(Locale.US, "%.1f GB", telemetry.ramUsedGb),
                        onClick = onOpenCharts
                    )
                    IosHairlineDivider(startIndent = 47.dp)
                    IosListRow(
                        title = stringResource(R.string.core_net_label),
                        leadingIcon = Icons.Rounded.Wifi,
                        trailingText = "${telemetry.pingMs} ms",
                        onClick = onOpenCharts
                    )
                }
            }
        }
    }
}

@Composable
private fun HomeHealthMetricsRow(
    telemetry: SystemTelemetry,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        HomeHealthMetricPill(
            label = "CPU",
            value = "${telemetry.cpuPercent}%",
            accent = if (telemetry.cpuPercent >= 85) AccentCoral else OledTelemetryPlatinum,
            modifier = Modifier.weight(1f)
        )
        HomeHealthMetricPill(
            label = "GPU",
            value = "${telemetry.gpuPercent}%",
            accent = if (telemetry.gpuPercent >= 85) AccentCoral else OledTelemetryOrchid,
            modifier = Modifier.weight(1f)
        )
        HomeHealthMetricPill(
            label = "RAM",
            value = String.format(Locale.US, "%.1fG", telemetry.ramUsedGb),
            accent = OledTelemetryLavender,
            modifier = Modifier.weight(1f)
        )
        HomeHealthMetricPill(
            label = stringResource(R.string.core_net_label),
            value = "${telemetry.pingMs}ms",
            accent = OledTelemetryChampagne,
            modifier = Modifier.weight(1f)
        )
    }
}

@Composable
private fun HomeOpenChartsPill(onOpenCharts: () -> Unit) {
    Surface(
        onClick = onOpenCharts,
        color = OledGlassControl,
        shape = CircleShape,
        modifier = Modifier.testTag("home_open_charts_btn")
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Text(
                text = stringResource(R.string.home_health_open_charts),
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 10.5.sp,
                    fontWeight = FontWeight.SemiBold
                ),
                color = DeskTextPrimary,
                maxLines = 1
            )
            Icon(
                imageVector = Icons.AutoMirrored.Rounded.ArrowForward,
                contentDescription = stringResource(R.string.cd_home_open_charts),
                tint = DeskTextSecondary,
                modifier = Modifier.size(13.dp)
            )
        }
    }
}

@Composable
private fun HomeHealthMetricPill(
    label: String,
    value: String,
    accent: Color,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(12.dp))
            .background(DeskSurfaceElevated)
            .padding(horizontal = 8.dp, vertical = 7.dp),
        verticalArrangement = Arrangement.spacedBy(3.dp),
        horizontalAlignment = Alignment.Start
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(5.5.dp)
                    .clip(CircleShape)
                    .background(accent)
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall.copy(
                    fontSize = 9.sp,
                    letterSpacing = 0.4.sp
                ),
                color = DeskTextMuted,
                maxLines = 1
            )
        }
        Text(
            text = value,
            style = MaterialTheme.typography.labelSmall.copy(
                fontFamily = JetBrainsMono,
                fontSize = 11.5.sp,
                fontWeight = FontWeight.SemiBold
            ),
            color = DeskTextPrimary,
            maxLines = 1,
            softWrap = false
        )
    }
}

@Composable
fun ControlDeckGaugesPage(
    state: DeskUiState,
    onMacroClick: (MacroButton) -> Unit,
    onMacroLongPress: (MacroButton) -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onToggleMute: () -> Unit,
    modifier: Modifier = Modifier,
    onSelectMacroProfile: (MacroProfileId) -> Unit = {},
    onSelectCustomProfile: (String) -> Unit = {},
    onSelectPowerProfile: (PowerProfilePreset) -> Unit = {},
    onToggleMicMute: () -> Unit = {},
    onToggleOnAir: () -> Unit = {},
    onTriggerPowerAction: (PcPowerAction) -> Unit = {},
    onOpenBridgeSettings: () -> Unit = {},
    onRetryReconnect: () -> Unit = {},
    thresholds: AlertThresholds = AlertThresholds(),
    onOpenTelemetry: () -> Unit = {},
    animationsEnabled: Boolean = true
) {
    ControlDeckDashboard(
        state = state,
        thresholds = thresholds,
        animationsEnabled = animationsEnabled,
        onCommandTrigger = { trigger ->
            when (trigger) {
                is DeskCommandTrigger.TriggerMacro -> onMacroClick(trigger.macro)
                DeskCommandTrigger.ToggleMicMute -> onToggleMicMute()
                DeskCommandTrigger.ToggleOnAir -> onToggleOnAir()
                DeskCommandTrigger.ToggleMediaPlayPause -> onPlayPause()
                DeskCommandTrigger.MediaNext -> onNext()
                DeskCommandTrigger.MediaPrevious -> onPrevious()
                DeskCommandTrigger.ToggleMasterMute -> onToggleMute()
                is DeskCommandTrigger.TriggerPower -> onTriggerPowerAction(trigger.action)
                is DeskCommandTrigger.SelectPowerProfile -> onSelectPowerProfile(trigger.preset)
                DeskCommandTrigger.OpenBridgeSettings -> onOpenBridgeSettings()
                DeskCommandTrigger.OpenTelemetryDashboard -> onOpenTelemetry()
                DeskCommandTrigger.RetryReconnect -> onRetryReconnect()
            }
        },
        onMacroLongPress = onMacroLongPress,
        onSelectMacroProfile = onSelectMacroProfile,
        onSelectCustomProfile = onSelectCustomProfile,
        modifier = modifier
    )
}

@Composable
fun SystemDetailPage(
    hostState: HostTelemetryUiState,
    modifier: Modifier = Modifier,
    processSortMode: ProcessSortMode = ProcessSortMode.CPU,
    onSetProcessSortMode: (ProcessSortMode) -> Unit = {},
    onTerminateProcess: (PcProcessInfo) -> Unit = {},
    onOpenLiveCharts: () -> Unit = {}
) {
    val telemetry = hostState.telemetry
    val space = DeskSpace
    val cpuTempOver = hostState.isCpuTempOverThreshold
    val gpuTempOver = hostState.isGpuTempOverThreshold

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .testTag("system_detail_page")
    ) {
        val isWide = isWideDeskLayout(maxWidth, maxHeight)
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = space.screenHorizontal, vertical = space.screenVertical),
            verticalArrangement = Arrangement.spacedBy(space.cardGap)
        ) {
            SystemMonitorHeaderCard(
                hostState = hostState,
                onOpenLiveCharts = onOpenLiveCharts
            )
            ThermalAlertBanner(
                cpuTempOver = cpuTempOver,
                cpuTempC = telemetry.cpuTempC,
                cpuTempLimit = hostState.thresholds.cpuTempThresholdC,
                gpuTempOver = gpuTempOver,
                gpuTempC = telemetry.gpuTempC,
                gpuTempLimit = hostState.thresholds.gpuTempThresholdC
            )
            MemoryDisksCard(
                telemetry = telemetry,
                ramOverThreshold = hostState.isRamOverThreshold,
                diskThresholdPercent = hostState.thresholds.diskThresholdPercent,
                alertsEnabled = hostState.thresholds.alertsEnabled,
                modifier = Modifier.fillMaxWidth()
            )
            ActiveProcessesCard(
                processes = telemetry.processes,
                sortMode = processSortMode,
                onSetSortMode = onSetProcessSortMode,
                onTerminateProcess = onTerminateProcess,
                modifier = Modifier.fillMaxWidth()
            )
            Spacer(modifier = Modifier.height(space.bottomScrollPadding))
        }
    }
}

@Composable
private fun ThermalAlertBanner(
    cpuTempOver: Boolean,
    cpuTempC: Int,
    cpuTempLimit: Int,
    gpuTempOver: Boolean,
    gpuTempC: Int,
    gpuTempLimit: Int
) {
    AnimatedVisibility(
        visible = cpuTempOver || gpuTempOver,
        enter = expandVertically() + fadeIn(),
        exit = shrinkVertically() + fadeOut()
    ) {
        val parts = buildList {
            if (cpuTempOver) add("CPU ${cpuTempC}°C ≥ ${cpuTempLimit}°C")
            if (gpuTempOver) add("GPU ${gpuTempC}°C ≥ ${gpuTempLimit}°C")
        }
        Surface(
            color = AccentCoral.copy(alpha = 0.16f),
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier
                .fillMaxWidth()
                .testTag("thermal_breach_banner")
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Thermostat,
                    contentDescription = stringResource(R.string.cd_thermal_alert),
                    tint = AccentCoral,
                    modifier = Modifier.size(18.dp)
                )
                Text(
                    text = stringResource(R.string.thermal_alert_label),
                    style = MaterialTheme.typography.labelMedium,
                    color = AccentRedSoft
                )
                Text(
                    text = "·  ${parts.joinToString("  ·  ")}",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 11.sp
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}

@Composable
private fun SystemMonitorHeaderCard(
    hostState: HostTelemetryUiState,
    onOpenLiveCharts: () -> Unit,
    modifier: Modifier = Modifier
) {
    val status = hostState.monitorStatus
    val dotColor = when (status.transportMode) {
        TelemetryTransportMode.WEBSOCKET -> AccentGreen
        TelemetryTransportMode.HTTP_POLL -> AccentAmber
        TelemetryTransportMode.PREVIEW -> OledActiveLimeInk
        TelemetryTransportMode.STOPPED -> DeskTextMuted
    }

    DeskCard(
        modifier = modifier
            .fillMaxWidth()
            .testTag("system_monitor_header_card"),
        cornerRadius = 18.dp
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.weight(1f)
            ) {
                Box(
                    modifier = Modifier
                        .size(8.dp)
                        .clip(CircleShape)
                        .background(dotColor)
                )
                Text(
                    text = stringResource(R.string.system_monitor_title),
                    style = MaterialTheme.typography.titleSmall.copy(
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 14.sp
                    ),
                    color = DeskTextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Surface(
                    color = OledGlassControl,
                    shape = CircleShape
                ) {
                    Text(
                        text = status.transportMode.badge,
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                        color = dotColor,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                    )
                }
                Text(
                    text = hostState.telemetry.uptimeText,
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.sp
                    ),
                    color = DeskTextMuted,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }

            Surface(
                onClick = onOpenLiveCharts,
                color = OledGlassControl,
                shape = CircleShape,
                modifier = Modifier
                    .minimumInteractiveComponentSize()
                    .testTag("system_open_charts_btn")
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    Text(
                        text = stringResource(R.string.system_monitor_open_charts),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary
                    )
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.ArrowForward,
                        contentDescription = stringResource(R.string.cd_system_open_charts),
                        tint = DeskTextSecondary,
                        modifier = Modifier.size(13.dp)
                    )
                }
            }
        }
    }
}

@Composable
private fun MemoryDisksCard(
    telemetry: SystemTelemetry,
    ramOverThreshold: Boolean = false,
    diskThresholdPercent: Int = 90,
    alertsEnabled: Boolean = true,
    modifier: Modifier = Modifier
) {
    val ramBarColor = if (ramOverThreshold) AccentCoral else OledTelemetryLavender
    val space = DeskSpace
    val batteryVal = telemetry.hostBatteryPercent?.let { "$it%" } ?: stringResource(R.string.core_power_ac)
    val batterySub = when (telemetry.hostBatteryCharging) {
        true -> stringResource(R.string.core_power_charging)
        false -> stringResource(R.string.core_power_battery)
        null -> stringResource(R.string.core_power_desktop)
    }

    DeskCard(
        modifier = modifier.testTag("system_memory_disks_card"),
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            CardHeaderRow(
                title = if (ramOverThreshold) stringResource(R.string.core_memory_alert) else stringResource(R.string.core_memory_disks),
                titleColor = ramBarColor,
                trailingText = telemetry.uptimeText
            )

            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text("RAM", style = MaterialTheme.typography.bodyMedium, color = DeskTextSecondary)
                    Text(
                        text = String.format(Locale.US, "%.1f / %.0f GB", telemetry.ramUsedGb, telemetry.ramTotalGb),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 12.sp),
                        color = DeskTextPrimary
                    )
                }
                SlimProgressBar(
                    progress = (telemetry.ramUsedGb / telemetry.ramTotalGb).coerceIn(0f, 1f),
                    color = ramBarColor,
                    height = 7.dp
                )
            }

            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(stringResource(R.string.core_vram_label), style = MaterialTheme.typography.bodyMedium, color = DeskTextSecondary)
                    Text(
                        text = String.format(Locale.US, "%.1f / %.0f GB", telemetry.vramUsedGb, telemetry.vramTotalGb),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 12.sp),
                        color = DeskTextPrimary
                    )
                }
                SlimProgressBar(
                    progress = (telemetry.vramUsedGb / telemetry.vramTotalGb).coerceIn(0f, 1f),
                    color = OledTelemetryOrchid,
                    height = 7.dp
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                telemetry.disks.forEach { disk ->
                    val diskAlert = alertsEnabled && disk.percent >= diskThresholdPercent
                    val barTint = when {
                        diskAlert -> AccentCoral
                        disk.percent >= 80 -> AccentAmber
                        else -> DeskTextSecondary
                    }
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(disk.drive, style = MaterialTheme.typography.labelSmall, color = DeskTextSecondary)
                            Text(
                                text = "${disk.percent}%",
                                style = MaterialTheme.typography.labelSmall,
                                color = if (diskAlert) AccentRedSoft else DeskTextPrimary
                            )
                        }
                        SlimProgressBar(
                            progress = disk.percent / 100f,
                            color = barTint,
                            height = 6.dp
                        )
                    }
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(DeskSurfaceElevated)
                    .padding(horizontal = 12.dp, vertical = 9.dp)
                    .testTag("host_battery_row"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        imageVector = if (telemetry.hostBatteryCharging == true) {
                            Icons.Rounded.BatteryChargingFull
                        } else {
                            Icons.Rounded.BatteryStd
                        },
                        contentDescription = null,
                        tint = OledActiveLimeInk,
                        modifier = Modifier.size(16.dp)
                    )
                    Text(
                        text = stringResource(R.string.system_host_battery_label),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 12.5.sp),
                        color = DeskTextSecondary
                    )
                }
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Text(
                        text = batterySub,
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 11.sp),
                        color = DeskTextMuted
                    )
                    Text(
                        text = batteryVal,
                        style = MaterialTheme.typography.labelMedium.copy(
                            fontFamily = JetBrainsMono,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = DeskTextPrimary
                    )
                }
            }
        }
    }
}

