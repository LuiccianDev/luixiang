import { memo, useEffect, useMemo, useRef, useState } from 'react';
import type { BackdropMode, RgbTuple, TrackItem } from '../config/types';
import { hexToRgb } from '../engine/color';
import {
  computeBackdropBeatVisuals,
  sampleMusicRhythmFrame,
} from '../engine/rhythm';

interface DesktopMusicGlowBackdropProps {
  track: TrackItem;
  isPlaying: boolean;
  musicEmpty: boolean;
  enabled: boolean;
  intensity: number;
  backdrop: BackdropMode;
  isTransitioning?: boolean;
}

const BACKDROP_W = 160;
const BACKDROP_H = 64;

function drawSoftPlume(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  rx: number,
  ry: number,
  cInner: RgbTuple,
  cMid: RgbTuple,
  alphaInner: number,
  alphaMid: number
) {
  if (alphaInner <= 0.004) return;
  ctx.save();
  ctx.translate(cx, cy);
  ctx.scale(rx, Math.max(1, ry));
  const grad = ctx.createRadialGradient(0, 0, 0, 0, 0, 1);
  grad.addColorStop(
    0,
    `rgba(${Math.round(cInner[0])}, ${Math.round(cInner[1])}, ${Math.round(cInner[2])}, ${alphaInner.toFixed(3)})`
  );
  grad.addColorStop(
    0.42,
    `rgba(${Math.round(cMid[0])}, ${Math.round(cMid[1])}, ${Math.round(cMid[2])}, ${alphaMid.toFixed(3)})`
  );
  grad.addColorStop(
    0.72,
    `rgba(${Math.round(cMid[0])}, ${Math.round(cMid[1])}, ${Math.round(cMid[2])}, ${(alphaMid * 0.28).toFixed(3)})`
  );
  grad.addColorStop(1, 'rgba(0, 0, 0, 0)');
  ctx.fillStyle = grad;
  ctx.beginPath();
  ctx.arc(0, 0, 1, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}

/**
 * Restrained, zero-upload-per-frame desktop Living Glow atmosphere synchronized to the active
 * music player's BPM and groove. Pre-renders a compact top-canopy canvas centered under the
 * notch/island (never overlapping the bottom StudioBar) and animates strictly via GPU compositor
 * opacity + scale.
 */
export const DesktopMusicGlowBackdrop = memo(function DesktopMusicGlowBackdrop({
  track,
  isPlaying,
  musicEmpty,
  enabled,
  intensity,
  backdrop,
  isTransitioning = false,
}: DesktopMusicGlowBackdropProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const [reducedMotion, setReducedMotion] = useState(false);

  useEffect(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return;
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const sync = () => setReducedMotion(mq.matches);
    sync();
    mq.addEventListener?.('change', sync);
    return () => mq.removeEventListener?.('change', sync);
  }, []);

  const isActive = enabled && isPlaying && !musicEmpty && intensity > 0.02;

  const paletteRgb = useMemo(
    () => track.palette.map(hexToRgb),
    [track.palette]
  );

  const propsRef = useRef({
    bpm: track.bpm,
    groove: track.groove,
    intensity,
    backdrop,
    isTransitioning,
  });
  propsRef.current = {
    bpm: track.bpm,
    groove: track.groove,
    intensity,
    backdrop,
    isTransitioning,
  };

  // Pre-render the compact atmospheric canopy canvas once when track, palette, or active state changes
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    ctx.clearRect(0, 0, BACKDROP_W, BACKDROP_H);
    if (!isActive) return;

    const c0 = paletteRgb[0] ?? [217, 70, 239];
    const c1 = paletteRgb[1] ?? [139, 92, 246];
    const c2 = paletteRgb[2] ?? [236, 72, 153];
    const c4 = paletteRgb[4] ?? [244, 114, 182];

    const backdropGain = backdrop === 'light' ? 0.55 : backdrop === 'dark' ? 0.85 : 0.72;

    drawSoftPlume(
      ctx,
      BACKDROP_W * 0.5,
      -BACKDROP_H * 0.06,
      BACKDROP_W * 0.44,
      BACKDROP_H * 0.72,
      c2,
      c0,
      0.34 * backdropGain,
      0.19 * backdropGain
    );
    drawSoftPlume(
      ctx,
      BACKDROP_W * 0.34,
      BACKDROP_H * 0.04,
      BACKDROP_W * 0.24,
      BACKDROP_H * 0.48,
      c4,
      c1,
      0.20 * backdropGain,
      0.10 * backdropGain
    );
  }, [isActive, paletteRgb, backdrop]);

  // Animate strictly via GPU compositor opacity + scale (paused during open/close transitions)
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    if (!isActive || reducedMotion) {
      canvas.style.opacity = isActive ? '0.65' : '0';
      canvas.style.transform = 'translate3d(-50%, 0, 0) scale3d(1, 1, 1)';
      return;
    }

    let rafId = 0;
    let cancelled = false;
    let lastTs = performance.now();
    let lastWriteTs = 0;
    let beatClock = 0;
    let smoothOp = 0.45;
    let smoothScale = 1;
    let writtenOp = -1;
    let writtenScale = -1;

    const tick = (now: number) => {
      rafId = 0;
      if (cancelled) return;
      if (typeof document !== 'undefined' && document.hidden) {
        return;
      }
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTs) / 1000));
      lastTs = now;
      beatClock += dt;

      const p = propsRef.current;
      if (!p.isTransitioning && now - lastWriteTs >= 55) {
        lastWriteTs = now;
        const frame = sampleMusicRhythmFrame(beatClock, p.bpm, p.groove, true, false);
        const vis = computeBackdropBeatVisuals(frame, p.intensity, p.backdrop);

        const targetOp = Math.min(1, Math.max(0.32, vis.canopyOpacity * 1.45));
        const targetScale = 1 + (vis.canopyScaleY - 1) * 0.45;

        const k = 0.28;
        smoothOp += (targetOp - smoothOp) * k;
        smoothScale += (targetScale - smoothScale) * k;

        if (writtenOp < 0 || Math.abs(smoothOp - writtenOp) >= 0.014) {
          writtenOp = smoothOp;
          canvas.style.opacity = smoothOp.toFixed(3);
        }
        if (writtenScale < 0 || Math.abs(smoothScale - writtenScale) >= 0.008) {
          writtenScale = smoothScale;
          canvas.style.transform = `translate3d(-50%, 0, 0) scale3d(${smoothScale.toFixed(3)}, ${smoothScale.toFixed(3)}, 1)`;
        }
      }

      if (!cancelled) {
        rafId = window.requestAnimationFrame(tick);
      }
    };

    const handleVisibilityChange = () => {
      if (cancelled || typeof document === 'undefined') return;
      if (document.hidden) {
        if (rafId !== 0) {
          window.cancelAnimationFrame(rafId);
          rafId = 0;
        }
      } else if (rafId === 0) {
        lastTs = performance.now();
        rafId = window.requestAnimationFrame(tick);
      }
    };

    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', handleVisibilityChange);
    }

    if (typeof document === 'undefined' || !document.hidden) {
      rafId = window.requestAnimationFrame(tick);
    }
    return () => {
      cancelled = true;
      if (rafId !== 0) {
        window.cancelAnimationFrame(rafId);
        rafId = 0;
      }
      if (typeof document !== 'undefined') {
        document.removeEventListener('visibilitychange', handleVisibilityChange);
      }
    };
  }, [isActive, reducedMotion]);

  return (
    <div
      ref={rootRef}
      aria-hidden="true"
      data-testid="desktop-music-glow-backdrop"
      data-active={isActive ? 'true' : 'false'}
      data-bpm={String(track.bpm)}
      data-groove={track.groove}
      data-track-id={track.id}
      data-beat-energy={isActive ? '0.35' : '0.00'}
      className={`pointer-events-none fixed inset-x-0 top-0 z-0 h-[230px] overflow-hidden transform-gpu transition-opacity duration-500 ${
        isActive ? 'opacity-100' : 'opacity-0'
      }`}
      style={{ contain: 'strict', willChange: 'opacity' }}
    >
      <canvas
        ref={canvasRef}
        width={BACKDROP_W}
        height={BACKDROP_H}
        className="pointer-events-none absolute top-0 left-1/2 h-[220px] w-[720px] max-w-[96vw] transform-gpu will-change-[transform,opacity]"
        style={{
          opacity: 0,
          transform: 'translate3d(-50%, 0, 0) scale3d(1, 1, 1)',
          transformOrigin: 'top center',
        }}
      />
    </div>
  );
});
