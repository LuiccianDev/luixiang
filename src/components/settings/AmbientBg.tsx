import { memo, useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import type { MusicGrooveId, RgbTuple } from '../../config/types';
import { lerpColor } from '../../engine/color';
import {
  computeBackdropBeatVisuals,
  sampleMusicRhythmFrame,
} from '../../engine/rhythm';
import {
  createWebGLAmbientBackdrop,
  packColorsNorm,
  type WebGLAmbientBackdropController,
} from '../../engine/ambient';

interface SettingsAmbientCanvasProps {
  targetPalette: RgbTuple[];
  intensity: number;
  refraction: number;
  chromaticIntensity: number;
  reducedMotion: boolean;
  pointerRef: MutableRefObject<{ u: number; v: number; active: boolean }>;
  active?: boolean;
  scrollingRef?: MutableRefObject<boolean>;
  isPlaying?: boolean;
  musicEmpty?: boolean;
  trackBpm?: number;
  trackGroove?: MusicGrooveId;
  musicBeatSync?: boolean;
}

const AMBIENT_FRAME_INTERVAL_MS = 50; // 20 FPS cap for subtle atmospheric mist

export const SettingsAmbientCanvas = memo(function SettingsAmbientCanvas({
  targetPalette,
  intensity,
  refraction,
  chromaticIntensity,
  reducedMotion,
  pointerRef,
  active = true,
  scrollingRef,
  isPlaying = false,
  musicEmpty = false,
  trackBpm = 108,
  trackGroove = 'synthwave',
  musicBeatSync = true,
}: SettingsAmbientCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [webglReady, setWebglReady] = useState(true);
  const wakeupLoopRef = useRef<(() => void) | null>(null);

  const propsRef = useRef({
    targetPalette,
    intensity,
    refraction,
    chromaticIntensity,
    reducedMotion,
    active,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    musicBeatSync,
  });
  propsRef.current = {
    targetPalette,
    intensity,
    refraction,
    chromaticIntensity,
    reducedMotion,
    active,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    musicBeatSync,
  };

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const controller: WebGLAmbientBackdropController | null = createWebGLAmbientBackdrop(
      canvas,
      (lost) => setWebglReady(!lost)
    );
    setWebglReady(controller !== null);
    if (!controller) return;

    let rafId = 0;
    let cancelled = false;
    let lastTs = performance.now();
    let lastRenderTs = 0;
    let time = 1.8;
    let beatClock = 0;
    let smoothIntensityBoost = 0;
    let smoothTimeScale = 1;
    let curColors: RgbTuple[] = propsRef.current.targetPalette.map((c) => [...c] as RgbTuple);
    let ptrX = 0.5;
    let ptrY = 0.5;
    let ptrInf = 0;
    const colorsNorm = new Float32Array(15);

    const initRect = canvas.getBoundingClientRect();
    const size = { width: initRect.width, height: initRect.height };
    let ro: ResizeObserver | null = null;
    if (typeof ResizeObserver !== 'undefined') {
      ro = new ResizeObserver((entries) => {
        const cr = entries[0]?.contentRect;
        if (cr && cr.width > 1 && cr.height > 1) {
          size.width = cr.width;
          size.height = cr.height;
        }
      });
      ro.observe(canvas);
    }

    const scheduleNext = () => {
      if (!cancelled && rafId === 0) {
        rafId = window.requestAnimationFrame(tick);
      }
    };

    const tick = (now: number) => {
      rafId = 0;
      if (cancelled) return;

      const p = propsRef.current;
      const hidden = typeof document !== 'undefined' && document.hidden;
      if (!p.active || hidden) {
        lastTs = now;
        return;
      }

      if (p.intensity <= 0.005) {
        controller.clear();
        lastTs = now;
        return;
      }

      // Yield GPU frame budget cleanly during active container scroll
      if (scrollingRef?.current) {
        lastTs = now;
        scheduleNext();
        return;
      }

      // Throttle to 20 FPS max (50 ms) to keep UI scroll and slider response effortless
      if (lastRenderTs > 0 && now - lastRenderTs < AMBIENT_FRAME_INTERVAL_MS - 2) {
        scheduleNext();
        return;
      }
      lastRenderTs = now;

      const dt = Math.min(0.08, Math.max(0.001, (now - lastTs) / 1000));
      lastTs = now;

      let targetBoost = 0;
      let targetTimeScale = 1;

      if (!p.reducedMotion) {
        beatClock += dt;
        if (p.musicBeatSync && p.isPlaying && !p.musicEmpty && p.intensity > 0.01) {
          const frame = sampleMusicRhythmFrame(
            beatClock,
            p.trackBpm,
            p.trackGroove,
            p.isPlaying,
            p.musicEmpty
          );
          const vis = computeBackdropBeatVisuals(frame, p.intensity, 'dark');
          targetBoost = vis.settingsIntensityBoost;
          targetTimeScale = vis.settingsTimeScale;
        }
        const boostRate = targetBoost > smoothIntensityBoost ? 14 : 6.5;
        smoothIntensityBoost += (targetBoost - smoothIntensityBoost) * Math.min(1, dt * boostRate);
        smoothTimeScale += (targetTimeScale - smoothTimeScale) * Math.min(1, dt * 6);
        time += dt * smoothTimeScale;
      } else {
        smoothIntensityBoost = 0;
        smoothTimeScale = 1;
      }

      const colorFactor = p.reducedMotion ? 0.35 : 1 - Math.exp(-dt / 0.24);
      for (let i = 0; i < 5; i++) {
        const tgt = p.targetPalette[i] ?? p.targetPalette[0];
        curColors[i] = lerpColor(curColors[i] ?? tgt, tgt, colorFactor);
      }

      const ptr = pointerRef.current;
      const lerpRate = Math.min(1, dt * 6);
      if (ptr.active && !p.reducedMotion) {
        ptrX += (ptr.u - ptrX) * lerpRate;
        ptrY += (ptr.v - ptrY) * lerpRate;
        ptrInf += (1 - ptrInf) * lerpRate;
      } else {
        ptrInf += (0 - ptrInf) * Math.min(1, dt * 4);
      }

      if (size.width > 1 && size.height > 1) {
        packColorsNorm(curColors, colorsNorm);
        const effectiveIntensity = Math.min(1, p.intensity + smoothIntensityBoost);
        controller.render({
          width: size.width,
          height: size.height,
          time: p.reducedMotion ? 1.8 : time,
          intensity: effectiveIntensity,
          refraction: p.refraction,
          chromaticIntensity: p.chromaticIntensity,
          pointerX: ptrX,
          pointerY: ptrY,
          pointerInfluence: ptrInf,
          colorsNorm,
        });
      }

      if (!p.reducedMotion) {
        scheduleNext();
      }
    };

    const wakeup = () => {
      if (cancelled) return;
      const p = propsRef.current;
      const hidden = typeof document !== 'undefined' && document.hidden;
      if (!p.active || hidden) return;
      if (p.intensity <= 0.005) {
        controller.clear();
        return;
      }
      lastTs = performance.now();
      lastRenderTs = 0;
      scheduleNext();
    };

    wakeupLoopRef.current = wakeup;
    const onVisibilityChange = () => {
      if (!document.hidden) wakeup();
    };
    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', onVisibilityChange);
    }

    wakeup();
    return () => {
      cancelled = true;
      wakeupLoopRef.current = null;
      if (rafId !== 0) window.cancelAnimationFrame(rafId);
      if (typeof document !== 'undefined') {
        document.removeEventListener('visibilitychange', onVisibilityChange);
      }
      ro?.disconnect();
      controller.dispose();
    };
  }, [pointerRef, scrollingRef]);

  useEffect(() => {
    wakeupLoopRef.current?.();
  }, [active, intensity, reducedMotion, targetPalette, refraction, chromaticIntensity]);

  const fallbackGradient = useMemo(() => {
    const c0 = targetPalette[0] ?? [99, 102, 241];
    const c2 = targetPalette[2] ?? [56, 189, 248];
    const c4 = targetPalette[4] ?? [168, 85, 247];
    const a1 = (0.14 * intensity).toFixed(3);
    const a2 = (0.12 * intensity).toFixed(3);
    const a3 = (0.09 * intensity).toFixed(3);
    return `radial-gradient(ellipse 58% 54% at 14% 88%, rgba(${c0[0]},${c0[1]},${c0[2]},${a1}), transparent 65%), radial-gradient(ellipse 52% 48% at 86% 14%, rgba(${c2[0]},${c2[1]},${c2[2]},${a2}), transparent 62%), radial-gradient(ellipse 46% 42% at 62% 92%, rgba(${c4[0]},${c4[1]},${c4[2]},${a3}), transparent 68%)`;
  }, [targetPalette, intensity]);

  const isBeatSyncLive = musicBeatSync && isPlaying && !musicEmpty && intensity > 0.01;

  return (
    <div
      aria-hidden="true"
      data-testid="settings-ambient-webgl"
      data-beat-sync={isBeatSyncLive ? 'true' : 'false'}
      data-bpm={String(trackBpm)}
      className="pointer-events-none absolute inset-0 z-0 overflow-hidden"
    >
      {webglReady ? (
        <canvas
          ref={canvasRef}
          className="h-full w-full opacity-100 transition-opacity duration-300"
        />
      ) : (
        <div
          className="h-full w-full transition-opacity duration-300"
          style={{ backgroundImage: fallbackGradient }}
        />
      )}
    </div>
  );
});
