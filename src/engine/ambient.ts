import type { RgbTuple } from '../config/types';

export interface AmbientBackdropUniforms {
  width: number;
  height: number;
  time: number;
  intensity: number;
  refraction: number;
  chromaticIntensity: number;
  pointerX: number;
  pointerY: number;
  pointerInfluence: number;
  colorsNorm: Float32Array;
}

export interface WebGLAmbientBackdropController {
  isSoftwareGl: boolean;
  isContextLost: () => boolean;
  render: (uniforms: AmbientBackdropUniforms) => void;
  clear: () => void;
  dispose: () => void;
}

const VERTEX_SHADER_SRC = `
attribute vec2 aPos;
varying vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}
`;

/**
 * Single-pass ultra-calm prismatic ambient mist shader for the Configuration surface.
 * - Zero procedural noise, zero harsh neon peaks, zero sharp wave ridges.
 * - 5 deeply feathered Gaussian plumes drifting slowly near opposite perimeter zones
 *   with a deep obsidian central reading sanctuary for effortless WCAG AA+ legibility.
 */
const AMBIENT_FRAGMENT_SHADER_SRC = `
precision mediump float;

varying vec2 vUv;

uniform vec2 uResolution;
uniform float uTime;
uniform float uIntensity;
uniform float uRefraction;
uniform float uChromaticIntensity;
uniform vec2 uPointer;
uniform float uPointerInfluence;
uniform vec3 uColors[5];

vec3 sampleMistField(vec2 uv, float t, float aspect) {
  // Whisper-slow organic atmospheric drift
  vec2 drift = vec2(
    0.024 * sin(uv.y * 2.4 - t * 0.22) + 0.014 * cos(uv.x * 2.0 + t * 0.17),
    0.018 * cos(uv.x * 2.2 + t * 0.19) + 0.012 * sin(uv.y * 1.9 - t * 0.15)
  ) * (0.65 + 0.35 * uRefraction);

  vec2 p = uv + drift;

  // Anchored softly around lower-left, bottom-center, and upper-right edges
  vec2 anchors[5];
  anchors[0] = vec2(0.14, 0.14);
  anchors[1] = vec2(0.38, 0.08);
  anchors[2] = vec2(0.84, 0.86);
  anchors[3] = vec2(0.68, 0.12);
  anchors[4] = vec2(0.20, 0.84);

  vec2 radii[5];
  radii[0] = vec2(0.42, 0.40);
  radii[1] = vec2(0.46, 0.34);
  radii[2] = vec2(0.44, 0.42);
  radii[3] = vec2(0.40, 0.34);
  radii[4] = vec2(0.38, 0.38);

  float weights[5];
  weights[0] = 0.24;
  weights[1] = 0.20;
  weights[2] = 0.22;
  weights[3] = 0.18;
  weights[4] = 0.16;

  vec3 accum = vec3(0.0);

  for (int i = 0; i < 5; i++) {
    float fi = float(i);
    float dir = (i == 1 || i == 3) ? -1.0 : 1.0;

    vec2 wander = vec2(
      0.065 * sin(t * (0.14 + fi * 0.024) * dir + fi * 1.45),
      0.055 * cos(t * (0.11 + fi * 0.019) - fi * 1.12)
    );

    vec2 center = anchors[i] + wander;
    vec2 d = (p - center) / radii[i];
    d.x *= mix(1.0, aspect * 0.68, 0.35);

    float breath = 0.90 + 0.10 * sin(t * (0.28 + fi * 0.05) + fi * 1.9);
    float plume = exp(-dot(d, d) * 1.55) * breath;
    accum += uColors[i] * (plume * weights[i]);
  }

  return accum;
}

void main() {
  vec2 uv = vUv;
  float aspect = clamp(uResolution.x / max(1.0, uResolution.y), 0.75, 2.4);
  float t = uTime;

  // Single-pass mist + analytical edge prismatic dispersion (-67% ALU/px vs 3x sampling)
  float disp = (0.004 + 0.009 * uRefraction) * (0.35 + 0.65 * uChromaticIntensity);
  vec2 dispDir = normalize(uv - vec2(0.5) + vec2(0.001));

  vec3 cCenter = sampleMistField(uv, t, aspect);
  float edgeDisp = clamp(uChromaticIntensity * 0.78, 0.0, 0.85);
  float radialSpread = clamp(length(uv - vec2(0.5)) * 1.4, 0.0, 1.0);
  vec3 chromaShift = vec3(
    dot(dispDir, vec2(0.7, 0.3)),
    0.0,
    -dot(dispDir, vec2(0.7, 0.3))
  ) * (disp * 22.0 * radialSpread * edgeDisp);
  vec3 mist = clamp(cCenter + cCenter * chromaShift, 0.0, 1.5);

  // Whisper-gentle cursor warmth so the glass feels tactile without distraction
  vec2 dPtr = vec2((uv.x - uPointer.x) * aspect, uv.y - uPointer.y);
  float ptrSoft = exp(-dot(dPtr, dPtr) * 3.8) * uPointerInfluence;
  vec3 avgTint = (uColors[0] + uColors[2] + uColors[3]) * 0.3333;
  mist += mix(vec3(0.85, 0.90, 0.98), avgTint, 0.6) * (ptrSoft * 0.075);

  // Deep calm reading sanctuary in the center so typography remains effortlessly crisp
  vec2 centered = (uv - vec2(0.52, 0.50)) * vec2(1.15, 1.0);
  float centerQuiet = smoothstep(0.06, 0.64, length(centered));
  float spatialPresence = mix(0.44, 1.0, centerQuiet);

  // Subtle bottom-horizon pearl whisper mirroring the Luixiang notch DNA
  float bottomBreath = exp(-pow(uv.y / 0.24, 1.75)) * smoothstep(0.04, 0.32, uv.x) * smoothstep(0.96, 0.68, uv.x);
  vec3 horizonWhisper = mix(avgTint, vec3(0.92, 0.95, 1.0), 0.32) * (bottomBreath * 0.14);

  // Restrained intensity scaling + smooth filmic rolloff (zero neon blowout)
  float gain = clamp(uIntensity, 0.0, 1.0) * 0.62;
  vec3 color = (mist * spatialPresence + horizonWhisper) * gain;
  color = color / (1.0 + color * 1.15);

  // Soft outer corner vignette keeps frame edges refined
  float edgeVignette = smoothstep(0.0, 0.14, uv.x) * smoothstep(1.0, 0.86, uv.x) *
                       smoothstep(0.0, 0.10, uv.y) * smoothstep(1.0, 0.90, uv.y);
  color *= mix(0.76, 1.0, edgeVignette);

  float lum = max(max(color.r, color.g), color.b);
  float alpha = clamp(lum * 1.35, 0.0, 0.42) * smoothstep(0.0, 0.04, uIntensity);

  gl_FragColor = vec4(color, alpha);
}
`;

interface InternalResources {
  gl: WebGLRenderingContext;
  program: WebGLProgram;
  vert: WebGLShader;
  frag: WebGLShader;
  quadBuffer: WebGLBuffer | null;
  aPosLoc: number;
  uResolutionLoc: WebGLUniformLocation | null;
  uTimeLoc: WebGLUniformLocation | null;
  uIntensityLoc: WebGLUniformLocation | null;
  uRefractionLoc: WebGLUniformLocation | null;
  uChromaticIntensityLoc: WebGLUniformLocation | null;
  uPointerLoc: WebGLUniformLocation | null;
  uPointerInfluenceLoc: WebGLUniformLocation | null;
  uColorsLoc: WebGLUniformLocation | null;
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

function initResources(gl: WebGLRenderingContext): InternalResources | null {
  const vert = compileShader(gl, gl.VERTEX_SHADER, VERTEX_SHADER_SRC);
  const frag = compileShader(gl, gl.FRAGMENT_SHADER, AMBIENT_FRAGMENT_SHADER_SRC);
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

  const quadBuffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quadBuffer);
  gl.bufferData(
    gl.ARRAY_BUFFER,
    new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
    gl.STATIC_DRAW
  );

  return {
    gl,
    program,
    vert,
    frag,
    quadBuffer,
    aPosLoc: gl.getAttribLocation(program, 'aPos'),
    uResolutionLoc: gl.getUniformLocation(program, 'uResolution'),
    uTimeLoc: gl.getUniformLocation(program, 'uTime'),
    uIntensityLoc: gl.getUniformLocation(program, 'uIntensity'),
    uRefractionLoc: gl.getUniformLocation(program, 'uRefraction'),
    uChromaticIntensityLoc: gl.getUniformLocation(program, 'uChromaticIntensity'),
    uPointerLoc: gl.getUniformLocation(program, 'uPointer'),
    uPointerInfluenceLoc: gl.getUniformLocation(program, 'uPointerInfluence'),
    uColorsLoc: gl.getUniformLocation(program, 'uColors'),
  };
}

function disposeResources(r: InternalResources) {
  if (r.quadBuffer) r.gl.deleteBuffer(r.quadBuffer);
  r.gl.deleteProgram(r.program);
  r.gl.deleteShader(r.vert);
  r.gl.deleteShader(r.frag);
}

export function packColorsNorm(colors: RgbTuple[], out?: Float32Array): Float32Array {
  const arr = out ?? new Float32Array(15);
  for (let i = 0; i < 5; i++) {
    const c = colors[i] ?? colors[0] ?? [140, 155, 220];
    arr[i * 3] = c[0] / 255;
    arr[i * 3 + 1] = c[1] / 255;
    arr[i * 3 + 2] = c[2] / 255;
  }
  return arr;
}

export function createWebGLAmbientBackdrop(
  canvas: HTMLCanvasElement,
  onContextChange?: (lost: boolean) => void
): WebGLAmbientBackdropController | null {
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

  const rendererInfo = String(gl.getParameter(gl.RENDERER) ?? '');
  const isSoftwareGl = /swiftshader|llvmpipe|software|mesa/i.test(rendererInfo);

  let resources = initResources(gl);
  if (!resources) return null;

  let contextLost = false;

  const handleContextLost = (e: Event) => {
    e.preventDefault();
    contextLost = true;
    onContextChange?.(true);
  };

  const handleContextRestored = () => {
    resources = initResources(gl);
    contextLost = resources === null;
    onContextChange?.(contextLost);
  };

  canvas.addEventListener('webglcontextlost', handleContextLost, false);
  canvas.addEventListener('webglcontextrestored', handleContextRestored, false);

  const render = (u: AmbientBackdropUniforms) => {
    if (contextLost || !resources) return;

    // Quarter-resolution FBO keeps atmospheric mist silky with minimal GPU fillrate
    const scale = isSoftwareGl ? 0.2 : 0.25;
    const targetW = Math.max(80, Math.round(u.width * scale));
    const targetH = Math.max(56, Math.round(u.height * scale));

    if (canvas.width !== targetW || canvas.height !== targetH) {
      canvas.width = targetW;
      canvas.height = targetH;
    }

    const r = resources;
    r.gl.viewport(0, 0, targetW, targetH);
    r.gl.clearColor(0, 0, 0, 0);
    r.gl.clear(r.gl.COLOR_BUFFER_BIT);

    r.gl.useProgram(r.program);
    r.gl.bindBuffer(r.gl.ARRAY_BUFFER, r.quadBuffer);
    r.gl.enableVertexAttribArray(r.aPosLoc);
    r.gl.vertexAttribPointer(r.aPosLoc, 2, r.gl.FLOAT, false, 0, 0);

    if (r.uResolutionLoc) r.gl.uniform2f(r.uResolutionLoc, targetW, targetH);
    if (r.uTimeLoc) r.gl.uniform1f(r.uTimeLoc, u.time);
    if (r.uIntensityLoc) r.gl.uniform1f(r.uIntensityLoc, u.intensity);
    if (r.uRefractionLoc) r.gl.uniform1f(r.uRefractionLoc, u.refraction);
    if (r.uChromaticIntensityLoc) r.gl.uniform1f(r.uChromaticIntensityLoc, u.chromaticIntensity);
    if (r.uPointerLoc) r.gl.uniform2f(r.uPointerLoc, u.pointerX, u.pointerY);
    if (r.uPointerInfluenceLoc) r.gl.uniform1f(r.uPointerInfluenceLoc, u.pointerInfluence);
    if (r.uColorsLoc) r.gl.uniform3fv(r.uColorsLoc, u.colorsNorm);

    r.gl.drawArrays(r.gl.TRIANGLES, 0, 6);
  };

  const clear = () => {
    if (contextLost || !resources) return;
    resources.gl.clearColor(0, 0, 0, 0);
    resources.gl.clear(resources.gl.COLOR_BUFFER_BIT);
  };

  const dispose = () => {
    canvas.removeEventListener('webglcontextlost', handleContextLost, false);
    canvas.removeEventListener('webglcontextrestored', handleContextRestored, false);
    if (resources) {
      const activeGl = resources.gl;
      disposeResources(resources);
      resources = null;
      const loseExt = activeGl.getExtension('WEBGL_lose_context');
      loseExt?.loseContext();
    }
    canvas.width = 0;
    canvas.height = 0;
  };

  return {
    isSoftwareGl,
    isContextLost: () => contextLost,
    render,
    clear,
    dispose,
  };
}
