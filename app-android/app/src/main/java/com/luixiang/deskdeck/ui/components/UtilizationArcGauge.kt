package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

private const val ARC_START_ANGLE_DEG = 150f
private const val ARC_SWEEP_ANGLE_DEG = 240f
private const val THRESHOLD_85_ANGLE_DEG =
    ARC_START_ANGLE_DEG + SPIKE_THRESHOLD_PROGRESS * ARC_SWEEP_ANGLE_DEG
private val THRESHOLD_85_COS = cos(THRESHOLD_85_ANGLE_DEG * (PI / 180.0)).toFloat()
private val THRESHOLD_85_SIN = sin(THRESHOLD_85_ANGLE_DEG * (PI / 180.0)).toFloat()
private const val ARC_TICK_COUNT = 7
private val ARC_TICK_COS = FloatArray(ARC_TICK_COUNT) { i ->
    val step = ARC_SWEEP_ANGLE_DEG / (ARC_TICK_COUNT - 1)
    cos((ARC_START_ANGLE_DEG + i * step) * (PI / 180.0)).toFloat()
}
private val ARC_TICK_SIN = FloatArray(ARC_TICK_COUNT) { i ->
    val step = ARC_SWEEP_ANGLE_DEG / (ARC_TICK_COUNT - 1)
    sin((ARC_START_ANGLE_DEG + i * step) * (PI / 180.0)).toFloat()
}

internal val GaugeSpikingKey = SemanticsPropertyKey<Boolean>("GaugeSpiking")
private var SemanticsPropertyReceiver.gaugeSpiking by GaugeSpikingKey

internal val GaugeThresholdMarkerGlowKey =
    SemanticsPropertyKey<Boolean>("GaugeThresholdMarkerGlow")
private var SemanticsPropertyReceiver.gaugeThresholdMarkerGlow by GaugeThresholdMarkerGlowKey

/**
 * Open 240-degree speedometer-style arc gauge with critically damped spring physics,
 * fixed 85% threshold marker, subtle breathing spike halo, glowing tip on >85% utilization,
 * and geometry/stroke caching via [Modifier.drawWithCache] for zero per-frame allocations
 * and zero recompositions.
 */
@Composable
fun UtilizationArcGauge(
    progress: Float,
    accentColor: Color,
    modifier: Modifier = Modifier,
    strokeWidth: Dp = 7.dp,
    trackColor: Color = DeskTextPrimary.copy(alpha = 0.09f),
    tickColor: Color = DeskTextMuted,
    isSpiking: Boolean = false,
    spikeColor: Color = AccentCoral,
    thresholdMarkerColor: Color = DeskTextMuted,
    coreHighlightColor: Color = DeskTextPrimary,
    pulseProvider: () -> Float = { 0f },
    animationsEnabled: Boolean = true,
    animatedProgressProvider: (() -> Float)? = null,
    accentColorProvider: (() -> Color)? = null,
    centerContent: @Composable BoxScope.() -> Unit
) {
    val ownedProgressState = if (animatedProgressProvider == null) {
        rememberAnimatedGaugeProgress(
            progress = progress,
            animationsEnabled = animationsEnabled
        )
    } else {
        null
    }
    val resolvedProgressProvider: () -> Float = remember(animatedProgressProvider, ownedProgressState) {
        animatedProgressProvider ?: { ownedProgressState?.value ?: progress.coerceIn(0f, 1f) }
    }

    val spikeGlowState = animateFloatAsState(
        targetValue = if (isSpiking) 1f else 0f,
        animationSpec = if (animationsEnabled) {
            DeskGaugeMotionDefaults.spikeGlowSpringSpec()
        } else {
            DeskGaugeMotionDefaults.arcSnapSpec()
        },
        label = "utilization_arc_spike_glow"
    )

    val strokeWidthState = rememberUpdatedState(strokeWidth)
    val accentColorState = rememberUpdatedState(accentColor)
    val trackColorState = rememberUpdatedState(trackColor)
    val tickColorState = rememberUpdatedState(tickColor)
    val spikeColorState = rememberUpdatedState(spikeColor)
    val thresholdMarkerColorState = rememberUpdatedState(thresholdMarkerColor)
    val coreHighlightColorState = rememberUpdatedState(coreHighlightColor)

    Box(
        modifier = modifier.semantics {
            gaugeSpiking = isSpiking
            gaugeThresholdMarkerGlow = isSpiking
        },
        contentAlignment = Alignment.Center
    ) {
        Spacer(
            modifier = Modifier
                .fillMaxSize()
                .drawWithCache {
                    val strokePx = strokeWidthState.value.toPx()
                    val inset = strokePx * 0.90f + 1.5.dp.toPx()
                    val diameter = (size.minDimension - inset * 2f).coerceAtLeast(1f)
                    val radius = diameter / 2f
                    val centerX = size.width / 2f
                    val centerY = size.height / 2f
                    val topLeft = Offset(
                        x = (size.width - diameter) / 2f,
                        y = (size.height - diameter) / 2f
                    )
                    val arcSize = Size(diameter, diameter)

                    val mainStroke = Stroke(width = strokePx, cap = StrokeCap.Round)
                    val innerHaloStroke = Stroke(width = strokePx * 1.44f, cap = StrokeCap.Round)
                    val outerHaloStroke = Stroke(width = strokePx * 2.04f, cap = StrokeCap.Round)
                    val restingTickStrokePx = 1.5.dp.toPx()
                    val glowingTickStrokePx = 2.0.dp.toPx()

                    val tickRadius = (radius - strokePx * 0.92f).coerceAtLeast(1f)
                    val tickDotRadius = 1.25.dp.toPx()
                    val tickOffsets = Array(ARC_TICK_COUNT) { i ->
                        Offset(
                            x = centerX + tickRadius * ARC_TICK_COS[i],
                            y = centerY + tickRadius * ARC_TICK_SIN[i]
                        )
                    }

                    val markerInnerRadius = (radius - strokePx * 0.56f).coerceAtLeast(1f)
                    val markerOuterRadius = radius + strokePx * 0.56f
                    val markerStart = Offset(
                        x = centerX + markerInnerRadius * THRESHOLD_85_COS,
                        y = centerY + markerInnerRadius * THRESHOLD_85_SIN
                    )
                    val markerEnd = Offset(
                        x = centerX + markerOuterRadius * THRESHOLD_85_COS,
                        y = centerY + markerOuterRadius * THRESHOLD_85_SIN
                    )
                    val markerCenter = Offset(
                        x = centerX + radius * THRESHOLD_85_COS,
                        y = centerY + radius * THRESHOLD_85_SIN
                    )
                    val markerCoreDotRadius = 1.3.dp.toPx()
                    val tipCoreRadius = strokePx * 0.34f

                    onDrawBehind {
                        val activeProgress = resolvedProgressProvider().coerceIn(0f, 1f)
                        val spikeGlowWeight = spikeGlowState.value.coerceIn(0f, 1f)
                        val resolvedAccent = accentColorProvider?.invoke() ?: accentColorState.value
                        val resolvedTrack = trackColorState.value
                        val resolvedDotColor = tickColorState.value.copy(alpha = 0.34f)
                        val resolvedSpikeColor = spikeColorState.value
                        val resolvedMarkerColor = thresholdMarkerColorState.value
                        val resolvedCoreColor = coreHighlightColorState.value
                        val pulse = if (spikeGlowWeight > 0.01f) {
                            pulseProvider().coerceIn(0f, 1f)
                        } else {
                            0f
                        }

                        // Subtle radial scale ticks just inside the open 240° track
                        for (i in 0 until ARC_TICK_COUNT) {
                            drawCircle(
                                color = resolvedDotColor,
                                radius = tickDotRadius,
                                center = tickOffsets[i]
                            )
                        }

                        // Open 240° background track
                        drawArc(
                            color = resolvedTrack,
                            startAngle = ARC_START_ANGLE_DEG,
                            sweepAngle = ARC_SWEEP_ANGLE_DEG,
                            useCenter = false,
                            topLeft = topLeft,
                            size = arcSize,
                            style = mainStroke
                        )

                        val sweepDeg = activeProgress * ARC_SWEEP_ANGLE_DEG

                        // Soft breathing Coral halo behind active arc during >85% spike
                        if (spikeGlowWeight > 0.01f && activeProgress > 0.004f) {
                            drawArc(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.07f + 0.07f * pulse) * spikeGlowWeight
                                ),
                                startAngle = ARC_START_ANGLE_DEG,
                                sweepAngle = sweepDeg,
                                useCenter = false,
                                topLeft = topLeft,
                                size = arcSize,
                                style = outerHaloStroke
                            )
                            drawArc(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.14f + 0.10f * pulse) * spikeGlowWeight
                                ),
                                startAngle = ARC_START_ANGLE_DEG,
                                sweepAngle = sweepDeg,
                                useCenter = false,
                                topLeft = topLeft,
                                size = arcSize,
                                style = innerHaloStroke
                            )
                        }

                        // Active live utilization sweep
                        if (activeProgress > 0.004f) {
                            drawArc(
                                color = resolvedAccent,
                                startAngle = ARC_START_ANGLE_DEG,
                                sweepAngle = sweepDeg,
                                useCenter = false,
                                topLeft = topLeft,
                                size = arcSize,
                                style = mainStroke
                            )
                        }

                        // Fixed 85% threshold radial tick marker
                        if (spikeGlowWeight < 0.99f) {
                            drawLine(
                                color = resolvedMarkerColor.copy(alpha = 0.52f * (1f - spikeGlowWeight)),
                                start = markerStart,
                                end = markerEnd,
                                strokeWidth = restingTickStrokePx,
                                cap = StrokeCap.Round
                            )
                        }

                        if (spikeGlowWeight > 0.01f) {
                            drawCircle(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.16f + 0.12f * pulse) * spikeGlowWeight
                                ),
                                radius = strokePx * (1.22f + 0.24f * pulse),
                                center = markerCenter
                            )
                            drawCircle(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.34f + 0.16f * pulse) * spikeGlowWeight
                                ),
                                radius = strokePx * (0.76f + 0.12f * pulse),
                                center = markerCenter
                            )
                            drawLine(
                                color = resolvedSpikeColor.copy(alpha = 0.94f * spikeGlowWeight),
                                start = markerStart,
                                end = markerEnd,
                                strokeWidth = glowingTickStrokePx,
                                cap = StrokeCap.Round
                            )
                            drawCircle(
                                color = resolvedCoreColor.copy(alpha = 0.90f * spikeGlowWeight),
                                radius = markerCoreDotRadius,
                                center = markerCenter
                            )
                        }

                        // Glowing leading tip at the active arc endpoint during >85% spike
                        if (spikeGlowWeight > 0.01f && activeProgress > 0.004f) {
                            val tipAngleRad = (ARC_START_ANGLE_DEG + sweepDeg) * (PI / 180.0)
                            val tipCenter = Offset(
                                x = centerX + radius * cos(tipAngleRad).toFloat(),
                                y = centerY + radius * sin(tipAngleRad).toFloat()
                            )
                            drawCircle(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.16f + 0.14f * pulse) * spikeGlowWeight
                                ),
                                radius = strokePx * (1.28f + 0.30f * pulse),
                                center = tipCenter
                            )
                            drawCircle(
                                color = resolvedSpikeColor.copy(
                                    alpha = (0.36f + 0.18f * pulse) * spikeGlowWeight
                                ),
                                radius = strokePx * (0.78f + 0.14f * pulse),
                                center = tipCenter
                            )
                            drawCircle(
                                color = resolvedCoreColor.copy(alpha = 0.92f * spikeGlowWeight),
                                radius = tipCoreRadius,
                                center = tipCenter
                            )
                        }
                    }
                }
        )
        centerContent()
    }
}

/**
 * Isolated center percentage readout leaf synced to the gauge spring progress via
 * [derivedStateOf], recomposing only when the rounded integer changes without invalidating
 * parent cards or the sibling Canvas.
 */
@Composable
internal fun GaugePercentReadout(
    progressProvider: () -> Float,
    isAlert: Boolean,
    valueFontSize: TextUnit,
    percentSymbolSize: TextUnit,
    percentBottomPadding: Dp,
    percentStartPadding: Dp,
    metricKey: String
) {
    val displayedPercent by remember(progressProvider) {
        derivedStateOf {
            (progressProvider().coerceIn(0f, 1f) * 100f).roundToInt().coerceIn(0, 100)
        }
    }

    Row(
        verticalAlignment = Alignment.Bottom,
        horizontalArrangement = Arrangement.Center
    ) {
        Text(
            text = "$displayedPercent",
            style = MaterialTheme.typography.titleLarge.copy(
                fontFamily = JetBrainsMono,
                fontSize = valueFontSize,
                fontWeight = FontWeight.SemiBold
            ),
            color = if (isAlert) AccentCoral else DeskTextPrimary,
            modifier = Modifier.testTag("gauge_value_$metricKey")
        )
        Text(
            text = "%",
            style = MaterialTheme.typography.labelSmall.copy(
                fontFamily = JetBrainsMono,
                fontSize = percentSymbolSize
            ),
            color = DeskTextSecondary,
            modifier = Modifier.padding(bottom = percentBottomPadding, start = percentStartPadding)
        )
    }
}
