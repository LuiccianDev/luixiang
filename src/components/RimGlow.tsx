import { memo, useEffect, useLayoutEffect, useRef, type MutableRefObject } from 'react';
import { useReducedMotion } from 'motion/react';
import type { AudioSimMode, MusicGrooveId, RgbTuple } from '../config/types';
import {
  computeInnerRimFrame,
  formatGlassRimColor,
  resolveInnerRimTriggerState,
} from '../engine/rim';
import { buildPerimeterPaths } from '../engine/perimeter';

interface NotchInnerRimGlowProps {
  width: number;
  height: number;
  radius: number;
  topRadius?: number;
  isIsland?: boolean;
  isPlaying: boolean;
  musicEmpty: boolean;
  trackBpm: number;
  trackGroove: MusicGrooveId;
  highFrequencyMode: boolean;
  audioMode: AudioSimMode;
  micActive: boolean;
  readMicRmsRef: MutableRefObject<() => number>;
  targetPalette: RgbTuple[];
  intensity: number;
  isTransitioning?: boolean;
}

/**
 * Subtle, GPU-friendly dynamic inner-border luminance strictly clipped inside `.notch-inner-clip`.
 * Pre-renders the harmonic glass rim onto a crisp 2D canvas once per settled shell dimension or
 * palette change, pausing during shell open/close transitions and modulating opacity without
 * triggering per-frame SVG rasterization over the WebGL layer.
 */
export const NotchInnerRimGlow = memo(function NotchInnerRimGlow({
  width,
  height,
  radius,
  topRadius,
  isIsland = false,
  isPlaying,
  musicEmpty,
  trackBpm,
  trackGroove,
  highFrequencyMode,
  audioMode,
  micActive,
  readMicRmsRef,
  targetPalette,
  intensity,
  isTransitioning = false,
}: NotchInnerRimGlowProps) {
  const prefersReducedMotion = Boolean(useReducedMotion());
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const trigger = resolveInnerRimTriggerState({
    isPlaying,
    musicEmpty,
    highFrequencyMode,
    audioMode,
    micActive,
  });

  const c0 = targetPalette[0] ?? ([129, 140, 248] as RgbTuple);
  const c2 = targetPalette[2] ?? ([56, 189, 248] as RgbTuple);
  const c4 = targetPalette[4] ?? ([232, 121, 249] as RgbTuple);
  const paletteKey = `${c0[0]},${c0[1]},${c0[2]}|${c2[0]},${c2[1]},${c2[2]}|${c4[0]},${c4[1]},${c4[2]}`;

  const latestRef = useRef({
    width,
    height,
    radius,
    topRadius,
    isIsland,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    trigger,
    micActive,
    intensity,
    prefersReducedMotion,
    isTransitioning,
    c0,
    c2,
    c4,
    paletteKey,
  });
  latestRef.current = {
    width,
    height,
    radius,
    topRadius,
    isIsland,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    trigger,
    micActive,
    intensity,
    prefersReducedMotion,
    isTransitioning,
    c0,
    c2,
    c4,
    paletteKey,
  };

  const lastBakedRef = useRef({
    w: -1,
    h: -1,
    r: -1,
    topR: -1,
    isIsland: false,
    paletteKey: '',
    dpr: 0,
  });

  const observedBoxRef = useRef({ w: width, h: height });

  const bakeCanvas = useRef((force = false) => {
    const canvas = canvasRef.current;
    const cfg = latestRef.current;
    if (!canvas || !cfg.trigger.active) return;
    const obs = observedBoxRef.current;
    const liveW = obs.w > 4 ? obs.w : cfg.width;
    const liveH = obs.h > 4 ? obs.h : cfg.height;
    const liveR = cfg.radius;
    const liveTopR = cfg.topRadius ?? cfg.radius;
    const dpr = typeof window !== 'undefined' ? Math.min(2, window.devicePixelRatio || 1) : 1;

    const prev = lastBakedRef.current;
    if (
      !force &&
      Math.abs(liveW - prev.w) < 0.25 &&
      Math.abs(liveH - prev.h) < 0.25 &&
      Math.abs(liveR - prev.r) < 0.25 &&
      Math.abs(liveTopR - prev.topR) < 0.25 &&
      cfg.isIsland === prev.isIsland &&
      cfg.paletteKey === prev.paletteKey &&
      dpr === prev.dpr
    ) {
      return;
    }

    lastBakedRef.current = {
      w: liveW,
      h: liveH,
      r: liveR,
      topR: liveTopR,
      isIsland: cfg.isIsland,
      paletteKey: cfg.paletteKey,
      dpr,
    };

    const targetPxW = Math.max(2, Math.round(liveW * dpr));
    const targetPxH = Math.max(2, Math.round(liveH * dpr));
    if (canvas.width !== targetPxW || canvas.height !== targetPxH) {
      canvas.width = targetPxW;
      canvas.height = targetPxH;
    }

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, targetPxW, targetPxH);
    ctx.scale(dpr, dpr);

    const geom = buildPerimeterPaths(liveW, liveH, liveR, {
      isIsland: cfg.isIsland,
      topRadius: liveTopR,
    });

    const primaryGrad = ctx.createLinearGradient(0, liveH * 0.15, liveW, liveH * 0.95);
    primaryGrad.addColorStop(0, formatGlassRimColor(cfg.c0, cfg.isIsland ? 0.22 : 0.0, 0.25));
    primaryGrad.addColorStop(0.28, formatGlassRimColor(cfg.c2, 0.34, 0.85));
    primaryGrad.addColorStop(0.54, formatGlassRimColor(cfg.c4, 0.42, 0.95));
    primaryGrad.addColorStop(0.82, formatGlassRimColor(cfg.c2, 0.3, 0.65));
    primaryGrad.addColorStop(1, formatGlassRimColor(cfg.c0, 0.22, 0.2));

    const sheenGrad = ctx.createLinearGradient(
      liveW * 0.18,
      liveH * 0.92,
      liveW * 0.82,
      liveH * 0.25
    );
    sheenGrad.addColorStop(0, 'rgba(255,255,255,0)');
    sheenGrad.addColorStop(0.36, formatGlassRimColor(cfg.c2, 0.62, 0.38));
    sheenGrad.addColorStop(0.5, 'rgba(255,255,255,0.88)');
    sheenGrad.addColorStop(0.64, formatGlassRimColor(cfg.c4, 0.58, 0.36));
    sheenGrad.addColorStop(1, 'rgba(255,255,255,0)');

    const leftPath = typeof Path2D !== 'undefined' ? new Path2D(geom.dLeft) : null;
    const rightPath = typeof Path2D !== 'undefined' ? new Path2D(geom.dRight) : null;
    if (!leftPath || !rightPath) return;

    ctx.lineCap = 'round';

    // Soft feathered inner bevel veil
    ctx.save();
    ctx.globalAlpha = 0.48;
    ctx.strokeStyle = primaryGrad;
    ctx.lineWidth = 2.8;
    ctx.stroke(leftPath);
    ctx.stroke(rightPath);
    ctx.restore();

    // Crisp glass inner-border specular hairline
    ctx.save();
    ctx.globalAlpha = 0.92;
    ctx.strokeStyle = primaryGrad;
    ctx.lineWidth = 1.15;
    ctx.stroke(leftPath);
    ctx.stroke(rightPath);

    ctx.globalAlpha = 0.66;
    ctx.strokeStyle = sheenGrad;
    ctx.lineWidth = 1.1;
    ctx.stroke(leftPath);
    ctx.stroke(rightPath);
    ctx.restore();
  });

  // Re-bake only when active and settled geometry or palette changes
  useLayoutEffect(() => {
    if (isTransitioning || !trigger.active) return;
    observedBoxRef.current = { w: width, h: height };
    bakeCanvas.current(false);
  }, [width, height, radius, topRadius, isIsland, isTransitioning, paletteKey, trigger.active]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver((entries) => {
      const cr = entries[0]?.contentRect;
      if (cr && cr.width > 4 && cr.height > 4) {
        observedBoxRef.current = { w: cr.width, h: cr.height };
      }
      if (!latestRef.current.isTransitioning && latestRef.current.trigger.active) {
        bakeCanvas.current(false);
      }
    });
    observer.observe(canvas);
    return () => observer.disconnect();
  }, []);

  // Lightweight opacity-only pulse loop (throttled DOM updates + zero SVG churn)
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    let lastWrittenOp = -1;
    let lastWriteTs = 0;

    const writeOpacity = (nextOp: number, force = false) => {
      const clamped = Math.max(0, Math.min(1, nextOp));
      if (!force && lastWrittenOp >= 0 && Math.abs(clamped - lastWrittenOp) < 0.018) {
        return;
      }
      lastWrittenOp = clamped;
      canvas.style.opacity = clamped.toFixed(3);
    };

    if (!trigger.active) {
      writeOpacity(0, true);
      return;
    }

    const applyFrame = (timeSec: number, now: number) => {
      const cfg = latestRef.current;
      if (cfg.isTransitioning) {
        if (lastWrittenOp !== 0) {
          writeOpacity(0, true);
        }
        return;
      }

      if (now - lastWriteTs < 48) {
        return;
      }
      lastWriteTs = now;

      bakeCanvas.current(false);

      const micRms = cfg.micActive ? readMicRmsRef.current() : 0;
      const frame = computeInnerRimFrame({
        timeSec,
        trigger: cfg.trigger,
        bpm: cfg.trackBpm,
        groove: cfg.trackGroove,
        isPlaying: cfg.isPlaying,
        musicEmpty: cfg.musicEmpty,
        micRms,
        intensity: cfg.intensity,
        reducedMotion: cfg.prefersReducedMotion,
      });

      writeOpacity(Math.min(1, frame.rimOpacity * 1.15));
    };

    if (prefersReducedMotion) {
      applyFrame(0, performance.now());
      return;
    }

    let rafId = 0;
    let cancelled = false;
    let lastTs = performance.now();
    let elapsedSec = 0;

    const tick = (now: number) => {
      rafId = 0;
      if (cancelled) return;
      if (typeof document !== 'undefined' && document.hidden) {
        return;
      }
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTs) / 1000));
      lastTs = now;
      elapsedSec += dt;
      applyFrame(elapsedSec, now);
      if (!cancelled) {
        rafId = requestAnimationFrame(tick);
      }
    };

    const handleVisibilityChange = () => {
      if (cancelled || typeof document === 'undefined') return;
      if (document.hidden) {
        if (rafId !== 0) {
          cancelAnimationFrame(rafId);
          rafId = 0;
        }
      } else if (rafId === 0) {
        lastTs = performance.now();
        rafId = requestAnimationFrame(tick);
      }
    };

    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', handleVisibilityChange);
    }

    if (typeof document === 'undefined' || !document.hidden) {
      rafId = requestAnimationFrame(tick);
    }
    return () => {
      cancelled = true;
      if (rafId !== 0) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
      if (typeof document !== 'undefined') {
        document.removeEventListener('visibilitychange', handleVisibilityChange);
      }
    };
  }, [trigger.active, trigger.mode, prefersReducedMotion, readMicRmsRef]);

  return (
    <canvas
      ref={canvasRef}
      data-testid="notch-inner-rim-glow"
      data-rim-active={trigger.active ? 'true' : 'false'}
      data-rim-mode={trigger.mode}
      data-reduced-motion={prefersReducedMotion ? 'true' : 'false'}
      aria-hidden="true"
      className="pointer-events-none absolute inset-0 z-[2] h-full w-full transform-gpu"
      style={{ opacity: 0 }}
    />
  );
});
