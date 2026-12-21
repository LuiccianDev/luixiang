package com.example.ui.components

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

private const val AURORA_CYCLE_DURATION_MS = 14_000f
private const val TWO_PI = (2.0 * PI).toFloat()

/**
 * Native GPU fragment shader (AGSL — Android's equivalent to WebGL 2 GLSL shaders)
 * ported from Luixiang Desktop's domain-warped silk mist shader (`src/engine/ambient.ts`).
 *
 * Renders 5 anisotropic Gaussian plumes woven through a double-pass trigonometric flow-field
 * warp with analytical chromatic dispersion, tactile touch warmth, pearlescent moonlight highlight,
 * smooth filmic rolloff, and micro-dithering so there is ZERO banding or hard blob contour.
 */
private const val MESH_AURORA_AGSL_SRC = """
uniform float2 uResolution;
uniform float uTime;
uniform float uBandHeight;
uniform float uIsDark;
uniform float2 uPointer;
uniform float uPointerInfluence;

float hash21(float2 p) {
    return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453);
}

float plumeGlow(float2 p, float2 center, float2 radius, float aspect) {
    float2 d = (p - center) / radius;
    d.x *= mix(1.0, aspect * 0.78, 0.28);
    return exp(-dot(d, d) * 1.48);
}

float3 sampleSilkMesh(float2 uv, float t, float aspect) {
    // Two-pass organic domain warp creates gracefully flowing liquid-silk ribbons
    float2 w1 = float2(
        0.132 * sin(uv.y * 4.4 - t * 0.96) + 0.082 * cos(uv.x * 3.6 + t * 0.74),
        0.098 * cos(uv.x * 4.0 + t * 0.80) + 0.068 * sin(uv.y * 3.2 - t * 0.68)
    );
    float2 p = uv + w1;
    float2 w2 = float2(
        0.068 * cos(p.y * 6.8 + p.x * 2.5 + t * 1.18),
        0.052 * sin(p.x * 6.0 - p.y * 2.3 - t * 0.92)
    );
    p += w2;

    // 5 wandering multi-chromatic mesh anchors sweeping smoothly across the upper horizon
    float2 c0 = float2(0.16 + 0.16 * sin(t * 0.64 + 0.4), 0.18 + 0.09 * cos(t * 0.54 + 0.9));
    float2 c1 = float2(0.48 + 0.18 * cos(t * 0.52 + 1.7), 0.08 + 0.08 * sin(t * 0.62 + 0.2));
    float2 c2 = float2(0.84 + 0.15 * sin(t * 0.58 - 1.2), 0.20 + 0.10 * cos(t * 0.48 - 0.5));
    float2 c3 = float2(0.64 + 0.15 * cos(t * 0.68 + 2.5), 0.34 + 0.09 * sin(t * 0.46 + 1.4));
    float2 c4 = float2(0.30 + 0.15 * sin(t * 0.50 + 3.1), 0.38 + 0.08 * cos(t * 0.56 - 1.9));

    // Gentle breathing radii so plumes expand and fold softly like drifting silk
    float b0 = 1.0 + 0.14 * sin(t * 0.72 + 0.3);
    float b1 = 1.0 + 0.12 * cos(t * 0.60 + 1.4);
    float b2 = 1.0 + 0.15 * sin(t * 0.66 - 0.8);
    float b3 = 1.0 + 0.13 * cos(t * 0.58 + 2.2);
    float b4 = 1.0 + 0.14 * sin(t * 0.54 - 1.6);

    float g0 = plumeGlow(p, c0, float2(0.46, 0.42) * b0, aspect);
    float g1 = plumeGlow(p, c1, float2(0.56, 0.40) * b1, aspect);
    float g2 = plumeGlow(p, c2, float2(0.46, 0.42) * b2, aspect);
    float g3 = plumeGlow(p, c3, float2(0.45, 0.38) * b3, aspect);
    float g4 = plumeGlow(p, c4, float2(0.46, 0.38) * b4, aspect);

    // Dual intersecting silk ribbon sheen echoing Luixiang Desktop WebGL glass refraction
    float ribbon1 = 0.5 + 0.5 * sin(p.x * 5.6 + p.y * 3.0 - t * 1.42);
    float ribbon2 = 0.5 + 0.5 * cos(p.x * 4.2 - p.y * 3.8 + t * 1.12);
    float ribbonMask = exp(-max(0.0, p.y - 0.10) * 1.95);
    float ribbonBand = (smoothstep(0.18, 0.94, ribbon1) * 0.62 + smoothstep(0.28, 0.96, ribbon2) * 0.38) * ribbonMask;

    // Subtle harmonic color breathing between rose, iris, and sky-cyan
    float breath = 0.5 + 0.5 * sin(t * 0.42);

    if (uIsDark > 0.5) {
        // Dark OLED: pearlescent near-white moonlight woven with vibrant blush rose, iris & glacial cyan
        float3 col0 = mix(float3(1.00, 0.60, 0.78), float3(0.95, 0.58, 0.92), breath * 0.42);
        float3 col1 = float3(0.97, 0.95, 1.00); // Luminous pearl moonlight
        float3 col2 = mix(float3(0.52, 0.89, 1.00), float3(0.58, 0.72, 1.00), (1.0 - breath) * 0.36);
        float3 col3 = mix(float3(0.68, 0.58, 1.00), float3(1.00, 0.66, 0.84), breath * 0.32);
        float3 col4 = float3(1.00, 0.76, 0.88);

        float3 mesh = col0 * (g0 * 0.60)
                    + col1 * (g1 * 0.64)
                    + col2 * (g2 * 0.54)
                    + col3 * (g3 * 0.46)
                    + col4 * (g4 * 0.38);
        mesh += mix(float3(0.96, 0.94, 1.00), float3(0.90, 0.97, 1.00), ribbon2) * (ribbonBand * 0.28);
        return mesh;
    } else {
        // Light Editorial Ivory: bright colorful silk wash with crisp alabaster-pearl lift
        float3 col0 = mix(float3(0.98, 0.56, 0.75), float3(0.92, 0.58, 0.90), breath * 0.36);
        float3 col1 = float3(1.00, 1.00, 1.00); // Crisp pearl white sheen
        float3 col2 = mix(float3(0.46, 0.84, 0.97), float3(0.58, 0.74, 0.99), (1.0 - breath) * 0.34);
        float3 col3 = float3(0.66, 0.58, 0.99); // Airy periwinkle-violet
        float3 col4 = float3(0.99, 0.72, 0.64); // Soft warm peach-blush

        float3 mesh = col0 * (g0 * 0.48)
                    + col1 * (g1 * 0.34)
                    + col2 * (g2 * 0.44)
                    + col3 * (g3 * 0.40)
                    + col4 * (g4 * 0.32);
        mesh += float3(1.00, 0.99, 1.00) * (ribbonBand * 0.18);
        return mesh;
    }
}

half4 main(float2 fragCoord) {
    float2 res = max(uResolution, float2(1.0, 1.0));
    float2 uv = fragCoord / res;
    float aspect = clamp(res.x / res.y, 0.45, 2.5);
    float band = max(uBandHeight, 0.25);

    // Normalized coordinate across the upper atmospheric band (0 at top, 1 at bottom of band)
    float bandY = uv.y / band;
    float vertMask = 1.0 - smoothstep(0.18, 1.0, bandY);
    vertMask = vertMask * vertMask * (3.0 - 2.0 * vertMask);

    float2 sampleUv = float2(uv.x, bandY);
    float3 cCenter = sampleSilkMesh(sampleUv, uTime, aspect);

    // Subtle analytical chromatic dispersion along flowing silk edges (zero extra texture fetch cost)
    float2 dir = uv - float2(0.5, 0.18);
    float spread = clamp(length(dir) * 1.4, 0.0, 1.0);
    float chroma = dot(dir, float2(0.72, 0.28)) * spread * 0.22;
    float3 mist = max(float3(0.0), cCenter + cCenter * float3(chroma, 0.0, -chroma));

    // Gentle non-blocking touch warmth so dragging/tapping across the screen breathes through the silk
    float2 dPtr = float2((uv.x - uPointer.x) * aspect, uv.y - uPointer.y);
    float ptrGlow = exp(-dot(dPtr, dPtr) * 8.5) * uPointerInfluence;
    float3 ptrColor = (uIsDark > 0.5)
        ? float3(0.96, 0.96, 1.00)
        : float3(1.00, 0.88, 0.94);
    mist += ptrColor * (ptrGlow * 0.24);

    // Anti-banding micro dither
    float dither = (hash21(fragCoord) - 0.5) / 255.0;

    if (uIsDark > 0.5) {
        // Pure #000000 OLED canvas beneath the silk mesh with luminous pearl-white near the top edge
        float topPearl = exp(-max(0.0, uv.y) * 5.0);
        float3 col = mist * vertMask;
        col += float3(0.95, 0.95, 1.00) * (topPearl * 0.18);
        // Smooth filmic rolloff prevents harsh clipping while staying vivid and nearly white up top
        col = col / (1.0 + col * 0.68);
        col = clamp(col + dither, 0.0, 1.0);
        return half4(col, 1.0);
    } else {
        // Crisp alabaster-ivory base (#F4F2EE) softly tinted with bright vibrant pastel silk
        float3 baseIvory = float3(0.957, 0.949, 0.933);
        float washStrength = clamp(vertMask * 0.68, 0.0, 0.74);
        float3 normTint = mist / (1.0 + mist * 0.42);
        float3 targetColor = clamp(baseIvory * 0.50 + normTint * 0.62, 0.0, 1.0);
        float3 col = mix(baseIvory, targetColor, washStrength);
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
 * Living GPU-accelerated domain-warped silk mesh backdrop.
 *
 * - On Android 13+ (API 33+), runs a real native AGSL fragment shader ([RuntimeShader]) ported
 *   from Luixiang Desktop's WebGL mist mesh, with smooth flowing ribbons, chromatic sheen,
 *   anti-banding dithering, and subtle non-blocking touch warmth.
 * - On Android 7–12 (API 24–32) and JVM unit tests, degrades cleanly to a soft multi-lobe
 *   radial mesh fallback using the exact same pearlescent vibrant palette.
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
                    val follow = (deltaSec * 6.5f).coerceIn(0f, 1f)
                    touchState.x += (touchState.targetX - touchState.x) * follow
                    touchState.y += (touchState.targetY - touchState.y) * follow
                    touchState.influence += (touchState.targetInfluence - touchState.influence) * (deltaSec * 3.8f).coerceIn(0f, 1f)
                    touchState.targetInfluence = (touchState.targetInfluence - deltaSec * 0.48f).coerceAtLeast(0f)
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
                        touchState.targetInfluence = if (change.pressed) 0.9f else 0f
                    }
                    if (!event.changes.any { it.pressed }) break
                }
            }
        }
        .then(
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                Modifier.agslSilkMeshBackground(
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
private fun Modifier.agslSilkMeshBackground(
    isDark: Boolean,
    timeProvider: () -> Float,
    touchState: AuroraTouchState
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val isLandscape = w > h
    val bandHeight = if (isLandscape) 0.62f else 0.50f

    val shaderBundle = runCatching {
        val shader = RuntimeShader(MESH_AURORA_AGSL_SRC)
        shader.setFloatUniform("uResolution", w, h)
        shader.setFloatUniform("uBandHeight", bandHeight)
        shader.setFloatUniform("uIsDark", if (isDark) 1f else 0f)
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
 * Fallback multi-lobe luminous mesh rendered on API 24–32 and JVM unit tests when AGSL
 * [RuntimeShader] is unavailable. Mirrors the pearlescent blush, iris, and sky-aqua palette.
 */
fun Modifier.oledAmbientDuotoneBackground(
    isDark: Boolean = true,
    motionPhaseProvider: () -> Float = { 0f }
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val isLandscape = w > h
    val auraBandHeight = if (isLandscape) h * 0.56f else h * 0.44f
    val baseBg = if (isDark) DarkDeskBg else LightDeskBg

    val leftCenter = Offset(x = w * 0.16f, y = auraBandHeight * 0.18f)
    val leftRadius = (w * 0.86f).coerceAtLeast(auraBandHeight * 1.15f)
    val leftBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientViolet.copy(alpha = 0.52f),
                0.45f to OledAmbientVioletDeep.copy(alpha = 0.28f),
                0.82f to Color.Transparent,
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientViolet.copy(alpha = 0.52f),
                0.46f to LightAmbientVioletSoft.copy(alpha = 0.28f),
                0.84f to Color.Transparent,
                1.00f to Color.Transparent
            )
        },
        center = leftCenter,
        radius = leftRadius
    )

    val rightCenter = Offset(x = w * 0.86f, y = auraBandHeight * 0.20f)
    val rightRadius = (w * 0.82f).coerceAtLeast(auraBandHeight * 1.10f)
    val rightBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientPeach.copy(alpha = 0.48f),
                0.44f to OledAmbientPeachDeep.copy(alpha = 0.24f),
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
        center = rightCenter,
        radius = rightRadius
    )

    val bridgeCenter = Offset(x = w * 0.50f, y = auraBandHeight * 0.06f)
    val bridgeRadius = (w * 0.78f).coerceAtLeast(auraBandHeight * 0.92f)
    val bridgeBrush = Brush.radialGradient(
        colorStops = if (isDark) {
            arrayOf(
                0.00f to OledAmbientMidBlend.copy(alpha = 0.46f),
                0.50f to Color(0xFFF5F3FF).copy(alpha = 0.16f),
                1.00f to Color.Transparent
            )
        } else {
            arrayOf(
                0.00f to LightAmbientMidBlend.copy(alpha = 0.40f),
                0.55f to Color.White.copy(alpha = 0.20f),
                1.00f to Color.Transparent
            )
        },
        center = bridgeCenter,
        radius = bridgeRadius
    )

    val featherScrim = Brush.verticalGradient(
        colorStops = arrayOf(
            0.00f to Color.Transparent,
            0.22f to Color.Transparent,
            0.38f to baseBg.copy(alpha = 0.80f),
            0.50f to baseBg,
            1.00f to baseBg
        ),
        startY = 0f,
        endY = h
    )

    val padX = w * 0.22f
    val padY = auraBandHeight * 0.24f
    val bleedTopLeft = Offset(-padX, -padY)
    val bleedSize = Size(w + padX * 2f, h + padY * 2f)

    onDrawBehind {
        val phase = motionPhaseProvider()
        drawRect(color = baseBg)
        if (phase == 0f) {
            drawRect(brush = leftBrush)
            drawRect(brush = rightBrush)
            drawRect(brush = bridgeBrush)
        } else {
            val sinT = sin(phase)
            val cosT = cos(phase)
            withTransform({
                translate(left = sinT * w * 0.12f, top = cosT * auraBandHeight * 0.12f)
                scale(
                    scaleX = 1f + 0.06f * sin(phase + 0.6f),
                    scaleY = 1f + 0.06f * sin(phase + 0.6f),
                    pivot = leftCenter
                )
            }) {
                drawRect(brush = leftBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
            withTransform({
                translate(left = cos(phase + 1.1f) * w * 0.12f, top = sin(phase + 0.8f) * auraBandHeight * 0.11f)
                scale(
                    scaleX = 1f + 0.06f * cos(phase - 0.4f),
                    scaleY = 1f + 0.06f * cos(phase - 0.4f),
                    pivot = rightCenter
                )
            }) {
                drawRect(brush = rightBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
            withTransform({
                translate(left = sin(phase + 2.2f) * w * 0.14f, top = cos(phase * 2f) * auraBandHeight * 0.08f)
                scale(
                    scaleX = 1f + 0.08f * sin(phase + 1.7f),
                    scaleY = 1f + 0.08f * sin(phase + 1.7f),
                    pivot = bridgeCenter
                )
            }) {
                drawRect(brush = bridgeBrush, topLeft = bleedTopLeft, size = bleedSize)
            }
        }
        drawRect(brush = featherScrim)
    }
}
