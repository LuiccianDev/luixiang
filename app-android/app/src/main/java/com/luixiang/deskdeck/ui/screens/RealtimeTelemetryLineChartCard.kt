package com.luixiang.deskdeck.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.luixiang.deskdeck.R
import com.luixiang.deskdeck.ui.components.DeskCard
import com.luixiang.deskdeck.ui.theme.AccentCoral
import com.luixiang.deskdeck.ui.theme.AccentRedSoft
import com.luixiang.deskdeck.ui.theme.DeskSpace
import com.luixiang.deskdeck.ui.theme.DeskSurface
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill
import com.luixiang.deskdeck.ui.theme.DeskTextMuted
import com.luixiang.deskdeck.ui.theme.DeskTextPrimary
import com.luixiang.deskdeck.ui.theme.DeskTextSecondary
import com.luixiang.deskdeck.ui.theme.JetBrainsMono
import kotlin.math.roundToInt

@Immutable
internal data class TelemetryChartSeries(
    val points: List<Float>
)

@Immutable
internal data class ChartStatSummary(
    val avgText: String,
    val peakText: String,
    val limitText: String
)

@Composable
internal fun RealtimeTelemetryLineChartCard(
    title: String,
    subtitle: String,
    primaryValue: String,
    badgeText: String,
    series: TelemetryChartSeries,
    lineColor: Color,
    isExceeded: Boolean,
    thresholdPercent: Int?,
    statSummary: ChartStatSummary,
    chartTestTag: String,
    modifier: Modifier = Modifier,
    badgeAlert: Boolean = false
) {
    var inspectedIndex by remember { mutableStateOf<Int?>(null) }
    val safeValues = remember(series) {
        if (series.points.size >= 2) series.points else listOf(0f, 0f)
    }
    val space = DeskSpace

    DeskCard(
        modifier = modifier,
        cornerRadius = space.cardCornerRadius
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(space.cardPadding),
            verticalArrangement = Arrangement.spacedBy(space.itemGap)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Text(
                            text = title,
                            style = MaterialTheme.typography.labelMedium,
                            color = lineColor
                        )
                        if (isExceeded) {
                            Surface(
                                color = AccentCoral.copy(alpha = 0.18f),
                                shape = RoundedCornerShape(6.dp),
                                modifier = Modifier.testTag("${chartTestTag}_exceeded_badge")
                            ) {
                                Text(
                                    text = stringResource(R.string.threshold_exceeded_short),
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontSize = 9.sp,
                                        fontWeight = FontWeight.Bold
                                    ),
                                    color = AccentRedSoft,
                                    modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp)
                                )
                            }
                        }
                    }
                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.bodyMedium.copy(fontSize = 11.sp),
                        color = DeskTextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Surface(
                        color = if (badgeAlert) AccentCoral.copy(alpha = 0.18f) else DeskSurfacePill,
                        shape = RoundedCornerShape(8.dp)
                    ) {
                        Text(
                            text = badgeText,
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontSize = 11.sp,
                                fontWeight = if (badgeAlert) FontWeight.Bold else FontWeight.Medium
                            ),
                            color = if (badgeAlert) AccentRedSoft else DeskTextSecondary,
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                        )
                    }
                    Text(
                        text = primaryValue,
                        style = MaterialTheme.typography.headlineMedium.copy(
                            fontFamily = JetBrainsMono,
                            fontSize = 25.sp
                        ),
                        color = if (isExceeded) AccentRedSoft else DeskTextPrimary
                    )
                }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .testTag(chartTestTag)
            ) {
                Row(modifier = Modifier.fillMaxSize()) {
                    Column(
                        modifier = Modifier
                            .fillMaxHeight()
                            .width(34.dp)
                            .padding(vertical = 2.dp),
                        verticalArrangement = Arrangement.SpaceBetween,
                        horizontalAlignment = Alignment.End
                    ) {
                        Text("100%", style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.sp), color = DeskTextMuted)
                        Text("50%", style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.sp), color = DeskTextMuted)
                        Text("0%", style = MaterialTheme.typography.labelSmall.copy(fontSize = 9.sp), color = DeskTextMuted)
                    }

                    Spacer(modifier = Modifier.width(6.dp))

                    val density = LocalDensity.current
                    val lineStroke = remember(density) {
                        Stroke(
                            width = with(density) { 2.25.dp.toPx() },
                            cap = StrokeCap.Round,
                            join = StrokeJoin.Round
                        )
                    }
                    val latestLastIndex by rememberUpdatedState(safeValues.lastIndex)
                    val strokePath = remember { Path() }
                    val fillPath = remember { Path() }
                    val limitDashEffect = remember { PathEffect.dashPathEffect(floatArrayOf(10f, 8f), 0f) }
                    val crosshairDashEffect = remember { PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f) }
                    val fillGradientColors = remember(lineColor) {
                        listOf(lineColor.copy(alpha = 0.28f), Color.Transparent)
                    }
                    val fillBrushCache = remember { DashboardChartBrushCache() }

                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .pointerInput(Unit) {
                                detectTapGestures(
                                    onPress = { offset ->
                                        val frac = (offset.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                        inspectedIndex = (frac * latestLastIndex).roundToInt()
                                        tryAwaitRelease()
                                        inspectedIndex = null
                                    }
                                )
                            }
                            .pointerInput(Unit) {
                                detectHorizontalDragGestures(
                                    onDragEnd = { inspectedIndex = null },
                                    onDragCancel = { inspectedIndex = null },
                                    onHorizontalDrag = { change, _ ->
                                        val frac = (change.position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                        inspectedIndex = (frac * latestLastIndex).roundToInt()
                                    }
                                )
                            }
                    ) {
                        val limitLineColor = AccentCoral.copy(alpha = if (isExceeded) 0.95f else 0.7f)
                        val crosshairColor = DeskTextSecondary.copy(alpha = 0.55f)
                        val dotHaloColor = DeskSurface

                        Canvas(modifier = Modifier.fillMaxSize()) {
                            val w = size.width
                            val h = size.height
                            if (w <= 0f || h <= 0f) return@Canvas

                            thresholdPercent?.let { limit ->
                                val limitY = h - ((limit / 100f).coerceIn(0f, 1f) * h)
                                drawLine(
                                    color = limitLineColor,
                                    start = Offset(0f, limitY),
                                    end = Offset(w, limitY),
                                    strokeWidth = (if (isExceeded) 1.75.dp else 1.25.dp).toPx(),
                                    pathEffect = limitDashEffect
                                )
                            }

                            val count = safeValues.size
                            val stepX = w / (count - 1).coerceAtLeast(1)
                            val focusIdx = inspectedIndex?.coerceIn(0, count - 1) ?: (count - 1)

                            strokePath.reset()
                            fillPath.reset()

                            var prevX = 0f
                            var prevY = h - ((safeValues[0] / 100f).coerceIn(0.01f, 1f) * h)
                            var focusX = prevX
                            var focusY = prevY
                            strokePath.moveTo(prevX, prevY)
                            fillPath.moveTo(prevX, h)
                            fillPath.lineTo(prevX, prevY)

                            for (idx in 1 until count) {
                                val x = idx * stepX
                                val y = h - ((safeValues[idx] / 100f).coerceIn(0.01f, 1f) * h)
                                val midX = (prevX + x) * 0.5f
                                strokePath.cubicTo(midX, prevY, midX, y, x, y)
                                fillPath.cubicTo(midX, prevY, midX, y, x, y)
                                if (idx == focusIdx) {
                                    focusX = x
                                    focusY = y
                                }
                                prevX = x
                                prevY = y
                            }
                            fillPath.lineTo(prevX, h)
                            fillPath.close()

                            drawPath(
                                path = fillPath,
                                brush = fillBrushCache.resolveVertical(
                                    height = h,
                                    colors = fillGradientColors
                                )
                            )

                            drawPath(
                                path = strokePath,
                                color = lineColor,
                                style = lineStroke
                            )

                            val focusPt = Offset(focusX, focusY)

                            if (inspectedIndex != null) {
                                drawLine(
                                    color = crosshairColor,
                                    start = Offset(focusPt.x, 0f),
                                    end = Offset(focusPt.x, h),
                                    strokeWidth = 1.dp.toPx(),
                                    pathEffect = crosshairDashEffect
                                )
                            }

                            drawCircle(
                                color = dotHaloColor,
                                radius = 5.5.dp.toPx(),
                                center = focusPt
                            )
                            drawCircle(
                                color = lineColor,
                                radius = 3.5.dp.toPx(),
                                center = focusPt
                            )
                        }

                        inspectedIndex?.let { idx ->
                            val clampedIdx = idx.coerceIn(0, safeValues.lastIndex)
                            val secsAgo = safeValues.lastIndex - clampedIdx
                            val sampleVal = safeValues[clampedIdx].roundToInt()
                            Surface(
                                color = DeskSurfacePill,
                                shape = RoundedCornerShape(8.dp),
                                modifier = Modifier
                                    .align(Alignment.TopEnd)
                                    .padding(4.dp)
                            ) {
                                Text(
                                    text = if (secsAgo == 0) stringResource(R.string.chart_now_value, sampleVal) else "-${secsAgo}s · $sampleVal%",
                                    style = MaterialTheme.typography.labelSmall.copy(
                                        fontFamily = JetBrainsMono,
                                        fontSize = 10.sp
                                    ),
                                    color = DeskTextPrimary,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                                )
                            }
                        }
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TelemetryStatItem(
                        label = stringResource(R.string.chart_avg),
                        value = statSummary.avgText,
                        valueColor = DeskTextPrimary
                    )
                    TelemetryStatItem(
                        label = stringResource(R.string.chart_peak),
                        value = statSummary.peakText,
                        valueColor = DeskTextPrimary
                    )
                    TelemetryStatItem(
                        label = stringResource(R.string.chart_limit),
                        value = statSummary.limitText,
                        valueColor = if (isExceeded) AccentRedSoft else DeskTextPrimary
                    )
                }
                Text(
                    text = stringResource(R.string.network_window_label, safeValues.size),
                    style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp),
                    color = DeskTextMuted
                )
            }
        }
    }
}

@Composable
private fun TelemetryStatItem(
    label: String,
    value: String,
    valueColor: Color
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Text(label, style = MaterialTheme.typography.labelSmall.copy(fontSize = 10.sp), color = DeskTextMuted)
        Text(
            text = value,
            style = MaterialTheme.typography.labelSmall.copy(
                fontFamily = JetBrainsMono,
                fontSize = 11.sp,
                fontWeight = FontWeight.SemiBold
            ),
            color = valueColor
        )
    }
}

@Immutable
internal data class HistoryStats(val avg: Int, val peak: Int)

internal fun computeHistoryStats(history: List<Float>, fallback: Int): HistoryStats {
    if (history.isEmpty()) return HistoryStats(avg = fallback, peak = fallback)
    var sum = 0f
    var maxVal = history[0]
    for (i in 0 until history.size) {
        val v = history[i]
        sum += v
        if (v > maxVal) maxVal = v
    }
    return HistoryStats(
        avg = (sum / history.size).roundToInt(),
        peak = maxVal.roundToInt()
    )
}

private class DashboardChartBrushCache {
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
