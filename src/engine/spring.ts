import type { AudioSimMode, MusicGrooveId, ViewId } from '../config/types';
import { sampleAiActivityAmplitude } from './glow';
import { sampleMusicRhythmFrame } from './rhythm';

export interface SpringState {
  value: number;
  velocity: number;
}

/**
 * Semi-implicit Euler damped harmonic oscillator step.
 * Directly portable to Rust (f32) for Win32 / Direct2D 60-120Hz render loops.
 */
export function stepSpring(
  state: SpringState,
  target: number,
  stiffness: number,
  damping: number,
  dt: number,
  clampMinZero = true
): SpringState {
  const safeDt = Math.max(0, Math.min(0.05, dt));
  const force = (target - state.value) * stiffness - state.velocity * damping;
  let velocity = state.velocity + force * safeDt;
  let value = state.value + velocity * safeDt;

  if (clampMinZero && value < 0) {
    value = 0;
    velocity *= -0.25;
  }

  return { value, velocity };
}

/**
 * Computes synthetic audio amplitude envelope (0..1) when live mic isn't active.
 */
export function sampleSyntheticAudio(
  t: number,
  view: ViewId,
  audioMode: AudioSimMode,
  isPlaying: boolean,
  musicEmpty: boolean,
  aiMode: 'idle' | 'streaming' | 'answered' = 'idle',
  aiTypingBoost = 0,
  trackBpm = 108,
  trackGroove: MusicGrooveId = 'synthwave',
  aiComposing = false
): number {
  if (view === 'dict_cleanup') {
    return 0.26 + 0.14 * Math.sin(t * 3.2);
  }

  if (audioMode === 'silent') {
    return 0.035 + 0.016 * Math.sin(t * 1.15);
  }
  if (audioMode === 'loud') {
    return 0.72 + 0.22 * Math.abs(Math.sin(t * 6.8) * Math.cos(t * 2.9));
  }

  if (view === 'dict_listening' || view === 'dict_compact') {
    const phrase = Math.max(
      0,
      Math.sin(t * 0.92) * 0.62 + Math.sin(t * 1.95 + 1.1) * 0.34 + 0.24
    );
    const syllable = 0.42 + 0.58 * Math.abs(Math.sin(t * 6.4) * Math.sin(t * 3.8 + 0.8));
    return Math.min(0.92, 0.055 + phrase * syllable * 0.74);
  }

  if (view === 'ai') {
    return sampleAiActivityAmplitude(t, aiMode, aiTypingBoost, aiComposing);
  }

  if (view === 'music' || view === 'lyrics' || view === 'pill' || view === 'home') {
    if (!isPlaying || musicEmpty) {
      const quietRim =
        0.05 + 0.018 * Math.sin(t * 0.95) + 0.01 * Math.sin(t * 1.7 + 1.1);
      return Math.max(0.025, Math.min(0.09, quietRim));
    }
    const frame = sampleMusicRhythmFrame(t, trackBpm, trackGroove, isPlaying, musicEmpty);
    const scale = view === 'home' ? 0.82 : 1.0;
    return Math.min(0.88, frame.energy * scale);
  }

  return 0;
}
