package com.luixiang.deskdeck.ui.components

import android.graphics.RuntimeShader
import android.os.Build
import android.provider.Settings
import androidx.annotation.RequiresApi
import androidx.compose.foundation.gestures.awaitEachGesture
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
import androidx.compose.ui.graphics.ShaderBrush
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import com.luixiang.deskdeck.ui.theme.DarkDeskBg
import com.luixiang.deskdeck.ui.theme.LightAmbientMidBlend
import com.luixiang.deskdeck.ui.theme.LightAmbientPeach
import com.luixiang.deskdeck.ui.theme.LightAmbientPeachSoft
import com.luixiang.deskdeck.ui.theme.LightAmbientViolet
import com.luixiang.deskdeck.ui.theme.LightAmbientVioletSoft
import com.luixiang.deskdeck.ui.theme.LightDeskBg
import com.luixiang.deskdeck.ui.theme.OledAmbientMidBlend
import com.luixiang.deskdeck.ui.theme.OledAmbientPeach
import com.luixiang.deskdeck.ui.theme.OledAmbientPeachDeep
import com.luixiang.deskdeck.ui.theme.OledAmbientViolet
import com.luixiang.deskdeck.ui.theme.OledAmbientVioletDeep
import kotlinx.coroutines.isActive
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private const val AURORA_CYCLE_DURATION_MS = 20_000f
private const val TWO_PI = (2.0 * PI).toFloat()

/**
 * Clean, ultra-smooth native GPU mesh shader (AGSL — Android API 33+).
 *
 * Design principles:
 * - Zero sinusoidal wave ridges, zero stripe ribbons, zero abrupt horizontal cutoff masks.
 * - Uses normalized weighted Gaussian pigment blending so Light Mode can mathematically NEVER
 *   darken toward gray/black, and Dark Mode preserves vivid chromatic purity fading deeply into #000000.
 * - Adapts anchor geometry cleanly between Portrait (vertical) and Landscape (horizontal) with
 *   aspect-compensated isotropic distances so gradients stay plush and balanced in both orientations.
 * - Very gentle, calm anchor drift + harmonic color breathing creates an effortless living glow.
 */
private const val MESH_AURORA_AGSL_SRC = """
uniform float2 uResolution;
uniform float uTime;
uniform float uIsDark;
uniform float uIsLandscape;
uniform float2 uPointer;
uniform float uPointerInfluence;

float hash21(float2 p) {
    return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453);
}

float softPlume(float2 uv, float2 center, float2 radius, float aspect) {
    float2 d = (uv - center) / radius;
    // Gentle aspect compensation keeps lobes round and smooth in both 9:20 and 20:9
    d.x *= mix(1.0, aspect, 0.34);
    return exp(-dot(d, d) * 1.18);
}

half4 main(float2 fragCoord) {
    float2 res = max(uResolution, float2(1.0, 1.0));
    float2 uv = fragCoord / res;
    float aspect = clamp(res.x / res.y, 0.45, 2.5);
    float t = uTime;

    // Gentle orbital anchor drift (NO harsh waves or warping ripples)
    float2 drift0 = float2(0.055 * sin(t * 0.24), 0.045 * cos(t * 0.20));
    float2 drift1 = float2(0.060 * cos(t * 0.19 + 1.2), 0.040 * sin(t * 0.22 + 0.5));
    float2 drift2 = float2(0.055 * sin(t * 0.21 + 2.4), 0.045 * cos(t * 0.18 + 1.9));
    float2 drift3 = float2(0.045 * cos(t * 0.17 + 3.6), 0.040 * sin(t * 0.23 + 2.8));

    // Breath smoothly without distorting shape
    float b0 = 1.0 + 0.06 * sin(t * 0.28);
    float b1 = 1.0 + 0.06 * cos(t * 0.25 + 1.3);
    float b2 = 1.0 + 0.06 * sin(t * 0.22 + 2.7);
    float b3 = 1.0 + 0.05 * cos(t * 0.26 + 4.1);

    // Orientation-aware diagonal placement: deeply feathered perimeter glow, zero horizontal cut
    float2 a0 = mix(float2(0.06, 0.04), float2(0.05, 0.10), uIsLandscape) + drift0; // Top-left Rose
    float2 a1 = mix(float2(0.56, 0.06), float2(0.46, -0.04), uIsLandscape) + drift1; // Upper Iris-Violet
    float2 a2 = mix(float2(0.98, 0.24), float2(0.95, 0.16), uIsLandscape) + drift2; // Upper-right Sky/Cyan
    float2 a3 = mix(float2(0.18, 0.56), float2(0.84, 0.88), uIsLandscape) + drift3; // Soft opposing Accent

    float2 r0 = mix(float2(0.66, 0.44), float2(0.62, 0.62), uIsLandscape) * b0;
    float2 r1 = mix(float2(0.72, 0.42), float2(0.70, 0.58), uIsLandscape) * b1;
    float2 r2 = mix(float2(0.68, 0.48), float2(0.66, 0.64), uIsLandscape) * b2;
    float2 r3 = mix(float2(0.58, 0.36), float2(0.54, 0.52), uIsLandscape) * b3;

    float w0 = softPlume(uv, a0, r0, aspect);
    float w1 = softPlume(uv, a1, r1, aspect) * 0.92;
    float w2 = softPlume(uv, a2, r2, aspect) * 0.96;
    float w3 = softPlume(uv, a3, r3, aspect) * mix(0.44, 0.52, uIsLandscape);

    // Subtle smooth color evolution (pure harmonic crossfade)
    float breath = 0.5 + 0.5 * sin(t * 0.22);

    // Subtle non-blocking pointer warmth
    float2 dPtr = float2((uv.x - uPointer.x) * aspect, uv.y - uPointer.y);
    float ptrGlow = exp(-dot(dPtr, dPtr) * 4.5) * uPointerInfluence * 0.26;

    // Anti-banding micro dither
    float dither = (hash21(fragCoord) - 0.5) / 255.0;

    float wSum = w0 + w1 + w2 + w3;
    float invSum = 1.0 / max(wSum, 0.0001);

    if (uIsDark > 0.5) {
        // Dark OLED: bright luminous blush-rose pearl top diffusing smoothly down into pure #000000.
        // Delicate almost-rosy ivory (#FDF0F3 / #F9E0E7 / #F4D5DE), zero dark red or green.
        float3 col0 = mix(float3(0.992, 0.941, 0.953), float3(0.996, 0.957, 0.969), breath * 0.35); // Blush pearl (#FDF0F3)
        float3 col1 = float3(0.976, 0.878, 0.906); // Soft petal blush (#F9E0E7)
        float3 col2 = float3(0.957, 0.835, 0.871); // Delicate rose mist (#F4D5DE)
        float3 col3 = float3(0.812, 0.647, 0.698); // Warm dusty rose fade (#CFA5B2)

        float3 pigment = (col0 * w0 + col1 * w1 + col2 * w2 + col3 * w3) * invSum;

        // Luminous blush-pearl bloom at top smoothly diffusing downward into #000000 OLED
        float verticalFade = mix(
            1.0 - smoothstep(0.08, 0.66, uv.y),
            1.0 - smoothstep(0.08, 0.78, uv.y),
            uIsLandscape
        );
        float topGlow = pow(clamp(1.0 - uv.y, 0.0, 1.0), mix(1.95, 1.75, uIsLandscape));
        float meshLift = (1.0 - exp(-wSum * 0.85)) * 0.24;
        float strength = clamp(topGlow * 0.78 + verticalFade * meshLift + ptrGlow * 0.22, 0.0, 0.88);

        float3 col = pigment * strength;
        col = clamp(col + dither, 0.0, 1.0);
        return half4(col, 1.0);
    } else {
        // Light Editorial Ivory: pure #F4F2EE blended strictly with vivid colors sampled
        // directly from the Luixiang icon & cover (blush-rose #CF5C69, petal pink hair,
        // botanical sage-emerald iris #87A863, and warm cream #DFDEDA).
        float3 baseIvory = float3(0.957, 0.949, 0.933); // #F4F2EE

        float3 col0 = mix(float3(0.910, 0.416, 0.498), float3(0.941, 0.490, 0.576), breath * 0.35); // Vivid blush-rose
        float3 col1 = mix(float3(0.969, 0.588, 0.702), float3(0.980, 0.655, 0.753), breath * 0.30); // Petal hair pink
        float3 col2 = mix(float3(0.549, 0.765, 0.439), float3(0.620, 0.808, 0.514), (1.0 - breath) * 0.35); // Iris sage-emerald
        float3 col3 = float3(0.949, 0.875, 0.808); // Warm cream-peach

        float3 pigment = (col0 * w0 + col1 * w1 + col2 * w2 + col3 * w3) * invSum;

        // Smooth long exponential blend into crisp alabaster-ivory (zero gray/black drop)
        float coverage = 1.0 - exp(-wSum * 0.92);
        float blend = clamp(coverage * 0.54 + ptrGlow * 0.22, 0.0, 0.62);

        float3 col = mix(baseIvory, pigment, blend);
        col = clamp(col + dither, 0.0, 1.0);
        return half4(col, 1.0);
    }
}
"""

private class AuroraTouchState {
    var targetX = 0.5f
    var targetY = 0.16f
    var targetInfluence = 0f
    var x = 0.5f
    var y = 0.16f
    var influence = 0f
}

/**
 * Living GPU-accelerated smooth mesh gradient backdrop.
 *
 * - On Android 13+ (API 33+), runs a clean native AGSL fragment shader ([RuntimeShader]) with
 *   normalized Gaussian pigment blending, zero wave ridges, zero dark blotches in Light Mode,
 *   vivid color contrast fading deeply into #000000 OLED in Dark Mode, and orientation-aware
 *   geometry for both Portrait and Landscape.
 * - On Android 7–12 (API 24–32) and JVM/Compose previews, renders a matching ultra-feathered
 *   diagonal multi-lobe radial mesh with zero horizontal scrim cutoff.
 * - Pauses automatically when [motionEnabled] is false, [isPaused] is true, or system animations
 *   are disabled. Never recomposes on animation frames.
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
    var timeSec by remember { mutableFloatStateOf(0f) }
    val touchState = remember { AuroraTouchState() }

    LaunchedEffect(motionEnabled, systemAnimationsEnabled) {
        if (!motionEnabled || !systemAnimationsEnabled) {
            timeSec = 0f
            touchState.targetInfluence = 0f
            touchState.influence = 0f
        }
    }

    LaunchedEffect(shouldTick) {
        if (!shouldTick) return@LaunchedEffect
        var lastNanos = 0L
        while (isActive) {
            withFrameNanos { nowNanos ->
                if (lastNanos != 0L) {
                    val deltaSec = ((nowNanos - lastNanos) / 1_000_000_000f).coerceIn(0f, 0.1f)
                    timeSec = (timeSec + deltaSec) % 600f
                    val follow = (deltaSec * 6.0f).coerceIn(0f, 1f)
                    touchState.x += (touchState.targetX - touchState.x) * follow
                    touchState.y += (touchState.targetY - touchState.y) * follow
                    touchState.influence += (touchState.targetInfluence - touchState.influence) * (deltaSec * 3.5f).coerceIn(0f, 1f)
                    touchState.targetInfluence = (touchState.targetInfluence - deltaSec * 0.45f).coerceAtLeast(0f)
                }
                lastNanos = nowNanos
            }
        }
    }

    val phaseProvider = remember { { (timeSec / (AURORA_CYCLE_DURATION_MS / 1000f)) * TWO_PI } }
    val timeProvider = remember { { timeSec } }

    this
        .pointerInput(motionEnabled, systemAnimationsEnabled) {
            if (!motionEnabled || !systemAnimationsEnabled) return@pointerInput
            awaitEachGesture {
                while (true) {
                    val event = awaitPointerEvent(PointerEventPass.Initial)
                    val change = event.changes.firstOrNull() ?: break
                    if (size.width > 0 && size.height > 0) {
                        touchState.targetX = (change.position.x / size.width.toFloat()).coerceIn(0f, 1f)
                        touchState.targetY = (change.position.y / size.height.toFloat()).coerceIn(0f, 1f)
                        touchState.targetInfluence = if (change.pressed) 0.85f else 0f
                    }
                    if (!event.changes.any { it.pressed }) break
                }
            }
        }
        .then(
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                Modifier.agslSmoothMeshBackground(
                    isDark = isDark,
                    timeProvider = timeProvider,
                    touchState = touchState
                )
            } else {
                Modifier.oledAmbientDuotoneBackground(
                    isDark = isDark,
                    motionPhaseProvider = phaseProvider
                )
            }
        )
}

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
private fun Modifier.agslSmoothMeshBackground(
    isDark: Boolean,
    timeProvider: () -> Float,
    touchState: AuroraTouchState
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val isLandscape = if (w > h) 1f else 0f

    val shaderBundle = runCatching {
        val shader = RuntimeShader(MESH_AURORA_AGSL_SRC)
        shader.setFloatUniform("uResolution", w, h)
        shader.setFloatUniform("uIsDark", if (isDark) 1f else 0f)
        shader.setFloatUniform("uIsLandscape", isLandscape)
        shader to ShaderBrush(shader)
    }.getOrNull()

    if (shaderBundle == null) {
        val baseBg = if (isDark) DarkDeskBg else LightDeskBg
        onDrawBehind {
            drawRect(color = baseBg)
        }
    } else {
        val (shader, brush) = shaderBundle
        onDrawBehind {
            shader.setFloatUniform("uTime", timeProvider())
            shader.setFloatUniform("uPointer", touchState.x, touchState.y)
            shader.setFloatUniform("uPointerInfluence", touchState.influence)
            drawRect(brush = brush)
        }
    }
}

/**
 * Fallback ultra-feathered diagonal radial mesh rendered on API 24–32 and Compose Previews
 * when AGSL [RuntimeShader] is unavailable. Zero horizontal scrim cutoff, crisp vibrant tones.
 */
fun Modifier.oledAmbientDuotoneBackground(
    isDark: Boolean = true,
    motionPhaseProvider: () -> Float = { 0f }
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val maxDim = w.coerceAtLeast(h)
    val isLandscape = w > h
    val baseBg = if (isDark) DarkDeskBg else LightDeskBg

    val roseCenter = if (isLandscape) Offset(w * 0.08f, h * 0.14f) else Offset(w * 0.10f, h * 0.08f)
    val roseRadius = maxDim * if (isLandscape) 0.72f else 0.74f
    val roseBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientViolet.copy(alpha = 0.48f),
                0.42f to OledAmbientVioletDeep.copy(alpha = 0.22f),
                0.80f to Color.Transparent,
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientViolet.copy(alpha = 0.56f),
                0.44f to LightAmbientVioletSoft.copy(alpha = 0.30f),
                0.82f to Color.Transparent,
                1.00f to Color.Transparent
            )
        },
        center = roseCenter,
        radius = roseRadius
    )

    val irisCenter = if (isLandscape) Offset(w * 0.48f, h * 0.02f) else Offset(w * 0.56f, h * 0.06f)
    val irisRadius = maxDim * if (isLandscape) 0.68f else 0.70f
    val irisBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientMidBlend.copy(alpha = 0.44f),
                0.46f to OledAmbientMidBlend.copy(alpha = 0.16f),
                0.86f to Color.Transparent,
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientMidBlend.copy(alpha = 0.50f),
                0.48f to LightAmbientMidBlend.copy(alpha = 0.20f),
                0.86f to Color.Transparent,
                1.00f to Color.Transparent
            )
        },
        center = irisCenter,
        radius = irisRadius
    )

    val cyanCenter = if (isLandscape) Offset(w * 0.94f, h * 0.20f) else Offset(w * 0.96f, h * 0.22f)
    val cyanRadius = maxDim * if (isLandscape) 0.70f else 0.72f
    val cyanBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientPeach.copy(alpha = 0.38f),
                0.44f to OledAmbientPeachDeep.copy(alpha = 0.16f),
                0.82f to Color.Transparent,
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientPeach.copy(alpha = 0.46f),
                0.46f to LightAmbientPeachSoft.copy(alpha = 0.24f),
                0.84f to Color.Transparent,
                1.00f to Color.Transparent
            )
        },
        center = cyanCenter,
        radius = cyanRadius
    )

    val padX = w * 0.18f
    val padY = h * 0.18f
    val bleedTopLeft = Offset(-padX, -padY)
    val bleedSize = Size(w + padX * 2f, h + padY * 2f)

    val darkTopSheen = Brush.verticalGradient(
        colorStops = arrayOf(
            0.00f to OledAmbientViolet.copy(alpha = 0.82f),
            0.16f to OledAmbientMidBlend.copy(alpha = 0.56f),
            0.36f to OledAmbientPeachDeep.copy(alpha = 0.22f),
            0.60f to Color.Transparent,
            1.00f to Color.Transparent
        ),
        startY = 0f,
        endY = h
    )

    onDrawBehind {
        val phase = motionPhaseProvider()
        drawRect(color = baseBg)
        if (isDark) {
            drawRect(brush = darkTopSheen)
        }
        if (phase == 0f) {
            drawRect(brush = roseBrush)
            drawRect(brush = irisBrush)
            drawRect(brush = cyanBrush)
        } else {
            withTransform({
                translate(left = sin(phase) * w * 0.05f, top = cos(phase) * h * 0.04f)
            }) {
                drawRect(brush = roseBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
            withTransform({
                translate(left = cos(phase + 1.1f) * w * 0.05f, top = sin(phase + 0.8f) * h * 0.04f)
            }) {
                drawRect(brush = irisBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
            withTransform({
                translate(left = sin(phase + 2.2f) * w * 0.05f, top = cos(phase + 1.6f) * h * 0.04f)
            }) {
                drawRect(brush = cyanBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
        }
    }
}
