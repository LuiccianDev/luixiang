import type {
  GlowReadout,
  WebGLEnginePhase,
  WebGLFluidEngineMetrics,
  WebGLTransitionCertSummary,
} from '../config/types';

export interface TimerStatusSnapshot {
  text: string;
  closed: boolean;
}

export interface TransitionSampleSummary {
  avgFps: number;
  minFps: number;
  avgFrameMs: number;
  worstFrameMs: number;
  webglFps: number;
  stableAt60: boolean;
}

export interface WebglDrawRecordInput {
  nowMs: number;
  fboWidth: number;
  fboHeight: number;
  depthWidth: number;
  depthHeight: number;
  isTransitioning: boolean;
  direction?: 'open' | 'close';
  scenario?: string;
  didTexRealloc?: boolean;
}

export interface WebglFpsTracker {
  recordDraw: (input: WebglDrawRecordInput) => WebGLFluidEngineMetrics;
  getMetrics: () => WebGLFluidEngineMetrics;
  resetActiveTransition: () => void;
}

type Listener = () => void;

export const DEFAULT_GLOW_READOUT: GlowReadout = {
  fps: 60,
  webglFps: 60,
  frameMs: 16.7,
  maxFrameMs: 16.7,
  amp: 0.18,
  vel: 0,
  offscreenRes: 'WebGL 1/4',
  backendLabel: 'WebGL',
  phase: 'idle',
  texReallocs: 0,
  lastExpandSummary: null,
  lastTransitionDirection: null,
  lastTransitionScenario: null,
  lastTransitionAvgFps: null,
  lastTransitionMinFps: null,
  lastTransitionWorstMs: null,
  lastTransitionWebglFrames: 0,
};

let latestGlowReadout: GlowReadout = DEFAULT_GLOW_READOUT;

let latestTimerStatus: TimerStatusSnapshot = {
  text: 'Timer: —',
  closed: false,
};

const glowListeners = new Set<Listener>();
const timerListeners = new Set<Listener>();

export function summarizeTransitionSample(
  frameDtsMs: readonly number[],
  webglDraws: number
): TransitionSampleSummary {
  if (frameDtsMs.length === 0) {
    return {
      avgFps: 60,
      minFps: 60,
      avgFrameMs: 16.7,
      worstFrameMs: 16.7,
      webglFps: 60,
      stableAt60: true,
    };
  }

  let totalMs = 0;
  let worstMs = 0;
  for (let i = 0; i < frameDtsMs.length; i++) {
    const dt = Math.max(1, Math.min(200, frameDtsMs[i]));
    totalMs += dt;
    if (dt > worstMs) worstMs = dt;
  }

  const avgFrameMs = totalMs / frameDtsMs.length;
  const avgFps = Math.min(120, Math.round(1000 / Math.max(4, avgFrameMs)));
  const minFps = Math.min(120, Math.round(1000 / Math.max(4, worstMs)));
  const webglFps =
    totalMs > 0
      ? Math.min(120, Math.round((Math.max(0, webglDraws) * 1000) / totalMs))
      : avgFps;

  return {
    avgFps,
    minFps,
    avgFrameMs: Number(avgFrameMs.toFixed(1)),
    worstFrameMs: Number(worstMs.toFixed(1)),
    webglFps,
    stableAt60: avgFps >= 55 && worstMs <= 34,
  };
}

export function evaluateWebglExpansionCertification(params: {
  direction: 'open' | 'close';
  scenario: string;
  drawDtsMs: readonly number[];
  texReallocs: number;
}): WebGLTransitionCertSummary {
  const drawCount = params.drawDtsMs.length;
  const summary = summarizeTransitionSample(params.drawDtsMs, drawCount);
  const safeReallocs = Math.max(0, Math.round(params.texReallocs));
  const certified60Fps =
    drawCount > 0 &&
    safeReallocs === 0 &&
    summary.avgFps >= 55 &&
    summary.webglFps >= 55 &&
    summary.worstFrameMs <= 34;

  return {
    direction: params.direction,
    scenario: params.scenario,
    avgFps: summary.avgFps,
    minFps: summary.minFps,
    avgFrameMs: summary.avgFrameMs,
    worstFrameMs: summary.worstFrameMs,
    webglFps: summary.webglFps,
    drawCount,
    texReallocs: safeReallocs,
    certified60Fps,
  };
}

export function createWebglFpsTracker(): WebglFpsTracker {
  let lastDrawMs: number | null = null;
  let windowFrames = 0;
  let windowMs = 0;
  let windowWorstMs = 16.7;

  let fps = 60;
  let avgFrameMs = 16.7;
  let worstFrameMs = 16.7;
  let drawCount = 0;
  let fboWidth = 0;
  let fboHeight = 0;
  let depthWidth = 0;
  let depthHeight = 0;
  let texReallocs = 0;
  let phase: WebGLEnginePhase = 'idle';
  let lastExpand: WebGLTransitionCertSummary | null = null;
  let lastClose: WebGLTransitionCertSummary | null = null;

  let activeTransition: {
    direction: 'open' | 'close';
    scenario: string;
    drawDtsMs: number[];
    reallocsAtStart: number;
  } | null = null;

  const finalizeTransition = () => {
    if (!activeTransition) return;
    const summary = evaluateWebglExpansionCertification({
      direction: activeTransition.direction,
      scenario: activeTransition.scenario,
      drawDtsMs:
        activeTransition.drawDtsMs.length > 0 ? activeTransition.drawDtsMs : [avgFrameMs],
      texReallocs: Math.max(0, texReallocs - activeTransition.reallocsAtStart),
    });
    if (summary.direction === 'open') {
      lastExpand = summary;
    } else {
      lastClose = summary;
    }
    activeTransition = null;
  };

  const snapshot = (): WebGLFluidEngineMetrics => ({
    fps,
    avgFrameMs,
    worstFrameMs,
    drawCount,
    fboWidth,
    fboHeight,
    depthWidth,
    depthHeight,
    texReallocs,
    phase,
    isQuarterResLocked: texReallocs === 0 && fboWidth > 0 && fboHeight > 0,
    lastExpand,
    lastClose,
  });

  const recordDraw = (input: WebglDrawRecordInput): WebGLFluidEngineMetrics => {
    const rawDelta =
      lastDrawMs !== null ? input.nowMs - lastDrawMs : 16.7;
    lastDrawMs = input.nowMs;

    // Treat long pauses (> 250ms, e.g. tab/layer wake) as a clean cadence reset
    const dtMs = rawDelta > 250 ? 16.7 : Math.max(1, Math.min(200, rawDelta));

    drawCount++;
    fboWidth = input.fboWidth;
    fboHeight = input.fboHeight;
    depthWidth = input.depthWidth;
    depthHeight = input.depthHeight;
    if (input.didTexRealloc) {
      texReallocs++;
    }

    windowFrames++;
    windowMs += dtMs;
    if (dtMs > windowWorstMs) windowWorstMs = dtMs;

    if (windowMs >= 260) {
      const nextAvgMs = windowMs / Math.max(1, windowFrames);
      fps = Math.min(120, Math.round((windowFrames * 1000) / windowMs));
      avgFrameMs = Number(nextAvgMs.toFixed(1));
      worstFrameMs = Number(windowWorstMs.toFixed(1));
      windowFrames = 0;
      windowMs = 0;
      windowWorstMs = 0;
    }

    if (input.isTransitioning) {
      const nextDir = input.direction ?? 'open';
      const nextScenario = input.scenario ?? 'Notch';
      if (!activeTransition) {
        activeTransition = {
          direction: nextDir,
          scenario: nextScenario,
          drawDtsMs: [],
          reallocsAtStart: texReallocs,
        };
      } else if (activeTransition.direction !== nextDir) {
        // Direction reversed mid-flight: close prior sample cleanly before starting new one
        finalizeTransition();
        activeTransition = {
          direction: nextDir,
          scenario: nextScenario,
          drawDtsMs: [],
          reallocsAtStart: texReallocs,
        };
      }
      activeTransition.drawDtsMs.push(dtMs);
      phase = nextDir === 'open' ? 'expanding' : 'collapsing';
    } else {
      if (activeTransition) {
        finalizeTransition();
      }
      phase = 'idle';
    }

    return snapshot();
  };

  return {
    recordDraw,
    getMetrics: snapshot,
    resetActiveTransition: () => {
      activeTransition = null;
      phase = 'idle';
    },
  };
}

export function publishGlowReadout(next: GlowReadout): void {
  latestGlowReadout = next;
  glowListeners.forEach((listener) => listener());
}

export function getGlowReadoutSnapshot(): GlowReadout {
  return latestGlowReadout;
}

export function subscribeGlowReadout(listener: Listener): () => void {
  glowListeners.add(listener);
  return () => {
    glowListeners.delete(listener);
  };
}

export function hasGlowReadoutListeners(): boolean {
  return glowListeners.size > 0;
}

export function publishTimerStatus(next: TimerStatusSnapshot): void {
  if (
    latestTimerStatus.text === next.text &&
    latestTimerStatus.closed === next.closed
  ) {
    return;
  }
  latestTimerStatus = next;
  timerListeners.forEach((listener) => listener());
}

export function getTimerStatusSnapshot(): TimerStatusSnapshot {
  return latestTimerStatus;
}

export function subscribeTimerStatus(listener: Listener): () => void {
  timerListeners.add(listener);
  return () => {
    timerListeners.delete(listener);
  };
}
