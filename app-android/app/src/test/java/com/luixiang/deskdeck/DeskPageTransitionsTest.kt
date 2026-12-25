package com.luixiang.deskdeck

import androidx.compose.animation.core.Spring
import com.luixiang.deskdeck.ui.components.DeskModalMotionDefaults
import com.luixiang.deskdeck.ui.components.DeskPageMotionDefaults
import com.luixiang.deskdeck.ui.components.computeModalEntranceTransform
import com.luixiang.deskdeck.ui.components.computePageTransitionTransform
import com.luixiang.deskdeck.ui.components.shouldUseDistantJumpTransition
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DeskPageTransitionsTest {

    @Test
    fun computePageTransitionTransform_centeredPage_isFullScaleAndOpaque() {
        val result = computePageTransitionTransform(offsetDistance = 0f, motionEnabled = true)
        assertEquals(1f, result.scale, 0.0001f)
        assertEquals(1f, result.alpha, 0.0001f)
    }

    @Test
    fun computePageTransitionTransform_adjacentOrBeyondPages_clampsToSubtleDepthBounds() {
        val rightAdjacent = computePageTransitionTransform(offsetDistance = 1f, motionEnabled = true)
        val leftAdjacent = computePageTransitionTransform(offsetDistance = -1f, motionEnabled = true)
        val farOffscreen = computePageTransitionTransform(offsetDistance = 3.2f, motionEnabled = true)

        assertEquals(DeskPageMotionDefaults.MIN_PAGE_SCALE, rightAdjacent.scale, 0.0001f)
        assertEquals(DeskPageMotionDefaults.MIN_PAGE_ALPHA, rightAdjacent.alpha, 0.0001f)
        assertEquals(rightAdjacent, leftAdjacent)
        assertEquals(rightAdjacent, farOffscreen)
    }

    @Test
    fun computePageTransitionTransform_midpoint_interpolatesSymmetrically() {
        val posMid = computePageTransitionTransform(offsetDistance = 0.5f, motionEnabled = true)
        val negMid = computePageTransitionTransform(offsetDistance = -0.5f, motionEnabled = true)

        assertEquals(0.9825f, posMid.scale, 0.0001f)
        assertEquals(0.86f, posMid.alpha, 0.0001f)
        assertEquals(posMid, negMid)
    }

    @Test
    fun computePageTransitionTransform_reducedMotion_staysNeutral() {
        val offCenter = computePageTransitionTransform(offsetDistance = 0.75f, motionEnabled = false)
        assertEquals(1f, offCenter.scale, 0.0001f)
        assertEquals(1f, offCenter.alpha, 0.0001f)
    }

    @Test
    fun shouldUseDistantJumpTransition_branchesAtTwoPageThreshold() {
        assertFalse(shouldUseDistantJumpTransition(currentPage = 0, targetPage = 0))
        assertFalse(shouldUseDistantJumpTransition(currentPage = 0, targetPage = 1))
        assertFalse(shouldUseDistantJumpTransition(currentPage = 4, targetPage = 2))
        assertTrue(shouldUseDistantJumpTransition(currentPage = 0, targetPage = 3))
        assertTrue(shouldUseDistantJumpTransition(currentPage = 13, targetPage = 0))
    }

    @Test
    fun silkySpringSpec_usesNoBouncyCriticallyDampedSpring() {
        val spec = DeskPageMotionDefaults.silkySpringSpec()
        assertEquals(Spring.DampingRatioNoBouncy, spec.dampingRatio, 0.0001f)
        assertEquals(DeskPageMotionDefaults.PAGE_SPRING_STIFFNESS, spec.stiffness, 0.0001f)
    }

    @Test
    fun computeModalEntranceTransform_interpolatesScaleOpacityAndLift() {
        val start = computeModalEntranceTransform(progress = 0f, motionEnabled = true)
        val mid = computeModalEntranceTransform(progress = 0.5f, motionEnabled = true)
        val settled = computeModalEntranceTransform(progress = 1f, motionEnabled = true)

        assertEquals(DeskModalMotionDefaults.ENTRANCE_START_SCALE, start.scale, 0.0001f)
        assertEquals(0f, start.alpha, 0.0001f)
        assertEquals(DeskModalMotionDefaults.ENTRANCE_OFFSET_DP, start.translationYOffsetDp, 0.0001f)

        assertEquals(0.965f, mid.scale, 0.0001f)
        assertEquals(0.5f, mid.alpha, 0.0001f)
        assertEquals(5f, mid.translationYOffsetDp, 0.0001f)

        assertEquals(1f, settled.scale, 0.0001f)
        assertEquals(1f, settled.alpha, 0.0001f)
        assertEquals(0f, settled.translationYOffsetDp, 0.0001f)
    }

    @Test
    fun computeModalEntranceTransform_reducedMotion_isImmediatelySettled() {
        val disabled = computeModalEntranceTransform(progress = 0f, motionEnabled = false)
        assertEquals(1f, disabled.scale, 0.0001f)
        assertEquals(1f, disabled.alpha, 0.0001f)
        assertEquals(0f, disabled.translationYOffsetDp, 0.0001f)
    }
}
