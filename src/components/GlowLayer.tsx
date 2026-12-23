import { memo, useEffect, useRef, useState, type MutableRefObject } from 'react';
import type {
  AudioSimMode,
  GlowEngineMode,
  GlowReadout,
  MiniNotchMode,
  MusicGrooveId,
  RgbTuple,
  ShellStyle,
  SpringParams,
  ViewId,
} from '../config/types';
import { VIEW_CONFIG } from '../config/data';
import { lerpColor } from '../engine/color';
import {
  buildGlowUniforms,
  normalizePointerToRect,
  resolveMiniNotchSpec,
  shouldHibernateGlowFrame,
  shouldWakeHibernatedGlow,
} from '../engine/glow';
import { sampleMusicRhythmFrame } from '../engine/rhythm';
import { sampleSyntheticAudio, stepSpring } from '../engine/spring';
import { createWebGLFluidGlow, type WebGLFluidGlowController } from '../engine/fluid';
import {
  hasGlowReadoutListeners,
  publishGlowReadout,
  summarizeTransitionSample,
} from '../engine/telemetry';
import type { PointerPositionState } from './MiniNotch';

const SILENT_IDLE_INTERVAL_MS = 100;
const WEBGL_HIBERNATE_DELAY_MS = 12_000;

interface LivingGlowLayerProps {
  view: ViewId;
  collapsedMiniMode: MiniNotchMode | null;
  isExpanded: boolean;
  cornerRadius?: number;
  engineMode: GlowEngineMode;
  audioMode: AudioSimMode;
  isPlaying: boolean;
  musicEmpty: boolean;
  trackBpm?: number;
  trackGroove?: MusicGrooveId;
  musicBeatSync?: boolean;
  aiMode: 'idle' | 'streaming' | 'answered';
  aiComposing?: boolean;
  aiTypingSignal: number;
  paletteSource?: string;
  micActive: boolean;
  readMicRmsRef: MutableRefObject<() => number>;
  pointerPosRef: MutableRefObject<PointerPositionState>;
  targetPalette: RgbTuple[];
  spring: SpringParams;
  pulseSignal: number;
  targetWidth?: number;
  targetHeight?: number;
  envelopeWidth?: number;
  envelopeHeight?: number;
  isTransitioning?: boolean;
  shellStyle?: ShellStyle;
  onReadout?: (readout: GlowReadout) => void;
}

interface LobeState {
  baseX: number;
  freq: number;
  phase: number;
  rxBase: number;
  ryBase: number;
  lift: number;
  liftVel: number;
}

const INITIAL_LOBES = (): LobeState[] => [
  { baseX: 0.22, freq: 0.56, phase: 0.2, rxBase: 0.23, ryBase: 0.16, lift: 0.06, liftVel: 0 },
  { baseX: 0.36, freq: 0.72, phase: 1.7, rxBase: 0.26, ryBase: 0.18, lift: 0.06, liftVel: 0 },
  { baseX: 0.50, freq: 0.64, phase: 3.2, rxBase: 0.28, ryBase: 0.20, lift: 0.06, liftVel: 0 },
  { baseX: 0.64, freq: 0.78, phase: 4.6, rxBase: 0.26, ryBase: 0.18, lift: 0.06, liftVel: 0 },
  { baseX: 0.78, freq: 0.52, phase: 2.3, rxBase: 0.23, ryBase: 0.16, lift: 0.06, liftVel: 0 },
];

export const LivingGlowLayer = memo(function LivingGlowLayer({
  view,
  collapsedMiniMode,
  isExpanded,
  cornerRadius = 21,
  engineMode,
  audioMode,
  isPlaying,
  musicEmpty,
  trackBpm = 108,
  trackGroove = 'synthwave',
  musicBeatSync = true,
  aiMode,
  aiComposing = false,
  aiTypingSignal,
  paletteSource = 'aurora',
  micActive,
  readMicRmsRef,
  pointerPosRef,
  targetPalette,
  spring,
  pulseSignal,
  targetWidth = 620,
  targetHeight = 192,
  envelopeWidth = 660,
  envelopeHeight = 220,
  isTransitioning = false,
  shellStyle = 'notch',
  onReadout,
}: LivingGlowLayerProps) {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const webglCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const canvas2dRef = useRef<HTMLCanvasElement | null>(null);
  const cssBlobsRef = useRef<Array<HTMLDivElement | null>>([]);
  const stageRectRef = useRef({
    left: 410,
    top: 0,
    width: targetWidth,
    height: targetHeight,
  });
  const visible = collapsedMiniMode !== null || VIEW_CONFIG[view].hasAurora;
  const [webglReady, setWebglReady] = useState(true);
  const [webglHibernated, setWebglHibernated] = useState(!visible);
  const [reducedMotion, setReducedMotion] = useState(false);
  const wakeLoopRef = useRef<(() => void) | null>(null);

  // Detect prefers-reduced-motion cleanly
  useEffect(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return;
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => setReducedMotion(mq.matches);
    update();
    mq.addEventListener?.('change', update);
    return () => mq.removeEventListener?.('change', update);
  }, []);

  // Track stage bounding box passively via ResizeObserver (zero getBoundingClientRect inside rAF)
  useEffect(() => {
    stageRectRef.current.width = Math.max(1, targetWidth);
    stageRectRef.current.height = Math.max(1, targetHeight);
  }, [targetWidth, targetHeight]);

  useEffect(() => {
    const el = stageRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;
    const syncRect = () => {
      const r = el.getBoundingClientRect();
      if (r.width > 1 && r.height > 1) {
        stageRectRef.current = { left: r.left, top: r.top, width: r.width, height: r.height };
      }
    };
    syncRect();
    const ro = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const cr = entry.contentRect;
      if (cr.width > 1 && cr.height > 1) {
        stageRectRef.current.width = cr.width;
        stageRectRef.current.height = cr.height;
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const propsRef = useRef({
    view,
    collapsedMiniMode,
    isExpanded,
    cornerRadius,
    engineMode,
    audioMode,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    musicBeatSync,
    aiMode,
    aiComposing,
    micActive,
    targetPalette,
    spring,
    reducedMotion,
    targetWidth,
    targetHeight,
    envelopeWidth,
    envelopeHeight,
    isTransitioning,
    shellStyle,
    onReadout,
  });
  propsRef.current = {
    view,
    collapsedMiniMode,
    isExpanded,
    cornerRadius,
    engineMode,
    audioMode,
    isPlaying,
    musicEmpty,
    trackBpm,
    trackGroove,
    musicBeatSync,
    aiMode,
    aiComposing,
    micActive,
    targetPalette,
    spring,
    reducedMotion,
    targetWidth,
    targetHeight,
    envelopeWidth,
    envelopeHeight,
    isTransitioning,
    shellStyle,
    onReadout,
  };

  const simRef = useRef({
    amp: 0.08,
    vel: 0,
    targetAmp: 0.08,
    typingBoost: 0,
    expandAmount: isExpanded ? 1 : 0,
    ptrX: 0.5,
    ptrY: 0.22,
    ptrInfluence: 0,
    time: 0,
    beatClock: 0,
    lobes: INITIAL_LOBES(),
    curColors: targetPalette.map((c) => [...c] as RgbTuple),
  });

  // Explicit spring velocity impulse (Spacebar / Pulse / Track change)
  useEffect(() => {
    if (pulseSignal === 0) return;
    const sim = simRef.current;
    sim.vel += 6.0;
    sim.lobes.forEach((l, i) => {
      l.liftVel += 4.2 + (i % 3) * 1.05;
    });
  }, [pulseSignal]);

  // Subtle keystroke micro-impulse for Ask AI composer
  useEffect(() => {
    if (aiTypingSignal === 0) return;
    const sim = simRef.current;
    sim.typingBoost = Math.min(1, sim.typingBoost + 0.34);
    sim.vel += 1.65;
    const idx = aiTypingSignal % sim.lobes.length;
    sim.lobes[idx].liftVel += 2.2;
  }, [aiTypingSignal]);

  const isSilentIdleCollapsed =
    collapsedMiniMode === 'ambient_eyes' &&
    !isExpanded &&
    !isTransitioning &&
    !micActive &&
    !(isPlaying && !musicEmpty);
  const paletteKey = targetPalette.map((c) => c.join(',')).join('|');
  const visualKey = `${paletteKey}|${targetWidth}|${targetHeight}|${cornerRadius}|${view}|${collapsedMiniMode ?? ''}|${isExpanded ? 1 : 0}|${aiMode}|${aiComposing ? 1 : 0}|${shellStyle}|${spring.intensity}|${spring.refraction}|${spring.chromaticIntensity}`;
  const prevVisibleRef = useRef(visible);
  const prevVisualKeyRef = useRef(visualKey);

  useEffect(() => {
    const wasVisiblePrev = prevVisibleRef.current;
    const visualPropsChanged = prevVisualKeyRef.current !== visualKey;
    prevVisibleRef.current = visible;
    prevVisualKeyRef.current = visualKey;

    if (!visible) {
      if (!webglHibernated) {
        setWebglHibernated(true);
      }
      const c2d = canvas2dRef.current;
      const ctx = c2d?.getContext('2d');
      if (c2d && ctx) {
        ctx.clearRect(0, 0, c2d.width, c2d.height);
      }
      return;
    }

    if (webglHibernated) {
      if (
        shouldWakeHibernatedGlow({
          visible,
          wasVisible: wasVisiblePrev,
          engineMode,
          reducedMotion,
          isSilentIdleCollapsed,
          visualPropsChanged,
        })
      ) {
        setWebglHibernated(false);
      }
      return;
    }

    if (visible && (!isSilentIdleCollapsed || visualPropsChanged || !wasVisiblePrev)) {
      wakeLoopRef.current?.();
    }
  }, [
    webglHibernated,
    visible,
    isSilentIdleCollapsed,
    engineMode,
    reducedMotion,
    visualKey,
  ]);

  useEffect(() => {
    if (webglHibernated) return;

    const webglCanvas = webglCanvasRef.current;
    const canvas2d = canvas2dRef.current;
    if (!canvas2d) return;

    const ctx2d = canvas2d.getContext('2d');
    if (!ctx2d) return;

    const offCanvas = document.createElement('canvas');
    const offCtx = offCanvas.getContext('2d');
    if (!offCtx) return;

    let glController: WebGLFluidGlowController | null = null;
    if (webglCanvas) {
      const initRect = stageRectRef.current;
      const initP = propsRef.current;
      const initSx = Math.max(0.05, Math.min(2, initRect.width / Math.max(1, initP.envelopeWidth)));
      const initSy = Math.max(0.05, Math.min(2, initRect.height / Math.max(1, initP.envelopeHeight)));
      webglCanvas.style.transform = `translate3d(-50%, 0, 0) scale3d(${initSx.toFixed(3)}, ${initSy.toFixed(3)}, 1)`;

      glController = createWebGLFluidGlow(webglCanvas, (lost) => {
        setWebglReady(!lost);
      });
      setWebglReady(glController !== null);
    }

    let rafId = 0;
    let idleTimerId: number | null = null;
    let cancelled = false;
    let lastTs = performance.now();
    let silentIdleStartTs: number | null = null;
    let fpsFrames = 0;
    let webglDrawsInWindow = 0;
    let fpsAccum = 0;
    let maxDtInWindowMs = 16.7;
    let currentFps = 60;
    let currentWebglFps = 60;
    let currentAvgMs = 16.7;
    let currentMaxMs = 16.7;
    let readoutAccum = 0;
    let wasVisible = true;
    let wasTransitioning = false;
    let lastResLabel = 'WebGL 1/4';
    let lastAttrFps = '';
    let lastAttrFbo = '';
    let lastAttrReallocs = '';
    let lastAttrExpandCert = '';
    let lastCanvasSx = -1;
    let lastCanvasSy = -1;

    const cancelScheduledTick = () => {
      if (rafId !== 0) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
      if (idleTimerId !== null) {
        window.clearTimeout(idleTimerId);
        idleTimerId = null;
      }
    };

    const colorsNormBuf = new Float32Array(15);
    const lobeLiftsBuf = [0, 0, 0, 0, 0];

    let activeTransition: {
      direction: 'open' | 'close';
      scenario: string;
      frameDtsMs: number[];
      webglDraws: number;
    } | null = null;

    let lastTransitionSummary: {
      direction: 'open' | 'close' | null;
      scenario: string | null;
      avgFps: number | null;
      minFps: number | null;
      worstMs: number | null;
      webglFrames: number;
    } = {
      direction: null,
      scenario: null,
      avgFps: null,
      minFps: null,
      worstMs: null,
      webglFrames: 0,
    };

    const tick = (now: number) => {
      rafId = 0;
      if (cancelled) return;
      if (typeof document !== 'undefined' && document.hidden) {
        lastTs = now;
        return;
      }
      const rawDtMs = Math.max(1, now - lastTs);
      const dt = Math.min(0.05, Math.max(0.001, rawDtMs / 1000));
      lastTs = now;

      const p = propsRef.current;
      const cfg = VIEW_CONFIG[p.view];
      const miniSpec = p.collapsedMiniMode ? resolveMiniNotchSpec(p.collapsedMiniMode) : null;
      const isVisible = miniSpec !== null || cfg.hasAurora;
      const silentIdleNow =
        p.collapsedMiniMode === 'ambient_eyes' &&
        !p.isExpanded &&
        !p.isTransitioning &&
        !p.micActive &&
        !(p.isPlaying && !p.musicEmpty);
      const sim = simRef.current;

      if (isVisible) {
        wasVisible = true;
        if (!silentIdleNow) {
          silentIdleStartTs = null;
        } else if (silentIdleStartTs === null) {
          silentIdleStartTs = now;
        }
        // Graceful liquid decay for Ask AI typing boost
        sim.typingBoost = Math.max(0, sim.typingBoost - dt * 1.15);

        const targetExpand = p.isExpanded ? 1 : 0;
        sim.expandAmount = p.reducedMotion
          ? targetExpand
          : sim.expandAmount + (targetExpand - sim.expandAmount) * Math.min(1, dt * 8.5);

        const activeEngine: GlowEngineMode =
          p.engineMode === 'webgl' && (!glController || glController.isContextLost())
            ? 'canvas'
            : p.engineMode;

        const effectiveMaxLift = miniSpec ? miniSpec.maxLift : cfg.maxLift;
        // Keep Ask AI pearl core restrained so extracted wallpaper/harmonic colors remain rich and velvety
        const effectiveCoreScale = miniSpec
          ? miniSpec.coreGlowScale
          : p.view === 'ai'
            ? p.aiMode === 'streaming'
              ? 0.62
              : p.aiComposing
                ? 0.48
                : 0.36
            : 1.0;

        if (p.reducedMotion) {
          const restAmp = miniSpec ? miniSpec.baseAmp : p.view === 'ai' ? 0.36 : 0.24;
          sim.amp = restAmp;
          sim.vel = 0;
          sim.targetAmp = restAmp;
          sim.ptrInfluence = 0;
          for (let i = 0; i < 5; i++) {
            const tgt = p.targetPalette[i] ?? p.targetPalette[0];
            sim.curColors[i] = [tgt[0], tgt[1], tgt[2]];
            sim.lobes[i].lift = restAmp;
            sim.lobes[i].liftVel = 0;
          }
        } else {
          sim.beatClock += dt;

          const isMusicSyncActive =
            p.musicBeatSync &&
            p.isPlaying &&
            !p.musicEmpty &&
            p.audioMode !== 'silent';

          const rhythmFrame = isMusicSyncActive
            ? sampleMusicRhythmFrame(
                sim.beatClock,
                p.trackBpm,
                p.trackGroove,
                p.isPlaying,
                p.musicEmpty
              )
            : null;

          const micRms = p.micActive ? readMicRmsRef.current() : 0;

          // Subtle tempo-aware fluid drift speed when synchronized to active playback or mic
          const flowDrive = rhythmFrame
            ? 0.94 + rhythmFrame.flowBoost * 0.78 + (p.micActive ? micRms * 0.35 : 0)
            : p.micActive
              ? 0.96 + micRms * 0.55
              : 1.0;
          sim.time += dt * flowDrive;

          let rawTarget: number;
          if (miniSpec) {
            if (p.micActive && rhythmFrame) {
              rawTarget = Math.min(
                0.94,
                miniSpec.baseAmp * 0.36 +
                  Math.max(micRms, rhythmFrame.energy) * 0.62 +
                  rhythmFrame.kick * 0.14
              );
            } else if (p.micActive) {
              rawTarget = Math.min(0.90, miniSpec.baseAmp * 0.40 + micRms * 0.66);
            } else if (rhythmFrame && miniSpec.mode === 'media_clock') {
              rawTarget = Math.min(
                0.88,
                miniSpec.baseAmp * 0.44 + rhythmFrame.energy * 0.56 + rhythmFrame.kick * 0.14
              );
            } else {
              // Smooth continuous breathing horizon in collapsed Mini-Notch mode
              rawTarget =
                miniSpec.mode === 'ambient_eyes'
                  ? miniSpec.baseAmp +
                    0.12 * Math.sin(sim.time * 1.05) +
                    0.05 * Math.cos(sim.time * 1.95)
                  : miniSpec.baseAmp +
                    0.08 * Math.sin(sim.time * 2.2) +
                    0.05 * Math.sin(sim.time * 4.1);
            }
          } else {
            if (p.micActive && rhythmFrame) {
              rawTarget = Math.min(
                1.0,
                Math.max(micRms, rhythmFrame.energy) + rhythmFrame.kick * 0.16
              );
            } else if (p.micActive) {
              rawTarget = Math.min(1.0, micRms);
            } else {
              rawTarget = sampleSyntheticAudio(
                sim.beatClock,
                p.view,
                p.audioMode,
                p.isPlaying,
                p.musicEmpty,
                p.aiMode,
                sim.typingBoost,
                p.trackBpm,
                p.trackGroove,
                p.aiComposing
              );
            }
          }

          const shapedRate = rawTarget > sim.targetAmp ? 18 : 6.2;
          sim.targetAmp += (rawTarget - sim.targetAmp) * Math.min(1, dt * shapedRate);

          const nextMain = stepSpring(
            { value: sim.amp, velocity: sim.vel },
            sim.targetAmp,
            p.spring.stiffness,
            p.spring.damping,
            dt,
            true
          );
          sim.amp = nextMain.value;
          sim.vel = nextMain.velocity;

          const colorFactor = 1 - Math.exp(-dt / 0.13);
          for (let i = 0; i < 5; i++) {
            const tgt = p.targetPalette[i] ?? p.targetPalette[0];
            sim.curColors[i] = lerpColor(sim.curColors[i] ?? tgt, tgt, colorFactor);
          }

          for (let i = 0; i < sim.lobes.length; i++) {
            const l = sim.lobes[i];
            let lobeTarget: number;
            if (rhythmFrame) {
              const band = rhythmFrame.lobeTargets[i];
              lobeTarget = miniSpec
                ? Math.min(0.95, sim.amp * (0.64 + band * 0.68))
                : Math.min(1.0, sim.amp * 0.45 + band * 0.65);
            } else {
              const lobeMod = miniSpec
                ? 0.92 + 0.14 * Math.sin(sim.time * (1.4 + i * 0.3) + l.phase)
                : 0.8 + 0.28 * Math.sin(sim.time * (2.1 + i * 0.45) + l.phase);
              lobeTarget = sim.amp * lobeMod;
            }
            const nextLobe = stepSpring(
              { value: l.lift, velocity: l.liftVel },
              lobeTarget,
              p.spring.stiffness * 0.86,
              p.spring.damping * 0.9,
              dt,
              true
            );
            l.lift = nextLobe.value;
            l.liftVel = nextLobe.velocity;
          }
        }

        let resLabel = p.reducedMotion ? 'Reduced Motion' : 'CSS Blur';
        let didWebglDraw = false;
        const activeBackendLabel =
          activeEngine === 'webgl'
            ? glController?.isSoftwareGl
              ? 'WebGL SW'
              : 'WebGL GPU'
            : activeEngine === 'canvas'
              ? 'Canvas 2D'
              : 'CSS';

        if (activeEngine === 'webgl' && glController && webglCanvas) {
          const rect = stageRectRef.current;
          const ptr = pointerPosRef.current;
          const ptrLerp = Math.min(1, dt * 11);

          if (ptr.active && !p.reducedMotion && rect.width > 1 && rect.height > 1) {
            const norm = normalizePointerToRect(ptr.x, ptr.y, rect, 210);
            if (miniSpec?.mode === 'ambient_eyes') {
              // Smooth global horizontal pointer tracking synchronized with ambient eye gaze
              const anchorX = rect.left + rect.width * 0.5;
              const gazeU = 0.5 + Math.tanh((ptr.x - anchorX) / 360) * 0.28;
              const eyeInfluence = Math.max(0.45, norm.proximity);
              sim.ptrX += (gazeU - sim.ptrX) * ptrLerp;
              sim.ptrY += (0.28 - sim.ptrY) * ptrLerp;
              sim.ptrInfluence += (eyeInfluence - sim.ptrInfluence) * ptrLerp;
            } else {
              sim.ptrX += (norm.u - sim.ptrX) * ptrLerp;
              sim.ptrY += (norm.v - sim.ptrY) * ptrLerp;
              sim.ptrInfluence += (norm.proximity - sim.ptrInfluence) * ptrLerp;
            }
          } else {
            sim.ptrX += (0.5 - sim.ptrX) * Math.min(1, dt * 4);
            sim.ptrY += (0.22 - sim.ptrY) * Math.min(1, dt * 4);
            sim.ptrInfluence += (0 - sim.ptrInfluence) * Math.min(1, dt * 6);
          }

          for (let i = 0; i < 5; i++) {
            lobeLiftsBuf[i] = sim.lobes[i].lift;
          }

          const uniforms = buildGlowUniforms({
            width: rect.width,
            height: rect.height,
            cornerRadius: p.cornerRadius,
            time: p.reducedMotion ? 1.4 : sim.time,
            amp: sim.amp,
            maxLift: effectiveMaxLift,
            intensity: p.spring.intensity,
            coreGlowScale: effectiveCoreScale,
            refraction: p.spring.refraction,
            chromaticIntensity: p.spring.chromaticIntensity,
            pointerX: sim.ptrX,
            pointerY: sim.ptrY,
            pointerInfluence: sim.ptrInfluence,
            expandAmount: sim.expandAmount,
            lobeLifts: lobeLiftsBuf,
            colors: sim.curColors,
            outColorsNorm: colorsNormBuf,
          });
          const activeScenario = `${p.shellStyle === 'island' ? 'Isla' : 'Notch'} · ${
            p.isPlaying && !p.musicEmpty ? 'Música' : 'Reposo'
          }`;
          const envW = Math.max(1, p.envelopeWidth);
          const envH = Math.max(1, p.envelopeHeight);
          const nextSx = Math.max(0.05, Math.min(2, rect.width / envW));
          const nextSy = Math.max(0.05, Math.min(2, rect.height / envH));
          if (
            lastCanvasSx < 0 ||
            Math.abs(nextSx - lastCanvasSx) >= 0.002 ||
            Math.abs(nextSy - lastCanvasSy) >= 0.002
          ) {
            lastCanvasSx = nextSx;
            lastCanvasSy = nextSy;
            webglCanvas.style.transform = `translate3d(-50%, 0, 0) scale3d(${nextSx.toFixed(3)}, ${nextSy.toFixed(3)}, 1)`;
          }
          resLabel = glController.render(uniforms, {
            envelopeWidth: p.envelopeWidth,
            envelopeHeight: p.envelopeHeight,
            isTransitioning: p.isTransitioning,
            direction: p.isExpanded ? 'open' : 'close',
            scenario: activeScenario,
          });
          didWebglDraw = true;

          // Hibernation: immediately after 1 static frame under reducedMotion, or after 12s in
          // silent collapsed idle, snapshot exact WebGL frame onto the 2D canvas and release WebGL2.
          if (
            shouldHibernateGlowFrame({
              reducedMotion: p.reducedMotion,
              silentIdleNow,
              silentIdleStartTs,
              now,
              hibernateDelayMs: WEBGL_HIBERNATE_DELAY_MS,
            })
          ) {
            const snapW = Math.max(1, Math.round(rect.width));
            const snapH = Math.max(1, Math.round(rect.height));
            if (canvas2d.width !== snapW || canvas2d.height !== snapH) {
              canvas2d.width = snapW;
              canvas2d.height = snapH;
            }
            ctx2d.clearRect(0, 0, snapW, snapH);
            ctx2d.imageSmoothingEnabled = true;
            ctx2d.imageSmoothingQuality = 'high';
            ctx2d.drawImage(webglCanvas, 0, 0, snapW, snapH);

            glController.dispose();
            glController = null;
            cancelScheduledTick();
            setWebglHibernated(true);
            return;
          }
        } else if (activeEngine === 'canvas') {
          const rect = stageRectRef.current;
          const W = Math.max(1, Math.round(rect.width));
          const H = Math.max(1, Math.round(rect.height));

          if (canvas2d.width !== W || canvas2d.height !== H) {
            canvas2d.width = W;
            canvas2d.height = H;
          }

          // 1/4-resolution Direct2D-parity offscreen bitmap
          const oW = Math.max(56, Math.round(W / 4));
          const oH = Math.max(20, Math.round(H / 4));
          if (offCanvas.width !== oW || offCanvas.height !== oH) {
            offCanvas.width = oW;
            offCanvas.height = oH;
          }
          resLabel = `D2D ${oW}×${oH}`;

          offCtx.save();
          offCtx.clearRect(0, 0, oW, oH);
          offCtx.globalCompositeOperation = 'lighter';
          offCtx.filter = 'blur(4.5px)';

          const maxFrac = effectiveMaxLift * p.spring.intensity;
          const speedBoost = 1 + sim.amp * 1.1;
          const renderTime = p.reducedMotion ? 1.4 : sim.time;

          // 5 smoky chromatic mist plumes strictly bounded inside the interior bottom edge
          const isCompactEyes = miniSpec?.mode === 'ambient_eyes';
          for (let i = 0; i < sim.lobes.length; i++) {
            const l = sim.lobes[i];
            const [r, g, b] = sim.curColors[i].map((c) => Math.round(c));

            const drift = Math.sin(renderTime * l.freq * speedBoost + l.phase) * (oW * 0.06);
            const ptrShift = isCompactEyes ? (sim.ptrX - 0.5) * (oW * 0.22) : 0;
            const cx = Math.max(oW * 0.18, Math.min(oW * 0.82, oW * l.baseX + drift + ptrShift));
            const cy = oH + 1.0;

            const rx = oW * l.rxBase * (0.86 + l.lift * 0.18);
            const ry = isCompactEyes
              ? oH * (0.32 + l.lift * 0.28 * p.spring.intensity)
              : oH * (0.060 + l.lift * maxFrac * 0.42);
            const alpha = Math.min(
              0.72,
              (isCompactEyes ? 0.22 : 0.09) + l.lift * 0.48 * p.spring.intensity
            );

            offCtx.save();
            offCtx.translate(cx, cy);
            offCtx.scale(rx, Math.max(0.5, ry));
            const grad = offCtx.createRadialGradient(0, 0, 0, 0, 0, 1);
            grad.addColorStop(0, `rgba(${r}, ${g}, ${b}, ${alpha.toFixed(3)})`);
            grad.addColorStop(0.5, `rgba(${r}, ${g}, ${b}, ${(alpha * 0.42).toFixed(3)})`);
            grad.addColorStop(1, `rgba(${r}, ${g}, ${b}, 0)`);
            offCtx.fillStyle = grad;
            offCtx.beginPath();
            offCtx.arc(0, 0, 1, 0, Math.PI * 2);
            offCtx.fill();
            offCtx.restore();
          }

          // Soft feathered pearl bottom core (fades nearly away during silence/pause)
          const coreAlpha =
            Math.min(0.72, 0.03 + sim.amp * 0.62 * p.spring.intensity) * effectiveCoreScale;
          if (coreAlpha > 0.03) {
            const coreShift = Math.sin(renderTime * 0.65) * (oW * 0.05);
            offCtx.save();
            offCtx.translate(oW * 0.5 + coreShift, oH + 0.5);
            offCtx.scale(
              oW * (0.30 + sim.amp * 0.12),
              Math.max(2.0, oH * (0.06 + sim.amp * 0.10 * p.spring.intensity))
            );
            const coreGrad = offCtx.createRadialGradient(0, 0, 0, 0, 0, 1);
            coreGrad.addColorStop(0, `rgba(255, 250, 248, ${coreAlpha.toFixed(3)})`);
            coreGrad.addColorStop(0.45, `rgba(240, 248, 255, ${(coreAlpha * 0.36).toFixed(3)})`);
            coreGrad.addColorStop(1, 'rgba(255, 255, 255, 0)');
            offCtx.fillStyle = coreGrad;
            offCtx.beginPath();
            offCtx.arc(0, 0, 1, 0, Math.PI * 2);
            offCtx.fill();
            offCtx.restore();
          }

          offCtx.restore();

          ctx2d.clearRect(0, 0, W, H);
          ctx2d.save();
          const clipR = Math.max(0, Math.min(p.cornerRadius, W * 0.5, H));
          ctx2d.beginPath();
          ctx2d.moveTo(0, 0);
          ctx2d.lineTo(W, 0);
          ctx2d.lineTo(W, H - clipR);
          ctx2d.quadraticCurveTo(W, H, W - clipR, H);
          ctx2d.lineTo(clipR, H);
          ctx2d.quadraticCurveTo(0, H, 0, H - clipR);
          ctx2d.closePath();
          ctx2d.clip();
          ctx2d.imageSmoothingEnabled = true;
          ctx2d.imageSmoothingQuality = 'high';
          ctx2d.drawImage(offCanvas, 0, 0, W, H);

          // Keep bottom edge flush (zero dark gap) while softly tapering lateral edges inside the rounded curves
          const sideFeatherPx = isCompactEyes ? Math.min(12, W * 0.1) : 4;
          ctx2d.globalCompositeOperation = 'destination-out';

          const lGrad = ctx2d.createLinearGradient(0, 0, sideFeatherPx, 0);
          lGrad.addColorStop(0, 'rgba(0,0,0,1)');
          lGrad.addColorStop(1, 'rgba(0,0,0,0)');
          ctx2d.fillStyle = lGrad;
          ctx2d.fillRect(0, 0, sideFeatherPx, H);

          const rGrad = ctx2d.createLinearGradient(W - sideFeatherPx, 0, W, 0);
          rGrad.addColorStop(0, 'rgba(0,0,0,0)');
          rGrad.addColorStop(1, 'rgba(0,0,0,1)');
          ctx2d.fillStyle = rGrad;
          ctx2d.fillRect(W - sideFeatherPx, 0, sideFeatherPx, H);

          ctx2d.restore();
        } else {
          // Legacy CSS Blur comparison path
          for (let i = 0; i < 4; i++) {
            const el = cssBlobsRef.current[i];
            if (!el) continue;
            const [r, g, b] = sim.curColors[i].map((c) => Math.round(c));
            const scaleY = (0.72 + sim.targetAmp * 1.12 * p.spring.intensity).toFixed(2);
            el.style.backgroundColor = `rgb(${r}, ${g}, ${b})`;
            el.style.transform = `scaleY(${scaleY})`;
            el.style.opacity = Math.min(0.85, 0.3 + sim.targetAmp * 0.36).toFixed(2);
          }
        }

        lastResLabel = resLabel;

        // Track open/close transition window accurately
        if (!wasTransitioning && p.isTransitioning) {
          activeTransition = {
            direction: p.isExpanded ? 'open' : 'close',
            scenario: `${p.shellStyle === 'island' ? 'Isla' : 'Notch'} · ${
              p.isPlaying && !p.musicEmpty ? 'Música' : 'Reposo'
            }`,
            frameDtsMs: [],
            webglDraws: 0,
          };
        }
        if (p.isTransitioning && activeTransition) {
          activeTransition.frameDtsMs.push(Math.min(200, rawDtMs));
          if (didWebglDraw) activeTransition.webglDraws++;
        }

        const transitionJustSettled = wasTransitioning && !p.isTransitioning;
        if (transitionJustSettled && activeTransition) {
          const summary = summarizeTransitionSample(
            activeTransition.frameDtsMs,
            activeTransition.webglDraws
          );
          lastTransitionSummary = {
            direction: activeTransition.direction,
            scenario: activeTransition.scenario,
            avgFps: summary.avgFps,
            minFps: summary.minFps,
            worstMs: summary.worstFrameMs,
            webglFrames: activeTransition.webglDraws,
          };
          activeTransition = null;
        }
        wasTransitioning = p.isTransitioning;

        fpsFrames++;
        if (didWebglDraw) webglDrawsInWindow++;
        fpsAccum += rawDtMs / 1000;
        if (rawDtMs > maxDtInWindowMs) maxDtInWindowMs = rawDtMs;

        if (fpsAccum >= 0.28) {
          currentFps = Math.min(120, Math.round(fpsFrames / fpsAccum));
          currentWebglFps = Math.min(120, Math.round(webglDrawsInWindow / fpsAccum));
          currentAvgMs = Number(((fpsAccum * 1000) / Math.max(1, fpsFrames)).toFixed(1));
          currentMaxMs = Number(Math.min(200, maxDtInWindowMs).toFixed(1));
          fpsFrames = 0;
          webglDrawsInWindow = 0;
          fpsAccum = 0;
          maxDtInWindowMs = 0;
        }

        readoutAccum += rawDtMs / 1000;
        const needsTelemetry = Boolean(p.onReadout) || hasGlowReadoutListeners();
        if (needsTelemetry && (readoutAccum >= 0.25 || transitionJustSettled)) {
          readoutAccum = 0;
          const glMetrics =
            activeEngine === 'webgl' && glController ? glController.getMetrics() : null;
          const phase = p.isTransitioning
            ? p.isExpanded
              ? 'opening'
              : 'closing'
            : 'idle';

          if (webglCanvas && glMetrics) {
            const nextAttrFps = String(glMetrics.fps);
            const nextAttrFbo = `${glMetrics.fboWidth}x${glMetrics.fboHeight}`;
            const nextAttrReallocs = String(glMetrics.texReallocs);
            const nextAttrExpandCert = glMetrics.lastExpand
              ? glMetrics.lastExpand.certified60Fps
                ? 'true'
                : 'false'
              : 'pending';

            if (nextAttrFps !== lastAttrFps) {
              webglCanvas.setAttribute('data-webgl-fps', nextAttrFps);
              lastAttrFps = nextAttrFps;
            }
            if (nextAttrFbo !== lastAttrFbo) {
              webglCanvas.setAttribute('data-webgl-fbo', nextAttrFbo);
              lastAttrFbo = nextAttrFbo;
            }
            if (nextAttrReallocs !== lastAttrReallocs) {
              webglCanvas.setAttribute('data-webgl-reallocs', nextAttrReallocs);
              lastAttrReallocs = nextAttrReallocs;
            }
            if (nextAttrExpandCert !== lastAttrExpandCert) {
              webglCanvas.setAttribute('data-expand-certified', nextAttrExpandCert);
              lastAttrExpandCert = nextAttrExpandCert;
            }
          }

          const latestGlTransition =
            glMetrics?.lastClose ?? glMetrics?.lastExpand ?? null;
          const resolvedDirection =
            lastTransitionSummary.direction ?? latestGlTransition?.direction ?? null;
          const resolvedScenario =
            lastTransitionSummary.scenario ?? latestGlTransition?.scenario ?? null;
          const resolvedAvgFps =
            glMetrics && resolvedDirection === 'open' && glMetrics.lastExpand
              ? glMetrics.lastExpand.avgFps
              : glMetrics && resolvedDirection === 'close' && glMetrics.lastClose
                ? glMetrics.lastClose.avgFps
                : lastTransitionSummary.avgFps;
          const resolvedMinFps =
            glMetrics && resolvedDirection === 'open' && glMetrics.lastExpand
              ? glMetrics.lastExpand.minFps
              : glMetrics && resolvedDirection === 'close' && glMetrics.lastClose
                ? glMetrics.lastClose.minFps
                : lastTransitionSummary.minFps;
          const resolvedWorstMs =
            glMetrics && resolvedDirection === 'open' && glMetrics.lastExpand
              ? glMetrics.lastExpand.worstFrameMs
              : glMetrics && resolvedDirection === 'close' && glMetrics.lastClose
                ? glMetrics.lastClose.worstFrameMs
                : lastTransitionSummary.worstMs;
          const resolvedFrames =
            glMetrics && resolvedDirection === 'open' && glMetrics.lastExpand
              ? glMetrics.lastExpand.drawCount
              : glMetrics && resolvedDirection === 'close' && glMetrics.lastClose
                ? glMetrics.lastClose.drawCount
                : lastTransitionSummary.webglFrames;

          const nextReadout: GlowReadout = {
            fps: currentFps,
            webglFps: glMetrics ? glMetrics.fps : activeEngine === 'webgl' ? currentWebglFps : currentFps,
            frameMs: glMetrics ? glMetrics.avgFrameMs : currentAvgMs,
            maxFrameMs: glMetrics ? glMetrics.worstFrameMs : currentMaxMs,
            amp: sim.amp,
            vel: sim.vel,
            offscreenRes: lastResLabel,
            backendLabel: activeBackendLabel,
            phase,
            texReallocs: glMetrics ? glMetrics.texReallocs : 0,
            lastExpandSummary: glMetrics ? glMetrics.lastExpand : null,
            lastTransitionDirection: resolvedDirection,
            lastTransitionScenario: resolvedScenario,
            lastTransitionAvgFps: resolvedAvgFps,
            lastTransitionMinFps: resolvedMinFps,
            lastTransitionWorstMs: resolvedWorstMs,
            lastTransitionWebglFrames: resolvedFrames,
          };
          publishGlowReadout(nextReadout);
          p.onReadout?.(nextReadout);
        }
      } else {
        silentIdleStartTs = null;
        if (wasVisible) {
          wasVisible = false;
          wasTransitioning = false;
          activeTransition = null;
          ctx2d.clearRect(0, 0, canvas2d.width, canvas2d.height);
        }
        glController?.dispose();
        glController = null;
        cancelScheduledTick();
        setWebglHibernated(true);
        return;
      }

      if (!cancelled && !p.reducedMotion) {
        if (silentIdleNow) {
          idleTimerId = window.setTimeout(() => {
            idleTimerId = null;
            if (!cancelled) tick(performance.now());
          }, SILENT_IDLE_INTERVAL_MS);
        } else {
          rafId = requestAnimationFrame(tick);
        }
      }
    };

    const wakeLoop = () => {
      if (cancelled || rafId !== 0) return;
      if (typeof document !== 'undefined' && document.hidden) return;
      if (idleTimerId !== null) {
        window.clearTimeout(idleTimerId);
        idleTimerId = null;
      }
      lastTs = performance.now();
      rafId = requestAnimationFrame(tick);
    };
    wakeLoopRef.current = wakeLoop;

    const handleVisibilityChange = () => {
      if (typeof document === 'undefined') return;
      if (document.hidden) {
        cancelScheduledTick();
      } else {
        wakeLoop();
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
      wakeLoopRef.current = null;
      cancelScheduledTick();
      if (typeof document !== 'undefined') {
        document.removeEventListener('visibilitychange', handleVisibilityChange);
      }
      glController?.dispose();
    };
  }, [readMicRmsRef, pointerPosRef, webglHibernated]);

  const effectiveEngine: GlowEngineMode =
    engineMode === 'webgl' && !webglReady ? 'canvas' : engineMode;

  const safeEnvWidth = Math.max(204, envelopeWidth);
  const safeEnvHeight = Math.max(34, envelopeHeight);
  const showWebglCanvas = visible && effectiveEngine === 'webgl' && !webglHibernated;
  const showCanvas2d =
    visible && (effectiveEngine === 'canvas' || (effectiveEngine === 'webgl' && webglHibernated));

  return (
    <div
      ref={stageRef}
      data-testid="living-glow-stage"
      data-engine-active={effectiveEngine}
      data-webgl-hibernated={webglHibernated ? 'true' : 'false'}
      data-reduced-motion={reducedMotion ? 'true' : 'false'}
      data-music-beat-sync={musicBeatSync ? 'true' : 'false'}
      data-music-bpm={String(trackBpm)}
      data-music-playing={isPlaying && !musicEmpty ? 'true' : 'false'}
      data-ai-composing={aiComposing ? 'true' : 'false'}
      data-palette-source={paletteSource}
      aria-hidden="true"
      className="pointer-events-none absolute inset-0 z-[1] overflow-hidden"
    >
      {/* Primary WebGL Fluid Prism Shader (unmounted on deferred idle hibernation to free ANGLE/D3D11 VRAM) */}
      {!webglHibernated && (
        <canvas
          ref={webglCanvasRef}
          data-testid="living-glow-webgl"
          className={`pointer-events-none absolute bottom-0 left-1/2 transform-gpu transition-opacity duration-300 ${
            showWebglCanvas ? 'opacity-100' : 'hidden opacity-0'
          }`}
          style={{
            width: safeEnvWidth,
            height: safeEnvHeight,
            transformOrigin: 'bottom center',
            willChange: 'transform, opacity',
          }}
        />
      )}

      {/* Direct2D-Parity Canvas 2D Engine & Static WebGL Snapshot Receiver (204x34 ~27 KB in deep idle) */}
      <canvas
        ref={canvas2dRef}
        data-testid="living-glow-canvas"
        className={`pointer-events-none absolute inset-0 h-full w-full ${
          webglHibernated ? '' : 'transition-opacity duration-300'
        } ${showCanvas2d ? 'opacity-100' : 'hidden opacity-0'}`}
      />

      {/* Legacy CSS Blur Comparison Path */}
      <div
        data-testid="css-glow-layer"
        className={`pointer-events-none absolute inset-0 overflow-hidden transition-opacity duration-300 ${
          visible && effectiveEngine === 'css' ? 'opacity-100' : 'hidden opacity-0'
        }`}
      >
        {[
          { left: '16%', width: '30%', height: '42px' },
          { left: '30%', width: '32%', height: '46px' },
          { left: '42%', width: '32%', height: '44px' },
          { left: '54%', width: '30%', height: '42px' },
        ].map((box, idx) => (
          <div
            key={idx}
            ref={(el) => {
              cssBlobsRef.current[idx] = el;
            }}
            style={{
              left: box.left,
              width: box.width,
              height: box.height,
              bottom: '-24px',
              filter: 'blur(26px)',
              transition:
                'transform 0.14s ease-out, opacity 0.2s ease-out, background-color 0.4s ease',
            }}
            className="absolute rounded-full opacity-45"
          />
        ))}
      </div>
    </div>
  );
});
