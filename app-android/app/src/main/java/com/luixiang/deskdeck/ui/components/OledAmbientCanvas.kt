package com.luixiang.deskdeck.ui.components

import android.graphics.RuntimeShader
import android.os.Build
import android.provider.Settings
import androidx.annotation.RequiresApi
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ShaderBrush
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.node.CompositionLocalConsumerModifierNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.PointerInputModifierNode
import androidx.compose.ui.node.currentValueOf
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.IntSize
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
import kotlinx.coroutines.Job
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private const val AURORA_CYCLE_DURATION_MS = 20_000f
private const val TWO_PI = (2.0 * PI).toFloat()

/**
 * 40 ms minimum step interval (25 fps cap) keeps ambient backdrop updates strictly within
 * 20–30 fps across 60 Hz (20 fps), 90 Hz (22.5 fps), and 120 Hz (24 fps) displays.
 */
internal const val AMBIENT_FRAME_INTERVAL_NANOS = 40_000_000L

internal class AmbientFrameThrottle(
    private val minIntervalNanos: Long = AMBIENT_FRAME_INTERVAL_NANOS
) {
    private var lastEmittedNanos: Long = 0L

    fun reset() {
        lastEmittedNanos = 0L
    }

    /**
     * Returns elapsed delta seconds when [nowNanos] meets or exceeds [minIntervalNanos] since the
     * last emitted frame, or `null` when this vsync should be skipped.
     */
    fun step(nowNanos: Long): Float? {
        if (lastEmittedNanos == 0L) {
            lastEmittedNanos = nowNanos
            return null
        }
        val elapsedNanos = nowNanos - lastEmittedNanos
        if (elapsedNanos < minIntervalNanos) {
            return null
        }
        lastEmittedNanos = nowNanos
        return (elapsedNanos / 1_000_000_000f).coerceIn(0f, 0.1f)
    }
}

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

internal class AuroraTouchState {
    var targetX = 0.5f
    var targetY = 0.16f
    var targetInfluence = 0f
    var x = 0.5f
    var y = 0.16f
    var influence = 0f

    fun recordPointerEvent(pointerEvent: PointerEvent, bounds: IntSize) {
        val change = pointerEvent.changes.firstOrNull() ?: return
        if (bounds.width > 0 && bounds.height > 0) {
            targetX = (change.position.x / bounds.width.toFloat()).coerceIn(0f, 1f)
            targetY = (change.position.y / bounds.height.toFloat()).coerceIn(0f, 1f)
            targetInfluence = if (pointerEvent.changes.any { it.pressed }) 0.85f else 0f
        }
    }

    fun step(deltaSec: Float) {
        val follow = (deltaSec * 6.0f).coerceIn(0f, 1f)
        x += (targetX - x) * follow
        y += (targetY - y) * follow
        influence += (targetInfluence - influence) * (deltaSec * 3.5f).coerceIn(0f, 1f)
        targetInfluence = (targetInfluence - deltaSec * 0.45f).coerceAtLeast(0f)
    }

    fun resetInfluence() {
        targetInfluence = 0f
        influence = 0f
    }
}

/**
 * Non-blocking pointer observer on [PointerEventPass.Initial] that feeds pointer coordinates
 * into [touchState] without consuming gestures or triggering recomposition/draw invalidations.
 */
internal fun Modifier.ambientPointerTracker(
    touchState: AuroraTouchState,
    enabled: Boolean = true
): Modifier = this.then(
    AmbientPointerTrackerElement(
        touchState = touchState,
        enabled = enabled
    )
)

private data class AmbientPointerTrackerElement(
    val touchState: AuroraTouchState,
    val enabled: Boolean
) : ModifierNodeElement<AmbientPointerTrackerNode>() {
    override fun create(): AmbientPointerTrackerNode =
        AmbientPointerTrackerNode(touchState = touchState, enabled = enabled)

    override fun update(node: AmbientPointerTrackerNode) {
        node.touchState = touchState
        node.enabled = enabled
        if (!enabled) {
            touchState.resetInfluence()
        }
    }

    override fun InspectorInfo.inspectableProperties() {
        name = "ambientPointerTracker"
        properties["enabled"] = enabled
    }
}

private class AmbientPointerTrackerNode(
    var touchState: AuroraTouchState,
    var enabled: Boolean
) : Modifier.Node(), PointerInputModifierNode {
    override fun onPointerEvent(
        pointerEvent: PointerEvent,
        pass: PointerEventPass,
        bounds: IntSize
    ) {
        if (!enabled || pass != PointerEventPass.Initial) return
        touchState.recordPointerEvent(pointerEvent, bounds)
    }

    override fun onCancelPointerInput() {
        touchState.targetInfluence = 0f
    }
}

/**
 * Living GPU-accelerated smooth mesh gradient backdrop.
 *
 * - Implemented as a lightweight [Modifier.Node] (zero `Modifier.composed` materialization overhead).
 * - Throttles frame updates to 20–30 fps via [AmbientFrameThrottle] instead of every display vsync.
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
): Modifier = livingAmbientDuotoneBackground(
    isDark = isDark,
    motionEnabled = motionEnabled,
    isPaused = isPaused,
    touchState = null,
    onFrameEmitted = null
)

internal fun Modifier.livingAmbientDuotoneBackground(
    isDark: Boolean = true,
    motionEnabled: Boolean = true,
    isPaused: Boolean = false,
    touchState: AuroraTouchState? = null,
    onFrameEmitted: ((Float) -> Unit)? = null
): Modifier = this.then(
    LivingAmbientBackdropElement(
        isDark = isDark,
        motionEnabled = motionEnabled,
        isPaused = isPaused,
        externalTouchState = touchState,
        onFrameEmitted = onFrameEmitted
    )
)

private data class LivingAmbientBackdropElement(
    val isDark: Boolean,
    val motionEnabled: Boolean,
    val isPaused: Boolean,
    val externalTouchState: AuroraTouchState?,
    val onFrameEmitted: ((Float) -> Unit)?
) : ModifierNodeElement<LivingAmbientBackdropNode>() {
    override fun create(): LivingAmbientBackdropNode = LivingAmbientBackdropNode(
        isDark = isDark,
        motionEnabled = motionEnabled,
        isPaused = isPaused,
        externalTouchState = externalTouchState,
        onFrameEmitted = onFrameEmitted
    )

    override fun update(node: LivingAmbientBackdropNode) {
        node.updateState(
            isDark = isDark,
            motionEnabled = motionEnabled,
            isPaused = isPaused,
            externalTouchState = externalTouchState,
            onFrameEmitted = onFrameEmitted
        )
    }

    override fun InspectorInfo.inspectableProperties() {
        name = "livingAmbientDuotoneBackground"
        properties["isDark"] = isDark
        properties["motionEnabled"] = motionEnabled
        properties["isPaused"] = isPaused
    }
}

private class LivingAmbientBackdropNode(
    private var isDark: Boolean,
    private var motionEnabled: Boolean,
    private var isPaused: Boolean,
    private var externalTouchState: AuroraTouchState?,
    private var onFrameEmitted: ((Float) -> Unit)?
) : Modifier.Node(),
    DrawModifierNode,
    CompositionLocalConsumerModifierNode,
    PointerInputModifierNode {

    private val localTouchState = AuroraTouchState()
    private val activeTouchState: AuroraTouchState
        get() = externalTouchState ?: localTouchState

    private val throttle = AmbientFrameThrottle()
    private var systemAnimationsEnabled: Boolean = true
    private var timeSec: Float = 0f
    private var tickJob: Job? = null

    private var cachedWidth: Float = -1f
    private var cachedHeight: Float = -1f
    private var cachedIsDark: Boolean? = null
    private var agslShader: RuntimeShader? = null
    private var agslBrush: ShaderBrush? = null
    private var fallbackResources: AmbientFallbackResources? = null

    override fun onAttach() {
        systemAnimationsEnabled = readSystemAnimationsEnabled()
        syncTickLoop()
    }

    override fun onDetach() {
        tickJob?.cancel()
        tickJob = null
        throttle.reset()
    }

    fun updateState(
        isDark: Boolean,
        motionEnabled: Boolean,
        isPaused: Boolean,
        externalTouchState: AuroraTouchState?,
        onFrameEmitted: ((Float) -> Unit)?
    ) {
        val visualChanged = this.isDark != isDark
        val motionDisabledNow = this.motionEnabled && !motionEnabled
        this.isDark = isDark
        this.motionEnabled = motionEnabled
        this.isPaused = isPaused
        this.externalTouchState = externalTouchState
        this.onFrameEmitted = onFrameEmitted

        if (isAttached) {
            systemAnimationsEnabled = readSystemAnimationsEnabled()
            if (!motionEnabled || !systemAnimationsEnabled) {
                timeSec = 0f
                activeTouchState.resetInfluence()
            }
            syncTickLoop()
            if (visualChanged || motionDisabledNow) {
                invalidateDraw()
            }
        }
    }

    private fun readSystemAnimationsEnabled(): Boolean {
        val context = currentValueOf(LocalContext)
        return runCatching {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f
            ) > 0f
        }.getOrDefault(true)
    }

    private fun syncTickLoop() {
        val shouldTick = isAttached && motionEnabled && systemAnimationsEnabled && !isPaused
        if (!shouldTick) {
            tickJob?.cancel()
            tickJob = null
            throttle.reset()
            return
        }
        if (tickJob?.isActive == true) return
        throttle.reset()
        tickJob = coroutineScope.launch {
            while (isActive) {
                withFrameNanos { nowNanos ->
                    val deltaSec = throttle.step(nowNanos) ?: return@withFrameNanos
                    timeSec = (timeSec + deltaSec) % 600f
                    activeTouchState.step(deltaSec)
                    onFrameEmitted?.invoke(timeSec)
                    invalidateDraw()
                }
            }
        }
    }

    override fun onPointerEvent(
        pointerEvent: PointerEvent,
        pass: PointerEventPass,
        bounds: IntSize
    ) {
        // When an external touchState is supplied, the ancestor container tracks pointers.
        if (externalTouchState != null) return
        if (!motionEnabled || !systemAnimationsEnabled || pass != PointerEventPass.Initial) return
        localTouchState.recordPointerEvent(pointerEvent, bounds)
    }

    override fun onCancelPointerInput() {
        if (externalTouchState == null) {
            localTouchState.targetInfluence = 0f
        }
    }

    override fun ContentDrawScope.draw() {
        val w = size.width.coerceAtLeast(1f)
        val h = size.height.coerceAtLeast(1f)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            drawAgslMesh(w, h)
        } else {
            ensureFallbackResources(w, h)
            val resources = fallbackResources
            if (resources != null) {
                val phase = (timeSec / (AURORA_CYCLE_DURATION_MS / 1000f)) * TWO_PI
                drawAmbientFallback(resources, phase)
            }
        }
        drawContent()
    }

    @RequiresApi(Build.VERSION_CODES.TIRAMISU)
    private fun DrawScope.drawAgslMesh(w: Float, h: Float) {
        if (cachedWidth != w || cachedHeight != h || cachedIsDark != isDark) {
            cachedWidth = w
            cachedHeight = h
            cachedIsDark = isDark
            val isLandscape = if (w > h) 1f else 0f
            val bundle = runCatching {
                val shader = RuntimeShader(MESH_AURORA_AGSL_SRC)
                shader.setFloatUniform("uResolution", w, h)
                shader.setFloatUniform("uIsDark", if (isDark) 1f else 0f)
                shader.setFloatUniform("uIsLandscape", isLandscape)
                shader to ShaderBrush(shader)
            }.getOrNull()
            agslShader = bundle?.first
            agslBrush = bundle?.second
        }

        val shader = agslShader
        val brush = agslBrush
        if (shader == null || brush == null) {
            drawRect(color = if (isDark) DarkDeskBg else LightDeskBg)
        } else {
            val touch = activeTouchState
            shader.setFloatUniform("uTime", timeSec)
            shader.setFloatUniform("uPointer", touch.x, touch.y)
            shader.setFloatUniform("uPointerInfluence", touch.influence)
            drawRect(brush = brush)
        }
    }

    private fun ensureFallbackResources(w: Float, h: Float) {
        if (cachedWidth != w || cachedHeight != h || cachedIsDark != isDark || fallbackResources == null) {
            cachedWidth = w
            cachedHeight = h
            cachedIsDark = isDark
            fallbackResources = buildAmbientFallbackResources(w, h, isDark)
        }
    }
}

private class AmbientFallbackResources(
    val width: Float,
    val height: Float,
    val isDark: Boolean,
    val baseBg: Color,
    val darkTopSheen: Brush,
    val roseBrush: Brush,
    val irisBrush: Brush,
    val cyanBrush: Brush,
    val bleedTopLeft: Offset,
    val bleedSize: Size
)

private fun buildAmbientFallbackResources(
    w: Float,
    h: Float,
    isDark: Boolean
): AmbientFallbackResources {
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

    return AmbientFallbackResources(
        width = w,
        height = h,
        isDark = isDark,
        baseBg = baseBg,
        darkTopSheen = darkTopSheen,
        roseBrush = roseBrush,
        irisBrush = irisBrush,
        cyanBrush = cyanBrush,
        bleedTopLeft = bleedTopLeft,
        bleedSize = bleedSize
    )
}

private fun DrawScope.drawAmbientFallback(
    resources: AmbientFallbackResources,
    phase: Float
) {
    drawRect(color = resources.baseBg)
    if (resources.isDark) {
        drawRect(brush = resources.darkTopSheen)
    }
    if (phase == 0f) {
        drawRect(brush = resources.roseBrush)
        drawRect(brush = resources.irisBrush)
        drawRect(brush = resources.cyanBrush)
    } else {
        val w = resources.width
        val h = resources.height
        withTransform({
            translate(left = sin(phase) * w * 0.05f, top = cos(phase) * h * 0.04f)
        }) {
            drawRect(brush = resources.roseBrush, topLeft = resources.bleedTopLeft, size = resources.bleedSize)
        }
        withTransform({
            translate(left = cos(phase + 1.1f) * w * 0.05f, top = sin(phase + 0.8f) * h * 0.04f)
        }) {
            drawRect(brush = resources.irisBrush, topLeft = resources.bleedTopLeft, size = resources.bleedSize)
        }
        withTransform({
            translate(left = sin(phase + 2.2f) * w * 0.05f, top = cos(phase + 1.6f) * h * 0.04f)
        }) {
            drawRect(brush = resources.cyanBrush, topLeft = resources.bleedTopLeft, size = resources.bleedSize)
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
    val resources = buildAmbientFallbackResources(w, h, isDark)
    onDrawBehind {
        drawAmbientFallback(resources, motionPhaseProvider())
    }
}
