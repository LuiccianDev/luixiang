package com.luixiang.deskdeck.ui.components

import androidx.compose.animation.core.SnapSpec
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.SpringSpec
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import kotlin.math.abs
import kotlin.math.absoluteValue

@Immutable
data class PageTransitionTransform(
    val scale: Float,
    val alpha: Float
)

@Immutable
data class ModalTransitionTransform(
    val scale: Float,
    val alpha: Float,
    val translationYOffsetDp: Float
)

object DeskPageMotionDefaults {
    const val MIN_PAGE_SCALE = 0.965f
    const val MIN_PAGE_ALPHA = 0.72f
    const val DISTANT_JUMP_THRESHOLD = 2
    const val DISTANT_FADE_OUT_MS = 85
    const val PAGE_SPRING_STIFFNESS = 820f
    const val DOCK_INDICATOR_STIFFNESS = 780f
    const val DOCK_PRESS_STIFFNESS = 1100f

    fun silkySpringSpec(): SpringSpec<Float> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = PAGE_SPRING_STIFFNESS
    )

    fun silkyDpSpringSpec(): SpringSpec<Dp> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = PAGE_SPRING_STIFFNESS
    )

    fun dockIndicatorSpringSpec(): SpringSpec<Dp> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = DOCK_INDICATOR_STIFFNESS
    )

    fun dockPressSpringSpec(): SpringSpec<Float> = spring(
        dampingRatio = Spring.DampingRatioMediumBouncy,
        stiffness = DOCK_PRESS_STIFFNESS
    )
}

object DeskModalMotionDefaults {
    const val ENTRANCE_START_SCALE = 0.93f
    const val EXIT_TARGET_SCALE = 0.96f
    const val BACKDROP_DEPTH_SCALE = 0.985f
    val BACKDROP_BLUR_RADIUS = 14.dp
    const val ENTRANCE_OFFSET_DP = 10f
    const val DISMISS_DURATION_MS = 120

    fun modalSpringSpec(): SpringSpec<Float> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = Spring.StiffnessMediumLow
    )
}

object DeskGaugeMotionDefaults {
    const val ARC_SWEEP_STIFFNESS = 460f
    const val SPIKE_GLOW_STIFFNESS = 520f
    const val ACCENT_COLOR_STIFFNESS = 480f
    const val ARC_VISIBILITY_THRESHOLD = 0.001f
    const val SPIKE_VISIBILITY_THRESHOLD = 0.002f

    fun arcSweepSpringSpec(): SpringSpec<Float> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = ARC_SWEEP_STIFFNESS,
        visibilityThreshold = ARC_VISIBILITY_THRESHOLD
    )

    fun spikeGlowSpringSpec(): SpringSpec<Float> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = SPIKE_GLOW_STIFFNESS,
        visibilityThreshold = SPIKE_VISIBILITY_THRESHOLD
    )

    fun accentColorSpringSpec(): SpringSpec<Color> = spring(
        dampingRatio = Spring.DampingRatioNoBouncy,
        stiffness = ACCENT_COLOR_STIFFNESS
    )

    fun arcSnapSpec(): SnapSpec<Float> = snap()

    fun accentColorSnapSpec(): SnapSpec<Color> = snap()
}

/**
 * Computes GPU-only scale and alpha modulation for a [HorizontalPager] page based on its
 * signed [offsetDistance] from the current page (`0f` = centered, `±1f` = adjacent page).
 *
 * Returns neutral `(1f, 1f)` when system animations / reduced motion disables motion.
 */
fun computePageTransitionTransform(
    offsetDistance: Float,
    motionEnabled: Boolean
): PageTransitionTransform {
    if (!motionEnabled) {
        return PageTransitionTransform(scale = 1f, alpha = 1f)
    }
    val fraction = offsetDistance.absoluteValue.coerceIn(0f, 1f)
    return PageTransitionTransform(
        scale = lerp(1f, DeskPageMotionDefaults.MIN_PAGE_SCALE, fraction),
        alpha = lerp(1f, DeskPageMotionDefaults.MIN_PAGE_ALPHA, fraction)
    )
}

/**
 * Computes GPU-only modal entrance scale, opacity, and subtle vertical lift from [progress] in `0f..1f`.
 */
fun computeModalEntranceTransform(
    progress: Float,
    motionEnabled: Boolean
): ModalTransitionTransform {
    if (!motionEnabled) {
        return ModalTransitionTransform(scale = 1f, alpha = 1f, translationYOffsetDp = 0f)
    }
    val clamped = progress.coerceIn(0f, 1f)
    return ModalTransitionTransform(
        scale = lerp(DeskModalMotionDefaults.ENTRANCE_START_SCALE, 1f, clamped),
        alpha = clamped,
        translationYOffsetDp = lerp(DeskModalMotionDefaults.ENTRANCE_OFFSET_DP, 0f, clamped)
    )
}

/**
 * Nearby hops (<= 2 pages) slide directly via the silky no-bounce spring, whereas distant
 * jumps (> 2 pages) use a clean fade-scale snap and incoming spring settle to avoid dragging
 * numerous intermediate screens across the viewport.
 */
fun shouldUseDistantJumpTransition(currentPage: Int, targetPage: Int): Boolean {
    return abs(targetPage - currentPage) > DeskPageMotionDefaults.DISTANT_JUMP_THRESHOLD
}
