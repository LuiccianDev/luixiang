import { useEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import type { NotchEyeMoodState, RgbTuple, ShellStyle } from '../../config/types';
import { lerpColor } from '../../engine/color';
import {
  createWebGLFluidGlow,
  type WebGLFluidGlowController,
} from '../../engine/fluid';
import { buildGlowUniforms, normalizePointerToRect } from '../../engine/glow';
import { stepSpring } from '../../engine/spring';
import type { ExpressivePointerState } from '../ExpressiveEyes';

interface EyesPreviewWebGLAuraProps {
  targetPalette: RgbTuple[];
  pointerPosRef: MutableRefObject<ExpressivePointerState>;
  mood: NotchEyeMoodState;
  pulseId: number;
  silentFocusActive: boolean;
  shellStyle: ShellStyle;
}

interface PreviewLobe {
  phase: number;
  lift: number;
  liftVel: number;
}

const DEFAULT_PALETTE: RgbTuple[] = [
  [56, 189, 248],
  [99, 102, 241],
  [168, 85, 247],
  [236, 72, 153],
  [56, 189, 248],
];

const MOOD_GLOW_PROFILES: Record<
  NotchEyeMoodState,
  { ampBase: number; maxLift: number; coreScale: number; refraction: number; flowSpeed: number }
> = {
  idle: { ampBase: 0.64, maxLift: 0.9, coreScale: 0.54, refraction: 0.72, flowSpeed: 1.05 },
  blink: { ampBase: 0.62, maxLift: 0.88, coreScale: 0.5, refraction: 0.72, flowSpeed: 1.05 },
  double_blink: { ampBase: 0.68, maxLift: 0.92, coreScale: 0.56, refraction: 0.76, flowSpeed: 1.18 },
  wink: { ampBase: 0.76, maxLift: 0.94, coreScale: 0.64, refraction: 0.84, flowSpeed: 1.28 },
  happy: { ampBase: 0.82, maxLift: 0.96, coreScale: 0.72, refraction: 0.82, flowSpeed: 1.32 },
  curious: { ampBase: 0.74, maxLift: 0.94, coreScale: 0.62, refraction: 0.88, flowSpeed: 1.24 },
  sleepy: { ampBase: 0.34, maxLift: 0.56, coreScale: 0.22, refraction: 0.45, flowSpeed: 0.52 },
  starry: { ampBase: 0.9, maxLift: 1.0, coreScale: 0.82, refraction: 0.9, flowSpeed: 1.48 },
};

function normalizePalette(palette: RgbTuple[]): RgbTuple[] {
  const src = palette.length > 0 ? palette : DEFAULT_PALETTE;
  const out: RgbTuple[] = [];
  for (let i = 0; i < 5; i++) {
    const c = src[i] ?? src[i % src.length] ?? DEFAULT_PALETTE[i];
    out.push([c[0], c[1], c[2]]);
  }
  return out;
}

/**
 * Dedicated lightweight WebGL fluid prism aura for the Eyes settings interactive preview.
 * Mounts only while the Eyes tab is visible and releases its WebGL context cleanly on unmount.
 */
export function EyesPreviewWebGLAura({
  targetPalette,
  pointerPosRef,
  mood,
  pulseId,
  silentFocusActive,
  shellStyle,
}: EyesPreviewWebGLAuraProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [webglReady, setWebglReady] = useState(true);
  const [reducedMotion, setReducedMotion] = useState(false);

  const stageRectRef = useRef({ left: 0, top: 0, width: 280, height: 56 });
  const propsRef = useRef({
    targetPalette: normalizePalette(targetPalette),
    mood,
    silentFocusActive,
    shellStyle,
    reducedMotion,
  });

  const simRef = useRef<{
    time: number;
    amp: number;
    ampVel: number;
    gestureBoost: number;
    ptrX: number;
    ptrY: number;
    ptrInfluence: number;
    curColors: RgbTuple[];
    lobes: PreviewLobe[];
  }>({
    time: 0.8,
    amp: 0.64,
    ampVel: 0,
    gestureBoost: 0,
    ptrX: 0.5,
    ptrY: 0.26,
    ptrInfluence: 0,
    curColors: normalizePalette(targetPalette),
    lobes: [
      { phase: 0.2, lift: 0.6, liftVel: 0 },
      { phase: 1.5, lift: 0.64, liftVel: 0 },
      { phase: 2.8, lift: 0.68, liftVel: 0 },
      { phase: 4.1, lift: 0.64, liftVel: 0 },
      { phase: 5.3, lift: 0.6, liftVel: 0 },
    ],
  });

  useEffect(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return;
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const sync = () => setReducedMotion(mq.matches);
    sync();
    mq.addEventListener?.('change', sync);
    return () => mq.removeEventListener?.('change', sync);
  }, []);

  useEffect(() => {
    propsRef.current = {
      targetPalette: normalizePalette(targetPalette),
      mood,
      silentFocusActive,
      shellStyle,
      reducedMotion,
    };
  }, [targetPalette, mood, silentFocusActive, shellStyle, reducedMotion]);

  useEffect(() => {
    if (pulseId > 0) {
      simRef.current.gestureBoost = Math.min(0.45, simRef.current.gestureBoost + 0.34);
    }
  }, [pulseId]);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const syncRect = () => {
      const r = el.getBoundingClientRect();
      if (r.width > 1 && r.height > 1) {
        stageRectRef.current = { left: r.left, top: r.top, width: r.width, height: r.height };
      }
    };

    syncRect();
    const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(syncRect) : null;
    ro?.observe(el);
    window.addEventListener('scroll', syncRect, true);
    window.addEventListener('resize', syncRect);

    return () => {
      ro?.disconnect();
      window.removeEventListener('scroll', syncRect, true);
      window.removeEventListener('resize', syncRect);
    };
  }, [shellStyle]);

  const controllerRef = useRef<WebGLFluidGlowController | null>(null);
  const reducedColorsBufRef = useRef<Float32Array>(new Float32Array(15));

  const renderStaticReducedFrame = (controller: WebGLFluidGlowController | null) => {
    if (!controller || controller.isContextLost()) return;
    const p = propsRef.current;
    const rect = stageRectRef.current;
    const profile = p.silentFocusActive ? MOOD_GLOW_PROFILES.sleepy : MOOD_GLOW_PROFILES.idle;
    const uniforms = buildGlowUniforms({
      width: rect.width,
      height: rect.height,
      cornerRadius: p.shellStyle === 'island' ? 26 : 20,
      time: 1.6,
      amp: profile.ampBase,
      maxLift: profile.maxLift,
      intensity: 1.32,
      coreGlowScale: profile.coreScale,
      refraction: profile.refraction,
      chromaticIntensity: 0.72,
      pointerX: 0.5,
      pointerY: 0.25,
      pointerInfluence: 0,
      expandAmount: 0.92,
      lobeLifts: [
        profile.ampBase * 0.92,
        profile.ampBase,
        profile.ampBase * 1.06,
        profile.ampBase,
        profile.ampBase * 0.92,
      ],
      colors: p.targetPalette,
      outColorsNorm: reducedColorsBufRef.current,
    });
    controller.render(uniforms, {
      envelopeWidth: Math.max(280, Math.round(rect.width)),
      envelopeHeight: Math.max(56, Math.round(rect.height)),
    });
  };

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    let controller: WebGLFluidGlowController | null = createWebGLFluidGlow(canvas, (lost) => {
      setWebglReady(!lost);
    });
    controllerRef.current = controller;
    setWebglReady(controller !== null);

    if (!controller) return;

    const colorsNormBuf = new Float32Array(15);
    const lobeLiftsBuf = [0.6, 0.64, 0.68, 0.64, 0.6];

    if (propsRef.current.reducedMotion) {
      renderStaticReducedFrame(controller);
      return () => {
        controller?.dispose();
        controller = null;
        controllerRef.current = null;
      };
    }

    let rafId = 0;
    let cancelled = false;
    let lastTs = performance.now();

    const tick = (now: number) => {
      rafId = 0;
      if (cancelled) return;
      if (typeof document !== 'undefined' && document.hidden) {
        return;
      }
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTs) / 1000));
      lastTs = now;

      const p = propsRef.current;
      const sim = simRef.current;
      const rect = stageRectRef.current;

      if (controller && !controller.isContextLost()) {
        const profile = p.silentFocusActive
          ? MOOD_GLOW_PROFILES.sleepy
          : MOOD_GLOW_PROFILES[p.mood] ?? MOOD_GLOW_PROFILES.idle;

        sim.gestureBoost = Math.max(0, sim.gestureBoost - dt * 1.15);
        sim.time += dt * (profile.flowSpeed + sim.gestureBoost * 0.95);

        const ptr = pointerPosRef.current;
        const ptrLerp = Math.min(1, dt * 11);
        if (ptr.active && rect.width > 1 && rect.height > 1) {
          const norm = normalizePointerToRect(ptr.x, ptr.y, rect, 210);
          const anchorX = rect.left + rect.width * 0.5;
          const gazeU = Math.max(0.08, Math.min(0.92, 0.5 + Math.tanh((ptr.x - anchorX) / 220) * 0.42));
          const targetInfluence = Math.max(0.42, norm.proximity);
          sim.ptrX += (gazeU - sim.ptrX) * ptrLerp;
          sim.ptrY += (Math.max(0.16, Math.min(0.84, norm.v)) - sim.ptrY) * ptrLerp;
          sim.ptrInfluence += (targetInfluence - sim.ptrInfluence) * ptrLerp;
        } else {
          sim.ptrX += (0.5 - sim.ptrX) * Math.min(1, dt * 4.5);
          sim.ptrY += (0.26 - sim.ptrY) * Math.min(1, dt * 4.5);
          sim.ptrInfluence += (0 - sim.ptrInfluence) * Math.min(1, dt * 5.5);
        }

        const breath =
          0.08 * Math.sin(sim.time * 1.45) + 0.045 * Math.cos(sim.time * 2.35 + 0.6);
        const targetAmp = Math.min(
          1.12,
          profile.ampBase + breath + sim.ptrInfluence * 0.16 + sim.gestureBoost * 0.55
        );

        const nextAmp = stepSpring(
          { value: sim.amp, velocity: sim.ampVel },
          targetAmp,
          150,
          19,
          dt,
          true
        );
        sim.amp = nextAmp.value;
        sim.ampVel = nextAmp.velocity;

        const colorFactor = Math.min(1, dt * 5.5);
        for (let i = 0; i < 5; i++) {
          const tgt = p.targetPalette[i] ?? p.targetPalette[0];
          sim.curColors[i] = lerpColor(sim.curColors[i] ?? tgt, tgt, colorFactor);

          const l = sim.lobes[i];
          const ptrDist = Math.abs(i / 4 - sim.ptrX);
          const ptrLiftBoost = Math.max(0, 1 - ptrDist * 1.8) * sim.ptrInfluence * 0.22;
          const lobeWave = 0.86 + 0.24 * Math.sin(sim.time * (1.85 + i * 0.34) + l.phase);
          const lobeTarget = Math.min(1.25, sim.amp * lobeWave + ptrLiftBoost);
          const nextLobe = stepSpring(
            { value: l.lift, velocity: l.liftVel },
            lobeTarget,
            135,
            17,
            dt,
            true
          );
          l.lift = nextLobe.value;
          l.liftVel = nextLobe.velocity;
          lobeLiftsBuf[i] = l.lift;
        }

        const uniforms = buildGlowUniforms({
          width: rect.width,
          height: rect.height,
          cornerRadius: p.shellStyle === 'island' ? 26 : 20,
          time: sim.time,
          amp: sim.amp,
          maxLift: profile.maxLift,
          intensity: 1.38 + sim.gestureBoost * 0.28,
          coreGlowScale: Math.min(1.05, profile.coreScale + sim.gestureBoost * 0.35),
          refraction: Math.min(1, profile.refraction + sim.ptrInfluence * 0.14),
          chromaticIntensity: Math.min(1, 0.78 + sim.gestureBoost * 0.22),
          pointerX: sim.ptrX,
          pointerY: sim.ptrY,
          pointerInfluence: sim.ptrInfluence,
          expandAmount: 0.92,
          lobeLifts: lobeLiftsBuf,
          colors: sim.curColors,
          outColorsNorm: colorsNormBuf,
        });

        controller.render(uniforms, {
          envelopeWidth: Math.max(280, Math.round(rect.width)),
          envelopeHeight: Math.max(56, Math.round(rect.height)),
        });
      }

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
      controller?.dispose();
      controller = null;
      controllerRef.current = null;
    };
  }, [pointerPosRef, reducedMotion]);

  useEffect(() => {
    if (reducedMotion) {
      renderStaticReducedFrame(controllerRef.current);
    }
  }, [reducedMotion, targetPalette, shellStyle, silentFocusActive]);

  const fallbackGradient = useMemo(() => {
    const pal = normalizePalette(targetPalette);
    const c0 = `rgba(${pal[0][0]}, ${pal[0][1]}, ${pal[0][2]}, 0.72)`;
    const c2 = `rgba(${pal[2][0]}, ${pal[2][1]}, ${pal[2][2]}, 0.78)`;
    const c4 = `rgba(${pal[4][0]}, ${pal[4][1]}, ${pal[4][2]}, 0.72)`;
    return `radial-gradient(65% 110% at 22% 100%, ${c0} 0%, transparent 72%), radial-gradient(75% 120% at 50% 105%, ${c2} 0%, transparent 74%), radial-gradient(65% 110% at 78% 100%, ${c4} 0%, transparent 72%)`;
  }, [targetPalette]);

  const clipRadiusClass = shellStyle === 'island' ? 'rounded-full' : 'rounded-b-[20px]';

  return (
    <div
      ref={containerRef}
      data-testid="eyes-preview-webgl-aura"
      data-webgl-ready={webglReady ? 'true' : 'false'}
      aria-hidden="true"
      className={`pointer-events-none absolute inset-0 z-[1] overflow-hidden ${clipRadiusClass}`}
    >
      <canvas
        ref={canvasRef}
        data-testid="eyes-preview-webgl-canvas"
        className={`h-full w-full transform-gpu transition-opacity duration-300 ${
          webglReady ? 'opacity-100' : 'hidden opacity-0'
        }`}
      />

      {!webglReady && (
        <div
          data-testid="eyes-preview-css-fallback"
          style={{ backgroundImage: fallbackGradient }}
          className="absolute inset-0 opacity-90 blur-[10px]"
        />
      )}
    </div>
  );
}
