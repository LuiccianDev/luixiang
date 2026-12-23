package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.luixiang.deskdeck.ui.theme.DeskSurfacePill

/**
 * Smooth iOS-inspired spline area chart with soft vertical fade gradient and zero gridlines.
 */
@Composable
fun SparklineAreaChart(
    values: List<Float>,
    lineColor: Color,
    modifier: Modifier = Modifier,
    secondaryValues: List<Float>? = null,
    secondaryColor: Color = Color.Transparent,
    maxValueOverride: Float? = null
) {
    val density = LocalDensity.current
    val lineStroke = remember(density) {
        Stroke(
            width = with(density) { 2.2.dp.toPx() },
            cap = StrokeCap.Round,
            join = StrokeJoin.Round
        )
    }
    val primaryStrokePath = remember { Path() }
    val primaryFillPath = remember { Path() }
    val secondaryStrokePath = remember { Path() }
    val secondaryFillPath = remember { Path() }
    val primaryGradientColors = remember(lineColor) {
        listOf(
            lineColor.copy(alpha = 0.26f),
            lineColor.copy(alpha = 0.26f * 0.25f),
            Color.Transparent
        )
    }
    val secondaryGradientColors = remember(secondaryColor) {
        listOf(
            secondaryColor.copy(alpha = 0.14f),
            secondaryColor.copy(alpha = 0.14f * 0.25f),
            Color.Transparent
        )
    }

    val primaryBrushCache = remember { SparklineBrushCache() }
    val secondaryBrushCache = remember { SparklineBrushCache() }

    Canvas(modifier = modifier) {
        val w = size.width
        val h = size.height
        if (w <= 0f || h <= 0f) return@Canvas

        fun drawSmoothSeries(
            series: List<Float>,
            color: Color,
            gradientColors: List<Color>,
            brushCache: SparklineBrushCache,
            strokePath: Path,
            fillPath: Path
        ) {
            val count = series.size
            if (count < 2) return
            var maxV = maxValueOverride ?: 10f
            if (maxValueOverride == null) {
                for (i in 0 until count) {
                    if (series[i] > maxV) maxV = series[i]
                }
            }
            val stepX = w / (count - 1).coerceAtLeast(1)
            val usableH = h * 0.84f
            val bottomOffset = h * 0.06f

            strokePath.reset()
            fillPath.reset()

            var prevX = 0f
            var prevY = h - ((series[0] / maxV).coerceIn(0.04f, 0.98f) * usableH) - bottomOffset
            strokePath.moveTo(prevX, prevY)
            fillPath.moveTo(prevX, h)
            fillPath.lineTo(prevX, prevY)

            for (i in 1 until count) {
                val x = i * stepX
                val y = h - ((series[i] / maxV).coerceIn(0.04f, 0.98f) * usableH) - bottomOffset
                val midX = (prevX + x) * 0.5f
                strokePath.cubicTo(midX, prevY, midX, y, x, y)
                fillPath.cubicTo(midX, prevY, midX, y, x, y)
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
                color = color,
                style = lineStroke
            )
        }

        drawSmoothSeries(
            series = values,
            color = lineColor,
            gradientColors = primaryGradientColors,
            brushCache = primaryBrushCache,
            strokePath = primaryStrokePath,
            fillPath = primaryFillPath
        )
        if (secondaryValues != null && secondaryValues.size >= 2) {
            drawSmoothSeries(
                series = secondaryValues,
                color = secondaryColor,
                gradientColors = secondaryGradientColors,
                brushCache = secondaryBrushCache,
                strokePath = secondaryStrokePath,
                fillPath = secondaryFillPath
            )
        }
    }
}

private class SparklineBrushCache {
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

@Composable
fun CircularRingGauge(
    progress: Float,
    color: Color,
    modifier: Modifier = Modifier,
    strokeWidth: Dp = 8.dp,
    trackColor: Color = DeskSurfacePill,
    centerContent: @Composable BoxScope.() -> Unit
) {
    val density = LocalDensity.current
    val strokePx = remember(density, strokeWidth) { with(density) { strokeWidth.toPx() } }
    val arcStroke = remember(strokePx) { Stroke(width = strokePx, cap = StrokeCap.Round) }
    val animatedProgressState = animateFloatAsState(
        targetValue = progress.coerceIn(0f, 1f),
        animationSpec = tween(durationMillis = 450, easing = FastOutSlowInEasing),
        label = "ring_progress"
    )

    Box(
        modifier = modifier,
        contentAlignment = Alignment.Center
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val diameter = size.minDimension - strokePx
            val topLeft = Offset(
                (size.width - diameter) / 2f,
                (size.height - diameter) / 2f
            )
            val arcSize = Size(diameter, diameter)

            drawArc(
                color = trackColor,
                startAngle = -90f,
                sweepAngle = 360f,
                useCenter = false,
                topLeft = topLeft,
                size = arcSize,
                style = arcStroke
            )

            val animatedProgress = animatedProgressState.value
            if (animatedProgress > 0.005f) {
                drawArc(
                    color = color,
                    startAngle = -90f,
                    sweepAngle = animatedProgress * 360f,
                    useCenter = false,
                    topLeft = topLeft,
                    size = arcSize,
                    style = arcStroke
                )
            }
        }
        centerContent()
    }
}

@Composable
fun SlimProgressBar(
    progress: Float,
    color: Color,
    modifier: Modifier = Modifier,
    height: Dp = 6.dp,
    trackColor: Color = DeskSurfacePill
) {
    val animatedState = animateFloatAsState(
        targetValue = progress.coerceIn(0f, 1f),
        animationSpec = tween(350),
        label = "bar_progress"
    )
    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
    ) {
        if (size.width <= 0f || size.height <= 0f) return@Canvas
        val radius = size.height / 2f
        val corner = CornerRadius(radius, radius)
        drawRoundRect(
            color = trackColor,
            size = size,
            cornerRadius = corner
        )
        val fillWidth = (size.width * animatedState.value.coerceAtLeast(0.02f)).coerceAtMost(size.width)
        drawRoundRect(
            color = color,
            size = Size(fillWidth, size.height),
            cornerRadius = corner
        )
    }
}
