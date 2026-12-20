package com.example.ui.screens

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import com.example.R
import com.example.ui.labelRes
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.data.model.AlertThresholds
import com.example.data.model.AppThemeMode
import com.example.data.model.TelemetryTransportMode
import com.example.ui.components.DeskCard
import com.example.ui.components.DeskCardElevation
import com.example.ui.theme.AccentAmber
import com.example.ui.theme.AccentCoral
import com.example.ui.theme.AccentGreen
import com.example.ui.theme.AccentRedSoft
import com.example.ui.theme.DeskBorder
import com.example.ui.theme.DeskSpace
import com.example.ui.theme.DeskSurface
import com.example.ui.theme.DeskSurfacePill
import com.example.ui.theme.DeskTextMuted
import com.example.ui.theme.DeskTextPrimary
import com.example.ui.theme.DeskTextSecondary
import com.example.ui.theme.JetBrainsMono
import com.example.ui.theme.OledActiveLime
import com.example.ui.theme.OledActiveLimeInk
import com.example.ui.theme.OledCtaWhite
import com.example.ui.theme.OledGlassBorder
import com.example.ui.theme.OledGlassControl
import com.example.ui.theme.OledOnActiveLime
import com.example.ui.theme.OledOnCtaWhite
import com.example.ui.theme.OledTelemetryChampagne
import com.example.ui.theme.OledTelemetryLavender
import com.example.ui.theme.OledTelemetryPlatinum
import com.example.viewmodel.HostTelemetryUiState
import kotlin.math.roundToInt

@Composable
internal fun ThresholdBreachBanner(
    cpuExceeded: Boolean,
    cpuPercent: Int,
    cpuLimit: Int,
    ramExceeded: Boolean,
    ramPercent: Int,
    ramLimit: Int,
    cpuTempExceeded: Boolean = false,
    cpuTempC: Int = 0,
    cpuTempLimit: Int = 82,
    gpuTempExceeded: Boolean = false,
    gpuTempC: Int = 0,
    gpuTempLimit: Int = 80
) {
    AnimatedVisibility(
        visible = cpuExceeded || ramExceeded || cpuTempExceeded || gpuTempExceeded,
        enter = expandVertically() + fadeIn(),
        exit = shrinkVertically() + fadeOut()
    ) {
        val parts = buildList {
            if (cpuExceeded) add("CPU $cpuPercent% ≥ $cpuLimit%")
            if (ramExceeded) add("RAM $ramPercent% ≥ $ramLimit%")
            if (cpuTempExceeded) add("CPU ${cpuTempC}°C ≥ ${cpuTempLimit}°C")
            if (gpuTempExceeded) add("GPU ${gpuTempC}°C ≥ ${gpuTempLimit}°C")
        }
        Surface(
            color = AccentCoral.copy(alpha = 0.16f),
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier
                .fillMaxWidth()
                .testTag("threshold_breach_banner")
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.WarningAmber,
                    contentDescription = stringResource(R.string.threshold_exceeded_warning_cd),
                    tint = AccentCoral,
                    modifier = Modifier.size(18.dp)
                )
                Text(
                    text = stringResource(R.string.threshold_exceeded_badge),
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

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ThresholdSettingsPanel(
    thresholds: AlertThresholds,
    cpuPercent: Int,
    ramPercent: Int,
    cpuTempC: Int,
    gpuTempC: Int,
    isWide: Boolean,
    themeMode: AppThemeMode,
    onUpdateThresholds: (AlertThresholds) -> Unit,
    onSetThemeMode: (AppThemeMode) -> Unit
) {
    val space = DeskSpace
    DeskCard(
        modifier = Modifier
            .fillMaxWidth()
            .testTag("dashboard_threshold_settings_panel"),
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.SUBTLE
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = space.cardPadding, vertical = space.sectionGap),
            verticalArrangement = Arrangement.spacedBy(space.sectionGap)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Text(
                        text = stringResource(R.string.threshold_panel_title),
                        style = MaterialTheme.typography.titleMedium.copy(fontSize = 14.sp),
                        color = DeskTextPrimary
                    )
                    Surface(
                        onClick = {
                            onUpdateThresholds(
                                thresholds.copy(
                                    alertsEnabled = true,
                                    cpuThresholdPercent = 85,
                                    ramThresholdPercent = 85,
                                    cpuTempThresholdC = 82,
                                    gpuTempThresholdC = 80
                                )
                            )
                        },
                        color = OledGlassControl,
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        shape = CircleShape,
                        modifier = Modifier.testTag("threshold_reset_btn")
                    ) {
                        Text(
                            text = stringResource(R.string.threshold_reset_defaults),
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                            color = DeskTextSecondary,
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp)
                        )
                    }
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = if (thresholds.alertsEnabled) stringResource(R.string.threshold_indicators_on) else stringResource(R.string.threshold_indicators_off),
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary
                    )
                    Switch(
                        checked = thresholds.alertsEnabled,
                        onCheckedChange = { enabled ->
                            onUpdateThresholds(thresholds.copy(alertsEnabled = enabled))
                        },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = OledOnActiveLime,
                            checkedTrackColor = OledActiveLime
                        ),
                        modifier = Modifier.testTag("threshold_alerts_switch")
                    )
                }
            }

            if (isWide) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(18.dp)
                ) {
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_cpu_label),
                        currentValue = cpuPercent,
                        limitValue = thresholds.cpuThresholdPercent,
                        accentColor = OledTelemetryPlatinum,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "cpu_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(cpuThresholdPercent = next))
                        },
                        modifier = Modifier.weight(1f)
                    )
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_ram_label),
                        currentValue = ramPercent,
                        limitValue = thresholds.ramThresholdPercent,
                        accentColor = OledTelemetryLavender,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "ram_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(ramThresholdPercent = next))
                        },
                        modifier = Modifier.weight(1f)
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(18.dp)
                ) {
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_cpu_thermal_label),
                        currentValue = cpuTempC,
                        limitValue = thresholds.cpuTempThresholdC,
                        unit = "°C",
                        minValue = 50,
                        maxValue = 100,
                        accentColor = OledTelemetryChampagne,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "cpu_temp_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(cpuTempThresholdC = next))
                        },
                        modifier = Modifier.weight(1f)
                    )
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_gpu_thermal_label),
                        currentValue = gpuTempC,
                        limitValue = thresholds.gpuTempThresholdC,
                        unit = "°C",
                        minValue = 50,
                        maxValue = 100,
                        accentColor = AccentAmber,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "gpu_temp_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(gpuTempThresholdC = next))
                        },
                        modifier = Modifier.weight(1f)
                    )
                }
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_cpu_label),
                        currentValue = cpuPercent,
                        limitValue = thresholds.cpuThresholdPercent,
                        accentColor = OledTelemetryPlatinum,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "cpu_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(cpuThresholdPercent = next))
                        },
                        modifier = Modifier.fillMaxWidth()
                    )
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_ram_label),
                        currentValue = ramPercent,
                        limitValue = thresholds.ramThresholdPercent,
                        accentColor = OledTelemetryLavender,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "ram_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(ramThresholdPercent = next))
                        },
                        modifier = Modifier.fillMaxWidth()
                    )
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_cpu_thermal_label),
                        currentValue = cpuTempC,
                        limitValue = thresholds.cpuTempThresholdC,
                        unit = "°C",
                        minValue = 50,
                        maxValue = 100,
                        accentColor = OledTelemetryChampagne,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "cpu_temp_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(cpuTempThresholdC = next))
                        },
                        modifier = Modifier.fillMaxWidth()
                    )
                    ThresholdControlColumn(
                        label = stringResource(R.string.threshold_gpu_thermal_label),
                        currentValue = gpuTempC,
                        limitValue = thresholds.gpuTempThresholdC,
                        unit = "°C",
                        minValue = 50,
                        maxValue = 100,
                        accentColor = AccentAmber,
                        enabled = thresholds.alertsEnabled,
                        testTagPrefix = "gpu_temp_threshold",
                        onChange = { next ->
                            onUpdateThresholds(thresholds.copy(gpuTempThresholdC = next))
                        },
                        modifier = Modifier.fillMaxWidth()
                    )
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(OledGlassControl)
                    .border(0.75.dp, OledGlassBorder, RoundedCornerShape(14.dp))
                    .padding(horizontal = 10.dp, vertical = 7.dp)
                    .testTag("dashboard_theme_switcher"),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text(
                    text = stringResource(R.string.threshold_theme_label),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = DeskTextSecondary
                )
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .clip(CircleShape)
                        .background(DeskSurface)
                        .padding(2.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    AppThemeMode.entries.forEach { mode ->
                        val selected = themeMode == mode
                        val modeIcon = when (mode) {
                            AppThemeMode.SYSTEM -> Icons.Rounded.BrightnessAuto
                            AppThemeMode.LIGHT -> Icons.Rounded.LightMode
                            AppThemeMode.DARK -> Icons.Rounded.DarkMode
                        }
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .height(28.dp)
                                .clip(CircleShape)
                                .background(if (selected) OledActiveLime else Color.Transparent)
                                .clickable { onSetThemeMode(mode) }
                                .padding(horizontal = 6.dp)
                                .testTag("dashboard_theme_mode_${mode.name}"),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.Center
                        ) {
                            Icon(
                                imageVector = modeIcon,
                                contentDescription = null,
                                tint = if (selected) OledOnActiveLime else DeskTextSecondary,
                                modifier = Modifier.size(13.dp)
                            )
                            Spacer(modifier = Modifier.width(4.dp))
                            Text(
                                text = stringResource(mode.labelRes()),
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontSize = 10.5.sp,
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium
                                ),
                                color = if (selected) OledOnActiveLime else DeskTextSecondary,
                                maxLines = 1
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun ThresholdControlColumn(
    label: String,
    currentValue: Int,
    limitValue: Int,
    accentColor: Color,
    enabled: Boolean,
    testTagPrefix: String,
    onChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    unit: String = "%",
    minValue: Int = 10,
    maxValue: Int = 99
) {
    val exceeded = enabled && currentValue >= limitValue
    val activeTint = if (exceeded) AccentCoral else accentColor

    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Text(
                    text = label,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        fontWeight = FontWeight.Medium,
                        fontSize = 12.sp
                    ),
                    color = DeskTextPrimary
                )
                if (exceeded) {
                    Surface(
                        color = AccentCoral.copy(alpha = 0.16f),
                        shape = RoundedCornerShape(4.dp)
                    ) {
                        Text(
                            text = "EXCEEDED",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 9.sp,
                                fontWeight = FontWeight.Bold
                            ),
                            color = AccentRedSoft,
                            modifier = Modifier.padding(horizontal = 5.dp, vertical = 1.dp)
                        )
                    }
                }
            }

            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(CircleShape)
                        .background(DeskSurfacePill)
                        .clickable(enabled = enabled) { onChange((limitValue - 5).coerceIn(minValue, maxValue)) }
                        .testTag("${testTagPrefix}_minus"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Remove,
                        contentDescription = stringResource(R.string.cd_decrease_metric, label),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(14.dp)
                    )
                }
                Text(
                    text = "$limitValue$unit",
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold
                    ),
                    color = activeTint,
                    modifier = Modifier.testTag("${testTagPrefix}_value")
                )
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(CircleShape)
                        .background(DeskSurfacePill)
                        .clickable(enabled = enabled) { onChange((limitValue + 5).coerceIn(minValue, maxValue)) }
                        .testTag("${testTagPrefix}_plus"),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Add,
                        contentDescription = stringResource(R.string.cd_increase_metric, label),
                        tint = DeskTextPrimary,
                        modifier = Modifier.size(14.dp)
                    )
                }
            }
        }

        Slider(
            value = limitValue.toFloat(),
            onValueChange = { onChange(it.roundToInt().coerceIn(minValue, maxValue)) },
            valueRange = minValue.toFloat()..maxValue.toFloat(),
            enabled = enabled,
            colors = SliderDefaults.colors(
                thumbColor = activeTint,
                activeTrackColor = activeTint,
                inactiveTrackColor = DeskBorder
            ),
            modifier = Modifier
                .fillMaxWidth()
                .height(26.dp)
                .testTag("${testTagPrefix}_slider")
        )
    }
}

@Composable
internal fun DashboardHeaderStrip(
    hostState: HostTelemetryUiState,
    isSettingsOpen: Boolean,
    hasActiveAlert: Boolean,
    onToggleSettings: () -> Unit,
    onToggleMonitorService: () -> Unit,
    onRefreshNow: () -> Unit
) {
    val status = hostState.monitorStatus
    val dotColor = when {
        hasActiveAlert -> AccentCoral
        status.transportMode == TelemetryTransportMode.WEBSOCKET -> AccentGreen
        status.transportMode == TelemetryTransportMode.HTTP_POLL -> AccentAmber
        status.transportMode == TelemetryTransportMode.PREVIEW -> OledActiveLimeInk
        else -> DeskTextMuted
    }

    DeskCard(
        modifier = Modifier.fillMaxWidth(),
        cornerRadius = 18.dp,
        elevation = DeskCardElevation.HERO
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
                    text = stringResource(R.string.live_telemetry_header),
                    style = MaterialTheme.typography.labelMedium,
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
                status.latencyMs?.let { ms ->
                    Text(
                        text = "${ms}ms",
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                        color = DeskTextMuted
                    )
                }
            }

            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Surface(
                    onClick = onToggleSettings,
                    color = when {
                        isSettingsOpen -> OledActiveLime
                        hasActiveAlert -> AccentCoral.copy(alpha = 0.16f)
                        else -> OledGlassControl
                    },
                    border = if (isSettingsOpen) null else BorderStroke(0.75.dp, OledGlassBorder),
                    shape = CircleShape,
                    modifier = Modifier.testTag("dashboard_thresholds_toggle_btn")
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Tune,
                            contentDescription = stringResource(R.string.cd_configure_thresholds),
                            tint = when {
                                isSettingsOpen -> OledOnActiveLime
                                hasActiveAlert -> AccentRedSoft
                                else -> DeskTextSecondary
                            },
                            modifier = Modifier.size(13.dp)
                        )
                        Text(
                            text = stringResource(R.string.action_settings),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 11.sp,
                                fontWeight = if (isSettingsOpen) FontWeight.SemiBold else FontWeight.Medium
                            ),
                            color = if (isSettingsOpen) OledOnActiveLime else DeskTextPrimary
                        )
                    }
                }

                if (status.isServiceRunning) {
                    Surface(
                        onClick = onRefreshNow,
                        color = OledGlassControl,
                        border = BorderStroke(0.75.dp, OledGlassBorder),
                        shape = CircleShape,
                        modifier = Modifier.testTag("dashboard_sync_btn")
                    ) {
                        Text(
                            text = stringResource(R.string.action_sync),
                            style = MaterialTheme.typography.labelSmall.copy(fontSize = 11.sp),
                            color = DeskTextPrimary,
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
                        )
                    }
                }
                Surface(
                    onClick = onToggleMonitorService,
                    color = if (status.isServiceRunning) AccentCoral.copy(alpha = 0.16f) else OledCtaWhite,
                    shape = CircleShape,
                    modifier = Modifier.testTag("dashboard_monitor_toggle_btn")
                ) {
                    Text(
                        text = if (status.isServiceRunning) stringResource(R.string.notif_action_stop) else stringResource(R.string.action_start_1s),
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = if (status.isServiceRunning) AccentRedSoft else OledOnCtaWhite,
                        modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp)
                    )
                }
            }
        }
    }
}
