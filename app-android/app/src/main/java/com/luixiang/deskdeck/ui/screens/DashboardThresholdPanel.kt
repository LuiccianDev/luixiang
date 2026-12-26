package com.luixiang.deskdeck.ui.screens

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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import com.composables.icons.lucide.R as LucideR
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.ui.components.IosCircleButton
import com.luixiang.deskdeck.ui.theme.OledActiveSoftTint
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.HostMonitorStatus
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.components.DeskCardElevation
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentGreen
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.DeskBorder
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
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
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.viewmodel.HostTelemetryUiState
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
    onUpdateThresholds: (AlertThresholds) -> Unit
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
    status: HostMonitorStatus,
    isSettingsOpen: Boolean,
    hasActiveAlert: Boolean,
    onToggleSettings: () -> Unit,
    onToggleMonitorService: () -> Unit,
    onRefreshNow: () -> Unit
) {
    val dotColor = when {
        hasActiveAlert -> AccentCoral
        status.transportMode == TelemetryTransportMode.WEBSOCKET -> AccentGreen
        status.transportMode == TelemetryTransportMode.HTTP_POLL -> AccentAmber
        status.transportMode == TelemetryTransportMode.PREVIEW -> OledActiveLimeInk
        else -> DeskTextMuted
    }
    val statusText = buildString {
        append(status.transportMode.badge)
        status.latencyMs?.let { ms ->
            append(" · ")
            append("${ms} ms")
        }
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 2.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(
                text = stringResource(R.string.live_telemetry_header),
                style = MaterialTheme.typography.titleLarge.copy(
                    fontSize = 20.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = (-0.3).sp
                ),
                color = DeskTextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(6.dp)
                        .clip(CircleShape)
                        .background(dotColor)
                )
                Text(
                    text = statusText,
                    style = MaterialTheme.typography.bodySmall.copy(
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium
                    ),
                    color = if (hasActiveAlert) AccentCoral else DeskTextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            IosCircleButton(
                painter = painterResource(LucideR.drawable.lucide_ic_bell),
                contentDescription = stringResource(R.string.cd_configure_thresholds),
                onClick = onToggleSettings,
                size = 36.dp,
                iconSize = 17.dp,
                tint = when {
                    hasActiveAlert -> AccentCoral
                    isSettingsOpen -> OledActiveLimeInk
                    else -> DeskTextPrimary
                },
                containerColor = when {
                    hasActiveAlert -> AccentCoral.copy(alpha = 0.14f)
                    isSettingsOpen -> OledActiveSoftTint
                    else -> Color.White
                },
                modifier = Modifier.testTag("dashboard_thresholds_toggle_btn")
            )

            if (status.isServiceRunning) {
                IosCircleButton(
                    painter = painterResource(LucideR.drawable.lucide_ic_refresh_cw),
                    contentDescription = stringResource(R.string.action_sync),
                    onClick = onRefreshNow,
                    size = 36.dp,
                    iconSize = 16.dp,
                    tint = DeskTextSecondary,
                    modifier = Modifier.testTag("dashboard_sync_btn")
                )
            }

            IosCircleButton(
                painter = painterResource(
                    if (status.isServiceRunning) LucideR.drawable.lucide_ic_square
                    else LucideR.drawable.lucide_ic_play
                ),
                contentDescription = if (status.isServiceRunning) {
                    stringResource(R.string.notif_action_stop)
                } else {
                    stringResource(R.string.action_start_1s)
                },
                onClick = onToggleMonitorService,
                size = 36.dp,
                iconSize = if (status.isServiceRunning) 14.dp else 16.dp,
                tint = if (status.isServiceRunning) AccentCoral else DeskTextPrimary,
                containerColor = if (status.isServiceRunning) AccentCoral.copy(alpha = 0.14f) else Color.White,
                modifier = Modifier.testTag("dashboard_monitor_toggle_btn")
            )
        }
    }
}
