import type { AudioSimMode, MusicGrooveId, RgbTuple } from '../config/types';
import { sampleMusicRhythmFrame } from './rhythm';

export type InnerRimTriggerMode = 'idle' | 'music' | 'high_freq' | 'dual';

export interface InnerRimTriggerInput {
  isPlaying: boolean;
  musicEmpty: boolean;
  highFrequencyMode: boolean;
  audioMode: AudioSimMode;
  micActive: boolean;
}

export interface InnerRimTriggerState {
  active: boolean;
  mode: InnerRimTriggerMode;
  musicActive: boolean;
  highFreqActive: boolean;
}

export interface InnerRimFrameInput {
  timeSec: number;
  trigger: InnerRimTriggerState;
  bpm: number;
  groove: MusicGrooveId;
  isPlaying: boolean;
  musicEmpty: boolean;
  micRms: number;
  intensity: number;
  reducedMotion: boolean;
}

export interface InnerRimFrame {
  active: boolean;
  mode: InnerRimTriggerMode;
  /** Primary traveling sheen center [0..1] along horizontal/perimeter axis */
  sweepA: number;
  /** Secondary counter-drifting harmonic sheen center [0..1] */
  sweepB: number;
  /** Subtle razor-fine inner hairline opacity (strictly bounded <= 0.42, zero neon) */
  rimOpacity: number;
  /** Ultra-soft inner glass bevel veil opacity (strictly bounded <= 0.16) */
  veilOpacity: number;
  /** Harmonic energy envelope [0..1] modulating specular reach */
  energy: number;
  /** Instantaneous angular/linear motion cadence (0 under reduced motion or idle) */
  phaseRate: number;
}

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.max(min, Math.min(max, value));
}

/**
 * Determines whether the subtle inner-border shimmer should be active based on
 * live music playback and high-frequency mode (explicit toggle, loud audio mode, or active mic).
 */
export function resolveInnerRimTriggerState(
  input: InnerRimTriggerInput
): InnerRimTriggerState {
  const musicActive = input.isPlaying && !input.musicEmpty && input.audioMode !== 'silent';
  const highFreqActive =
    input.highFrequencyMode || input.audioMode === 'loud' || input.micActive;

  if (musicActive && highFreqActive) {
    return { active: true, mode: 'dual', musicActive: true, highFreqActive: true };
  }
  if (highFreqActive) {
    return { active: true, mode: 'high_freq', musicActive: false, highFreqActive: true };
  }
  if (musicActive) {
    return { active: true, mode: 'music', musicActive: true, highFreqActive: false };
  }
  return { active: false, mode: 'idle', musicActive: false, highFreqActive: false };
}

/**
 * Computes restrained, Apple-grade inner-edge specular sheen parameters.
 * Never produces neon bloom or flashing strobes; stays velvety and respects prefers-reduced-motion.
 */
export function computeInnerRimFrame(input: InnerRimFrameInput): InnerRimFrame {
  const { trigger, reducedMotion } = input;
  if (!trigger.active) {
    return {
      active: false,
      mode: 'idle',
      sweepA: 0.5,
      sweepB: 0.5,
      rimOpacity: 0,
      veilOpacity: 0,
      energy: 0,
      phaseRate: 0,
    };
  }

  const safeIntensity = clamp(input.intensity, 0.35, 1.45);
  const safeMic = clamp(input.micRms, 0, 1);

  if (reducedMotion) {
    const staticBase = trigger.mode === 'dual' ? 0.24 : trigger.mode === 'high_freq' ? 0.22 : 0.20;
    return {
      active: true,
      mode: trigger.mode,
      sweepA: 0.35,
      sweepB: 0.65,
      rimOpacity: Number(clamp(staticBase * safeIntensity, 0.12, 0.28).toFixed(3)),
      veilOpacity: Number(clamp(staticBase * 0.34 * safeIntensity, 0.04, 0.10).toFixed(3)),
      energy: 0.25,
      phaseRate: 0,
    };
  }

  const t = Math.max(0, Number.isFinite(input.timeSec) ? input.timeSec : 0);
  const rhythm = trigger.musicActive
    ? sampleMusicRhythmFrame(t, input.bpm, input.groove, input.isPlaying, input.musicEmpty)
    : null;

  // High-frequency mode introduces a crisp, airy harmonic shimmer without ever strobing
  const hfWave =
    0.5 +
    0.32 * Math.sin(t * 3.1) +
    0.18 * Math.cos(t * 5.2 + 0.85);
  const hfEnergy = clamp(0.32 + hfWave * 0.28 + safeMic * 0.44, 0, 1);

  const musicEnergy = rhythm
    ? clamp(0.24 + rhythm.energy * 0.42 + rhythm.kick * 0.20 + rhythm.hat * 0.16, 0, 1)
    : 0;

  let energy = 0;
  let phaseRate = 0.34;
  if (trigger.mode === 'dual') {
    energy = clamp(Math.max(musicEnergy, hfEnergy) * 0.78 + Math.min(musicEnergy, hfEnergy) * 0.28, 0, 1);
    phaseRate = 0.64 + (rhythm?.flowBoost ?? 0.25) * 0.42 + safeMic * 0.22;
  } else if (trigger.mode === 'high_freq') {
    energy = hfEnergy;
    phaseRate = 0.72 + safeMic * 0.32;
  } else {
    energy = musicEnergy;
    phaseRate = 0.36 + (rhythm?.flowBoost ?? 0.2) * 0.38;
  }

  // Smooth orbital glide for the two opposing inner-border specular highlights
  const sweepA = 0.5 + 0.42 * Math.sin(t * phaseRate * 1.45);
  const sweepB = 0.5 + 0.42 * Math.cos(t * phaseRate * 1.05 + 1.4);

  // Calibrated hairline & bevel veil ceilings (clean glass edge, zero neon bloom)
  const rawRim = (0.14 + energy * 0.22) * (0.72 + safeIntensity * 0.28);
  const rawVeil = (0.04 + energy * 0.095) * (0.72 + safeIntensity * 0.28);

  return {
    active: true,
    mode: trigger.mode,
    sweepA: Number(clamp(sweepA, 0.05, 0.95).toFixed(4)),
    sweepB: Number(clamp(sweepB, 0.05, 0.95).toFixed(4)),
    rimOpacity: Number(clamp(rawRim, 0.08, 0.42).toFixed(3)),
    veilOpacity: Number(clamp(rawVeil, 0.02, 0.16).toFixed(3)),
    energy: Number(energy.toFixed(3)),
    phaseRate: Number(phaseRate.toFixed(3)),
  };
}

/**
 * Formats an RGB tuple blended softly toward cool-pearl white so inner borders
 * read as refined glass specular reflections rather than saturated neon lines.
 */
export function formatGlassRimColor(rgb: RgbTuple, pearlMix = 0.34, alpha = 1): string {
  const m = clamp(pearlMix, 0, 1);
  const r = Math.round(clamp(rgb[0] * (1 - m) + 242 * m, 0, 255));
  const g = Math.round(clamp(rgb[1] * (1 - m) + 246 * m, 0, 255));
  const b = Math.round(clamp(rgb[2] * (1 - m) + 255 * m, 0, 255));
  const a = clamp(alpha, 0, 1);
  return `rgba(${r}, ${g}, ${b}, ${a.toFixed(3)})`;
}
