package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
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
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.ui.theme.AccentAmber
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentEmerald
import com.luixiang.deskdeck.ui.theme.AccentTeal
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import com.luixiang.deskdeck.ui.theme.OledGlassBorder
import com.luixiang.deskdeck.ui.theme.OledGlassControl
import com.luixiang.deskdeck.ui.theme.OledTelemetryLavender
import java.util.Locale
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.roundToInt

enum class PingHealthLevel {
    OPTIMAL,
    FAIR,
    DEGRADED
}

@Immutable
data class NetworkGraphSummary(
    val downSeries: List<Float>,
    val upSeries: List<Float>,
    val pingSeries: List<Float>,
    val scaleMaxKbps: Float,
    val avgDownKbps: Float,
    val peakDownKbps: Float,
    val avgPingMs: Int,
    val jitterMs: Int,
    val healthLevel: PingHealthLevel
)

internal fun resolvePingHealthLevel(pingMs: Int, packetLossPercent: Int): PingHealthLevel {
    return when {
        packetLossPercent > 0 || pingMs > 85 -> PingHealthLevel.DEGRADED
        pingMs >= 35 -> PingHealthLevel.FAIR
        else -> PingHealthLevel.OPTIMAL
    }
}

internal fun formatNetworkThroughput(kbps: Float): String {
    val safe = kbps.coerceAtLeast(0f)
    return if (safe >= 1000f) {
        String.format(Locale.US, "%.1f MB/s", safe / 1024f)
    } else {
        "${safe.roundToInt()} KB/s"
    }
}

internal fun formatCompactAxisSpeed(kbps: Float): String {
    val safe = kbps.coerceAtLeast(0f)
    return when {
        safe <= 0.5f -> "0"
        safe >= 1024f -> String.format(Locale.US, "%.1fM", safe / 1024f)
        else -> "${safe.roundToInt()}K"
    }
}

internal fun computeNiceThroughputScaleMax(peakKbps: Float): Float {
    val floored = max(peakKbps, 80f) * 1.15f
    return when {
        floored <= 150f -> (ceil(floored / 50f) * 50f)
        floored <= 600f -> (ceil(floored / 100f) * 100f)
        floored <= 2048f -> (ceil(floored / 256f) * 256f)
        else -> (ceil(floored / 512f) * 512f)
    }
}

internal fun computeNetworkGraphSummary(telemetry: SystemTelemetry): NetworkGraphSummary {
    val down = if (telemetry.netDownHistory.size >= 2) {
        telemetry.netDownHistory
    } else {
        listOf(telemetry.netDownKbps, telemetry.netDownKbps)
    }
    val up = alignSeriesLength(
        series = telemetry.netUpHistory,
        targetSize = down.size,
        fallback = telemetry.netUpKbps
    )
    val ping = alignSeriesLength(
        series = telemetry.pingHistory,
        targetSize = down.size,
        fallback = telemetry.pingMs.toFloat()
    )

    var maxThroughput = 0f
    var downSum = 0f
    var downPeak = 0f
    for (i in down.indices) {
        val d = down[i].coerceAtLeast(0f)
        val u = up[i].coerceAtLeast(0f)
        downSum += d
        if (d > downPeak) downPeak = d
        if (d > maxThroughput) maxThroughput = d
        if (u > maxThroughput) maxThroughput = u
    }

    var pingSum = 0f
    var deltaSum = 0f
    for (i in ping.indices) {
        val p = ping[i].coerceAtLeast(0f)
        pingSum += p
        if (i > 0) {
            deltaSum += abs(p - ping[i - 1].coerceAtLeast(0f))
        }
    }

    val jitter = if (ping.size > 1) (deltaSum / (ping.size - 1)).roundToInt() else 0

    return NetworkGraphSummary(
        downSeries = down,
        upSeries = up,
        pingSeries = ping,
        scaleMaxKbps = computeNiceThroughputScaleMax(maxThroughput),
        avgDownKbps = downSum / down.size,
        peakDownKbps = downPeak,
        avgPingMs = (pingSum / ping.size).roundToInt(),
        jitterMs = jitter,
        healthLevel = resolvePingHealthLevel(telemetry.pingMs, telemetry.packetLossPercent)
    )
}

private fun alignSeriesLength(series: List<Float>, targetSize: Int, fallback: Float): List<Float> {
    if (series.size == targetSize) return series
    if (series.isEmpty()) return List(targetSize) { fallback }
    if (series.size > targetSize) {
        return series.subList(series.size - targetSize, series.size)
    }
    val padCount = targetSize - series.size
    val padVal = series.first()
    return List(padCount) { padVal } + series
}

private class NetworkBrushCache {
    private var lastHeight: Float = -1f
    private var lastColors: List<Color>? = null
    private var cachedBrush: Brush? = null

    fun resolveVertical(height: Float, colors: List<Color>): Brush {
        val current = cachedBrush
        if (current != null && lastHeight == height && lastColors === colors) {
            return current
        }
        val created = Brush.verticalGradient(
            colors = colors,
            startY = 0f,
            endY = height
        )
        lastHeight = height
        lastColors = colors
        cachedBrush = created
        return created
    }
}

/**
 * Real-time network latency & dual Down/Up bandwidth graph card supporting:
 * - Color-coded Ping Health status pill (Optimal / Fair / High)
 * - Dual smooth Bezier throughput curves (Download = AccentTeal, Upload = OledTelemetryLavender)
 * - Press & horizontal drag touch scrubbing with sample crosshair & historical tooltip
 * - Compact Control Deck variant (full-width or narrow landscape rail) and expanded Live Charts variant.
 */
@Composable
fun NetworkTelemetryGraphCard(
    telemetry: SystemTelemetry,
    modifier: Modifier = Modifier,
    expanded: Boolean = false,
    compactRail: Boolean = false,
    chartTestTag: String = if (expanded) "network_realtime_chart" else "control_deck_network_widget",
    onOpenLiveCharts: (() -> Unit)? = null
) {
    val space = DeskSpace
    val haptic = LocalHapticFeedback.current
    val summary = remember(
        telemetry.netDownHistory,
        telemetry.netUpHistory,
        telemetry.pingHistory,
        telemetry.netDownKbps,
        telemetry.netUpKbps,
        telemetry.pingMs,
        telemetry.packetLossPercent
    ) {
        computeNetworkGraphSummary(telemetry)
    }

    var inspectedIndex by remember { mutableStateOf<Int?>(null) }

    val downColor = AccentTeal
    val upColor = OledTelemetryLavender
    val targetHealthColor = when (summary.healthLevel) {
        PingHealthLevel.OPTIMAL -> AccentEmerald
        PingHealthLevel.FAIR -> AccentAmber
        PingHealthLevel.DEGRADED -> AccentCoral
    }
    val healthColor by animateColorAsState(
        targetValue = targetHealthColor,
        animationSpec = tween(durationMillis = 220),
        label = "network_ping_health_color"
    )
    val healthLabel = when (summary.healthLevel) {
        PingHealthLevel.OPTIMAL -> stringResource(R.string.network_ping_optimal)
        PingHealthLevel.FAIR -> stringResource(R.string.network_ping_fair)
        PingHealthLevel.DEGRADED -> stringResource(R.string.network_ping_degraded)
    }

    val downText = formatNetworkThroughput(telemetry.netDownKbps)
    val upText = formatNetworkThroughput(telemetry.netUpKbps)
    val pingUnit = stringResource(R.string.network_ping_unit)
    val widgetDesc = stringResource(
        R.string.cd_network_widget,
        telemetry.pingMs,
        healthLabel,
        downText,
        upText
    )

    DeskCard(
        modifier = modifier
            .fillMaxWidth()
            .semantics { contentDescription = widgetDesc }
            .testTag(chartTestTag),
        cornerRadius = space.cardCornerRadius,
        elevation = DeskCardElevation.HERO
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(
                    horizontal = if (compactRail) 12.dp else space.cardPadding,
                    vertical = if (expanded) space.cardPadding else 10.dp
                ),
            verticalArrangement = Arrangement.spacedBy(if (expanded) space.itemGap else 6.dp)
        ) {
            // Header Row: Title + Live Ping Health Pill (+ Open Charts shortcut on Control Deck)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    modifier = Modifier.weight(1f),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(if (compactRail) 18.dp else 20.dp)
                            .clip(CircleShape)
                            .background(downColor.copy(alpha = 0.16f)),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Wifi,
                            contentDescription = null,
                            tint = downColor,
                            modifier = Modifier.size(if (compactRail) 11.dp else 12.dp)
                        )
                    }
                    Column {
                        Text(
                            text = if (expanded) {
                                stringResource(R.string.network_widget_charts_title)
                            } else {
                                stringResource(R.string.network_widget_title)
                            },
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontWeight = FontWeight.SemiBold,
                                fontSize = if (compactRail) 11.sp else 12.sp
                            ),
                            color = if (expanded) downColor else DeskTextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        if (expanded) {
                            Text(
                                text = stringResource(R.string.network_widget_subtitle),
                                style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                                color = DeskTextSecondary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Surface(
                        color = healthColor.copy(alpha = 0.16f),
                        border = BorderStroke(0.75.dp, healthColor.copy(alpha = 0.48f)),
                        shape = CircleShape,
                        modifier = Modifier
                            .semantics(mergeDescendants = true) {}
                            .testTag("${chartTestTag}_ping_badge")
                    ) {
                        Row(
                            modifier = Modifier.padding(
                                horizontal = if (compactRail) 7.dp else 9.dp,
                                vertical = 3.5.dp
                            ),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(6.dp)
                                    .clip(CircleShape)
                                    .background(healthColor)
                            )
                            Text(
                                text = if (compactRail) {
                                    "${telemetry.pingMs} $pingUnit"
                                } else {
                                    "${telemetry.pingMs} $pingUnit · $healthLabel"
                                },
                                style = MaterialTheme.typography.labelSmall.copy(
                                    fontFamily = JetBrainsMono,
                                    fontSize = if (compactRail) 9.5.sp else 10.sp,
                                    fontWeight = FontWeight.SemiBold
                                ),
                                color = healthColor,
                                maxLines = 1,
                                softWrap = false
                            )
                        }
                    }

                    if (onOpenLiveCharts != null && !expanded) {
                        val openChartsDesc = stringResource(R.string.cd_network_open_charts)
                        Box(
                            modifier = Modifier
                                .minimumInteractiveComponentSize()
                                .clip(CircleShape)
                                .clickable {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onOpenLiveCharts()
                                }
                                .semantics { contentDescription = openChartsDesc }
                                .testTag("${chartTestTag}_open_charts_btn"),
                            contentAlignment = Alignment.Center
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(28.dp)
                                    .clip(CircleShape)
                                    .background(OledGlassControl),
                                contentAlignment = Alignment.Center
                            ) {
                                Icon(
                                    imageVector = Icons.AutoMirrored.Rounded.OpenInNew,
                                    contentDescription = openChartsDesc,
                                    tint = DeskTextSecondary,
                                    modifier = Modifier.size(13.dp)
                                )
                            }
                        }
                    }
                }
            }

            // Live Down / Up Throughput Readout Row
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(if (compactRail) 8.dp else 14.dp)
                ) {
                    ThroughputSeriesPill(
                        prefix = "↓",
                        valueText = downText,
                        accentColor = downColor,
                        compact = compactRail,
                        modifier = Modifier.testTag("${chartTestTag}_down_value")
                    )
                    ThroughputSeriesPill(
                        prefix = "↑",
                        valueText = upText,
                        accentColor = upColor,
                        compact = compactRail,
                        modifier = Modifier.testTag("${chartTestTag}_up_value")
                    )
                }

                if (!expanded && !compactRail && telemetry.packetLossPercent > 0) {
                    Text(
                        text = "${stringResource(R.string.network_stat_loss)} ${telemetry.packetLossPercent}%",
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 10.sp,
                            fontWeight = FontWeight.SemiBold
                        ),
                        color = AccentCoral
                    )
                }
            }

            // Dual Down/Up Curve Canvas with Optional Y-Axis Ticks & Touch-Scrub Tooltip
            val latestLastIndex by rememberUpdatedState(summary.downSeries.lastIndex)
            val downStrokePath = remember { Path() }
            val downFillPath = remember { Path() }
            val upStrokePath = remember { Path() }
            val upFillPath = remember { Path() }
            val midDashEffect = remember { PathEffect.dashPathEffect(floatArrayOf(6f, 8f), 0f) }
            val crosshairDashEffect = remember { PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f) }
            val downGradientColors = remember(downColor) {
                listOf(downColor.copy(alpha = 0.28f), downColor.copy(alpha = 0.04f), Color.Transparent)
            }
            val upGradientColors = remember(upColor) {
                listOf(upColor.copy(alpha = 0.16f), upColor.copy(alpha = 0.02f), Color.Transparent)
            }
            val downBrushCache = remember { NetworkBrushCache() }
            val upBrushCache = remember { NetworkBrushCache() }
            val midGuideColor = OledGlassBorder
            val crosshairColor = DeskTextSecondary.copy(alpha = 0.6f)
            val dotHaloColor = DeskSurface

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
            ) {
                if (expanded) {
                    Column(
                        modifier = Modifier
                            .fillMaxHeight()
                            .width(40.dp)
                            .padding(vertical = 2.dp),
                        verticalArrangement = Arrangement.SpaceBetween,
                        horizontalAlignment = Alignment.End
                    ) {
                        Text(
                            text = formatCompactAxisSpeed(summary.scaleMaxKbps),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 9.sp
                            ),
                            color = DeskTextMuted
                        )
                        Text(
                            text = formatCompactAxisSpeed(summary.scaleMaxKbps * 0.5f),
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 9.sp
                            ),
                            color = DeskTextMuted
                        )
                        Text(
                            text = "0",
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontFamily = JetBrainsMono,
                                fontSize = 9.sp
                            ),
                            color = DeskTextMuted
                        )
                    }
                    Spacer(modifier = Modifier.width(6.dp))
                }

                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .testTag("${chartTestTag}_canvas")
                        .pointerInput(Unit) {
                            awaitEachGesture {
                                val down = awaitFirstDown(requireUnconsumed = false)
                                val downPos = down.position
                                val slop = viewConfiguration.touchSlop
                                val initialFrac = (downPos.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                val initialIdx = (initialFrac * latestLastIndex).roundToInt()
                                if (inspectedIndex != initialIdx) {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    inspectedIndex = initialIdx
                                }
                                var scrubLocked = false

                                while (true) {
                                    val event = awaitPointerEvent()
                                    val change = event.changes.firstOrNull { it.id == down.id }
                                        ?: event.changes.firstOrNull()
                                    if (change == null || !change.pressed) {
                                        break
                                    }
                                    val dx = abs(change.position.x - downPos.x)
                                    val dy = abs(change.position.y - downPos.y)
                                    if (!scrubLocked) {
                                        if (dy > slop && dy > dx * 1.2f) {
                                            // Yield to parent vertical scroll
                                            break
                                        }
                                        if (dx > slop) {
                                            scrubLocked = true
                                        }
                                    }
                                    if (scrubLocked && change.positionChanged()) {
                                        change.consume()
                                        val frac = (change.position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                        val nextIdx = (frac * latestLastIndex).roundToInt()
                                        if (inspectedIndex != nextIdx) {
                                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                            inspectedIndex = nextIdx
                                        }
                                    }
                                }
                                inspectedIndex = null
                            }
                        }
                ) {
                    Canvas(modifier = Modifier.fillMaxSize()) {
                        val w = size.width
                        val h = size.height
                        if (w <= 0f || h <= 0f) return@Canvas

                        // Subtle horizontal 50% throughput reference line
                        val midY = h * 0.5f
                        drawLine(
                            color = midGuideColor,
                            start = Offset(0f, midY),
                            end = Offset(w, midY),
                            strokeWidth = 0.8.dp.toPx(),
                            pathEffect = midDashEffect
                        )

                        val maxV = summary.scaleMaxKbps.coerceAtLeast(1f)
                        val downFocusPt = drawThroughputSeries(
                            series = summary.downSeries,
                            maxV = maxV,
                            focusIndex = inspectedIndex ?: summary.downSeries.lastIndex,
                            lineColor = downColor,
                            strokeWidthPx = (if (expanded) 2.25.dp else 1.9.dp).toPx(),
                            gradientColors = downGradientColors,
                            brushCache = downBrushCache,
                            strokePath = downStrokePath,
                            fillPath = downFillPath
                        )
                        val upFocusPt = drawThroughputSeries(
                            series = summary.upSeries,
                            maxV = maxV,
                            focusIndex = inspectedIndex ?: summary.upSeries.lastIndex,
                            lineColor = upColor,
                            strokeWidthPx = (if (expanded) 1.85.dp else 1.55.dp).toPx(),
                            gradientColors = upGradientColors,
                            brushCache = upBrushCache,
                            strokePath = upStrokePath,
                            fillPath = upFillPath
                        )

                        if (inspectedIndex != null) {
                            drawLine(
                                color = crosshairColor,
                                start = Offset(downFocusPt.x, 0f),
                                end = Offset(downFocusPt.x, h),
                                strokeWidth = 1.dp.toPx(),
                                pathEffect = crosshairDashEffect
                            )
                        }

                        // Upload focal dot
                        drawCircle(color = dotHaloColor, radius = 4.2.dp.toPx(), center = upFocusPt)
                        drawCircle(color = upColor, radius = 2.6.dp.toPx(), center = upFocusPt)

                        // Download focal dot
                        drawCircle(color = dotHaloColor, radius = 5.dp.toPx(), center = downFocusPt)
                        drawCircle(color = downColor, radius = 3.2.dp.toPx(), center = downFocusPt)
                    }

                    inspectedIndex?.let { idx ->
                        val clampedIdx = idx.coerceIn(0, summary.downSeries.lastIndex)
                        val secsAgo = summary.downSeries.lastIndex - clampedIdx
                        val timeLabel = if (secsAgo == 0) {
                            stringResource(R.string.network_scrub_now)
                        } else {
                            "-${secsAgo}s"
                        }
                        val sampleDown = formatNetworkThroughput(summary.downSeries[clampedIdx])
                        val sampleUp = formatNetworkThroughput(summary.upSeries[clampedIdx])
                        val samplePing = summary.pingSeries[clampedIdx].roundToInt()
                        val sampleHealthColor = when (resolvePingHealthLevel(samplePing, telemetry.packetLossPercent)) {
                            PingHealthLevel.OPTIMAL -> AccentEmerald
                            PingHealthLevel.FAIR -> AccentAmber
                            PingHealthLevel.DEGRADED -> AccentCoral
                        }

                        Surface(
                            color = DeskSurfacePill.copy(alpha = 0.94f),
                            border = BorderStroke(0.75.dp, sampleHealthColor.copy(alpha = 0.45f)),
                            shape = RoundedCornerShape(8.dp),
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .padding(2.dp)
                                .semantics(mergeDescendants = true) {}
                                .testTag("${chartTestTag}_scrub_tooltip")
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.5.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(5.dp)
                                        .clip(CircleShape)
                                        .background(sampleHealthColor)
                                )
                                Text(
                                    text = if (compactRail) {
                                        "$timeLabel · ↓$sampleDown · ${samplePing}$pingUnit"
                                    } else {
                                        "$timeLabel · ↓ $sampleDown · ↑ $sampleUp · $samplePing $pingUnit"
                                    },
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontFamily = JetBrainsMono,
                                        fontSize = 9.5.sp,
                                        fontWeight = FontWeight.Medium
                                    ),
                                    color = DeskTextPrimary,
                                    maxLines = 1
                                )
                            }
                        }
                    }
                }
            }

            if (expanded) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        NetworkFooterStat(
                            label = stringResource(R.string.network_stat_avg_down),
                            value = formatNetworkThroughput(summary.avgDownKbps)
                        )
                        NetworkFooterStat(
                            label = stringResource(R.string.network_stat_peak_down),
                            value = formatNetworkThroughput(summary.peakDownKbps)
                        )
                        NetworkFooterStat(
                            label = stringResource(R.string.network_stat_avg_ping),
                            value = "${summary.avgPingMs} $pingUnit"
                        )
                        NetworkFooterStat(
                            label = if (telemetry.packetLossPercent > 0) {
                                stringResource(R.string.network_stat_loss)
                            } else {
                                stringResource(R.string.network_stat_jitter)
                            },
                            value = if (telemetry.packetLossPercent > 0) {
                                "${telemetry.packetLossPercent}%"
                            } else {
                                "${summary.jitterMs} $pingUnit"
                            },
                            highlightAlert = telemetry.packetLossPercent > 0
                        )
                    }
                    Text(
                        text = stringResource(R.string.network_window_label, summary.downSeries.size),
                        style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                        color = DeskTextMuted
                    )
                }
            }
        }
    }
}

@Composable
private fun ThroughputSeriesPill(
    prefix: String,
    valueText: String,
    accentColor: Color,
    compact: Boolean,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier.semantics(mergeDescendants = true) {},
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Box(
            modifier = Modifier
                .size(6.dp)
                .clip(CircleShape)
                .background(accentColor)
        )
        Text(
            text = "$prefix $valueText",
            style = MaterialTheme.typography.labelMedium.copy(
                fontFamily = JetBrainsMono,
                fontSize = if (compact) 11.sp else 12.5.sp,
                fontWeight = FontWeight.SemiBold
            ),
            color = DeskTextPrimary,
            maxLines = 1
        )
    }
}

@Composable
private fun NetworkFooterStat(
    label: String,
    value: String,
    highlightAlert: Boolean = false
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
            color = DeskTextMuted
        )
        Text(
            text = value,
            style = MaterialTheme.typography.labelSmall.copy(
                fontFamily = JetBrainsMono,
                fontSize = 11.sp,
                fontWeight = FontWeight.SemiBold
            ),
            color = if (highlightAlert) AccentCoral else DeskTextPrimary
        )
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawThroughputSeries(
    series: List<Float>,
    maxV: Float,
    focusIndex: Int,
    lineColor: Color,
    strokeWidthPx: Float,
    gradientColors: List<Color>,
    brushCache: NetworkBrushCache,
    strokePath: Path,
    fillPath: Path
): Offset {
    val count = series.size
    val w = size.width
    val h = size.height
    val stepX = w / (count - 1).coerceAtLeast(1)
    val usableH = h * 0.84f
    val bottomPad = h * 0.06f
    val clampedFocus = focusIndex.coerceIn(0, count - 1)

    strokePath.reset()
    fillPath.reset()

    var prevX = 0f
    var prevY = h - ((series[0] / maxV).coerceIn(0.02f, 0.98f) * usableH) - bottomPad
    var focusPt = Offset(prevX, prevY)

    strokePath.moveTo(prevX, prevY)
    fillPath.moveTo(prevX, h)
    fillPath.lineTo(prevX, prevY)

    for (idx in 1 until count) {
        val x = idx * stepX
        val y = h - ((series[idx] / maxV).coerceIn(0.02f, 0.98f) * usableH) - bottomPad
        val midX = (prevX + x) * 0.5f
        strokePath.cubicTo(midX, prevY, midX, y, x, y)
        fillPath.cubicTo(midX, prevY, midX, y, x, y)
        if (idx == clampedFocus) {
            focusPt = Offset(x, y)
        }
        prevX = x
        prevY = y
    }

    fillPath.lineTo(prevX, h)
    fillPath.close()

    drawPath(
        path = fillPath,
        brush = brushCache.resolveVertical(height = h, colors = gradientColors)
    )
    drawPath(
        path = strokePath,
        color = lineColor,
        style = Stroke(
            width = strokeWidthPx,
            cap = StrokeCap.Round,
            join = StrokeJoin.Round
        )
    )

    return focusPt
}
