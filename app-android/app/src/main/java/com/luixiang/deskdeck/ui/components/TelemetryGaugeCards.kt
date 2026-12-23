package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.Speed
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import com.luixiang.deskdeck.ui.theme.OledTelemetryOrchid
import com.luixiang.deskdeck.ui.theme.OledTelemetryPlatinum
import com.luixiang.deskdeck.ui.theme.isWideDeskLayout
import java.util.Locale

/**
 * Telemetry strip displaying three real-time 240-degree utilization gauges (CPU, RAM, GPU)
 * with threshold alert tinting and tap navigation.
 * Supports a full-width horizontal row (portrait) and a sleek stacked vertical rail (landscape).
 */
@Composable
fun TelemetryUtilizationGaugeStrip(
    telemetry: SystemTelemetry,
    thresholds: AlertThresholds,
    onOpenTelemetry: () -> Unit,
    modifier: Modifier = Modifier,
    verticalRail: Boolean = false,
    animationsEnabled: Boolean = true
) {
    val space = DeskSpace
    val cpuPercent = telemetry.cpuPercent.coerceIn(0, 100)
    val ramPercent = computeRamUsagePercent(telemetry.ramUsedGb, telemetry.ramTotalGb)
    val gpuPercent = telemetry.gpuPercent.coerceIn(0, 100)

    val cpuSpiking = isUtilizationSpike(cpuPercent)
    val ramSpiking = isUtilizationSpike(ramPercent)
    val gpuSpiking = isUtilizationSpike(gpuPercent)

    val cpuSeverity = if (cpuSpiking) GaugeSeverity.ALERT else {
        resolveCpuGaugeSeverity(cpuPercent, telemetry.cpuTempC, thresholds)
    }
    val ramSeverity = if (ramSpiking) GaugeSeverity.ALERT else {
        resolveRamGaugeSeverity(ramPercent, thresholds)
    }
    val gpuSeverity = if (gpuSpiking) GaugeSeverity.ALERT else {
        resolveGpuGaugeSeverity(gpuPercent, telemetry.gpuTempC, thresholds)
    }

    val motionActive = rememberGaugeMotionActive(animationsEnabled)
    val pulseProvider = rememberSpikePulseStrengthProvider(
        active = cpuSpiking || ramSpiking || gpuSpiking,
        motionActive = motionActive
    )

    val ramUsedFormatted = String.format(Locale.US, "%.1f", telemetry.ramUsedGb)
    val ramTotalFormatted = String.format(Locale.US, "%.0f", telemetry.ramTotalGb)

    val cpuDesc = stringResource(R.string.cd_gauge_cpu, cpuPercent, telemetry.cpuTempC)
    val ramDesc = stringResource(R.string.cd_gauge_ram, ramPercent, ramUsedFormatted, ramTotalFormatted)
    val gpuDesc = stringResource(R.string.cd_gauge_gpu, gpuPercent, telemetry.gpuTempC, telemetry.gpuPowerW)

    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .testTag("control_deck_gauge_strip")
    ) {
        if (verticalRail) {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(space.itemGap)
            ) {
                TelemetryCompactRailGaugeCard(
                    metricKey = "cpu",
                    label = stringResource(R.string.gauge_cpu_label),
                    icon = Icons.Rounded.Speed,
                    percent = cpuPercent,
                    subtitle = "${telemetry.cpuTempC}°C",
                    baseAccent = OledTelemetryPlatinum,
                    severity = cpuSeverity,
                    isSpiking = cpuSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    accessibilityDescription = cpuDesc,
                    onClick = onOpenTelemetry
                )
                TelemetryCompactRailGaugeCard(
                    metricKey = "ram",
                    label = stringResource(R.string.gauge_ram_label),
                    icon = Icons.Rounded.Memory,
                    percent = ramPercent,
                    subtitle = "$ramUsedFormatted/${ramTotalFormatted}G",
                    baseAccent = OledTelemetryLavender,
                    severity = ramSeverity,
                    isSpiking = ramSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    accessibilityDescription = ramDesc,
                    onClick = onOpenTelemetry
                )
                TelemetryCompactRailGaugeCard(
                    metricKey = "gpu",
                    label = stringResource(R.string.gauge_gpu_label),
                    icon = Icons.Rounded.GraphicEq,
                    percent = gpuPercent,
                    subtitle = "${telemetry.gpuTempC}°C · ${telemetry.gpuPowerW}W",
                    baseAccent = OledTelemetryOrchid,
                    severity = gpuSeverity,
                    isSpiking = gpuSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    accessibilityDescription = gpuDesc,
                    onClick = onOpenTelemetry
                )
            }
        } else {
            val isCompactWidth = maxWidth < 380.dp
            val isWide = isWideDeskLayout(maxWidth, maxHeight)
            val gaugeSize = when {
                isWide -> 72.dp
                isCompactWidth -> 64.dp
                else -> 70.dp
            }
            val strokeWidth = if (isCompactWidth) 6.dp else 7.dp
            val readoutSize = if (isCompactWidth) 17.sp else 19.sp

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(space.itemGap)
            ) {
                TelemetryArcGaugeCard(
                    metricKey = "cpu",
                    label = stringResource(R.string.gauge_cpu_label),
                    icon = Icons.Rounded.Speed,
                    percent = cpuPercent,
                    subtitle = "${telemetry.cpuTempC}°C",
                    baseAccent = OledTelemetryPlatinum,
                    severity = cpuSeverity,
                    isSpiking = cpuSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    gaugeSize = gaugeSize,
                    strokeWidth = strokeWidth,
                    readoutFontSize = readoutSize,
                    accessibilityDescription = cpuDesc,
                    onClick = onOpenTelemetry,
                    modifier = Modifier.weight(1f)
                )
                TelemetryArcGaugeCard(
                    metricKey = "ram",
                    label = stringResource(R.string.gauge_ram_label),
                    icon = Icons.Rounded.Memory,
                    percent = ramPercent,
                    subtitle = "$ramUsedFormatted/${ramTotalFormatted}G",
                    baseAccent = OledTelemetryLavender,
                    severity = ramSeverity,
                    isSpiking = ramSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    gaugeSize = gaugeSize,
                    strokeWidth = strokeWidth,
                    readoutFontSize = readoutSize,
                    accessibilityDescription = ramDesc,
                    onClick = onOpenTelemetry,
                    modifier = Modifier.weight(1f)
                )
                TelemetryArcGaugeCard(
                    metricKey = "gpu",
                    label = stringResource(R.string.gauge_gpu_label),
                    icon = Icons.Rounded.GraphicEq,
                    percent = gpuPercent,
                    subtitle = "${telemetry.gpuTempC}°C · ${telemetry.gpuPowerW}W",
                    baseAccent = OledTelemetryOrchid,
                    severity = gpuSeverity,
                    isSpiking = gpuSpiking,
                    animationsEnabled = motionActive,
                    pulseProvider = pulseProvider,
                    gaugeSize = gaugeSize,
                    strokeWidth = strokeWidth,
                    readoutFontSize = readoutSize,
                    accessibilityDescription = gpuDesc,
                    onClick = onOpenTelemetry,
                    modifier = Modifier.weight(1f)
                )
            }
        }
    }
}

@Composable
private fun TelemetryCompactRailGaugeCard(
    metricKey: String,
    label: String,
    icon: ImageVector,
    percent: Int,
    subtitle: String,
    baseAccent: Color,
    severity: GaugeSeverity,
    isSpiking: Boolean,
    animationsEnabled: Boolean,
    pulseProvider: () -> Float,
    accessibilityDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val haptic = LocalHapticFeedback.current
    val space = DeskSpace
    val spikeStateDesc = stringResource(R.string.gauge_spike_active)

    val targetAccent = when (severity) {
        GaugeSeverity.ALERT -> AccentCoral
        GaugeSeverity.ELEVATED -> AccentAmber
        GaugeSeverity.NORMAL -> baseAccent
    }
    val activeAccentState = animateColorAsState(
        targetValue = targetAccent,
        animationSpec = if (animationsEnabled) {
            DeskGaugeMotionDefaults.accentColorSpringSpec()
        } else {
            DeskGaugeMotionDefaults.accentColorSnapSpec()
        },
        label = "rail_gauge_accent_$metricKey"
    )
    val progressState = rememberAnimatedGaugeProgress(
        progress = percent / 100f,
        animationsEnabled = animationsEnabled
    )
    val tintAlpha = when (severity) {
        GaugeSeverity.ALERT -> 0.14f
        GaugeSeverity.ELEVATED -> 0.08f
        GaugeSeverity.NORMAL -> 0.04f
    }

    DeskCard(
        modifier = modifier
            .fillMaxWidth()
            .minimumInteractiveComponentSize()
            .semantics(mergeDescendants = true) {
                contentDescription = accessibilityDescription
                if (isSpiking) {
                    stateDescription = spikeStateDesc
                }
            }
            .testTag("gauge_card_$metricKey"),
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.HERO,
        onClick = {
            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
            onClick()
        }
    ) {
        val gradientCache = remember { GaugeGradientBrushCache() }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .drawBehind {
                    drawRect(
                        brush = gradientCache.resolveHorizontal(
                            width = size.width,
                            tint = activeAccentState.value.copy(alpha = tintAlpha)
                        )
                    )
                }
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(11.dp)
            ) {
                UtilizationArcGauge(
                    progress = percent / 100f,
                    accentColor = targetAccent,
                    strokeWidth = 4.5.dp,
                    isSpiking = isSpiking,
                    spikeColor = AccentCoral,
                    pulseProvider = pulseProvider,
                    animationsEnabled = animationsEnabled,
                    animatedProgressProvider = { progressState.value },
                    accentColorProvider = { activeAccentState.value },
                    modifier = Modifier
                        .size(48.dp)
                        .testTag("gauge_arc_$metricKey")
                ) {
                    GaugePercentReadout(
                        progressProvider = { progressState.value },
                        isAlert = severity == GaugeSeverity.ALERT,
                        valueFontSize = 13.sp,
                        percentSymbolSize = 8.sp,
                        percentBottomPadding = 1.dp,
                        percentStartPadding = 0.5.dp,
                        metricKey = metricKey
                    )
                }

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(3.dp)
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
                            Box(
                                modifier = Modifier
                                    .size(18.dp)
                                    .clip(CircleShape)
                                    .drawBehind {
                                        drawCircle(color = activeAccentState.value.copy(alpha = 0.16f))
                                    },
                                contentAlignment = Alignment.Center
                            ) {
                                Icon(
                                    imageVector = icon,
                                    contentDescription = null,
                                    tint = targetAccent,
                                    modifier = Modifier.size(11.dp)
                                )
                            }
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelMedium.copy(
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = DeskTextPrimary,
                                maxLines = 1
                            )
                        }

                        GaugeSeverityBadge(
                            severity = severity,
                            metricKey = metricKey,
                            fontSize = 8.sp,
                            verticalPadding = 1.dp
                        )
                    }

                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 10.5.sp
                        ),
                        color = DeskTextMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.testTag("gauge_subtitle_$metricKey")
                    )
                }
            }
        }
    }
}

@Composable
private fun TelemetryArcGaugeCard(
    metricKey: String,
    label: String,
    icon: ImageVector,
    percent: Int,
    subtitle: String,
    baseAccent: Color,
    severity: GaugeSeverity,
    isSpiking: Boolean,
    animationsEnabled: Boolean,
    pulseProvider: () -> Float,
    gaugeSize: Dp,
    strokeWidth: Dp,
    readoutFontSize: TextUnit,
    accessibilityDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val haptic = LocalHapticFeedback.current
    val space = DeskSpace
    val spikeStateDesc = stringResource(R.string.gauge_spike_active)

    val targetAccent = when (severity) {
        GaugeSeverity.ALERT -> AccentCoral
        GaugeSeverity.ELEVATED -> AccentAmber
        GaugeSeverity.NORMAL -> baseAccent
    }
    val activeAccentState = animateColorAsState(
        targetValue = targetAccent,
        animationSpec = if (animationsEnabled) {
            DeskGaugeMotionDefaults.accentColorSpringSpec()
        } else {
            DeskGaugeMotionDefaults.accentColorSnapSpec()
        },
        label = "gauge_accent_$metricKey"
    )
    val progressState = rememberAnimatedGaugeProgress(
        progress = percent / 100f,
        animationsEnabled = animationsEnabled
    )
    val tintAlpha = when (severity) {
        GaugeSeverity.ALERT -> 0.14f
        GaugeSeverity.ELEVATED -> 0.08f
        GaugeSeverity.NORMAL -> 0.04f
    }

    DeskCard(
        modifier = modifier
            .minimumInteractiveComponentSize()
            .semantics(mergeDescendants = true) {
                contentDescription = accessibilityDescription
                if (isSpiking) {
                    stateDescription = spikeStateDesc
                }
            }
            .testTag("gauge_card_$metricKey"),
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.HERO,
        onClick = {
            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
            onClick()
        }
    ) {
        val gradientCache = remember { GaugeGradientBrushCache() }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .drawBehind {
                    drawRect(
                        brush = gradientCache.resolveVertical(
                            height = size.height,
                            tint = activeAccentState.value.copy(alpha = tintAlpha)
                        )
                    )
                }
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 11.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(20.dp)
                                .clip(CircleShape)
                                .drawBehind {
                                    drawCircle(color = activeAccentState.value.copy(alpha = 0.16f))
                                },
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                imageVector = icon,
                                contentDescription = null,
                                tint = targetAccent,
                                modifier = Modifier.size(12.dp)
                            )
                        }
                        Text(
                            text = label,
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontWeight = FontWeight.SemiBold
                            ),
                            color = DeskTextSecondary,
                            maxLines = 1
                        )
                    }

                    GaugeSeverityBadge(
                        severity = severity,
                        metricKey = metricKey,
                        fontSize = 8.5.sp,
                        verticalPadding = 1.5.dp
                    )
                }

                Spacer(modifier = Modifier.height(6.dp))

                UtilizationArcGauge(
                    progress = percent / 100f,
                    accentColor = targetAccent,
                    strokeWidth = strokeWidth,
                    isSpiking = isSpiking,
                    spikeColor = AccentCoral,
                    pulseProvider = pulseProvider,
                    animationsEnabled = animationsEnabled,
                    animatedProgressProvider = { progressState.value },
                    accentColorProvider = { activeAccentState.value },
                    modifier = Modifier
                        .size(gaugeSize)
                        .testTag("gauge_arc_$metricKey")
                ) {
                    GaugePercentReadout(
                        progressProvider = { progressState.value },
                        isAlert = severity == GaugeSeverity.ALERT,
                        valueFontSize = readoutFontSize,
                        percentSymbolSize = 10.sp,
                        percentBottomPadding = 2.dp,
                        percentStartPadding = 1.dp,
                        metricKey = metricKey
                    )
                }

                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = 10.sp
                    ),
                    color = DeskTextMuted,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.testTag("gauge_subtitle_$metricKey")
                )
            }
        }
    }
}

@Composable
private fun GaugeSeverityBadge(
    severity: GaugeSeverity,
    metricKey: String,
    fontSize: TextUnit,
    verticalPadding: Dp
) {
    when (severity) {
        GaugeSeverity.ALERT -> {
            Surface(
                color = AccentCoral.copy(alpha = 0.20f),
                shape = RoundedCornerShape(6.dp),
                modifier = Modifier.testTag("gauge_alert_badge_$metricKey")
            ) {
                Text(
                    text = stringResource(R.string.gauge_status_alert),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = fontSize,
                        fontWeight = FontWeight.Bold
                    ),
                    color = AccentCoral,
                    modifier = Modifier.padding(horizontal = 5.dp, vertical = verticalPadding)
                )
            }
        }

        GaugeSeverity.ELEVATED -> {
            Surface(
                color = AccentAmber.copy(alpha = 0.18f),
                shape = RoundedCornerShape(6.dp),
                modifier = Modifier.testTag("gauge_elevated_badge_$metricKey")
            ) {
                Text(
                    text = stringResource(R.string.gauge_status_high),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontFamily = JetBrainsMono,
                        fontSize = fontSize,
                        fontWeight = FontWeight.SemiBold
                    ),
                    color = AccentAmber,
                    modifier = Modifier.padding(horizontal = 5.dp, vertical = verticalPadding)
                )
            }
        }

        GaugeSeverity.NORMAL -> Unit
    }
}
