import type { MusicGrooveId } from '../config/types';

export interface MusicBeatFrame {
  active: boolean;
  bpm: number;
  beatPhase: number;
  barPhase: number;
  kick: number;
  snare: number;
  hat: number;
  energy: number;
  flowBoost: number;
  lobeTargets: [number, number, number, number, number];
}

export interface BackdropBeatVisuals {
  active: boolean;
  canopyOpacity: number;
  canopyScaleX: number;
  canopyScaleY: number;
  leftPlumeOpacity: number;
  leftPlumeScale: number;
  leftPlumeShiftX: number;
  rightPlumeOpacity: number;
  rightPlumeScale: number;
  rightPlumeShiftX: number;
  settingsIntensityBoost: number;
  settingsTimeScale: number;
}

function clamp01(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.max(0, Math.min(1, value));
}

export function clampTrackBpm(bpm: number): number {
  if (!Number.isFinite(bpm)) return 108;
  return Math.max(60, Math.min(180, bpm));
}

/**
 * Smooth velvety transient envelope: gentle attack so OLED ambient glow never strobes,
 * followed by exponential musical decay locked to beat phase (0..1).
 */
function smoothBeatEnvelope(phase: number, attackWidth: number, decayRate: number): number {
  const p = ((phase % 1) + 1) % 1;
  if (p < attackWidth) {
    const t = p / Math.max(0.001, attackWidth);
    return t * t * (3 - 2 * t);
  }
  const decayPhase = (p - attackWidth) / Math.max(0.001, 1 - attackWidth);
  return Math.exp(-decayPhase * decayRate);
}

/**
 * Deterministic BPM-locked musical rhythm synthesizer for Living Glow surfaces.
 * Produces bass kick, backbeat snare, air hi-hat shimmer, phrase swell, and 5 harmonic
 * lobe targets synchronized to the active track's tempo and groove profile.
 */
export function sampleMusicRhythmFrame(
  timeSec: number,
  bpm: number,
  groove: MusicGrooveId,
  isPlaying: boolean,
  musicEmpty: boolean
): MusicBeatFrame {
  const safeBpm = clampTrackBpm(bpm);
  if (!isPlaying || musicEmpty) {
    return {
      active: false,
      bpm: safeBpm,
      beatPhase: 0,
      barPhase: 0,
      kick: 0,
      snare: 0,
      hat: 0,
      energy: 0,
      flowBoost: 0,
      lobeTargets: [0, 0, 0, 0, 0],
    };
  }

  const safeTime = Math.max(0, Number.isFinite(timeSec) ? timeSec : 0);
  const beatsPerSec = safeBpm / 60;
  const totalBeats = safeTime * beatsPerSec;
  const beatPhase = totalBeats % 1;
  const barBeats = totalBeats % 4;
  const barPhase = barBeats / 4;
  const beatIndex = Math.floor(barBeats); // 0, 1, 2, 3
  const eighthPhase = (totalBeats * 2) % 1;
  const phraseWave = 0.5 + 0.5 * Math.sin(totalBeats * Math.PI * 0.25); // 8-beat phrase arc

  let kick = 0;
  let snare = 0;
  let hat = 0;

  switch (groove) {
    case 'driving': {
      // Four-on-the-floor kick + energetic 2/4 backbeat + crisp 8th-note shimmer
      kick = smoothBeatEnvelope(beatPhase, 0.045, 5.2) * (beatIndex === 0 ? 1.0 : 0.88);
      snare =
        beatIndex === 1 || beatIndex === 3
          ? smoothBeatEnvelope(beatPhase, 0.06, 6.0) * 0.86
          : 0.08 * smoothBeatEnvelope(beatPhase, 0.08, 4.5);
      hat = smoothBeatEnvelope(eighthPhase, 0.08, 6.5) * 0.62;
      break;
    }
    case 'chill': {
      // Syncopated kick (beat 1, beat 3, subtle ghost on 3.5) + warm rimshot on 2 & 4
      const primaryKick =
        beatIndex === 0 || beatIndex === 2
          ? smoothBeatEnvelope(beatPhase, 0.07, 4.4) * (beatIndex === 0 ? 0.92 : 0.78)
          : 0;
      const syncKick =
        beatIndex === 3 && beatPhase >= 0.5
          ? smoothBeatEnvelope((beatPhase - 0.5) * 2, 0.09, 4.8) * 0.52
          : 0;
      kick = Math.max(primaryKick, syncKick);
      snare =
        beatIndex === 1 || beatIndex === 3
          ? smoothBeatEnvelope(beatPhase, 0.08, 5.0) * 0.74
          : 0.05;
      hat = smoothBeatEnvelope(eighthPhase, 0.12, 5.2) * 0.42;
      break;
    }
    case 'ambient': {
      // Wide half-time sub pulse on beats 1 & 3 + slow drifting harmonic swells
      kick =
        beatIndex === 0 || beatIndex === 2
          ? smoothBeatEnvelope(beatPhase, 0.12, 3.0) * (beatIndex === 0 ? 0.76 : 0.58)
          : 0.16 * phraseWave;
      snare =
        beatIndex === 2
          ? smoothBeatEnvelope(beatPhase, 0.15, 3.4) * 0.44
          : 0.12 * (0.5 + 0.5 * Math.cos(barPhase * Math.PI * 2));
      hat = (0.22 + 0.28 * phraseWave) * smoothBeatEnvelope(beatPhase, 0.16, 3.2);
      break;
    }
    case 'synthwave':
    default: {
      // Steady analog pulse + lush gated snare on 2 & 4 + rolling 8th-note bassline
      kick = smoothBeatEnvelope(beatPhase, 0.055, 4.6) * (beatIndex === 0 || beatIndex === 2 ? 0.96 : 0.76);
      snare =
        beatIndex === 1 || beatIndex === 3
          ? smoothBeatEnvelope(beatPhase, 0.07, 4.8) * 0.84
          : 0.10 * phraseWave;
      hat = smoothBeatEnvelope(eighthPhase, 0.10, 5.6) * 0.52;
      break;
    }
  }

  kick = clamp01(kick);
  snare = clamp01(snare);
  hat = clamp01(hat);

  // Overall smooth energy envelope (0.16..0.88 range while playing)
  const energy = clamp01(
    0.18 + phraseWave * 0.14 + kick * 0.34 + snare * 0.16 + hat * 0.08
  );

  // Subtle tempo-aware flow boost (faster songs glide slightly faster without frenzy)
  const tempoNorm = clamp01((safeBpm - 75) / 65);
  const flowBoost = clamp01(0.18 + tempoNorm * 0.36 + kick * 0.28 + snare * 0.14);

  // 5-lobe harmonic spectrum:
  // Lobe 2 (center): sub-bass kick core
  // Lobes 1 & 3 (inner): snare & mid-chord sway (opposite gentle stereo sway)
  // Lobes 0 & 4 (outer): hi-hat shimmer & atmospheric phrase breath
  const stereoSway = Math.sin(barPhase * Math.PI * 2) * 0.08;
  const lobe0 = clamp01(0.14 + phraseWave * 0.16 + hat * 0.34 + kick * 0.18 + stereoSway);
  const lobe1 = clamp01(0.18 + snare * 0.38 + kick * 0.28 + phraseWave * 0.12 - stereoSway * 0.6);
  const lobe2 = clamp01(0.22 + kick * 0.52 + phraseWave * 0.14 + snare * 0.10);
  const lobe3 = clamp01(0.18 + snare * 0.38 + kick * 0.28 + phraseWave * 0.12 + stereoSway * 0.6);
  const lobe4 = clamp01(0.14 + phraseWave * 0.16 + hat * 0.34 + kick * 0.18 - stereoSway);

  return {
    active: true,
    bpm: safeBpm,
    beatPhase,
    barPhase,
    kick,
    snare,
    hat,
    energy,
    flowBoost,
    lobeTargets: [lobe0, lobe1, lobe2, lobe3, lobe4],
  };
}

/**
 * Translates a MusicBeatFrame into restrained, hardware-grade GPU transform & opacity
 * values for both the desktop backdrop halo and the Settings ambient WebGL mist.
 */
export function computeBackdropBeatVisuals(
  frame: MusicBeatFrame,
  intensity = 1,
  backdropTone: 'dark' | 'light' | 'wallpaper' = 'wallpaper'
): BackdropBeatVisuals {
  const safeIntensity = Math.max(0, Math.min(1.5, Number.isFinite(intensity) ? intensity : 1));
  if (!frame.active || safeIntensity <= 0.01) {
    return {
      active: false,
      canopyOpacity: 0,
      canopyScaleX: 1,
      canopyScaleY: 1,
      leftPlumeOpacity: 0,
      leftPlumeScale: 1,
      leftPlumeShiftX: 0,
      rightPlumeOpacity: 0,
      rightPlumeScale: 1,
      rightPlumeShiftX: 0,
      settingsIntensityBoost: 0,
      settingsTimeScale: 1,
    };
  }

  // Keep light desktop subtle and wallpaper/dark rich yet never neon-overpowering
  const toneGain = backdropTone === 'light' ? 0.58 : backdropTone === 'wallpaper' ? 0.86 : 1.0;
  const gain = Math.min(1.15, safeIntensity) * toneGain;

  const sway = Math.sin(frame.barPhase * Math.PI * 2);
  const canopyOpacity = Math.min(0.34, (0.11 + frame.kick * 0.15 + frame.energy * 0.06) * gain);
  const canopyScaleX = 1 + frame.energy * 0.08 + frame.kick * 0.07;
  const canopyScaleY = 1 + frame.kick * 0.16 + frame.snare * 0.05;

  const leftPlumeOpacity = Math.min(
    0.26,
    (0.07 + frame.kick * 0.08 + frame.snare * 0.08 + frame.hat * 0.03) * gain
  );
  const rightPlumeOpacity = Math.min(
    0.26,
    (0.07 + frame.snare * 0.09 + frame.hat * 0.06 + frame.kick * 0.05) * gain
  );

  const leftPlumeScale = 1 + frame.kick * 0.09 + frame.energy * 0.05;
  const rightPlumeScale = 1 + frame.snare * 0.09 + frame.hat * 0.05;

  const leftPlumeShiftX = sway * 18;
  const rightPlumeShiftX = -sway * 18;

  const settingsIntensityBoost = Math.min(0.28, frame.kick * 0.15 + frame.energy * 0.11);
  const settingsTimeScale = 1 + frame.flowBoost * 0.95;

  return {
    active: true,
    canopyOpacity,
    canopyScaleX,
    canopyScaleY,
    leftPlumeOpacity,
    leftPlumeScale,
    leftPlumeShiftX,
    rightPlumeOpacity,
    rightPlumeScale,
    rightPlumeShiftX,
    settingsIntensityBoost,
    settingsTimeScale,
  };
}
