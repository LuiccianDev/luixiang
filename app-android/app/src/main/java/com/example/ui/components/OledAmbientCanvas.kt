package com.example.ui.components

import android.provider.Settings
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.platform.LocalContext
import com.example.ui.theme.DarkDeskBg
import com.example.ui.theme.LightAmbientMidBlend
import com.example.ui.theme.LightAmbientPeach
import com.example.ui.theme.LightAmbientPeachSoft
import com.example.ui.theme.LightAmbientViolet
import com.example.ui.theme.LightAmbientVioletSoft
import com.example.ui.theme.LightDeskBg
import com.example.ui.theme.OledAmbientMidBlend
import com.example.ui.theme.OledAmbientPeach
import com.example.ui.theme.OledAmbientPeachDeep
import com.example.ui.theme.OledAmbientViolet
import com.example.ui.theme.OledAmbientVioletDeep
import kotlinx.coroutines.isActive
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private const val AURORA_CYCLE_DURATION_MS = 20_000f
private const val TWO_PI = (2.0 * PI).toFloat()

/**
 * Living GPU-accelerated multi-lobe duotone backdrop with slow, meditative floating aurora drift.
 *
 * - Runs a frame clock ONLY when [motionEnabled] is true, [isPaused] is false (no modal blur
 *   or backgrounded lifecycle), and Android system animations are not disabled.
 * - Passes the phase via a draw-phase lambda reading a [mutableFloatStateOf] so Compose never
 *   recomposes on animation frames and GPU gradient shaders remain cached inside [drawWithCache].
 */
fun Modifier.livingAmbientDuotoneBackground(
    isDark: Boolean = true,
    motionEnabled: Boolean = true,
    isPaused: Boolean = false
): Modifier = composed {
    val context = LocalContext.current
    val systemAnimationsEnabled = remember(context) {
        runCatching {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f
            ) > 0f
        }.getOrDefault(true)
    }

    val shouldTick = motionEnabled && systemAnimationsEnabled && !isPaused
    var phase by remember { mutableFloatStateOf(0f) }

    LaunchedEffect(motionEnabled, systemAnimationsEnabled) {
        if (!motionEnabled || !systemAnimationsEnabled) {
            phase = 0f
        }
    }

    LaunchedEffect(shouldTick) {
        if (!shouldTick) return@LaunchedEffect
        var lastNanos = 0L
        while (isActive) {
            withFrameNanos { nowNanos ->
                if (lastNanos != 0L) {
                    val deltaMs = ((nowNanos - lastNanos) / 1_000_000f).coerceIn(0f, 100f)
                    phase = (phase + (deltaMs / AURORA_CYCLE_DURATION_MS) * TWO_PI) % TWO_PI
                }
                lastNanos = nowNanos
            }
        }
    }

    val phaseProvider = remember { { phase } }

    this.oledAmbientDuotoneBackground(
        isDark = isDark,
        motionPhaseProvider = phaseProvider
    )
}

/**
 * GPU-friendly multi-lobe duotone ambient mesh rendered in the upper atmospheric band while
 * feathering seamlessly into pure OLED Black (#000000) in Dark Mode or Warm Ivory (#F7F6F2)
 * in Light Mode for crisp lower-viewport legibility.
 *
 * Uses [drawWithCache] so radial gradient shaders are allocated only on size/theme changes,
 * while smooth floating aurora motion is applied purely via GPU canvas transforms during draw.
 */
fun Modifier.oledAmbientDuotoneBackground(
    isDark: Boolean = true,
    motionPhaseProvider: () -> Float = { 0f }
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val isLandscape = w > h
    val auraBandHeight = if (isLandscape) h * 0.62f else h * 0.50f
    val baseBg = if (isDark) DarkDeskBg else LightDeskBg

    // Lobe 1: Rich indigo-violet (dark) or vibrant iris-violet (light) anchored upper-left
    val violetCenter = Offset(x = w * 0.16f, y = auraBandHeight * 0.16f)
    val violetRadius = (w * 0.88f).coerceAtLeast(auraBandHeight * 1.18f)
    val violetBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientViolet.copy(alpha = 0.84f),
                0.42f to OledAmbientVioletDeep.copy(alpha = 0.46f),
                0.80f to OledAmbientVioletDeep.copy(alpha = 0.12f),
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientViolet.copy(alpha = 0.62f),
                0.44f to LightAmbientVioletSoft.copy(alpha = 0.34f),
                0.82f to LightAmbientVioletSoft.copy(alpha = 0.08f),
                1.00f to Color.Transparent
            )
        },
        center = violetCenter,
        radius = violetRadius
    )

    // Lobe 2: Radiant warm coral-peach anchored upper-right
    val peachCenter = Offset(x = w * 0.88f, y = auraBandHeight * 0.20f)
    val peachRadius = (w * 0.82f).coerceAtLeast(auraBandHeight * 1.12f)
    val peachBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientPeach.copy(alpha = 0.74f),
                0.40f to OledAmbientPeachDeep.copy(alpha = 0.38f),
                0.78f to OledAmbientPeachDeep.copy(alpha = 0.10f),
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientPeach.copy(alpha = 0.64f),
                0.44f to LightAmbientPeachSoft.copy(alpha = 0.34f),
                0.80f to LightAmbientPeachSoft.copy(alpha = 0.08f),
                1.00f to Color.Transparent
            )
        },
        center = peachCenter,
        radius = peachRadius
    )

    // Lobe 3: Luminous plum-rose / orchid bridge connecting violet and peach across upper center
    val bridgeCenter = Offset(x = w * 0.52f, y = auraBandHeight * 0.10f)
    val bridgeRadius = (w * 0.72f).coerceAtLeast(auraBandHeight * 0.96f)
    val bridgeBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientMidBlend.copy(alpha = 0.48f),
                0.55f to OledAmbientVioletDeep.copy(alpha = 0.20f),
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientMidBlend.copy(alpha = 0.42f),
                0.58f to LightAmbientVioletSoft.copy(alpha = 0.16f),
                1.00f to Color.Transparent
            )
        },
        center = bridgeCenter,
        radius = bridgeRadius
    )

    // Vertical feather scrim ensuring clean base canvas across the lower half for razor-sharp reading
    val featherScrim = Brush.verticalGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to Color.Transparent,
                0.26f to Color.Transparent,
                0.44f to baseBg.copy(alpha = 0.76f),
                0.56f to baseBg,
                1.00f to baseBg
            )
        } else {
            arrayOf(
                0.00f to Color.Transparent,
                0.28f to Color.Transparent,
                0.46f to baseBg.copy(alpha = 0.78f),
                0.58f to baseBg,
                1.00f to baseBg
            )
        },
        startY = 0f,
        endY = h
    )

    // Generous bleed bounds so GPU-translated radial shaders never clip an edge
    val padX = w * 0.22f
    val padY = auraBandHeight * 0.24f
    val bleedTopLeft = Offset(-padX, -padY)
    val bleedSize = Size(w + padX * 2f, h + padY * 2f)

    onDrawBehind {
        val phase = motionPhaseProvider()
        val hasMotion = phase != 0f

        drawRect(color = baseBg)

        if (!hasMotion) {
            drawRect(brush = violetBrush)
            drawRect(brush = peachBrush)
            drawRect(brush = bridgeBrush)
        } else {
            val sinT = sin(phase)
            val cosT = cos(phase)

            // Smooth slow orbital drift for upper-left violet lobe
            val vDx = sinT * w * 0.12f
            val vDy = cosT * auraBandHeight * 0.13f
            val vScale = 1f + 0.06f * sin(phase + 0.6f)
            withTransform({
                translate(left = vDx, top = vDy)
                scale(scaleX = vScale, scaleY = vScale, pivot = violetCenter)
            }) {
                drawRect(brush = violetBrush, topLeft = bleedTopLeft, size = bleedSize)
            }

            // Counter-phase organic drift for upper-right warm peach lobe
            val pDx = cos(phase + 1.1f) * w * 0.13f
            val pDy = sin(phase + 0.8f) * auraBandHeight * 0.12f
            val pScale = 1f + 0.06f * cos(phase - 0.4f)
            withTransform({
                translate(left = pDx, top = pDy)
                scale(scaleX = pScale, scaleY = pScale, pivot = peachCenter)
            }) {
                drawRect(brush = peachBrush, topLeft = bleedTopLeft, size = bleedSize)
            }

            // Graceful figure-eight sway for center orchid-rose bridge lobe
            val bDx = sin(phase + 2.2f) * w * 0.15f
            val bDy = cos(phase * 2f) * auraBandHeight * 0.08f
            val bScale = 1f + 0.08f * sin(phase + 1.7f)
            withTransform({
                translate(left = bDx, top = bDy)
                scale(scaleX = bScale, scaleY = bScale, pivot = bridgeCenter)
            }) {
                drawRect(brush = bridgeBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
        }

        drawRect(brush = featherScrim)
    }
}
