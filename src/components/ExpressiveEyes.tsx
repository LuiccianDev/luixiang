import { memo, useEffect, useRef, type MutableRefObject } from 'react';
import { useReducedMotion } from 'motion/react';
import type {
  NotchEyeConfig,
  NotchEyeGestureId,
  NotchEyeMoodState,
  NotchEyePreviewRequest,
} from '../config/types';
import {
  computeNextIdleEyeEventDelayMs,
  evaluateNotchEyePose,
  getGestureDurationMs,
  pickNextSpontaneousEyeMood,
  resolveCursorTargetForEyes,
  resolveNotchEyePersonalityProfile,
  shouldEnterSleepyIdle,
} from '../engine/eyes';

export interface ExpressivePointerState {
  x: number;
  y: number;
  active: boolean;
}

export interface NotchEyeContextSignal {
  id: number;
  mood: NotchEyeGestureId;
}

interface ExpressiveNotchEyesProps {
  eyeConfig: NotchEyeConfig;
  eyeColor?: string;
  pointerPosRef: MutableRefObject<ExpressivePointerState>;
  lastActivityMsRef?: MutableRefObject<number>;
  silentFocusActive?: boolean;
  previewRequest?: NotchEyePreviewRequest | null;
  contextSignal?: NotchEyeContextSignal | null;
  scale?: number;
  testId?: string;
  onMoodChange?: (mood: NotchEyeMoodState) => void;
}

export const ExpressiveNotchEyes = memo(function ExpressiveNotchEyes({
  eyeConfig,
  eyeColor = '#FFFFFF',
  pointerPosRef,
  lastActivityMsRef,
  silentFocusActive = false,
  previewRequest = null,
  contextSignal = null,
  scale = 1,
  testId = 'mini-notch-eyes',
  onMoodChange,
}: ExpressiveNotchEyesProps) {
  const prefersReducedMotion = Boolean(useReducedMotion());

  const containerRef = useRef<HTMLDivElement | null>(null);
  const clusterRef = useRef<HTMLDivElement | null>(null);
  const leftPillRef = useRef<SVGRectElement | null>(null);
  const rightPillRef = useRef<SVGRectElement | null>(null);
  const leftHappyRef = useRef<SVGPathElement | null>(null);
  const rightHappyRef = useRef<SVGPathElement | null>(null);
  const rightWinkRef = useRef<SVGPathElement | null>(null);
  const leftSleepyRef = useRef<SVGPathElement | null>(null);
  const rightSleepyRef = useRef<SVGPathElement | null>(null);
  const leftStarRef = useRef<SVGPathElement | null>(null);
  const rightStarRef = useRef<SVGPathElement | null>(null);

  const anchorRef = useRef({ x: 720, y: 18 });
  const configRef = useRef(eyeConfig);
  configRef.current = eyeConfig;
  const silentFocusRef = useRef(silentFocusActive);
  silentFocusRef.current = silentFocusActive;
  const onMoodChangeRef = useRef(onMoodChange);
  onMoodChangeRef.current = onMoodChange;

  const pendingPreviewRef = useRef<NotchEyePreviewRequest | null>(null);
  const pendingContextRef = useRef<NotchEyeContextSignal | null>(null);
  const lastHandledPreviewIdRef = useRef<number>(0);
  const lastHandledContextIdRef = useRef<number>(0);
  const wakeLoopRef = useRef<(() => void) | null>(null);

  if (previewRequest && previewRequest.id !== lastHandledPreviewIdRef.current) {
    lastHandledPreviewIdRef.current = previewRequest.id;
    pendingPreviewRef.current = previewRequest;
  }

  if (contextSignal && contextSignal.id !== lastHandledContextIdRef.current) {
    lastHandledContextIdRef.current = contextSignal.id;
    pendingContextRef.current = contextSignal;
  }

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    let settleTimer: number | null = null;
    const syncAnchor = () => {
      const r = el.getBoundingClientRect();
      if (r.width > 1 && r.height > 1) {
        anchorRef.current = { x: r.left + r.width * 0.5, y: r.top + r.height * 0.5 };
      }
    };
    const scheduleSync = () => {
      if (settleTimer !== null) window.clearTimeout(settleTimer);
      settleTimer = window.setTimeout(() => {
        settleTimer = null;
        syncAnchor();
      }, 180);
    };

    if (typeof window !== 'undefined') {
      anchorRef.current = { x: window.innerWidth * 0.5, y: 18 };
    }
    syncAnchor();
    scheduleSync();

    if (typeof ResizeObserver === 'undefined') {
      return () => {
        if (settleTimer !== null) window.clearTimeout(settleTimer);
      };
    }

    const ro = new ResizeObserver(scheduleSync);
    ro.observe(el);
    return () => {
      ro.disconnect();
      if (settleTimer !== null) window.clearTimeout(settleTimer);
    };
  }, [scale]);

  useEffect(() => {
    let rafId = 0;
    let idleTimerId: number | null = null;
    let lastTs = performance.now();
    let curX = 0;
    let curY = 0;
    let curBiasX = 1;

    let activeMood: NotchEyeMoodState = 'idle';
    let moodElapsedSec = 0;
    let moodDurationSec = 0;
    let isManualPreview = false;
    let isStickyPreview = false;

    const initialProfile = resolveNotchEyePersonalityProfile(configRef.current.personality);
    let blinkCountdownSec = initialProfile.blinkIntervalMinSec;
    let spontaneousCountdownSec =
      (initialProfile.spontaneousMinSec + initialProfile.spontaneousMaxSec) * 0.5;
    let curiousCooldownSec = 0;
    let wasCursorFar = true;
    let seedCounter = 0;
    let lastReportedMood: NotchEyeMoodState | null = null;
    let wasIdleSleeping = false;
    let isDormant = false;

    let lastClusterTransform = '';
    let lastEyeX = '';
    let lastEyeY = '';
    const elStyleCache = new WeakMap<SVGElement, { op: string; tf: string }>();

    const setElTransformOpacity = (
      el: SVGElement | null,
      opacity: number,
      transform: string
    ) => {
      if (!el) return;
      const nextOp = opacity.toFixed(3);
      const cached = elStyleCache.get(el);
      if (cached) {
        if (cached.op !== nextOp) {
          el.style.opacity = nextOp;
          cached.op = nextOp;
        }
        // Skip transform writes while element is completely invisible
        if (opacity > 0.001 && cached.tf !== transform) {
          el.style.transform = transform;
          cached.tf = transform;
        }
      } else {
        el.style.opacity = nextOp;
        el.style.transform = transform;
        elStyleCache.set(el, { op: nextOp, tf: transform });
      }
    };

    let cancelled = false;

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

    const tick = (now: number) => {
      rafId = 0;
      isDormant = false;
      if (cancelled) return;
      if (typeof document !== 'undefined' && document.hidden) {
        cancelScheduledTick();
        wasIdleSleeping = false;
        return;
      }
      const rawDt = Math.max(0.001, (now - lastTs) / 1000);
      const dt = Math.min(0.25, rawDt);
      const countdownDt = wasIdleSleeping ? Math.min(60, rawDt) : dt;
      const followDt = Math.min(0.05, rawDt);
      wasIdleSleeping = false;
      lastTs = now;
      const cfg = configRef.current;
      const profile = resolveNotchEyePersonalityProfile(cfg.personality);

      if (curiousCooldownSec > 0) {
        curiousCooldownSec = Math.max(0, curiousCooldownSec - countdownDt);
      }

      // 1. Consume explicit manual preview requests immediately
      if (pendingPreviewRef.current) {
        const req = pendingPreviewRef.current;
        pendingPreviewRef.current = null;
        if (req.gesture === 'auto') {
          activeMood = 'idle';
          moodElapsedSec = 0;
          moodDurationSec = 0;
          isManualPreview = false;
          isStickyPreview = false;
        } else {
          activeMood = req.gesture;
          moodElapsedSec = 0;
          moodDurationSec = getGestureDurationMs(req.gesture) / 1000;
          isManualPreview = true;
          isStickyPreview = Boolean(req.sticky);
        }
      }

      // 2. Consume automatic context reaction (unless master toggle off or manual preview active)
      if (pendingContextRef.current) {
        const sig = pendingContextRef.current;
        pendingContextRef.current = null;
        if (
          cfg.enabled &&
          cfg.autoContextReactions &&
          cfg.gestures[sig.mood] &&
          !isManualPreview
        ) {
          activeMood = sig.mood;
          moodElapsedSec = 0;
          moodDurationSec = getGestureDurationMs(sig.mood) / 1000;
          isStickyPreview = false;
        }
      }

      // 3. Evaluate cursor gaze target & proximity
      const cursorTarget = resolveCursorTargetForEyes({
        config: cfg,
        pointerX: pointerPosRef.current.x,
        pointerY: pointerPosRef.current.y,
        pointerActive: pointerPosRef.current.active,
        anchorX: anchorRef.current.x,
        anchorY: anchorRef.current.y,
        reducedMotion: prefersReducedMotion,
      });

      const follow = 1 - Math.exp(-followDt * 11);
      curX += (cursorTarget.x - curX) * follow;
      curY += (cursorTarget.y - curY) * follow;
      curBiasX += (cursorTarget.biasX - curBiasX) * Math.min(1, followDt * 8);

      if (cursorTarget.proximity < 0.45) {
        wasCursorFar = true;
      }

      // 4. Inactivity / Silent Focus sleepy check
      const idleMs = lastActivityMsRef ? Math.max(0, Date.now() - lastActivityMsRef.current) : 0;
      const shouldSleep = shouldEnterSleepyIdle({
        config: cfg,
        idleMs,
        silentFocusActive: silentFocusRef.current,
        hasActiveManualPreview: isManualPreview,
      });

      if (shouldSleep) {
        if (activeMood === 'idle' || activeMood === 'blink' || activeMood === 'double_blink') {
          activeMood = 'sleepy';
          moodElapsedSec = 0;
          moodDurationSec = 9999;
          isStickyPreview = false;
        }
      } else if (activeMood === 'sleepy' && !isManualPreview) {
        activeMood = 'idle';
        moodElapsedSec = 0;
        moodDurationSec = 0;
      }

      // 5. Cursor proximity curiosity trigger
      if (
        cfg.enabled &&
        cfg.autoContextReactions &&
        cfg.gestures.curious &&
        !isManualPreview &&
        activeMood === 'idle' &&
        wasCursorFar &&
        cursorTarget.proximity > 0.74 &&
        curiousCooldownSec <= 0
      ) {
        wasCursorFar = false;
        curiousCooldownSec = 9.5;
        activeMood = 'curious';
        moodElapsedSec = 0;
        moodDurationSec = getGestureDurationMs('curious') / 1000;
      }

      // 6. Advance active timed gesture or schedule organic blink / spontaneous gesture
      let blinkFactor = 0;
      if (activeMood !== 'idle') {
        moodElapsedSec += dt;

        if (activeMood === 'blink') {
          const dur = 0.14;
          if (moodElapsedSec >= dur) {
            activeMood = 'idle';
            moodElapsedSec = 0;
          } else {
            blinkFactor = Math.sin((moodElapsedSec / dur) * Math.PI);
          }
        } else if (activeMood === 'double_blink') {
          const dur = 0.36;
          if (moodElapsedSec >= dur) {
            activeMood = 'idle';
            moodElapsedSec = 0;
          } else {
            const p = moodElapsedSec / dur;
            if (p <= 0.38) {
              blinkFactor = Math.sin((p / 0.38) * Math.PI);
            } else if (p >= 0.56) {
              blinkFactor = Math.sin(((p - 0.56) / 0.44) * Math.PI);
            }
          }
        } else if (activeMood === 'sleepy') {
          if (isManualPreview && !isStickyPreview && moodElapsedSec >= moodDurationSec) {
            activeMood = 'idle';
            moodElapsedSec = 0;
            isManualPreview = false;
          }
        } else if (!isStickyPreview && moodElapsedSec >= moodDurationSec) {
          activeMood = 'idle';
          moodElapsedSec = 0;
          isManualPreview = false;
        }
      } else if (!prefersReducedMotion) {
        blinkCountdownSec -= countdownDt;
        if (blinkCountdownSec <= 0) {
          seedCounter += 1;
          const blinkSeed = (Math.sin(now * 0.0031 + seedCounter * 1.7) + 1) * 0.5;
          const useDouble = cfg.enabled && cfg.doubleBlinkEnabled && blinkSeed < profile.doubleBlinkRatio;
          activeMood = useDouble ? 'double_blink' : 'blink';
          moodElapsedSec = 0;
          blinkCountdownSec =
            profile.blinkIntervalMinSec +
            ((Math.sin(now * 0.0017 + seedCounter) + 1) * 0.5) *
              (profile.blinkIntervalMaxSec - profile.blinkIntervalMinSec);
        } else if (cfg.enabled) {
          spontaneousCountdownSec -= countdownDt;
          if (spontaneousCountdownSec <= 0) {
            seedCounter += 1;
            const gestureSeed = (Math.sin(now * 0.0023 + seedCounter * 2.13) + 1) * 0.5;
            const nextMood = pickNextSpontaneousEyeMood(cfg, gestureSeed);
            if (nextMood !== 'idle' && nextMood !== 'blink' && nextMood !== 'double_blink') {
              activeMood = nextMood;
              moodElapsedSec = 0;
              moodDurationSec = getGestureDurationMs(nextMood) / 1000;
            }
            const nextSpan =
              profile.spontaneousMinSec +
              ((Math.sin(now * 0.0019 + seedCounter * 0.9) + 1) * 0.5) *
                (profile.spontaneousMaxSec - profile.spontaneousMinSec);
            spontaneousCountdownSec = nextSpan;
          }
        }
      }

      // Ensure disabled master toggle clears spontaneous non-idle gestures immediately
      if (!cfg.enabled && !isManualPreview && activeMood !== 'idle' && activeMood !== 'blink') {
        activeMood = 'idle';
        moodElapsedSec = 0;
      }

      const moodProgress =
        activeMood === 'idle'
          ? 0
          : isStickyPreview
            ? 0.5
            : moodDurationSec > 0
              ? Math.min(1, moodElapsedSec / moodDurationSec)
              : 0.5;

      const pose = evaluateNotchEyePose({
        mood: activeMood,
        moodProgress,
        blinkFactor,
        curX: activeMood === 'sleepy' ? curX * 0.25 : curX,
        curY: activeMood === 'sleepy' ? curY * 0.25 : curY,
        timeSec: now / 1000,
        maxTiltDeg: profile.maxTiltDeg,
        pointerBiasX: curBiasX,
        reducedMotion: prefersReducedMotion,
      });

      if (pose.mood !== lastReportedMood) {
        lastReportedMood = pose.mood;
        onMoodChangeRef.current?.(pose.mood);
      }

      // Event-driven resting idle: commit settled pose once, then sleep until the next
      // blink, spontaneous gesture, sleepy threshold, or external wake trigger.
      const gazeDelta =
        Math.abs(cursorTarget.x - curX) + Math.abs(cursorTarget.y - curY);
      const isIdleSettled =
        activeMood === 'idle' &&
        blinkFactor <= 0.001 &&
        gazeDelta < 0.03 &&
        !isManualPreview;

      if (clusterRef.current) {
        const nextClusterTf = `translate3d(${pose.clusterX.toFixed(2)}px, ${pose.clusterY.toFixed(2)}px, 0) rotate(${pose.clusterRotateDeg.toFixed(2)}deg) scale(${pose.clusterScale.toFixed(3)})`;
        if (nextClusterTf !== lastClusterTransform) {
          clusterRef.current.style.transform = nextClusterTf;
          lastClusterTransform = nextClusterTf;
        }
        const nextEyeX = pose.clusterX.toFixed(2);
        if (nextEyeX !== lastEyeX) {
          clusterRef.current.dataset.eyeX = nextEyeX;
          lastEyeX = nextEyeX;
        }
        const nextEyeY = pose.clusterY.toFixed(2);
        if (nextEyeY !== lastEyeY) {
          clusterRef.current.dataset.eyeY = nextEyeY;
          lastEyeY = nextEyeY;
        }
        if (clusterRef.current.dataset.eyeMood !== pose.mood) {
          clusterRef.current.dataset.eyeMood = pose.mood;
        }
      }

      setElTransformOpacity(
        leftPillRef.current,
        pose.leftPillOpacity,
        `scale(${pose.leftScaleX.toFixed(3)}, ${pose.leftScaleY.toFixed(3)})`
      );
      setElTransformOpacity(
        rightPillRef.current,
        pose.rightPillOpacity,
        `scale(${pose.rightScaleX.toFixed(3)}, ${pose.rightScaleY.toFixed(3)})`
      );
      const happyTransform = `scale(${pose.happyScale.toFixed(3)})`;
      setElTransformOpacity(leftHappyRef.current, pose.happyOpacity, happyTransform);
      setElTransformOpacity(rightHappyRef.current, pose.happyOpacity, happyTransform);

      setElTransformOpacity(
        rightWinkRef.current,
        pose.winkArcOpacity,
        `scale(${(0.92 + 0.08 * pose.winkArcOpacity).toFixed(3)})`
      );
      setElTransformOpacity(leftSleepyRef.current, pose.sleepyOpacity, 'scale(1)');
      setElTransformOpacity(rightSleepyRef.current, pose.sleepyOpacity, 'scale(1)');

      const starTransform = `scale(${pose.starryScale.toFixed(3)}) rotate(${pose.starryRotateDeg.toFixed(2)}deg)`;
      setElTransformOpacity(leftStarRef.current, pose.starryOpacity, starTransform);
      setElTransformOpacity(rightStarRef.current, pose.starryOpacity, starTransform);

      if (!cancelled) {
        if (isIdleSettled) {
          const nextDelayMs = computeNextIdleEyeEventDelayMs({
            config: cfg,
            prefersReducedMotion,
            blinkCountdownSec,
            spontaneousCountdownSec,
            idleMs,
            hasActivityTracker: Boolean(lastActivityMsRef),
            silentFocusActive: silentFocusRef.current,
            hasActiveManualPreview: isManualPreview,
          });
          isDormant = true;
          if (nextDelayMs !== null) {
            wasIdleSleeping = true;
            idleTimerId = window.setTimeout(() => {
              idleTimerId = null;
              if (!cancelled && (typeof document === 'undefined' || !document.hidden)) {
                rafId = requestAnimationFrame(tick);
              }
            }, nextDelayMs);
          }
        } else {
          rafId = requestAnimationFrame(tick);
        }
      }
    };

    const wakeLoop = (resetTimestamp = false) => {
      if (cancelled || rafId !== 0) return;
      if (typeof document !== 'undefined' && document.hidden) return;
      if (idleTimerId !== null) {
        window.clearTimeout(idleTimerId);
        idleTimerId = null;
      }
      isDormant = false;
      if (resetTimestamp) {
        lastTs = performance.now();
        wasIdleSleeping = false;
      }
      rafId = requestAnimationFrame(tick);
    };
    wakeLoopRef.current = () => wakeLoop(false);

    const handlePointerWake = () => {
      if (isDormant || idleTimerId !== null) {
        wakeLoop(false);
      }
    };

    const handleVisibilityChange = () => {
      if (typeof document === 'undefined') return;
      if (document.hidden) {
        cancelScheduledTick();
        wasIdleSleeping = false;
      } else {
        wakeLoop(true);
      }
    };

    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', handleVisibilityChange);
      document.addEventListener('mouseleave', handlePointerWake);
    }
    if (typeof window !== 'undefined') {
      window.addEventListener('pointermove', handlePointerWake, { passive: true });
      window.addEventListener('notch:pointer-move', handlePointerWake);
      window.addEventListener('blur', handlePointerWake);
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
        document.removeEventListener('mouseleave', handlePointerWake);
      }
      if (typeof window !== 'undefined') {
        window.removeEventListener('pointermove', handlePointerWake);
        window.removeEventListener('notch:pointer-move', handlePointerWake);
        window.removeEventListener('blur', handlePointerWake);
      }
    };
  }, [lastActivityMsRef, pointerPosRef, prefersReducedMotion]);

  useEffect(() => {
    wakeLoopRef.current?.();
  }, [eyeConfig, silentFocusActive, previewRequest, contextSignal]);

  return (
    <div
      ref={containerRef}
      className="flex h-full w-full items-center justify-center pb-[2px]"
      style={
        scale !== 1
          ? {
              transform: `scale(${scale})`,
              transformOrigin: 'center center',
            }
          : undefined
      }
    >
      <div
        ref={clusterRef}
        data-testid={testId}
        data-eye-x="0.00"
        data-eye-y="0.00"
        data-eye-mood="idle"
        data-eye-color={eyeColor}
        style={{ color: eyeColor }}
        className="flex transform-gpu items-center justify-center gap-0 transition-colors duration-300"
        aria-label="Luixiang en reposo"
      >
        {/* Left Eye Vector Slot (14x14 centered around x=7, y=7 -> 14px center-to-center spacing) */}
        <svg
          width="14"
          height="14"
          viewBox="0 0 14 14"
          fill="none"
          overflow="visible"
          aria-hidden="true"
          className="block shrink-0"
        >
          <rect
            ref={leftPillRef}
            x="4.5"
            y="2.5"
            width="5"
            height="9"
            rx="2.5"
            fill="currentColor"
            style={{ transformOrigin: '7px 7px' }}
          />
          <path
            ref={leftHappyRef}
            d="M2.2 8.8 Q7 2.2 11.8 8.8"
            stroke="currentColor"
            strokeWidth="2.1"
            strokeLinecap="round"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
          <path
            ref={leftSleepyRef}
            d="M2.3 6.5 Q7 10.4 11.7 6.5"
            stroke="currentColor"
            strokeWidth="1.95"
            strokeLinecap="round"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
          <path
            ref={leftStarRef}
            d="M7 1.1 Q7.65 5.85 12.9 7 Q7.65 8.15 7 12.9 Q6.35 8.15 1.1 7 Q6.35 5.85 7 1.1 Z"
            fill="currentColor"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
        </svg>

        {/* Right Eye Vector Slot */}
        <svg
          width="14"
          height="14"
          viewBox="0 0 14 14"
          fill="none"
          overflow="visible"
          aria-hidden="true"
          className="block shrink-0"
        >
          <rect
            ref={rightPillRef}
            x="4.5"
            y="2.5"
            width="5"
            height="9"
            rx="2.5"
            fill="currentColor"
            style={{ transformOrigin: '7px 7px' }}
          />
          <path
            ref={rightHappyRef}
            d="M2.2 8.8 Q7 2.2 11.8 8.8"
            stroke="currentColor"
            strokeWidth="2.1"
            strokeLinecap="round"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
          <path
            ref={rightWinkRef}
            d="M2.2 8.3 Q7 3.8 11.8 8.3"
            stroke="currentColor"
            strokeWidth="2.05"
            strokeLinecap="round"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
          <path
            ref={rightSleepyRef}
            d="M2.3 6.5 Q7 10.4 11.7 6.5"
            stroke="currentColor"
            strokeWidth="1.95"
            strokeLinecap="round"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
          <path
            ref={rightStarRef}
            d="M7 1.1 Q7.65 5.85 12.9 7 Q7.65 8.15 7 12.9 Q6.35 8.15 1.1 7 Q6.35 5.85 7 1.1 Z"
            fill="currentColor"
            style={{ opacity: 0, transformOrigin: '7px 7px' }}
          />
        </svg>
      </div>
    </div>
  );
});
