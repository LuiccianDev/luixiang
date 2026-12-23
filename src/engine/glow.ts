import type {
  AuroraPresetId,
  BackdropMode,
  LivingGlowUniforms,
  LyricsStatus,
  MiniNotchIdleMode,
  MiniNotchMode,
  MiniNotchSpec,
  RgbTuple,
  SpringParams,
  ThemeId,
} from '../config/types';

/**
 * Splits a dictation phrase into clean word tokens for progressive word-by-word reveal.
 */
export function splitDictationWords(phrase: string): string[] {
  return phrase
    .trim()
    .split(/\s+/)
    .filter(Boolean);
}

/**
 * Returns the currently visible slice of words along with progress metadata.
 */
export function getVisibleDictationWords(
  phrase: string,
  wordCount: number
): { words: string[]; total: number; isComplete: boolean } {
  const all = splitDictationWords(phrase);
  const clamped = Math.max(0, Math.min(all.length, Math.floor(wordCount)));
  return {
    words: all.slice(0, clamped),
    total: all.length,
    isComplete: clamped >= all.length && all.length > 0,
  };
}

/**
 * Computes Ask AI luminous activity amplitude (0..1) from mode, typing impulse,
 * and active writing/composition state so the WebGL mist always has refined harmonic body.
 */
export function sampleAiActivityAmplitude(
  t: number,
  aiMode: 'idle' | 'streaming' | 'answered',
  typingBoost = 0,
  isComposing = false
): number {
  const safeBoost = Math.max(0, Math.min(1, typingBoost));

  if (aiMode === 'streaming') {
    const cadence = 0.62 + 0.16 * Math.sin(t * 3.2) + 0.08 * Math.sin(t * 6.1 + 0.9);
    return Math.min(0.94, Math.max(0.42, cadence + safeBoost * 0.16));
  }

  if (aiMode === 'answered') {
    const settle = 0.28 + 0.05 * Math.sin(t * 1.15) + 0.025 * Math.cos(t * 1.9);
    return Math.min(0.86, settle + (isComposing ? 0.14 : 0) + safeBoost * 0.34);
  }

  if (isComposing) {
    const writingBreath =
      0.48 + 0.08 * Math.sin(t * 1.85) + 0.04 * Math.cos(t * 3.1 + 0.7);
    return Math.min(0.88, writingBreath + safeBoost * 0.28);
  }

  // Serene, wallpaper-harmonized idle horizon matching the Mini-Notch resting presence
  const harmonicIdle = 0.34 + 0.06 * Math.sin(t * 1.05) + 0.03 * Math.cos(t * 1.85);
  return Math.min(0.84, harmonicIdle + safeBoost * 0.36);
}

export const DEFAULT_SPRING_PARAMS: SpringParams = {
  stiffness: 180,
  damping: 14,
  intensity: 1.0,
  refraction: 0.55,
  chromaticIntensity: 0.5,
};

function clampFinite(value: unknown, min: number, max: number, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  return Math.max(min, Math.min(max, value));
}

/**
 * Clamps and validates Living Glow optical & spring physics parameters against
 * supported UI slider bounds.
 */
export function normalizeSpringParams(raw: unknown): SpringParams {
  if (!raw || typeof raw !== 'object') {
    return { ...DEFAULT_SPRING_PARAMS };
  }
  const obj = raw as Partial<SpringParams>;
  return {
    stiffness: Math.round(clampFinite(obj.stiffness, 40, 420, DEFAULT_SPRING_PARAMS.stiffness)),
    damping: Math.round(clampFinite(obj.damping, 4, 36, DEFAULT_SPRING_PARAMS.damping)),
    intensity: Number(clampFinite(obj.intensity, 0.4, 1.5, DEFAULT_SPRING_PARAMS.intensity).toFixed(2)),
    refraction: Number(clampFinite(obj.refraction, 0, 1, DEFAULT_SPRING_PARAMS.refraction).toFixed(2)),
    chromaticIntensity: Number(
      clampFinite(obj.chromaticIntensity, 0, 1, DEFAULT_SPRING_PARAMS.chromaticIntensity).toFixed(2)
    ),
  };
}

export function normalizeAuroraPresetId(value: unknown): AuroraPresetId {
  if (
    value === 'iridescent' ||
    value === 'theme' ||
    value === 'ice' ||
    value === 'mono' ||
    value === 'custom'
  ) {
    return value;
  }
  return 'iridescent';
}

export function normalizeHexColor(value: unknown, fallback = '#E879F9'): string {
  if (typeof value !== 'string') return fallback;
  const trimmed = value.trim();
  return /^#[0-9a-fA-F]{6}$/.test(trimmed) ? trimmed.toUpperCase() : fallback;
}

/**
 * Determines which collapsed Mini-Notch mode should render when pointer is outside the notch:
 * - 'media_clock' when idleMode is 'auto' and music is actively playing
 * - 'ambient_eyes' when idleMode is 'ambient_eyes' or resting / paused
 */
export function resolveMiniNotchMode(
  isPlaying: boolean,
  musicEmpty: boolean,
  idleMode: MiniNotchIdleMode = 'auto'
): MiniNotchMode {
  if (idleMode === 'ambient_eyes') {
    return 'ambient_eyes';
  }
  return isPlaying && !musicEmpty ? 'media_clock' : 'ambient_eyes';
}

/**
 * Determines whether the active track has live synchronized lyrics eligible
 * for the idle Lyrics Pill resting surface.
 */
export function hasActiveSyncedLyrics(params: {
  isPlaying: boolean;
  musicEmpty: boolean;
  lyricsCount: number;
  lyricsStatus?: LyricsStatus;
  nativeDesktop: boolean;
}): boolean {
  const { isPlaying, musicEmpty, lyricsCount, lyricsStatus, nativeDesktop } = params;
  if (!isPlaying || musicEmpty || lyricsCount <= 0) {
    return false;
  }
  if (nativeDesktop) {
    return lyricsStatus === 'synced';
  }
  return lyricsStatus === undefined || lyricsStatus === 'synced';
}

/**
 * Returns deterministic collapsed Mini-Notch dimensions and bottom-edge glow tuning.
 */
export function resolveMiniNotchSpec(mode: MiniNotchMode): MiniNotchSpec {
  if (mode === 'media_clock') {
    return {
      mode: 'media_clock',
      w: 200,
      h: 36,
      r: 17,
      maxLift: 0.22,
      baseAmp: 0.16,
      coreGlowScale: 0,
    };
  }
  return {
    mode: 'ambient_eyes',
    w: 144,
    h: 30,
    r: 15,
    maxLift: 0.56,
    baseAmp: 0.38,
    coreGlowScale: 0.16,
  };
}

export interface EyeGazeOffset {
  x: number;
  y: number;
}

/**
 * Maps desktop cursor coordinates relative to the collapsed notch center into subtle,
 * smoothly bounded eye gaze translation offsets (in CSS px).
 */
export function computeEyeGazeOffset(
  cursorX: number,
  cursorY: number,
  anchorX: number,
  anchorY: number,
  maxX = 5.5,
  maxY = 2.5
): EyeGazeOffset {
  const dx = cursorX - anchorX;
  const dy = cursorY - anchorY;
  const normX = Math.tanh(dx / 320);
  const normY = Math.tanh(dy / 260);
  return {
    x: normX * maxX,
    y: normY * maxY,
  };
}

export interface NotchShadowSpec {
  collapsedBoxShadow: string;
  expandedBoxShadow: string;
  collapsedOpacity: number;
  expandedOpacity: number;
}

/**
 * Computes calm, multi-layered shadow definitions and opacity intensities
 * for collapsed vs expanded notch states across themes and desktop backdrops.
 */
export function resolveNotchShadowSpec(
  _theme: ThemeId,
  backdrop: BackdropMode
): NotchShadowSpec {
  const isLight = backdrop === 'light';
  const collapsedBoxShadow = isLight
    ? '0 8px 20px -6px rgba(15, 23, 42, 0.28), 0 2px 6px -2px rgba(15, 23, 42, 0.16)'
    : '0 10px 24px -8px rgba(0, 0, 0, 0.68), 0 3px 8px -2px rgba(0, 0, 0, 0.42)';

  const expandedOpacity = isLight ? 0.72 : 1.0;
  const collapsedOpacity = isLight ? 0.68 : 0.86;

  return {
    collapsedBoxShadow,
    expandedBoxShadow: isLight
      ? '0 26px 58px -14px rgba(15, 23, 42, 0.42), 0 10px 24px -10px rgba(15, 23, 42, 0.22)'
      : '0 30px 68px -12px rgba(0, 0, 0, 0.88), 0 12px 28px -10px rgba(0, 0, 0, 0.56)',
    collapsedOpacity,
    expandedOpacity,
  };
}

export interface NormalizedPointerResult {
  u: number;
  v: number;
  localX: number;
  localY: number;
  proximity: number;
}

/**
 * Maps viewport pointer coordinates into local normalized shader coordinates for a target rect:
 * - u: 0..1 left -> right
 * - v: 0..1 bottom -> top (matching WebGL vUv)
 * - proximity: 0..1 smooth optical proximity falloff outside the rect
 */
export function normalizePointerToRect(
  clientX: number,
  clientY: number,
  rect: { left: number; top: number; width: number; height: number },
  falloffPx = 220
): NormalizedPointerResult {
  const safeW = Math.max(1, rect.width);
  const safeH = Math.max(1, rect.height);
  const localX = clientX - rect.left;
  const localY = clientY - rect.top;

  const u = Math.max(0, Math.min(1, localX / safeW));
  const v = Math.max(0, Math.min(1, 1 - localY / safeH));

  const dx = localX < 0 ? -localX : localX > safeW ? localX - safeW : 0;
  const dy = localY < 0 ? -localY : localY > safeH ? localY - safeH : 0;
  const dist = Math.hypot(dx, dy);
  const safeFalloff = Math.max(24, falloffPx);
  const norm = Math.max(0, 1 - dist / safeFalloff);
  const proximity = norm * norm * (3 - 2 * norm);

  return { u, v, localX, localY, proximity };
}

export interface GlassDepthProfile {
  cavityDepth: number;
  parallaxStrength: number;
  bevelThickness: number;
}

/**
 * Computes physical glass cavity depth, parallax scale, and bevel thickness
 * as the notch transitions from collapsed (0) to expanded (1).
 */
export function computeGlassDepthProfile(
  expandAmount: number,
  refraction = 0.55
): GlassDepthProfile {
  const e = Math.max(0, Math.min(1, expandAmount));
  const r = Math.max(0, Math.min(1, refraction));
  const smoothE = e * e * (3 - 2 * e);
  return {
    cavityDepth: 0.22 + smoothE * 0.78,
    parallaxStrength: (0.012 + smoothE * 0.036) * (0.35 + 0.65 * r),
    bevelThickness: 0.28 + smoothE * 0.54,
  };
}

/**
 * Packs simulation state into a flat uniform struct shared by WebGL, Canvas 2D, and Rust WGSL export.
 */
export function buildGlowUniforms(params: {
  width: number;
  height: number;
  cornerRadius?: number;
  time: number;
  amp: number;
  maxLift: number;
  intensity: number;
  coreGlowScale?: number;
  refraction?: number;
  chromaticIntensity?: number;
  pointerX?: number;
  pointerY?: number;
  pointerInfluence?: number;
  expandAmount?: number;
  lobeLifts: number[];
  colors: RgbTuple[];
  outColorsNorm?: Float32Array;
}): LivingGlowUniforms {
  const safeWidth = Math.max(1, Math.round(params.width));
  const safeHeight = Math.max(1, Math.round(params.height));
  const safeCornerRadius = Math.max(
    0,
    Math.min(Math.min(safeWidth * 0.5, safeHeight), params.cornerRadius ?? 22)
  );
  const safeAmp = Math.max(0, Math.min(1.35, params.amp));
  const safeIntensity = Math.max(0.25, Math.min(1.6, params.intensity));
  const safeMaxLift = Math.max(0.1, Math.min(1.0, params.maxLift));
  const safeCoreScale = Math.max(0, Math.min(1.2, params.coreGlowScale ?? 1.0));
  const safeRefraction = Math.max(0, Math.min(1.0, params.refraction ?? 0.55));
  const safeChromatic = Math.max(0, Math.min(1.0, params.chromaticIntensity ?? 0.5));
  const safePointerX = Math.max(0, Math.min(1, params.pointerX ?? 0.5));
  const safePointerY = Math.max(0, Math.min(1, params.pointerY ?? 0.25));
  const safePointerInf = Math.max(0, Math.min(1, params.pointerInfluence ?? 0));
  const safeExpandAmount = Math.max(0, Math.min(1.0, params.expandAmount ?? 1.0));

  const lobeLifts: [number, number, number, number, number] = [0, 0, 0, 0, 0];
  const colorsNorm =
    params.outColorsNorm && params.outColorsNorm.length >= 15
      ? params.outColorsNorm
      : new Float32Array(15);

  for (let i = 0; i < 5; i++) {
    lobeLifts[i] = Math.max(0, Math.min(1.5, params.lobeLifts[i] ?? safeAmp));
    const rgb = params.colors[i] ?? params.colors[0] ?? [56, 189, 248];
    colorsNorm[i * 3] = Math.max(0, Math.min(1, rgb[0] / 255));
    colorsNorm[i * 3 + 1] = Math.max(0, Math.min(1, rgb[1] / 255));
    colorsNorm[i * 3 + 2] = Math.max(0, Math.min(1, rgb[2] / 255));
  }

  // Soft pearl bottom core fades nearly away in silence and blooms gently on vocal/music peaks
  const rawCore = Math.max(
    0.02,
    Math.min(0.92, 0.03 + safeAmp * 0.78 * safeIntensity)
  );
  const coreGlow = rawCore * safeCoreScale;

  return {
    width: safeWidth,
    height: safeHeight,
    cornerRadius: safeCornerRadius,
    time: params.time,
    amp: safeAmp,
    maxLift: safeMaxLift,
    intensity: safeIntensity,
    coreGlow,
    refraction: safeRefraction,
    chromaticIntensity: safeChromatic,
    pointerX: safePointerX,
    pointerY: safePointerY,
    pointerInfluence: safePointerInf,
    expandAmount: safeExpandAmount,
    lobeLifts,
    colorsNorm,
  };
}

export interface FixedQuarterFboSize {
  canvasW: number;
  canvasH: number;
  depthW: number;
  depthH: number;
}

/**
 * Computes a fixed 1/4-resolution WebGL buffer & depth FBO size quantized to a stable
 * envelope so hover/open spring animations never trigger per-frame texImage2D reallocations.
 */
export function resolveFixedQuarterFboSize(
  envelopeWidth: number,
  envelopeHeight: number,
  isSoftwareGl = false
): FixedQuarterFboSize {
  const safeW = Math.max(144, envelopeWidth);
  const safeH = Math.max(30, envelopeHeight);

  // Quantize to 16px steps at 1/4 scale so collapsed <-> expanded hover keeps a steady buffer
  const rawCanvasW = Math.ceil((safeW * 0.25) / 16) * 16;
  const rawCanvasH = Math.ceil((safeH * 0.25) / 8) * 8;

  const minW = isSoftwareGl ? 128 : 160;
  const minH = isSoftwareGl ? 40 : 48;
  const maxW = isSoftwareGl ? 192 : 240;
  const maxH = isSoftwareGl ? 64 : 80;

  const canvasW = Math.max(minW, Math.min(maxW, rawCanvasW));
  const canvasH = Math.max(minH, Math.min(maxH, rawCanvasH));

  // Depth-buffer FBO strictly fixed at 1/4-res envelope (max 128x48, quantized to 16px)
  const depthW = Math.max(64, Math.min(128, Math.ceil((canvasW * 0.5) / 16) * 16));
  const depthH = Math.max(24, Math.min(48, Math.ceil((canvasH * 0.5) / 8) * 8));

  return { canvasW, canvasH, depthW, depthH };
}

/**
 * Determines whether LivingGlowLayer should snapshot the current WebGL frame to 2D
 * and dispose its WebGL2 context after rendering.
 */
export function shouldHibernateGlowFrame(params: {
  reducedMotion: boolean;
  silentIdleNow: boolean;
  silentIdleStartTs: number | null;
  now: number;
  hibernateDelayMs: number;
}): boolean {
  const { reducedMotion, silentIdleNow, silentIdleStartTs, now, hibernateDelayMs } = params;
  if (reducedMotion) return true;
  if (silentIdleNow && silentIdleStartTs !== null && now - silentIdleStartTs >= hibernateDelayMs) {
    return true;
  }
  return false;
}

/**
 * Determines whether a hibernated LivingGlowLayer should wake up and recreate its WebGL2 context.
 * Never wakes while `!visible`; wakes when becoming visible again, switching away from WebGL,
 * entering active (non-reduced, non-silent-idle) rendering, or when visual props change while visible.
 */
export function shouldWakeHibernatedGlow(params: {
  visible: boolean;
  wasVisible: boolean;
  engineMode: 'webgl' | 'canvas' | 'css';
  reducedMotion: boolean;
  isSilentIdleCollapsed: boolean;
  visualPropsChanged: boolean;
}): boolean {
  const {
    visible,
    wasVisible,
    engineMode,
    reducedMotion,
    isSilentIdleCollapsed,
    visualPropsChanged,
  } = params;
  if (!visible) return false;
  if (!wasVisible) return true;
  if (engineMode !== 'webgl') return true;
  if (!reducedMotion && !isSilentIdleCollapsed) return true;
  if (visualPropsChanged) return true;
  return false;
}


