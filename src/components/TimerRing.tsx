import { memo, useEffect, useId, useLayoutEffect, useRef } from 'react';
import type { ViewId } from '../config/types';
import {
  buildPerimeterPaths,
  computeRetractOffset,
  resolveTimerStrokeStops,
} from '../engine/perimeter';
import { publishTimerStatus } from '../engine/telemetry';

interface PerimeterTimerSvgProps {
  width: number;
  height: number;
  radius: number;
  topRadius?: number;
  isIsland?: boolean;
  timerMs: number;
  view: ViewId;
  accentHex?: string;
  paletteHex?: string[];
  isHovering: boolean;
  forceHover: boolean;
  replaySignal: number;
  onStatusChange?: (status: { text: string; closed: boolean }) => void;
}

export const PerimeterTimerSvg = memo(function PerimeterTimerSvg({
  width,
  height,
  radius,
  topRadius,
  isIsland = false,
  timerMs,
  view,
  accentHex,
  paletteHex,
  isHovering,
  forceHover,
  replaySignal,
  onStatusChange,
}: PerimeterTimerSvgProps) {
  const gradientId = useId();
  const leftPathRef = useRef<SVGPathElement | null>(null);
  const rightPathRef = useRef<SVGPathElement | null>(null);
  const svgRef = useRef<SVGSVGElement | null>(null);

  const hoverRef = useRef(isHovering || forceHover);
  const prevHoverRef = useRef(isHovering || forceHover);
  const timerStateRef = useRef({
    active: false,
    total: timerMs,
    remaining: timerMs,
    pathLen: 0,
  });

  const latestConfigRef = useRef({
    width,
    height,
    radius,
    topRadius,
    isIsland,
    timerMs,
  });
  latestConfigRef.current = { width, height, radius, topRadius, isIsland, timerMs };

  const lastGeomRef = useRef({
    w: -1,
    h: -1,
    r: -1,
    topR: -1,
    isIsland: false,
  });

  const onStatusRef = useRef(onStatusChange);
  onStatusRef.current = onStatusChange;

  const observedBoxRef = useRef({ w: width, h: height });

  const syncGeometry = useRef((forcePath = false) => {
    const svg = svgRef.current;
    const leftEl = leftPathRef.current;
    const rightEl = rightPathRef.current;
    if (!svg || !leftEl || !rightEl) return;

    const cfg = latestConfigRef.current;
    const obs = observedBoxRef.current;
    const liveW = obs.w > 4 ? obs.w : cfg.width;
    const liveH = obs.h > 4 ? obs.h : cfg.height;
    const liveR = cfg.radius;
    const liveTopR = cfg.topRadius ?? cfg.radius;

    const prev = lastGeomRef.current;
    if (
      !forcePath &&
      Math.abs(liveW - prev.w) < 0.1 &&
      Math.abs(liveH - prev.h) < 0.1 &&
      Math.abs(liveR - prev.r) < 0.1 &&
      Math.abs(liveTopR - prev.topR) < 0.1 &&
      cfg.isIsland === prev.isIsland
    ) {
      return;
    }

    lastGeomRef.current = {
      w: liveW,
      h: liveH,
      r: liveR,
      topR: liveTopR,
      isIsland: cfg.isIsland,
    };

    const geom = buildPerimeterPaths(liveW, liveH, liveR, {
      isIsland: cfg.isIsland,
      topRadius: liveTopR,
      bottomCornersOnly: !cfg.isIsland,
    });

    svg.setAttribute('viewBox', `0 0 ${liveW.toFixed(2)} ${liveH.toFixed(2)}`);
    leftEl.setAttribute('d', geom.dLeft);
    rightEl.setAttribute('d', geom.dRight);

    const measuredLen = geom.approxHalfLength;

    timerStateRef.current.pathLen = measuredLen;
    leftEl.style.strokeDasharray = `${measuredLen} ${measuredLen}`;
    rightEl.style.strokeDasharray = `${measuredLen} ${measuredLen}`;

    const ts = timerStateRef.current;
    const offset =
      ts.total > 0 ? computeRetractOffset(measuredLen, ts.remaining, ts.total) : 0;
    leftEl.style.strokeDashoffset = offset.toFixed(2);
    rightEl.style.strokeDashoffset = offset.toFixed(2);
  });

  // Apply 1.5s grace period when mouse leaves hover while timer is active
  useEffect(() => {
    const paused = isHovering || forceHover;
    if (prevHoverRef.current && !paused) {
      const ts = timerStateRef.current;
      if (ts.active && ts.remaining > 1500) {
        ts.remaining = 1500;
      }
    }
    prevHoverRef.current = paused;
    hoverRef.current = paused;
  }, [isHovering, forceHover]);

  // Reset and start countdown strictly on view, timerMs, or replaySignal changes (never mid-resize)
  useLayoutEffect(() => {
    const svg = svgRef.current;
    const leftEl = leftPathRef.current;
    const rightEl = rightPathRef.current;
    if (!svg || !leftEl || !rightEl) return;

    const emitStatus = (next: { text: string; closed: boolean }) => {
      publishTimerStatus(next);
      onStatusRef.current?.(next);
    };

    if (!timerMs) {
      timerStateRef.current.active = false;
      timerStateRef.current.total = 0;
      timerStateRef.current.remaining = 0;
      svg.style.opacity = '0';
      emitStatus({ text: 'Timer: —', closed: false });
      return;
    }

    timerStateRef.current = {
      active: true,
      total: timerMs,
      remaining: timerMs,
      pathLen: timerStateRef.current.pathLen,
    };

    observedBoxRef.current = { w: width, h: height };
    syncGeometry.current(true);
    svg.style.opacity = '1';
    emitStatus({ text: `Timer: ${(timerMs / 1000).toFixed(1)}s`, closed: false });
  }, [timerMs, view, replaySignal, width, height]);

  // Sync stroke path immediately when shell style (Notch <-> Island) or target size changes
  useLayoutEffect(() => {
    if (!timerMs) return;
    observedBoxRef.current = { w: width, h: height };
    syncGeometry.current(true);
  }, [isIsland, timerMs, width, height]);

  // Live ResizeObserver + 60fps geometry-locked retraction loop (no rAF layout queries; gated on timerMs > 0)
  const hasTimer = timerMs > 0;
  useEffect(() => {
    if (!hasTimer) return;
    const svg = svgRef.current;
    if (!svg) return;

    const emitStatus = (next: { text: string; closed: boolean }) => {
      publishTimerStatus(next);
      onStatusRef.current?.(next);
    };

    let observer: ResizeObserver | null = null;
    if (typeof ResizeObserver !== 'undefined') {
      observer = new ResizeObserver((entries) => {
        const cr = entries[0]?.contentRect;
        if (cr && cr.width > 4 && cr.height > 4) {
          observedBoxRef.current = { w: cr.width, h: cr.height };
        }
        if (latestConfigRef.current.timerMs > 0) {
          syncGeometry.current(false);
        }
      });
      observer.observe(svg);
    }

    let rafId = 0;
    let cancelled = false;
    let lastTs = performance.now();
    let lastReportedDeci = -1;

    const tick = (now: number) => {
      if (cancelled) return;
      const dt = Math.min(50, now - lastTs);
      lastTs = now;

      const ts = timerStateRef.current;
      const leftEl = leftPathRef.current;
      const rightEl = rightPathRef.current;
      const curSvg = svgRef.current;

      if (ts.active && leftEl && rightEl && curSvg) {
        if (hoverRef.current) {
          const deci = Math.round(ts.remaining / 100);
          if (deci !== lastReportedDeci) {
            lastReportedDeci = deci;
            emitStatus({
              text: `Pausado (${(ts.remaining / 1000).toFixed(1)}s)`,
              closed: false,
            });
          }
        } else {
          ts.remaining = Math.max(0, ts.remaining - dt);
          const offset = computeRetractOffset(ts.pathLen, ts.remaining, ts.total);
          leftEl.style.strokeDashoffset = offset.toFixed(2);
          rightEl.style.strokeDashoffset = offset.toFixed(2);

          if (ts.remaining <= 0) {
            ts.active = false;
            curSvg.style.opacity = '0';
            emitStatus({ text: 'Auto-closed (↺ Replay)', closed: true });
          } else {
            const deci = Math.round(ts.remaining / 100);
            if (deci !== lastReportedDeci) {
              lastReportedDeci = deci;
              emitStatus({
                text: `Timer: ${(ts.remaining / 1000).toFixed(1)}s`,
                closed: false,
              });
            }
          }
        }
      }

      if (!cancelled) {
        rafId = requestAnimationFrame(tick);
      }
    };

    rafId = requestAnimationFrame(tick);
    return () => {
      cancelled = true;
      cancelAnimationFrame(rafId);
      observer?.disconnect();
    };
  }, [hasTimer]);

  const initialGeom = buildPerimeterPaths(width, height, radius, {
    isIsland,
    topRadius,
    bottomCornersOnly: !isIsland,
  });
  const stops = resolveTimerStrokeStops({ accentHex, paletteHex });

  return (
    <svg
      ref={svgRef}
      data-testid="perimeter-timer-svg"
      viewBox={`0 0 ${width} ${height}`}
      fill="none"
      aria-hidden="true"
      className="pointer-events-none absolute inset-0 z-[25] h-full w-full overflow-hidden transition-opacity duration-150"
      style={{
        opacity: timerMs > 0 ? 1 : 0,
      }}
    >
      <defs>
        <linearGradient id={gradientId} x1="0%" y1="0%" x2="100%" y2="0%">
          <stop offset="0%" stopColor={stops.edgeHex} stopOpacity={0.28} />
          <stop offset="22%" stopColor={stops.midHex} stopOpacity={0.72} />
          <stop offset="50%" stopColor={stops.centerHex} stopOpacity={0.86} />
          <stop offset="78%" stopColor={stops.midHex} stopOpacity={0.72} />
          <stop offset="100%" stopColor={stops.edgeHex} stopOpacity={0.28} />
        </linearGradient>
      </defs>
      <path
        ref={leftPathRef}
        d={initialGeom.dLeft}
        fill="none"
        stroke={`url(#${gradientId})`}
        strokeWidth={1.25}
        strokeLinecap="round"
      />
      <path
        ref={rightPathRef}
        d={initialGeom.dRight}
        fill="none"
        stroke={`url(#${gradientId})`}
        strokeWidth={1.25}
        strokeLinecap="round"
      />
    </svg>
  );
});
