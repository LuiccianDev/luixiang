package com.luixiang.deskdeck.ui.components

import android.provider.Settings
import androidx.compose.animation.core.EaseInOutSine
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner

private const val SPIKE_PULSE_HALF_CYCLE_MS = 750

internal class GaugeGradientBrushCache {
    private var lastExtent: Float = -1f
    private var lastTint: Color = Color.Unspecified
    private var cachedBrush: Brush? = null

    fun resolveHorizontal(width: Float, tint: Color): Brush {
        val current = cachedBrush
        if (current != null && lastExtent == width && lastTint == tint) return current
        val created = Brush.horizontalGradient(
            colors = listOf(tint, Color.Transparent),
            startX = 0f,
            endX = width
        )
        lastExtent = width
        lastTint = tint
        cachedBrush = created
        return created
    }

    fun resolveVertical(height: Float, tint: Color): Brush {
        val current = cachedBrush
        if (current != null && lastExtent == height && lastTint == tint) return current
        val created = Brush.verticalGradient(
            colors = listOf(tint, Color.Transparent),
            startY = 0f,
            endY = height
        )
        lastExtent = height
        lastTint = tint
        cachedBrush = created
        return created
    }
}

@Composable
internal fun rememberSystemAnimationsEnabled(): Boolean {
    val context = LocalContext.current
    return remember(context) {
        runCatching {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f
            ) > 0f
        }.getOrDefault(true)
    }
}

@Composable
internal fun rememberGaugeMotionActive(animationsEnabled: Boolean = true): Boolean {
    val systemAnimationsEnabled = rememberSystemAnimationsEnabled()
    val lifecycleOwner = LocalLifecycleOwner.current
    var isLifecycleStarted by remember(lifecycleOwner) {
        mutableStateOf(lifecycleOwner.lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED))
    }

    DisposableEffect(lifecycleOwner) {
        isLifecycleStarted = lifecycleOwner.lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)
        val observer = LifecycleEventObserver { _, _ ->
            isLifecycleStarted = lifecycleOwner.lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    return animationsEnabled && systemAnimationsEnabled && isLifecycleStarted
}

@Composable
internal fun rememberAnimatedGaugeProgress(
    progress: Float,
    animationsEnabled: Boolean = true
): State<Float> {
    val clampedTarget = progress.coerceIn(0f, 1f)
    val animatedState = animateFloatAsState(
        targetValue = clampedTarget,
        animationSpec = if (animationsEnabled) {
            DeskGaugeMotionDefaults.arcSweepSpringSpec()
        } else {
            DeskGaugeMotionDefaults.arcSnapSpec()
        },
        label = "utilization_arc_progress"
    )
    val instantTargetState = rememberUpdatedState(clampedTarget)
    return remember(animationsEnabled, animatedState, instantTargetState) {
        if (animationsEnabled) animatedState else instantTargetState
    }
}

/**
 * Shared lifecycle-aware breathing pulse provider for spiking arc gauges.
 * Runs a frame clock ONLY when [active] and [motionActive] are true, reading state strictly in
 * the draw phase for zero recompositions.
 */
@Composable
internal fun rememberSpikePulseStrengthProvider(
    active: Boolean,
    motionActive: Boolean
): () -> Float {
    val shouldTick = active && motionActive
    val pulseState: State<Float>? = if (shouldTick) {
        val transition = rememberInfiniteTransition(label = "gauge_spike_pulse")
        transition.animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(
                animation = tween(
                    durationMillis = SPIKE_PULSE_HALF_CYCLE_MS,
                    easing = EaseInOutSine
                ),
                repeatMode = RepeatMode.Reverse
            ),
            label = "gauge_spike_breath"
        )
    } else {
        null
    }

    return remember(active, motionActive, pulseState) {
        {
            when {
                !active -> 0f
                pulseState != null -> pulseState.value
                else -> 0.55f
            }
        }
    }
}
