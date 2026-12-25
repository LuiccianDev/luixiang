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
import com.luixiang.deskdeck.ui.theme.LightDeskBg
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
 * Light-Only Porcelain AGSL mesh shader (Android API 33+).
 * Renders a uniform #F5F5F7 porcelain canvas with an imperceptible pearl sheen and
 * 2% rose whisper at top-left so pure #FFFFFF cards separate cleanly in both orientations.
 */
private const val MESH_AURORA_AGSL_SRC = """
uniform float2 uResolution;
uniform float uTime;
uniform float2 uPointer;
uniform float uPointerInfluence;

float hash21(float2 p) {
    return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453);
}

float softPlume(float2 uv, float2 center, float2 radius, float aspect) {
    float2 d = (uv - center) / radius;
    d.x *= mix(1.0, aspect, 0.34);
    return exp(-dot(d, d) * 1.18);
}

half4 main(float2 fragCoord) {
    float2 res = max(uResolution, float2(1.0, 1.0));
    float2 uv = fragCoord / res;
    float aspect = clamp(res.x / res.y, 0.45, 2.5);
    float t = uTime;

    float2 drift0 = float2(0.04 * sin(t * 0.24), 0.03 * cos(t * 0.20));
    float2 dPtr = float2((uv.x - uPointer.x) * aspect, uv.y - uPointer.y);
    float ptrGlow = exp(-dot(dPtr, dPtr) * 4.5) * uPointerInfluence * 0.22;
    float dither = (hash21(fragCoord) - 0.5) / 255.0;

    float3 baseBg = float3(0.961, 0.961, 0.969); // #F5F5F7
    float3 topSheen = float3(0.985, 0.985, 0.992);
    float3 blushWhisper = float3(0.972, 0.955, 0.961);

    float vertical = pow(clamp(1.0 - uv.y, 0.0, 1.0), 1.9);
    float leftWhisper = softPlume(uv, float2(0.14, 0.06) + drift0, float2(0.65, 0.45), aspect) * 0.16;

    float3 col = mix(baseBg, topSheen, vertical * 0.55 + ptrGlow * 0.12);
    col = mix(col, blushWhisper, leftWhisper);
    col = clamp(col + dither, 0.0, 1.0);
    return half4(col, 1.0);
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

fun Modifier.livingAmbientDuotoneBackground(
    motionEnabled: Boolean = true,
    isPaused: Boolean = false
): Modifier = livingAmbientDuotoneBackground(
    motionEnabled = motionEnabled,
    isPaused = isPaused,
    touchState = null,
    onFrameEmitted = null
)

internal fun Modifier.livingAmbientDuotoneBackground(
    motionEnabled: Boolean = true,
    isPaused: Boolean = false,
    touchState: AuroraTouchState? = null,
    onFrameEmitted: ((Float) -> Unit)? = null
): Modifier = this.then(
    LivingAmbientBackdropElement(
        motionEnabled = motionEnabled,
        isPaused = isPaused,
        externalTouchState = touchState,
        onFrameEmitted = onFrameEmitted
    )
)

private data class LivingAmbientBackdropElement(
    val motionEnabled: Boolean,
    val isPaused: Boolean,
    val externalTouchState: AuroraTouchState?,
    val onFrameEmitted: ((Float) -> Unit)?
) : ModifierNodeElement<LivingAmbientBackdropNode>() {
    override fun create(): LivingAmbientBackdropNode = LivingAmbientBackdropNode(
        motionEnabled = motionEnabled,
        isPaused = isPaused,
        externalTouchState = externalTouchState,
        onFrameEmitted = onFrameEmitted
    )

    override fun update(node: LivingAmbientBackdropNode) {
        node.updateState(
            motionEnabled = motionEnabled,
            isPaused = isPaused,
            externalTouchState = externalTouchState,
            onFrameEmitted = onFrameEmitted
        )
    }

    override fun InspectorInfo.inspectableProperties() {
        name = "livingAmbientDuotoneBackground"
        properties["motionEnabled"] = motionEnabled
        properties["isPaused"] = isPaused
    }
}

private class LivingAmbientBackdropNode(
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
        motionEnabled: Boolean,
        isPaused: Boolean,
        externalTouchState: AuroraTouchState?,
        onFrameEmitted: ((Float) -> Unit)?
    ) {
        val motionDisabledNow = this.motionEnabled && !motionEnabled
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
            if (motionDisabledNow) {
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
        if (cachedWidth != w || cachedHeight != h) {
            cachedWidth = w
            cachedHeight = h
            val bundle = runCatching {
                val shader = RuntimeShader(MESH_AURORA_AGSL_SRC)
                shader.setFloatUniform("uResolution", w, h)
                shader to ShaderBrush(shader)
            }.getOrNull()
            agslShader = bundle?.first
            agslBrush = bundle?.second
        }

        val shader = agslShader
        val brush = agslBrush
        if (shader == null || brush == null) {
            drawRect(color = LightDeskBg)
        } else {
            val touch = activeTouchState
            shader.setFloatUniform("uTime", timeSec)
            shader.setFloatUniform("uPointer", touch.x, touch.y)
            shader.setFloatUniform("uPointerInfluence", touch.influence)
            drawRect(brush = brush)
        }
    }

    private fun ensureFallbackResources(w: Float, h: Float) {
        if (cachedWidth != w || cachedHeight != h || fallbackResources == null) {
            cachedWidth = w
            cachedHeight = h
            fallbackResources = buildAmbientFallbackResources(w, h)
        }
    }
}

private class AmbientFallbackResources(
    val width: Float,
    val height: Float,
    val baseBg: Color,
    val roseBrush: Brush,
    val irisBrush: Brush,
    val cyanBrush: Brush,
    val bleedTopLeft: Offset,
    val bleedSize: Size
)

private fun buildAmbientFallbackResources(
    w: Float,
    h: Float
): AmbientFallbackResources {
    val maxDim = w.coerceAtLeast(h)
    val isLandscape = w > h

    val roseCenter = if (isLandscape) Offset(w * 0.08f, h * 0.14f) else Offset(w * 0.10f, h * 0.08f)
    val roseRadius = maxDim * if (isLandscape) 0.72f else 0.74f
    val roseBrush = Brush.radialGradient(
        colorStops = arrayOf(
            0.00f to Color(0xFFF7ECEF).copy(alpha = 0.45f),
            0.55f to Color.Transparent,
            1.00f to Color.Transparent
        ),
        center = roseCenter,
        radius = roseRadius
    )

    val irisCenter = if (isLandscape) Offset(w * 0.48f, h * 0.02f) else Offset(w * 0.56f, h * 0.06f)
    val irisRadius = maxDim * if (isLandscape) 0.68f else 0.70f
    val irisBrush = Brush.radialGradient(
        colorStops = arrayOf(
            0.00f to Color.White.copy(alpha = 0.65f),
            0.58f to Color.Transparent,
            1.00f to Color.Transparent
        ),
        center = irisCenter,
        radius = irisRadius
    )

    val cyanCenter = if (isLandscape) Offset(w * 0.94f, h * 0.20f) else Offset(w * 0.96f, h * 0.22f)
    val cyanRadius = maxDim * if (isLandscape) 0.70f else 0.72f
    val cyanBrush = Brush.radialGradient(
        colorStops = arrayOf(
            0.00f to Color.White.copy(alpha = 0.40f),
            0.60f to Color.Transparent,
            1.00f to Color.Transparent
        ),
        center = cyanCenter,
        radius = cyanRadius
    )

    val padX = w * 0.18f
    val padY = h * 0.18f
    val bleedTopLeft = Offset(-padX, -padY)
    val bleedSize = Size(w + padX * 2f, h + padY * 2f)

    return AmbientFallbackResources(
        width = w,
        height = h,
        baseBg = LightDeskBg,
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

fun Modifier.oledAmbientDuotoneBackground(
    motionPhaseProvider: () -> Float = { 0f }
): Modifier = this.drawWithCache {
    val w = size.width.coerceAtLeast(1f)
    val h = size.height.coerceAtLeast(1f)
    val resources = buildAmbientFallbackResources(w, h)
    onDrawBehind {
        drawAmbientFallback(resources, motionPhaseProvider())
    }
}
