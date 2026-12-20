import type {
  LivingGlowUniforms,
  WebGLFluidEngineMetrics,
} from '../config/types';
import { resolveFixedQuarterFboSize } from './glow';
import { createWebglFpsTracker } from './telemetry';

const VERTEX_SHADER_SRC = `
attribute vec2 aPos;
varying vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}
`;

/**
 * PASS 1 — Smooth Offscreen Optical Depth-Buffer & Subtle Glass Normal Field (Zero Noise)
 * Writes RGBA8 depth-buffer texture (universal WebGL1/WebGL2, NPOT-safe LINEAR):
 * - R, G: whisper-smooth curved glass lens surface normal (nx, ny) packed to [0..1]
 * - B:    internal cavity depth zDepth (deepens smoothly as notch expands)
 * - A:    soft bottom-edge glass bevel thickness (zero corner arcs)
 */
const DEPTH_FRAGMENT_SHADER_SRC = `
precision mediump float;

varying vec2 vUv;

uniform vec2 uResolution;
uniform float uTime;
uniform float uAmp;
uniform float uRefraction;
uniform vec2 uPointer;
uniform float uPointerInfluence;
uniform float uExpandAmount;

// Pure analytical ultra-smooth glass dome + imperceptible atmospheric drift (zero noise)
float evalGlassHeight(vec2 uv, float t, float expandSmooth, float aspect) {
  float x = uv.x;
  float y = uv.y;

  float sideSoft = smoothstep(0.0, 0.24, x) * smoothstep(1.0, 0.76, x);
  float bottomSoft = smoothstep(0.0, 0.30 + expandSmooth * 0.10, y);
  float topSoft = smoothstep(1.0, 0.70, y);

  float dome = pow(max(0.0001, sideSoft * bottomSoft), 0.56) * (0.40 + 0.60 * expandSmooth);

  // Ultra-subtle slow atmospheric swell (keeps refraction silky, never wavy)
  float mistSwell =
    0.012 * sin(x * 3.8 - t * 0.55 + y * 2.1) +
    0.009 * cos(x * 5.2 + t * 0.42 - y * 1.8) +
    0.006 * sin((x - y * 0.45) * 3.0 + t * 0.65);

  // Gentle cursor optical lens curvature
  vec2 dPtr = vec2((x - uPointer.x) * aspect, y - uPointer.y);
  float ptrLens = exp(-dot(dPtr, dPtr) * 3.2) * uPointerInfluence * (0.07 + 0.09 * uRefraction);

  return (dome + mistSwell * (0.35 + uAmp * 0.45) * topSoft + ptrLens) * (0.36 + 0.64 * expandSmooth);
}

void main() {
  vec2 uv = vUv;
  float expandSmooth = smoothstep(0.0, 1.0, uExpandAmount);
  float t = uTime * (0.48 + uAmp * 0.36);
  float aspect = clamp(uResolution.x / max(1.0, uResolution.y), 1.0, 5.5);

  vec2 eps = vec2(1.0 / max(48.0, uResolution.x), 1.0 / max(20.0, uResolution.y)) * 2.0;
  float hC = evalGlassHeight(uv, t, expandSmooth, aspect);
  float hR = evalGlassHeight(uv + vec2(eps.x, 0.0), t, expandSmooth, aspect);
  float hL = evalGlassHeight(uv - vec2(eps.x, 0.0), t, expandSmooth, aspect);
  float hU = evalGlassHeight(uv + vec2(0.0, eps.y), t, expandSmooth, aspect);
  float hD = evalGlassHeight(uv - vec2(0.0, eps.y), t, expandSmooth, aspect);

  float slopeScale = 0.54 + 0.54 * uRefraction;
  float gx = clamp((hR - hL) * 3.1 * slopeScale, -1.0, 1.0);
  float gy = clamp((hU - hD) * 2.6 * slopeScale, -1.0, 1.0);
  vec3 normal = normalize(vec3(-gx, -gy, 1.0));

  // Internal cavity depth behind the glass pane
  float archX = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
  float archY = smoothstep(0.0, 0.34, uv.y) * smoothstep(1.0, 0.54, uv.y);
  float chamberArch = archX * (0.40 + 0.60 * archY);
  float cavityDepth = clamp(
    0.18 + expandSmooth * (0.28 + 0.50 * chamberArch) + uAmp * 0.10 * expandSmooth,
    0.0,
    1.0
  );

  // Soft bottom-edge optical bevel (feathered cleanly away from corners)
  float edgeFeather = smoothstep(0.0, 0.18, uv.x) * smoothstep(1.0, 0.82, uv.x);
  float bottomBevel = (1.0 - smoothstep(0.0, 0.28, uv.y)) * (0.30 + 0.70 * edgeFeather);
  float glassThickness = clamp(
    0.10 + bottomBevel * (0.48 + 0.24 * expandSmooth) + hC * 0.08,
    0.0,
    1.0
  );

  gl_FragColor = vec4(normal.x * 0.5 + 0.5, normal.y * 0.5 + 0.5, cavityDepth, glassThickness);
}
`;

/**
 * PASS 2 — Ultra-Soft Diffused Prismatic Mist WebGL Optical Glow (Zero Noise, Zero Sharp Ribbons)
 * Calibrated for deep, velvety atmospheric diffusion hugging the bottom edge:
 * - 5 broad, heavily feathered overlapping Gaussian chromatic mist plumes (zero drawn wave ridges)
 * - Slow, organic counter-drifting advection + whisper-subtle Snell refraction & RGB dispersion
 * - Recedes cleanly into a delicate, ultra-low bottom-rim whisper during silence/pause
 * - Soft feathered warm-pearl core bloom strictly hugging the bottom center when active
 */
const COMPOSITE_FRAGMENT_SHADER_SRC = `
precision mediump float;

varying vec2 vUv;

uniform sampler2D uDepthTex;
uniform vec2 uResolution;
uniform float uCornerRadius;
uniform float uTime;
uniform float uAmp;
uniform float uMaxLift;
uniform float uIntensity;
uniform float uCoreGlow;
uniform float uRefraction;
uniform float uChromaticIntensity;
uniform vec2 uPointer;
uniform float uPointerInfluence;
uniform float uExpandAmount;
uniform float uTransitionFast;
uniform float uLobeLifts[5];
uniform vec3 uColors[5];

// Evaluates 5 broad, deeply diffused overlapping prismatic mist plumes at depth plane zPlane [0..1].
// Balanced 60 FPS optimization: hoisted invariants, hardware exp2() (zero pow()), and single-pass RGB dispersion.
vec3 samplePrismaticMistSlice(
  vec2 p,
  float t,
  float zPlane,
  float reachScale,
  float softness,
  float dispX,
  float dispBlend
) {
  float wx = p.x;
  float wy = max(0.0, p.y);

  // Whisper-gentle curl-free atmospheric drift so plumes melt organically without visible waves
  float driftX =
    0.022 * sin(wy * 3.1 - t * 0.52 + zPlane * 1.9) +
    0.014 * cos(wx * 2.4 + t * 0.38 - zPlane * 1.2);
  float driftY =
    0.011 * sin(wx * 3.4 + t * 0.48 - zPlane * 1.4) * smoothstep(0.0, 0.24, wy);

  // Subtle pointer thermal current gently lifting nearby mist (exp2 replaces exp: 5.2 * LOG2E = 7.502014)
  float dPtrX = wx - uPointer.x;
  float ptrPull = exp2(-dPtrX * dPtrX * 7.502014) * uPointerInfluence;

  float advectScale = 0.65 + 0.35 * uRefraction;
  vec2 sp = vec2(
    wx + driftX * advectScale,
    max(0.0, wy + driftY * advectScale - ptrPull * 0.016)
  );

  // Hoist loop-invariant terms out of the 5-lobe accumulation loop
  float compactBoost = 1.0 - smoothstep(0.0, 0.45, uExpandAmount);
  float ptrClampedX = clamp(uPointer.x, 0.22, 0.78);
  float ptrBlend = uPointerInfluence * 0.14;
  float reachIntensity = uIntensity * reachScale;
  float ptrLiftExpanded = ptrPull * 0.018 * uIntensity;
  float ptrLiftCompact = ptrPull * 0.04 * uIntensity;
  float baseRx = 0.20 + 0.06 * softness;
  float baseVertY = max(0.0, sp.y + 0.012);

  float baseXs[5];
  baseXs[0] = 0.22;
  baseXs[1] = 0.36;
  baseXs[2] = 0.50;
  baseXs[3] = 0.64;
  baseXs[4] = 0.78;

  float lobeDepths[5];
  lobeDepths[0] = 0.26;
  lobeDepths[1] = 0.48;
  lobeDepths[2] = 0.72;
  lobeDepths[3] = 0.52;
  lobeDepths[4] = 0.30;

  vec3 accum = vec3(0.0);

  for (int i = 0; i < 5; i++) {
    float fi = float(i);
    float lift = clamp(uLobeLifts[i], 0.0, 1.35);

    // Depth plane Gaussian weight via exp2 (1/0.56 = 1.785714, LOG2E = 1.442695)
    float dz = (zPlane - lobeDepths[i]) * 1.785714;
    float depthMatch = exp2(-dz * dz * 1.442695);

    // Slow, opposing horizontal wander strictly bounded inside the notch interior
    float dir = (i == 1 || i == 3) ? -1.0 : 1.0;
    float wander =
      0.085 * sin(t * (0.30 + fi * 0.055) * dir + fi * 1.38 + zPlane * 0.8) +
      0.030 * cos(t * (0.19 + fi * 0.03) - fi * 0.9);
    float cx = clamp(mix(baseXs[i] + wander, ptrClampedX, ptrBlend), 0.18, 0.82);

    // Balanced horizontal spread keeps colors smoothly blended without pressing into side walls
    float invRx = 1.0 / (baseRx + 0.04 * lift);

    // Soft horizon reach: expands cleanly in compact Mini-Notch mode (uExpandAmount near 0)
    float breath = 0.90 + 0.10 * sin(t * (0.58 + fi * 0.11) + fi * 1.7);
    float ryExpanded = (0.040 + lift * uMaxLift * 0.35) * reachIntensity * breath + ptrLiftExpanded;
    float ryCompact = (0.34 + lift * 0.22) * reachIntensity * breath + ptrLiftCompact;
    float ry = max(0.030, mix(ryExpanded, ryCompact, compactBoost));

    // Anchor slightly below the bottom rim (y = -0.012) for natural upward atmospheric bloom
    float dy = baseVertY / ry;

    // Pow-free velvety vertical falloff matching exp(-dy^1.60) closely with hardware exp2()
    float vert = exp2(-(dy * dy / (0.32 + 0.68 * dy)) * 1.442695);

    // Calibrated smoky gain: whisper-subtle in silence, silky sapphire horizon in resting Mini-Notch
    float activeCurve = smoothstep(0.0, 0.85, lift);
    float expandedGain = (0.12 + 0.32 * activeCurve) * (0.62 + 0.38 * depthMatch);
    float compactGain = (0.30 + 0.36 * activeCurve) * (0.68 + 0.32 * depthMatch);
    float vertGain = vert * mix(expandedGain, compactGain, compactBoost);

    float dxG = (sp.x - cx) * invRx;
    // -1.28 * LOG2E = -1.84665
    float horizG = exp2(dxG * dxG * -1.84665);

    if (dispBlend > 0.005) {
      // Single-pass chromatic RGB horizontal dispersion reuses drift, wander, ry, and vert
      float dDisp = dispX * invRx;
      float dxR = dxG + dDisp;
      float dxB = dxG - dDisp;
      float horizR = exp2(dxR * dxR * -1.84665);
      float horizB = exp2(dxB * dxB * -1.84665);
      vec3 horizRgb = mix(vec3(horizG), vec3(horizR, horizG, horizB), dispBlend);
      accum += uColors[i] * (horizRgb * vertGain);
    } else {
      accum += uColors[i] * (horizG * vertGain);
    }
  }

  return accum;
}

void main() {
  vec2 uv = vUv;
  float x = uv.x;
  float y = uv.y;
  float expandSmooth = smoothstep(0.0, 1.0, uExpandAmount);
  float aspect = clamp(uResolution.x / max(1.0, uResolution.y), 1.0, 5.5);

  float compactMaskBoost = 1.0 - smoothstep(0.0, 0.45, expandSmooth);
  // Strict lateral containment envelope: soft curved bottom dissolve in resting capsule, zero lateral bleed in modules
  float latStart = mix(0.03, 0.04, compactMaskBoost);
  float latEnd = mix(0.22, 0.18, compactMaskBoost);
  float lateralMask = smoothstep(latStart, latEnd, x) * smoothstep(1.0 - latStart, 1.0 - latEnd, x);
  float edgeMask = lateralMask * lateralMask * (3.0 - 2.0 * lateralMask);

  // Sample Pass 1 smooth optical depth-buffer & subtle glass normal map
  vec4 depthData = texture2D(uDepthTex, uv);
  vec2 nXY = depthData.rg * 2.0 - 1.0;
  float nz = sqrt(max(0.12, 1.0 - clamp(dot(nXY, nXY), 0.0, 0.88)));
  float cavityDepth = depthData.b;
  float glassThickness = depthData.a;

  // Calm, unhurried atmospheric flow that accelerates gently with voice/music
  float flowSpeed = 0.55 + uAmp * 0.45;
  float t = uTime * flowSpeed;

  // Subtle depth-dependent parallax behind the glass surface
  vec2 viewOffset = (uv - mix(vec2(0.5, 0.26), uPointer, uPointerInfluence * 0.72));
  float parallaxBase = (0.007 + 0.018 * expandSmooth) * (0.30 + 0.70 * uRefraction);

  // Gentle Snell refraction offset (keeps mist ultra-smooth, never jagged)
  vec2 snellBase = nXY * glassThickness * (0.010 + 0.019 * uRefraction) * (0.45 + 0.55 * cavityDepth);

  // Restrained optical RGB dispersion subtly tinting plume edges
  float refractionEdge = clamp(glassThickness * (0.45 + 0.45 * length(nXY)) + (1.0 - nz) * 0.45, 0.0, 1.10);
  float dispAmt =
    uChromaticIntensity *
    (0.30 + 0.70 * uRefraction) *
    refractionEdge *
    (0.006 + 0.008 * cavityDepth + 0.005 * uAmp);
  float dispX = (nXY.x + (x - 0.5) * 0.30) * dispAmt;

  // --- DEPTH SLICE 1: Near atmospheric mist veil (z = 0.24) ---
  vec2 uvShallow = uv + snellBase * 0.40 - viewOffset * parallaxBase * 0.32;
  vec3 shallowCol = samplePrismaticMistSlice(
    vec2(uvShallow.x, max(0.0, uvShallow.y)),
    t,
    0.24,
    0.90,
    0.92,
    0.0,
    0.0
  );

  // --- DEPTH SLICE 2 & 3: Mid & Deep refracted prismatic mist (3 slices total vs. 7 previously) ---
  vec3 midCol;
  vec3 deepCol;
  if (uTransitionFast > 0.5) {
    // Fast transition path: 2 mist evaluations total during open/close animations
    vec2 uvMidBase = uv + snellBase * 0.90 - viewOffset * parallaxBase * 0.85;
    midCol = samplePrismaticMistSlice(vec2(uvMidBase.x, max(0.0, uvMidBase.y)), t, 0.56, 1.02, 1.14, 0.0, 0.0);
    deepCol = midCol * 0.72;
  } else {
    float dispBlendMid = clamp(uChromaticIntensity * (0.62 + 0.38 * uRefraction), 0.0, 1.0);
    vec2 uvMidBase = uv + snellBase * 0.90 - viewOffset * parallaxBase * 0.85;
    midCol = samplePrismaticMistSlice(
      vec2(uvMidBase.x, max(0.0, uvMidBase.y)),
      t,
      0.56,
      1.00,
      1.12,
      dispX,
      dispBlendMid
    );

    float dispBlendDeep = clamp(uChromaticIntensity * (0.68 + 0.32 * uRefraction), 0.0, 1.0);
    vec2 uvDeepBase = uv + snellBase * (1.28 + 0.28 * cavityDepth) - viewOffset * parallaxBase * (1.32 + 0.30 * cavityDepth);
    deepCol = samplePrismaticMistSlice(
      vec2(uvDeepBase.x, max(0.0, uvDeepBase.y)),
      t * 0.88,
      0.88,
      1.12,
      1.38,
      dispX * 1.35,
      dispBlendDeep
    );
  }

  // Velvety volumetric blend across the soft mist planes
  float deepReveal = expandSmooth * smoothstep(0.20, 0.88, cavityDepth);
  vec3 volumetricColor =
    shallowCol * 0.44 +
    midCol * 0.42 +
    deepCol * (0.12 + 0.20 * deepReveal);

  // Restrained, smoky atmospheric scaling strictly attenuated to 0.0 at lateral walls
  float ampPresence = 0.50 + 0.46 * smoothstep(0.0, 0.90, uAmp * uIntensity);
  vec3 prismColor = volumetricColor * ampPresence * edgeMask;

  // Whisper-subtle pointer sheen & glass Fresnel strictly contained inside lateral & lower bounds
  float bottomSoftFade = smoothstep(0.32, 0.0, y);
  float activeOptics = smoothstep(0.03, 0.25, uAmp);
  float oneMinusNz = max(0.0, 1.0 - nz);
  float fresnel = (oneMinusNz * oneMinusNz * oneMinusNz) * glassThickness * bottomSoftFade * edgeMask * activeOptics * (0.25 + 0.75 * expandSmooth);
  vec3 avgTint = (uColors[1] + uColors[2] + uColors[3]) * 0.3333;
  vec2 dPtrAspect = vec2((x - uPointer.x) * aspect, y - uPointer.y);
  float pointerFocus = exp2(-dot(dPtrAspect, dPtrAspect) * 7.502014) * bottomSoftFade * edgeMask * uPointerInfluence * (0.35 + 0.65 * activeOptics);
  vec3 subtleOptics =
    mix(vec3(0.95, 0.97, 1.0), avgTint, 0.55) *
    (fresnel * (0.04 + 0.04 * uRefraction) + pointerFocus * (0.028 + 0.024 * uRefraction));

  // Soft, feathered warm-pearl core bloom strictly hugging the bottom center (fades away in silence)
  float rimShift = 0.055 * sin(t * 0.52) + 0.025 * cos(t * 0.31 + 1.2);
  float rimCenter = clamp(mix(0.5 + rimShift, clamp(uPointer.x, 0.28, 0.72), uPointerInfluence * 0.22), 0.26, 0.74);
  float rimX = (x - rimCenter) / (0.24 + uAmp * 0.11);
  float rimSpan = exp(-rimX * rimX * 1.55) * edgeMask;

  float coreHeight = 0.018 + uAmp * 0.028 * uIntensity;
  float haloHeight = 0.050 + uAmp * 0.048 * uIntensity;
  float rimCore = exp(-pow(max(0.0001, y / max(0.014, coreHeight)), 1.68));
  float rimHalo = exp(-pow(max(0.0001, y / max(0.034, haloHeight)), 1.50));

  vec3 pearlTint = mix(
    vec3(1.0, 0.97, 0.95),
    vec3(0.94, 0.98, 1.0),
    0.35 + 0.35 * sin(x * 2.6 + t * 0.40)
  );
  // Subtle warm-pearl radiance blended smoothly with the surrounding mist
  vec3 coreLight =
    mix(pearlTint, avgTint * 0.45 + pearlTint * 0.55, 0.22) *
    (rimCore * 0.36 + rimHalo * 0.10) *
    uCoreGlow *
    rimSpan;

  vec3 finalColor = prismColor + subtleOptics + coreLight;

  // Keep upper transcript/header & resting eyes region pure deep obsidian black (smooth fade up from bottom horizon)
  float topEdgeStart = mix(0.68, 0.78, compactMaskBoost);
  float topEdgeEnd = mix(0.16, 0.08, compactMaskBoost);
  float topGuard = smoothstep(topEdgeStart, topEdgeEnd, y);
  finalColor *= topGuard;

  // Velvety filmic rolloff preserves smoky pastel elegance without neon saturation or white blowout
  finalColor = finalColor / (1.0 + finalColor * 0.88);

  // Flush bottom + rounded-corner GPU SDF containment mask (zero dark gap at bottom, crisp antialias along curves)
  vec2 fragPx = uv * uResolution;
  float rPx = clamp(uCornerRadius, 0.0, min(uResolution.x * 0.5, uResolution.y));
  float dxCorner = max(rPx - fragPx.x, fragPx.x - (uResolution.x - rPx));
  float dyCorner = rPx - fragPx.y;
  float sideInsetPx = 0.75;
  float rectDist = max(
    max(sideInsetPx - fragPx.x, fragPx.x - (uResolution.x - sideInsetPx)),
    max(-fragPx.y, fragPx.y - (uResolution.y - sideInsetPx))
  );
  float cornerDist = (dxCorner > 0.0 && dyCorner > 0.0)
    ? length(vec2(dxCorner, dyCorner)) - rPx
    : rectDist;
  float interiorMask = 1.0 - smoothstep(-0.25, 0.65, cornerDist);

  // Smooth noise-free residual-light floor cutoff eliminates faint dark haze outside the mist plume
  float lum = max(max(finalColor.r, finalColor.g), finalColor.b);
  float cleanCut = smoothstep(0.010, 0.042, lum);
  float finalMask = interiorMask * cleanCut;
  float alpha = clamp(
    lum * 1.04 + (pointerFocus * 0.02 + fresnel * 0.03) * topGuard,
    0.0,
    0.84
  );

  gl_FragColor = vec4(finalColor * finalMask, alpha * finalMask);
}
`;

export interface WebGLFluidRenderOptions {
  envelopeWidth?: number;
  envelopeHeight?: number;
  isTransitioning?: boolean;
  direction?: 'open' | 'close';
  scenario?: string;
}

export interface WebGLFluidGlowController {
  isSoftwareGl: boolean;
  isContextLost: () => boolean;
  render: (uniforms: LivingGlowUniforms, options?: WebGLFluidRenderOptions) => string;
  getMetrics: () => WebGLFluidEngineMetrics;
  clear: () => void;
  dispose: () => void;
}

interface DepthPassLocations {
  program: WebGLProgram;
  vert: WebGLShader;
  frag: WebGLShader;
  aPosLoc: number;
  uResolutionLoc: WebGLUniformLocation | null;
  uTimeLoc: WebGLUniformLocation | null;
  uAmpLoc: WebGLUniformLocation | null;
  uRefractionLoc: WebGLUniformLocation | null;
  uPointerLoc: WebGLUniformLocation | null;
  uPointerInfluenceLoc: WebGLUniformLocation | null;
  uExpandAmountLoc: WebGLUniformLocation | null;
}

interface CompositePassLocations {
  program: WebGLProgram;
  vert: WebGLShader;
  frag: WebGLShader;
  aPosLoc: number;
  uDepthTexLoc: WebGLUniformLocation | null;
  uResolutionLoc: WebGLUniformLocation | null;
  uCornerRadiusLoc: WebGLUniformLocation | null;
  uTimeLoc: WebGLUniformLocation | null;
  uAmpLoc: WebGLUniformLocation | null;
  uMaxLiftLoc: WebGLUniformLocation | null;
  uIntensityLoc: WebGLUniformLocation | null;
  uCoreGlowLoc: WebGLUniformLocation | null;
  uRefractionLoc: WebGLUniformLocation | null;
  uChromaticIntensityLoc: WebGLUniformLocation | null;
  uPointerLoc: WebGLUniformLocation | null;
  uPointerInfluenceLoc: WebGLUniformLocation | null;
  uExpandAmountLoc: WebGLUniformLocation | null;
  uTransitionFastLoc: WebGLUniformLocation | null;
  uLobeLiftsLoc: WebGLUniformLocation | null;
  uColorsLoc: WebGLUniformLocation | null;
}

interface InternalGlResources {
  gl: WebGLRenderingContext;
  quadBuffer: WebGLBuffer | null;
  depthFbo: WebGLFramebuffer | null;
  depthTex: WebGLTexture | null;
  depthW: number;
  depthH: number;
  hasDepthFrame: boolean;
  lastDepthExpand: number;
  depthPass: DepthPassLocations;
  compositePass: CompositePassLocations;
}

function compileShader(
  gl: WebGLRenderingContext,
  type: number,
  source: string
): WebGLShader | null {
  const shader = gl.createShader(type);
  if (!shader) return null;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
    gl.deleteShader(shader);
    return null;
  }
  return shader;
}

function buildProgram(
  gl: WebGLRenderingContext,
  vertSrc: string,
  fragSrc: string
): { program: WebGLProgram; vert: WebGLShader; frag: WebGLShader } | null {
  const vert = compileShader(gl, gl.VERTEX_SHADER, vertSrc);
  const frag = compileShader(gl, gl.FRAGMENT_SHADER, fragSrc);
  if (!vert || !frag) {
    if (vert) gl.deleteShader(vert);
    if (frag) gl.deleteShader(frag);
    return null;
  }

  const program = gl.createProgram();
  if (!program) {
    gl.deleteShader(vert);
    gl.deleteShader(frag);
    return null;
  }

  gl.attachShader(program, vert);
  gl.attachShader(program, frag);
  gl.linkProgram(program);

  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    gl.deleteProgram(program);
    gl.deleteShader(vert);
    gl.deleteShader(frag);
    return null;
  }

  return { program, vert, frag };
}

function configureDepthTexture(
  gl: WebGLRenderingContext,
  tex: WebGLTexture,
  fbo: WebGLFramebuffer,
  w: number,
  h: number
): boolean {
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);

  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  const complete = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.bindTexture(gl.TEXTURE_2D, null);
  return complete;
}

function initResources(gl: WebGLRenderingContext): InternalGlResources | null {
  const depthBuilt = buildProgram(gl, VERTEX_SHADER_SRC, DEPTH_FRAGMENT_SHADER_SRC);
  if (!depthBuilt) return null;

  const compBuilt = buildProgram(gl, VERTEX_SHADER_SRC, COMPOSITE_FRAGMENT_SHADER_SRC);
  if (!compBuilt) {
    gl.deleteProgram(depthBuilt.program);
    gl.deleteShader(depthBuilt.vert);
    gl.deleteShader(depthBuilt.frag);
    return null;
  }

  const quadBuffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quadBuffer);
  gl.bufferData(
    gl.ARRAY_BUFFER,
    new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
    gl.STATIC_DRAW
  );

  const depthFbo = gl.createFramebuffer();
  const depthTex = gl.createTexture();
  const initW = 96;
  const initH = 40;

  if (!depthFbo || !depthTex || !configureDepthTexture(gl, depthTex, depthFbo, initW, initH)) {
    if (depthFbo) gl.deleteFramebuffer(depthFbo);
    if (depthTex) gl.deleteTexture(depthTex);
    if (quadBuffer) gl.deleteBuffer(quadBuffer);
    gl.deleteProgram(depthBuilt.program);
    gl.deleteShader(depthBuilt.vert);
    gl.deleteShader(depthBuilt.frag);
    gl.deleteProgram(compBuilt.program);
    gl.deleteShader(compBuilt.vert);
    gl.deleteShader(compBuilt.frag);
    return null;
  }

  return {
    gl,
    quadBuffer,
    depthFbo,
    depthTex,
    depthW: initW,
    depthH: initH,
    hasDepthFrame: false,
    lastDepthExpand: -1,
    depthPass: {
      program: depthBuilt.program,
      vert: depthBuilt.vert,
      frag: depthBuilt.frag,
      aPosLoc: gl.getAttribLocation(depthBuilt.program, 'aPos'),
      uResolutionLoc: gl.getUniformLocation(depthBuilt.program, 'uResolution'),
      uTimeLoc: gl.getUniformLocation(depthBuilt.program, 'uTime'),
      uAmpLoc: gl.getUniformLocation(depthBuilt.program, 'uAmp'),
      uRefractionLoc: gl.getUniformLocation(depthBuilt.program, 'uRefraction'),
      uPointerLoc: gl.getUniformLocation(depthBuilt.program, 'uPointer'),
      uPointerInfluenceLoc: gl.getUniformLocation(depthBuilt.program, 'uPointerInfluence'),
      uExpandAmountLoc: gl.getUniformLocation(depthBuilt.program, 'uExpandAmount'),
    },
    compositePass: {
      program: compBuilt.program,
      vert: compBuilt.vert,
      frag: compBuilt.frag,
      aPosLoc: gl.getAttribLocation(compBuilt.program, 'aPos'),
      uDepthTexLoc: gl.getUniformLocation(compBuilt.program, 'uDepthTex'),
      uResolutionLoc: gl.getUniformLocation(compBuilt.program, 'uResolution'),
      uCornerRadiusLoc: gl.getUniformLocation(compBuilt.program, 'uCornerRadius'),
      uTimeLoc: gl.getUniformLocation(compBuilt.program, 'uTime'),
      uAmpLoc: gl.getUniformLocation(compBuilt.program, 'uAmp'),
      uMaxLiftLoc: gl.getUniformLocation(compBuilt.program, 'uMaxLift'),
      uIntensityLoc: gl.getUniformLocation(compBuilt.program, 'uIntensity'),
      uCoreGlowLoc: gl.getUniformLocation(compBuilt.program, 'uCoreGlow'),
      uRefractionLoc: gl.getUniformLocation(compBuilt.program, 'uRefraction'),
      uChromaticIntensityLoc: gl.getUniformLocation(compBuilt.program, 'uChromaticIntensity'),
      uPointerLoc: gl.getUniformLocation(compBuilt.program, 'uPointer'),
      uPointerInfluenceLoc: gl.getUniformLocation(compBuilt.program, 'uPointerInfluence'),
      uExpandAmountLoc: gl.getUniformLocation(compBuilt.program, 'uExpandAmount'),
      uTransitionFastLoc: gl.getUniformLocation(compBuilt.program, 'uTransitionFast'),
      uLobeLiftsLoc: gl.getUniformLocation(compBuilt.program, 'uLobeLifts'),
      uColorsLoc: gl.getUniformLocation(compBuilt.program, 'uColors'),
    },
  };
}

function disposeResources(r: InternalGlResources) {
  if (r.depthFbo) r.gl.deleteFramebuffer(r.depthFbo);
  if (r.depthTex) r.gl.deleteTexture(r.depthTex);
  if (r.quadBuffer) r.gl.deleteBuffer(r.quadBuffer);
  r.gl.deleteProgram(r.depthPass.program);
  r.gl.deleteShader(r.depthPass.vert);
  r.gl.deleteShader(r.depthPass.frag);
  r.gl.deleteProgram(r.compositePass.program);
  r.gl.deleteShader(r.compositePass.vert);
  r.gl.deleteShader(r.compositePass.frag);
}

export function createWebGLFluidGlow(
  canvas: HTMLCanvasElement,
  onContextChange?: (lost: boolean) => void
): WebGLFluidGlowController | null {
  const gl = canvas.getContext('webgl', {
    alpha: true,
    antialias: false,
    depth: false,
    stencil: false,
    powerPreference: 'low-power',
    premultipliedAlpha: true,
    preserveDrawingBuffer: false,
  });

  if (!gl) return null;

  const dbgExt = gl.getExtension('WEBGL_debug_renderer_info');
  const unmaskedRenderer = dbgExt
    ? String(gl.getParameter(dbgExt.UNMASKED_RENDERER_WEBGL) ?? '')
    : '';
  const rendererInfo = `${String(gl.getParameter(gl.RENDERER) ?? '')} ${unmaskedRenderer}`;
  const isSoftwareGl = /swiftshader|llvmpipe|software|mesa|subzero/i.test(rendererInfo);

  let resources = initResources(gl);
  if (!resources) return null;

  let contextLost = false;
  let hasRenderedFrame = false;
  const liftsArr = new Float32Array(5);
  const fpsTracker = createWebglFpsTracker();

  const handleContextLost = (e: Event) => {
    e.preventDefault();
    contextLost = true;
    fpsTracker.resetActiveTransition();
    onContextChange?.(true);
  };

  const handleContextRestored = () => {
    resources = initResources(gl);
    hasRenderedFrame = false;
    contextLost = resources === null;
    onContextChange?.(contextLost);
  };

  canvas.addEventListener('webglcontextlost', handleContextLost, false);
  canvas.addEventListener('webglcontextrestored', handleContextRestored, false);

  const render = (
    uniforms: LivingGlowUniforms,
    options?: WebGLFluidRenderOptions
  ): string => {
    if (contextLost || !resources) return 'WebGL Paused';

    const envW = Math.max(uniforms.width, options?.envelopeWidth ?? uniforms.width);
    const envH = Math.max(uniforms.height, options?.envelopeHeight ?? uniforms.height);
    const fboSpec = resolveFixedQuarterFboSize(envW, envH, isSoftwareGl);
    const targetW = fboSpec.canvasW;
    const targetH = fboSpec.canvasH;
    let didTexRealloc = false;

    if (canvas.width !== targetW || canvas.height !== targetH) {
      if (hasRenderedFrame) didTexRealloc = true;
      canvas.width = targetW;
      canvas.height = targetH;
    }

    const r = resources;

    // Lock offscreen depth-buffer FBO to fixed 1/4-res envelope (zero mid-spring texImage2D reallocations)
    const nextDepthW = fboSpec.depthW;
    const nextDepthH = fboSpec.depthH;
    if (
      (r.depthW !== nextDepthW || r.depthH !== nextDepthH) &&
      r.depthTex &&
      r.depthFbo
    ) {
      if (configureDepthTexture(r.gl, r.depthTex, r.depthFbo, nextDepthW, nextDepthH)) {
        if (hasRenderedFrame) didTexRealloc = true;
        r.depthW = nextDepthW;
        r.depthH = nextDepthH;
        r.hasDepthFrame = false;
      }
    }

    r.gl.bindBuffer(r.gl.ARRAY_BUFFER, r.quadBuffer);

    const isFastTransition = Boolean(options?.isTransitioning);
    const useFastMist = isFastTransition || isSoftwareGl;
    const needsDepthRefresh =
      !r.hasDepthFrame ||
      (!isFastTransition &&
        (!isSoftwareGl || Math.abs(uniforms.expandAmount - r.lastDepthExpand) >= 0.04));

    // -------------------------------------------------------------------------
    // PASS 1: Render smooth physical glass depth (reused during transitions & steady SW frames)
    // -------------------------------------------------------------------------
    if (needsDepthRefresh) {
      const dp = r.depthPass;
      r.gl.bindFramebuffer(r.gl.FRAMEBUFFER, r.depthFbo);
      r.gl.viewport(0, 0, r.depthW, r.depthH);
      r.gl.useProgram(dp.program);
      r.gl.enableVertexAttribArray(dp.aPosLoc);
      r.gl.vertexAttribPointer(dp.aPosLoc, 2, r.gl.FLOAT, false, 0, 0);

      if (dp.uResolutionLoc) r.gl.uniform2f(dp.uResolutionLoc, r.depthW, r.depthH);
      if (dp.uTimeLoc) r.gl.uniform1f(dp.uTimeLoc, uniforms.time);
      if (dp.uAmpLoc) r.gl.uniform1f(dp.uAmpLoc, uniforms.amp);
      if (dp.uRefractionLoc) r.gl.uniform1f(dp.uRefractionLoc, uniforms.refraction);
      if (dp.uPointerLoc) r.gl.uniform2f(dp.uPointerLoc, uniforms.pointerX, uniforms.pointerY);
      if (dp.uPointerInfluenceLoc) r.gl.uniform1f(dp.uPointerInfluenceLoc, uniforms.pointerInfluence);
      if (dp.uExpandAmountLoc) r.gl.uniform1f(dp.uExpandAmountLoc, uniforms.expandAmount);

      r.gl.drawArrays(r.gl.TRIANGLES, 0, 6);
      r.hasDepthFrame = true;
      r.lastDepthExpand = uniforms.expandAmount;
    }

    // -------------------------------------------------------------------------
    // PASS 2: Composite intertwining liquid-silk volumetric refraction
    // -------------------------------------------------------------------------
    const cp = r.compositePass;
    r.gl.bindFramebuffer(r.gl.FRAMEBUFFER, null);
    r.gl.viewport(0, 0, targetW, targetH);
    r.gl.clearColor(0, 0, 0, 0);
    r.gl.clear(r.gl.COLOR_BUFFER_BIT);

    r.gl.useProgram(cp.program);
    r.gl.enableVertexAttribArray(cp.aPosLoc);
    r.gl.vertexAttribPointer(cp.aPosLoc, 2, r.gl.FLOAT, false, 0, 0);

    r.gl.activeTexture(r.gl.TEXTURE0);
    r.gl.bindTexture(r.gl.TEXTURE_2D, r.depthTex);
    if (cp.uDepthTexLoc) r.gl.uniform1i(cp.uDepthTexLoc, 0);

    for (let i = 0; i < 5; i++) {
      liftsArr[i] = uniforms.lobeLifts[i];
    }

    const radiusScale = Math.min(
      targetW / Math.max(1, uniforms.width),
      targetH / Math.max(1, uniforms.height)
    );
    const effectiveChromatic = isFastTransition ? 0 : uniforms.chromaticIntensity;

    if (cp.uResolutionLoc) r.gl.uniform2f(cp.uResolutionLoc, targetW, targetH);
    if (cp.uCornerRadiusLoc) {
      r.gl.uniform1f(cp.uCornerRadiusLoc, Math.max(0, uniforms.cornerRadius * radiusScale));
    }
    if (cp.uTimeLoc) r.gl.uniform1f(cp.uTimeLoc, uniforms.time);
    if (cp.uAmpLoc) r.gl.uniform1f(cp.uAmpLoc, uniforms.amp);
    if (cp.uMaxLiftLoc) r.gl.uniform1f(cp.uMaxLiftLoc, uniforms.maxLift);
    if (cp.uIntensityLoc) r.gl.uniform1f(cp.uIntensityLoc, uniforms.intensity);
    if (cp.uCoreGlowLoc) r.gl.uniform1f(cp.uCoreGlowLoc, uniforms.coreGlow);
    if (cp.uRefractionLoc) r.gl.uniform1f(cp.uRefractionLoc, uniforms.refraction);
    if (cp.uChromaticIntensityLoc) {
      r.gl.uniform1f(cp.uChromaticIntensityLoc, effectiveChromatic);
    }
    if (cp.uPointerLoc) r.gl.uniform2f(cp.uPointerLoc, uniforms.pointerX, uniforms.pointerY);
    if (cp.uPointerInfluenceLoc) r.gl.uniform1f(cp.uPointerInfluenceLoc, uniforms.pointerInfluence);
    if (cp.uExpandAmountLoc) r.gl.uniform1f(cp.uExpandAmountLoc, uniforms.expandAmount);
    if (cp.uTransitionFastLoc) r.gl.uniform1f(cp.uTransitionFastLoc, useFastMist ? 1.0 : 0.0);
    if (cp.uLobeLiftsLoc) r.gl.uniform1fv(cp.uLobeLiftsLoc, liftsArr);
    if (cp.uColorsLoc) r.gl.uniform3fv(cp.uColorsLoc, uniforms.colorsNorm);

    r.gl.drawArrays(r.gl.TRIANGLES, 0, 6);
    r.gl.bindTexture(r.gl.TEXTURE_2D, null);
    hasRenderedFrame = true;

    fpsTracker.recordDraw({
      nowMs: typeof performance !== 'undefined' ? performance.now() : Date.now(),
      fboWidth: targetW,
      fboHeight: targetH,
      depthWidth: r.depthW,
      depthHeight: r.depthH,
      isTransitioning: Boolean(options?.isTransitioning),
      direction: options?.direction,
      scenario: options?.scenario,
      didTexRealloc,
    });

    return `WebGL FBO 1/4 (${targetW}×${targetH})`;
  };

  const clear = () => {
    fpsTracker.resetActiveTransition();
    if (contextLost || !resources) return;
    const r = resources;
    r.gl.bindFramebuffer(r.gl.FRAMEBUFFER, null);
    r.gl.viewport(0, 0, canvas.width, canvas.height);
    r.gl.clearColor(0, 0, 0, 0);
    r.gl.clear(r.gl.COLOR_BUFFER_BIT);
  };

  const dispose = () => {
    fpsTracker.resetActiveTransition();
    canvas.removeEventListener('webglcontextlost', handleContextLost, false);
    canvas.removeEventListener('webglcontextrestored', handleContextRestored, false);
    if (resources) {
      const gl = resources.gl;
      disposeResources(resources);
      resources = null;
      const loseExt = gl.getExtension('WEBGL_lose_context');
      loseExt?.loseContext();
    }
    canvas.width = 0;
    canvas.height = 0;
  };

  return {
    isSoftwareGl,
    isContextLost: () => contextLost,
    render,
    getMetrics: () => fpsTracker.getMetrics(),
    clear,
    dispose,
  };
}
