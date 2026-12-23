import type {
  NotchEyeConfig,
  NotchEyeGestureId,
  NotchEyeMoodState,
  NotchEyePersonality,
  NotchEyeStyleMode,
  RgbTuple,
} from '../config/types';
import { computeEyeGazeOffset } from './glow';

export interface NotchEyeGestureDefinition {
  id: NotchEyeGestureId;
  title: string;
  shortLabel: string;
  description: string;
  triggerHint: string;
  defaultDurationMs: number;
}

export const NOTCH_EYE_GESTURE_DEFINITIONS: NotchEyeGestureDefinition[] = [
  {
    id: 'wink',
    title: 'Guiño cómplice y parpadeo doble',
    shortLabel: 'Guiño',
    description:
      'Cierra un ojo en arco suave con una leve inclinación mientras el otro permanece atento, combinado con parpadeos dobles naturales.',
    triggerHint: 'Espontáneo en reposo y prueba manual',
    defaultDurationMs: 1450,
  },
  {
    id: 'happy',
    title: 'Ojos felices arqueados (^ ^)',
    shortLabel: '^ ^',
    description:
      'Transforma ambos ojos en arcos alegres estilo ^ ^ con un ligero rebote ascendente.',
    triggerHint: 'Al completar Pomodoro, tareas o Action Ring',
    defaultDurationMs: 2100,
  },
  {
    id: 'curious',
    title: 'Mirada curiosa e inclinación',
    shortLabel: 'Curioso',
    description:
      'Entrecierra un ojo mientras abre ligeramente el opuesto e inclina la mirada hacia la dirección del puntero.',
    triggerHint: 'Al acercar el cursor al notch o alternar contexto',
    defaultDurationMs: 1950,
  },
  {
    id: 'sleepy',
    title: 'Ojos somnolientos por inactividad',
    shortLabel: 'Sueño',
    description:
      'Párpados relajados en media luna descendente con respiración lenta tras un periodo sin actividad.',
    triggerHint: 'Tras umbral de inactividad o enfoque Silencio/Sueño',
    defaultDurationMs: 2800,
  },
  {
    id: 'starry',
    title: 'Ojos de brillo estelar (✦)',
    shortLabel: 'Estrella',
    description:
      'Pupilas geométricas en estrella de cuatro puntas con destello sutil para momentos de logro o respuesta IA.',
    triggerHint: 'Al completar logros o recibir respuesta de Ask AI',
    defaultDurationMs: 2150,
  },
];

export const DEFAULT_NOTCH_EYE_CONFIG: NotchEyeConfig = {
  enabled: true,
  personality: 'balanced',
  gazeTracking: true,
  doubleBlinkEnabled: true,
  idleSleepSec: 25,
  autoContextReactions: true,
  styleMode: 'oled_white',
  gestures: {
    wink: true,
    happy: true,
    curious: true,
    sleepy: true,
    starry: true,
  },
};

export interface NotchEyePersonalityProfile {
  spontaneousMinSec: number;
  spontaneousMaxSec: number;
  blinkIntervalMinSec: number;
  blinkIntervalMaxSec: number;
  doubleBlinkRatio: number;
  maxTiltDeg: number;
}

export function resolveNotchEyePersonalityProfile(
  personality: NotchEyePersonality
): NotchEyePersonalityProfile {
  switch (personality) {
    case 'calm':
      return {
        spontaneousMinSec: 9.0,
        spontaneousMaxSec: 15.0,
        blinkIntervalMinSec: 3.4,
        blinkIntervalMaxSec: 5.4,
        doubleBlinkRatio: 0.22,
        maxTiltDeg: 3.5,
      };
    case 'playful':
      return {
        spontaneousMinSec: 3.6,
        spontaneousMaxSec: 6.8,
        blinkIntervalMinSec: 2.2,
        blinkIntervalMaxSec: 3.8,
        doubleBlinkRatio: 0.42,
        maxTiltDeg: 6.5,
      };
    case 'balanced':
    default:
      return {
        spontaneousMinSec: 5.8,
        spontaneousMaxSec: 10.2,
        blinkIntervalMinSec: 2.8,
        blinkIntervalMaxSec: 4.6,
        doubleBlinkRatio: 0.32,
        maxTiltDeg: 5.0,
      };
  }
}

export function normalizeNotchEyeConfig(raw: unknown): NotchEyeConfig {
  const src = (raw && typeof raw === 'object' ? raw : {}) as Partial<NotchEyeConfig>;
  const rawGestures = (src.gestures && typeof src.gestures === 'object'
    ? src.gestures
    : {}) as Partial<Record<NotchEyeGestureId, boolean>>;

  const personality: NotchEyePersonality =
    src.personality === 'calm' || src.personality === 'playful' || src.personality === 'balanced'
      ? src.personality
      : DEFAULT_NOTCH_EYE_CONFIG.personality;

  const styleMode: NotchEyeStyleMode =
    src.styleMode === 'wallpaper_tint' || src.styleMode === 'oled_white'
      ? src.styleMode
      : DEFAULT_NOTCH_EYE_CONFIG.styleMode;

  const idleSleepSec =
    typeof src.idleSleepSec === 'number' && Number.isFinite(src.idleSleepSec)
      ? Math.max(10, Math.min(120, Math.round(src.idleSleepSec)))
      : DEFAULT_NOTCH_EYE_CONFIG.idleSleepSec;

  return {
    enabled: typeof src.enabled === 'boolean' ? src.enabled : DEFAULT_NOTCH_EYE_CONFIG.enabled,
    personality,
    gazeTracking:
      typeof src.gazeTracking === 'boolean'
        ? src.gazeTracking
        : DEFAULT_NOTCH_EYE_CONFIG.gazeTracking,
    doubleBlinkEnabled:
      typeof src.doubleBlinkEnabled === 'boolean'
        ? src.doubleBlinkEnabled
        : DEFAULT_NOTCH_EYE_CONFIG.doubleBlinkEnabled,
    idleSleepSec,
    autoContextReactions:
      typeof src.autoContextReactions === 'boolean'
        ? src.autoContextReactions
        : DEFAULT_NOTCH_EYE_CONFIG.autoContextReactions,
    styleMode,
    gestures: {
      wink:
        typeof rawGestures.wink === 'boolean'
          ? rawGestures.wink
          : DEFAULT_NOTCH_EYE_CONFIG.gestures.wink,
      happy:
        typeof rawGestures.happy === 'boolean'
          ? rawGestures.happy
          : DEFAULT_NOTCH_EYE_CONFIG.gestures.happy,
      curious:
        typeof rawGestures.curious === 'boolean'
          ? rawGestures.curious
          : DEFAULT_NOTCH_EYE_CONFIG.gestures.curious,
      sleepy:
        typeof rawGestures.sleepy === 'boolean'
          ? rawGestures.sleepy
          : DEFAULT_NOTCH_EYE_CONFIG.gestures.sleepy,
      starry:
        typeof rawGestures.starry === 'boolean'
          ? rawGestures.starry
          : DEFAULT_NOTCH_EYE_CONFIG.gestures.starry,
    },
  };
}

export function resolveNotchEyeColor(
  styleMode: NotchEyeStyleMode,
  targetPalette?: RgbTuple[]
): string {
  if (styleMode !== 'wallpaper_tint' || !targetPalette || targetPalette.length === 0) {
    return '#FFFFFF';
  }
  const c = targetPalette[1] ?? targetPalette[0] ?? [255, 255, 255];
  // Blend 20% accent into pure white so high-contrast OLED legibility stays crisp (> 15:1 on #000)
  const r = Math.round(255 * 0.8 + Math.min(255, Math.max(0, c[0])) * 0.2);
  const g = Math.round(255 * 0.8 + Math.min(255, Math.max(0, c[1])) * 0.2);
  const b = Math.round(255 * 0.8 + Math.min(255, Math.max(0, c[2])) * 0.2);
  return `rgb(${r}, ${g}, ${b})`;
}

export function getGestureDurationMs(gesture: NotchEyeGestureId): number {
  const def = NOTCH_EYE_GESTURE_DEFINITIONS.find((d) => d.id === gesture);
  return def ? def.defaultDurationMs : 1800;
}

export function pickNextSpontaneousEyeMood(
  config: NotchEyeConfig,
  seed = 0.5
): NotchEyeMoodState {
  if (!config.enabled) return 'blink';

  const pool: NotchEyeGestureId[] = [];
  if (config.gestures.wink) pool.push('wink');
  if (config.gestures.curious) pool.push('curious');
  if (config.gestures.happy && config.personality !== 'calm') pool.push('happy');
  if (config.gestures.starry && config.personality === 'playful') pool.push('starry');

  if (pool.length === 0) {
    return config.doubleBlinkEnabled ? 'double_blink' : 'blink';
  }

  const clampedSeed = Math.max(0, Math.min(0.9999, seed));
  const idx = Math.floor(clampedSeed * pool.length);
  return pool[idx] ?? 'wink';
}

export function shouldEnterSleepyIdle(params: {
  config: NotchEyeConfig;
  idleMs: number;
  silentFocusActive: boolean;
  hasActiveManualPreview: boolean;
}): boolean {
  const { config, idleMs, silentFocusActive, hasActiveManualPreview } = params;
  if (!config.enabled || !config.gestures.sleepy || hasActiveManualPreview) {
    return false;
  }
  if (config.autoContextReactions && silentFocusActive) {
    return true;
  }
  if (config.autoContextReactions && idleMs >= config.idleSleepSec * 1000) {
    return true;
  }
  return false;
}

export interface NotchEyePoseOutput {
  mood: NotchEyeMoodState;
  clusterX: number;
  clusterY: number;
  clusterRotateDeg: number;
  clusterScale: number;
  leftPillOpacity: number;
  rightPillOpacity: number;
  leftScaleX: number;
  leftScaleY: number;
  rightScaleX: number;
  rightScaleY: number;
  happyOpacity: number;
  happyScale: number;
  winkArcOpacity: number;
  sleepyOpacity: number;
  starryOpacity: number;
  starryScale: number;
  starryRotateDeg: number;
}

export function evaluateNotchEyePose(params: {
  mood: NotchEyeMoodState;
  moodProgress: number; // 0..1 within active gesture/blink
  blinkFactor: number; // 0 = open, 1 = closed
  curX: number;
  curY: number;
  timeSec: number;
  maxTiltDeg: number;
  pointerBiasX?: number; // -1..1 for curious tilt direction
  reducedMotion: boolean;
}): NotchEyePoseOutput {
  const {
    mood,
    moodProgress,
    blinkFactor,
    curX,
    curY,
    timeSec,
    maxTiltDeg,
    pointerBiasX = 1,
    reducedMotion,
  } = params;

  const p = Math.max(0, Math.min(1, moodProgress));
  // Smooth bell envelope: fast ease-in (0..0.18), steady hold (0.18..0.82), soft ease-out (0.82..1)
  const envelope =
    p < 0.18
      ? Math.sin((p / 0.18) * (Math.PI * 0.5))
      : p > 0.82
        ? Math.sin(((1 - p) / 0.18) * (Math.PI * 0.5))
        : 1;

  const baseScaleY = Math.max(0.08, 1 - Math.max(0, Math.min(1, blinkFactor)) * 0.92);
  const breatheY = reducedMotion || mood === 'idle' ? 0 : Math.sin(timeSec * 1.45) * 0.25;

  const pose: NotchEyePoseOutput = {
    mood,
    clusterX: curX,
    clusterY: curY + breatheY,
    clusterRotateDeg: 0,
    clusterScale: 1,
    leftPillOpacity: 1,
    rightPillOpacity: 1,
    leftScaleX: 1,
    leftScaleY: baseScaleY,
    rightScaleX: 1,
    rightScaleY: baseScaleY,
    happyOpacity: 0,
    happyScale: 0.85,
    winkArcOpacity: 0,
    sleepyOpacity: 0,
    starryOpacity: 0,
    starryScale: 0.72,
    starryRotateDeg: 0,
  };

  if (mood === 'wink') {
    const e = reducedMotion ? 1 : envelope;
    pose.rightPillOpacity = 1 - e;
    pose.winkArcOpacity = e;
    pose.leftScaleX = 1 + 0.08 * e;
    pose.leftScaleY = Math.min(1.1, baseScaleY + 0.06 * e);
    pose.clusterRotateDeg = -maxTiltDeg * 0.78 * e;
    pose.clusterY += -0.35 * e;
    return pose;
  }

  if (mood === 'happy') {
    const e = reducedMotion ? 1 : envelope;
    const bounce = reducedMotion ? 0 : Math.sin(p * Math.PI * 2) * 0.65;
    pose.leftPillOpacity = 1 - e;
    pose.rightPillOpacity = 1 - e;
    pose.happyOpacity = e;
    pose.happyScale = 0.88 + 0.16 * e;
    pose.clusterY += -0.75 * e + bounce;
    pose.clusterScale = 1 + 0.04 * e;
    return pose;
  }

  if (mood === 'curious') {
    const e = reducedMotion ? 1 : envelope;
    const dir = pointerBiasX < -0.15 ? -1 : 1;
    pose.clusterRotateDeg = dir * maxTiltDeg * e;
    if (dir >= 0) {
      pose.leftScaleY = Math.max(0.56, baseScaleY * (1 - 0.36 * e));
      pose.rightScaleY = Math.min(1.16, baseScaleY * (1 + 0.14 * e));
      pose.rightScaleX = 1 + 0.08 * e;
    } else {
      pose.rightScaleY = Math.max(0.56, baseScaleY * (1 - 0.36 * e));
      pose.leftScaleY = Math.min(1.16, baseScaleY * (1 + 0.14 * e));
      pose.leftScaleX = 1 + 0.08 * e;
    }
    pose.clusterX += dir * 0.65 * e;
    return pose;
  }

  if (mood === 'sleepy') {
    const e = reducedMotion ? 1 : Math.min(1, p * 2.4);
    const slowSigh = reducedMotion ? 0 : Math.sin(timeSec * 0.95) * 0.55;
    pose.leftPillOpacity = 1 - e;
    pose.rightPillOpacity = 1 - e;
    pose.sleepyOpacity = e;
    pose.clusterY += 0.9 * e + slowSigh;
    pose.clusterRotateDeg = -1.6 * e;
    return pose;
  }

  if (mood === 'starry') {
    const e = reducedMotion ? 1 : envelope;
    const shimmer = reducedMotion ? 1 : 0.96 + Math.sin(timeSec * 7.5) * 0.08;
    pose.leftPillOpacity = 1 - e;
    pose.rightPillOpacity = 1 - e;
    pose.starryOpacity = e;
    pose.starryScale = (0.86 + 0.22 * e) * shimmer;
    pose.starryRotateDeg = reducedMotion ? 0 : Math.sin(timeSec * 2.4) * 8 * e;
    pose.clusterScale = 1 + 0.05 * e;
    return pose;
  }

  return pose;
}

export function resolveCursorTargetForEyes(params: {
  config: NotchEyeConfig;
  pointerX: number;
  pointerY: number;
  pointerActive: boolean;
  anchorX: number;
  anchorY: number;
  reducedMotion: boolean;
}): { x: number; y: number; biasX: number; proximity: number } {
  const { config, pointerX, pointerY, pointerActive, anchorX, anchorY, reducedMotion } = params;
  if (reducedMotion || !config.gazeTracking || !pointerActive) {
    return { x: 0, y: 0, biasX: 1, proximity: 0 };
  }
  const gaze = computeEyeGazeOffset(pointerX, pointerY, anchorX, anchorY, 4.0, 1.85);
  const dx = pointerX - anchorX;
  const dy = pointerY - anchorY;
  const dist = Math.hypot(dx, dy);
  const proximity = Math.max(0, Math.min(1, 1 - dist / 240));
  const biasX = Math.abs(dx) < 8 ? 1 : Math.max(-1, Math.min(1, dx / 120));
  return { x: gaze.x, y: gaze.y, biasX, proximity };
}

/**
 * Computes the single timeout delay (in ms) until the next scheduled eye event
 * (blink, spontaneous gesture, or sleepy idle threshold) during settled resting idle.
 * Returns `null` when no timed eye event is pending (e.g., reduced motion with sleepy disabled).
 */
export function computeNextIdleEyeEventDelayMs(params: {
  config: NotchEyeConfig;
  prefersReducedMotion: boolean;
  blinkCountdownSec: number;
  spontaneousCountdownSec: number;
  idleMs: number;
  hasActivityTracker: boolean;
  silentFocusActive: boolean;
  hasActiveManualPreview: boolean;
}): number | null {
  const {
    config,
    prefersReducedMotion,
    blinkCountdownSec,
    spontaneousCountdownSec,
    idleMs,
    hasActivityTracker,
    silentFocusActive,
    hasActiveManualPreview,
  } = params;

  let nextDelayMs = Number.POSITIVE_INFINITY;

  if (!prefersReducedMotion) {
    nextDelayMs = Math.min(nextDelayMs, Math.max(0, blinkCountdownSec * 1000));
    if (config.enabled) {
      nextDelayMs = Math.min(nextDelayMs, Math.max(0, spontaneousCountdownSec * 1000));
    }
  }

  if (
    hasActivityTracker &&
    config.enabled &&
    config.gestures.sleepy &&
    config.autoContextReactions &&
    !hasActiveManualPreview &&
    !silentFocusActive
  ) {
    const remainingToSleepMs = Math.max(0, config.idleSleepSec * 1000 - Math.max(0, idleMs));
    nextDelayMs = Math.min(nextDelayMs, remainingToSleepMs);
  }

  if (!Number.isFinite(nextDelayMs)) {
    return null;
  }
  return Math.max(16, Math.ceil(nextDelayMs));
}
