import {
  memo,
  useCallback,
  useEffect,
  useRef,
  useState,
  type MutableRefObject,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import {
  AlertCircle,
  Bell,
  BellOff,
  Check,
  Coffee,
  Mic,
  Moon,
  Sun,
  User,
  UserCheck,
  Volume2,
  VolumeX,
  X,
} from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import type {
  AudioSimMode,
  BackdropMode,
  SideDictationPhase,
  SideDictationScale,
  SideNotchEdge,
  SideNotchFocusId,
  SideNotchMode,
} from '../config/types';
import {
  formatSideDictationScalePercent,
  resolveSideDictationMetrics,
  type SideDictationMetrics,
} from '../engine/scale';
import { useI18n } from '../i18n/I18nContext';

interface SideNotchProps {
  isNativeDesktopHost?: boolean;
  enabled: boolean;
  viewportReady?: boolean;
  edge: SideNotchEdge;
  mode: SideNotchMode;
  backdrop: BackdropMode;
  forceHover: boolean;
  volume: number;
  brightness: number;
  hudChannel: 'volume' | 'brightness';
  focusMode: SideNotchFocusId;
  stayAwake?: boolean;
  dictationPhase: SideDictationPhase;
  dictationScale?: SideDictationScale;
  audioMode: AudioSimMode;
  micActive: boolean;
  readMicRmsRef: MutableRefObject<() => number>;
  dictElapsedSec: number;
  dictWordCount: number;
  onSelectMode: (mode: SideNotchMode) => void;
  onChangeVolume: (val: number) => void;
  onChangeBrightness: (val: number) => void;
  onSwitchHudChannel: (ch: 'volume' | 'brightness') => void;
  onSelectFocusMode: (focus: SideNotchFocusId) => void;
  onToggleStayAwake?: () => void;
  onStartSideDictation: () => void;
  onCancelSideDictation: () => void;
  onConfirmSideDictation: () => void;
}

const FOCUS_OPTIONS: Array<{
  id: SideNotchFocusId;
  label: string;
  color: string;
}> = [
  { id: 'silent', label: 'Silent', color: '#F87171' },
  { id: 'sleep', label: 'Sleep', color: '#818CF8' },
  { id: 'work', label: 'Work', color: '#C084FC' },
  { id: 'personal', label: 'Personal', color: '#22D3EE' },
];

const SIDE_MODE_ORDER: SideNotchMode[] = ['hud', 'focus'];

// Tapered symmetrical diamond profile (10 horizontal bars, widest in center, proportioned to 34px container)
const WAVEFORM_MAX_WIDTHS = [6, 9, 12, 15, 18, 18, 15, 12, 9, 6];

function LateralWaveformBars({
  audioMode,
  micActive,
  readMicRmsRef,
  reducedMotion,
  metrics,
  ariaLabel,
}: {
  audioMode: AudioSimMode;
  micActive: boolean;
  readMicRmsRef: MutableRefObject<() => number>;
  reducedMotion: boolean;
  metrics: SideDictationMetrics;
  ariaLabel: string;
}) {
  const barRefs = useRef<Array<HTMLSpanElement | null>>([]);
  const smoothedRef = useRef<number[]>(WAVEFORM_MAX_WIDTHS.map(() => 0.48));
  const audioStateRef = useRef({ audioMode, micActive });
  audioStateRef.current = { audioMode, micActive };

  useEffect(() => {
    if (reducedMotion) {
      barRefs.current.forEach((bar, i) => {
        if (!bar) return;
        const base = audioMode === 'silent' && !micActive ? 0.42 : 0.78 - Math.abs(i - 4.5) * 0.03;
        bar.style.transform = `scaleX(${base.toFixed(3)})`;
        bar.style.opacity = '0.94';
      });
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
      const t = elapsedSec;
      const { audioMode: curAudio, micActive: curMic } = audioStateRef.current;

      let energy = 0.55;
      if (curMic) {
        const rms = readMicRmsRef.current();
        energy = Math.min(1, 0.24 + rms * 1.15);
      } else if (curAudio === 'silent') {
        energy = 0.14 + 0.04 * Math.sin(t * 2.1);
      } else if (curAudio === 'loud') {
        energy = 0.72 + 0.26 * Math.abs(Math.sin(t * 5.6 + Math.sin(t * 2.3)));
      } else {
        // Natural conversational cadence with brief breathing pauses
        const cadence = 0.5 + 0.5 * Math.sin(t * 2.15 + Math.sin(t * 0.85) * 1.4);
        const syllable = 0.5 + 0.5 * Math.sin(t * 7.8 + Math.cos(t * 3.1));
        energy = 0.26 + 0.68 * (0.55 * cadence + 0.45 * syllable);
      }

      const smoothed = smoothedRef.current;
      for (let i = 0; i < WAVEFORM_MAX_WIDTHS.length; i++) {
        const bar = barRefs.current[i];
        if (!bar) continue;
        const distFromCenter = Math.abs(i - 4.5) / 4.5;
        const wave =
          0.5 +
          0.5 *
            Math.sin(
              t * (curAudio === 'loud' ? 9.4 : 6.4) - i * 0.72 + Math.cos(t * 2.6 + i * 0.4) * 0.65
            );
        const centerBoost = 1 - distFromCenter * 0.18;
        const target = Math.max(
          0.28,
          Math.min(1, (0.34 + energy * 0.54 + wave * energy * 0.28) * centerBoost)
        );
        smoothed[i] += (target - smoothed[i]) * 0.22;
        const val = smoothed[i];
        bar.style.transform = `scaleX(${val.toFixed(3)})`;
        bar.style.opacity = (0.72 + val * 0.28).toFixed(3);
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
  }, [audioMode, micActive, readMicRmsRef, reducedMotion]);

  return (
    <div
      aria-label={ariaLabel}
      className="flex flex-col items-center justify-center"
      style={{
        gap: `${metrics.waveformGap}px`,
        paddingTop: `${metrics.waveformPaddingY}px`,
        paddingBottom: `${metrics.waveformPaddingY}px`,
      }}
    >
      {metrics.waveformWidths.map((w, idx) => (
        <span
          key={idx}
          ref={(el) => {
            barRefs.current[idx] = el;
          }}
          className="block rounded-full bg-white will-change-transform"
          style={{
            width: `${w}px`,
            height: `${metrics.waveformBarHeight}px`,
            transform: 'scaleX(0.65)',
          }}
        />
      ))}
    </div>
  );
}


function FocusIcon({ id, className }: { id: SideNotchFocusId; className?: string }) {
  if (id === 'silent') return <BellOff className={className} strokeWidth={2} />;
  if (id === 'sleep') return <Moon className={className} strokeWidth={2} />;
  if (id === 'work') return <User className={className} strokeWidth={2} />;
  return <UserCheck className={className} strokeWidth={2} />;
}

export const SideNotch = memo(function SideNotch({
  isNativeDesktopHost = false,
  enabled,
  viewportReady = true,
  edge,
  mode,
  backdrop,
  forceHover,
  volume,
  brightness,
  hudChannel,
  focusMode,
  stayAwake = false,
  dictationPhase,
  dictationScale = 1,
  audioMode,
  micActive,
  readMicRmsRef,
  dictElapsedSec,
  dictWordCount,
  onSelectMode,
  onChangeVolume,
  onChangeBrightness,
  onSwitchHudChannel,
  onSelectFocusMode,
  onToggleStayAwake,
  onStartSideDictation,
  onCancelSideDictation,
  onConfirmSideDictation,
}: SideNotchProps) {
  const prefersReducedMotion = useReducedMotion();
  const { t } = useI18n();
  const [isNotchHovered, setIsNotchHovered] = useState(false);
  const [isPeeking, setIsPeeking] = useState(false);
  const [isDraggingSlider, setIsDraggingSlider] = useState(false);
  const [isSliderHovered, setIsSliderHovered] = useState(false);
  const [sliderLimitBounce, setSliderLimitBounce] = useState<'top' | 'bottom' | null>(null);
  const [scrollDir, setScrollDir] = useState<1 | -1>(1);

  const asideRef = useRef<HTMLElement | null>(null);
  const sliderTrackRef = useRef<HTMLDivElement | null>(null);
  const closeTimerRef = useRef<number | null>(null);
  const peekTimerRef = useRef<number | null>(null);
  const bounceTimerRef = useRef<number | null>(null);
  const wheelLockRef = useRef<number>(0);
  const wheelAccumRef = useRef<number>(0);
  const modeRef = useRef(mode);
  modeRef.current = mode;

  const isDictating = dictationPhase !== 'idle';
  const isStandbyDict = dictationPhase === 'standby';
  const shouldRender = (enabled || isDictating) && viewportReady;
  const isDictatingRef = useRef(isDictating);
  isDictatingRef.current = isDictating;

  const hudStateRef = useRef({
    hudChannel,
    volume,
    brightness,
    onChangeVolume,
    onChangeBrightness,
  });
  hudStateRef.current = {
    hudChannel,
    volume,
    brightness,
    onChangeVolume,
    onChangeBrightness,
  };

  const isRight = edge === 'right';
  const isRevealed =
    isDictating ||
    isNotchHovered ||
    forceHover ||
    isPeeking ||
    isDraggingSlider;

  const hudValue = hudChannel === 'volume' ? volume : brightness;
  const activeFocus = FOCUS_OPTIONS.find((f) => f.id === focusMode) ?? FOCUS_OPTIONS[2];

  const triggerPeek = useCallback((durationMs = 2000) => {
    setIsPeeking(true);
    if (peekTimerRef.current !== null) window.clearTimeout(peekTimerRef.current);
    peekTimerRef.current = window.setTimeout(() => {
      setIsPeeking(false);
      peekTimerRef.current = null;
    }, durationMs);
  }, []);

  // Briefly peek open when mode or edge changes from the studio deck
  const prevSelectionRef = useRef({ mode, edge, enabled });
  useEffect(() => {
    const prev = prevSelectionRef.current;
    if (
      enabled &&
      (prev.mode !== mode || prev.edge !== edge || (!prev.enabled && enabled))
    ) {
      setIsSliderHovered(false);
      wheelAccumRef.current = 0;
      triggerPeek(2000);
    }
    prevSelectionRef.current = { mode, edge, enabled };
  }, [mode, edge, enabled, triggerPeek]);

  useEffect(() => {
    return () => {
      if (closeTimerRef.current !== null) window.clearTimeout(closeTimerRef.current);
      if (peekTimerRef.current !== null) window.clearTimeout(peekTimerRef.current);
      if (bounceTimerRef.current !== null) window.clearTimeout(bounceTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (typeof window === 'undefined') return;
    const rafId = window.requestAnimationFrame(() => {
      window.dispatchEvent(new Event('notch:hit-regions-dirty'));
    });
    return () => window.cancelAnimationFrame(rafId);
  }, [isRevealed, shouldRender, edge]);

  // Native non-passive wheel listener:
  // - Locked while lateral voice dictation is active
  // - Over HUD slider bar: smoothly adjust volume/brightness proportional to scroll intensity
  // - Anywhere else on SideNotch: scroll up/down to switch lateral modules
  useEffect(() => {
    const el = asideRef.current;
    if (!el || !shouldRender) return;

    const triggerBounce = (dir: 'top' | 'bottom') => {
      setSliderLimitBounce(dir);
      if (bounceTimerRef.current !== null) window.clearTimeout(bounceTimerRef.current);
      bounceTimerRef.current = window.setTimeout(() => {
        setSliderLimitBounce(null);
        bounceTimerRef.current = null;
      }, 150);
    };

    const handleWheel = (e: WheelEvent) => {
      if (isDictatingRef.current) {
        e.preventDefault();
        return;
      }

      const overSlider =
        modeRef.current === 'hud' &&
        sliderTrackRef.current !== null &&
        sliderTrackRef.current.contains(e.target as Node);

      if (overSlider) {
        if (Math.abs(e.deltaY) < 0.5) return;
        e.preventDefault();

        const pxDelta =
          e.deltaMode === 1
            ? e.deltaY * 16
            : e.deltaMode === 2
              ? e.deltaY * 120
              : e.deltaY;

        const rawDelta = Math.max(-18, Math.min(18, -pxDelta * 0.085));
        wheelAccumRef.current += rawDelta;
        const step = Math.trunc(wheelAccumRef.current);
        if (step === 0) return;
        wheelAccumRef.current -= step;

        const {
          hudChannel: ch,
          volume: curVol,
          brightness: curBri,
          onChangeVolume: setVol,
          onChangeBrightness: setBri,
        } = hudStateRef.current;

        const cur = ch === 'volume' ? curVol : curBri;
        const next = Math.max(0, Math.min(100, cur + step));

        if (next === cur) {
          if (step > 0 && cur >= 100) triggerBounce('top');
          else if (step < 0 && cur <= 0) triggerBounce('bottom');
          return;
        }

        if (ch === 'volume') setVol(next);
        else setBri(next);
        return;
      }

      if (Math.abs(e.deltaY) < 4) return;
      e.preventDefault();

      const now = performance.now();
      if (now - wheelLockRef.current < 210) return;
      wheelLockRef.current = now;

      const dir: 1 | -1 = e.deltaY > 0 ? 1 : -1;
      setScrollDir(dir);
      const curIdx = SIDE_MODE_ORDER.indexOf(modeRef.current);
      const nextMode =
        SIDE_MODE_ORDER[(curIdx + dir + SIDE_MODE_ORDER.length) % SIDE_MODE_ORDER.length];
      onSelectMode(nextMode);
    };

    el.addEventListener('wheel', handleWheel, { passive: false });
    return () => el.removeEventListener('wheel', handleWheel);
  }, [shouldRender, edge, onSelectMode]);

  const clearCloseTimer = () => {
    if (closeTimerRef.current !== null) {
      window.clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  };

  const scheduleClosePopover = () => {
    clearCloseTimer();
    closeTimerRef.current = window.setTimeout(() => {
      if (peekTimerRef.current !== null) {
        window.clearTimeout(peekTimerRef.current);
        peekTimerRef.current = null;
      }
      setIsPeeking(false);
      setIsSliderHovered(false);
      wheelAccumRef.current = 0;
      setIsNotchHovered(false);
      closeTimerRef.current = null;
    }, 240);
  };

  const updateSliderFromClientY = (clientY: number) => {
    const el = sliderTrackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = 1 - Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
    const next = Math.round(ratio * 100);
    if (hudChannel === 'volume') onChangeVolume(next);
    else onChangeBrightness(next);
  };

  const handleSliderPointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    setIsDraggingSlider(true);
    updateSliderFromClientY(e.clientY);
  };

  const handleSliderPointerMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (!isDraggingSlider) return;
    updateSliderFromClientY(e.clientY);
  };

  const handleSliderPointerUp = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
    setIsDraggingSlider(false);
  };

  // Geometry math: continuous tangential liquid S-curve concave ears proportioned cleanly to container width
  const dictMetrics = resolveSideDictationMetrics(dictationScale);
  const expandedW = isDictating ? dictMetrics.width : 38;
  const targetW = isRevealed ? expandedW : 8;
  const cornerR = isDictating ? dictMetrics.cornerR : isRevealed ? 15 : 7;
  const earW = isRevealed
    ? isDictating
      ? dictMetrics.earW
      : Math.max(8, expandedW - cornerR)
    : 8;
  const earH = isDictating ? dictMetrics.earH : isRevealed ? 18 : 13;
  const dictTimerFormatted = `00:${String(dictElapsedSec).padStart(2, '0')}`;

  const springTransition = prefersReducedMotion
    ? { duration: 0.14 }
    : { type: 'spring' as const, stiffness: 380, damping: 33, mass: 0.82 };

  return (
    <AnimatePresence>
      {shouldRender && (
        <>
          {/* 2px Vertical Screen Edge Bezel Rail (welds side notch into monitor edge) */}
          <div
            aria-hidden="true"
            className={`pointer-events-none fixed inset-y-0 z-30 w-[2px] bg-black ${
              isRight ? 'right-0' : 'left-0'
            }`}
          />

          <motion.aside
            ref={asideRef}
            key={edge}
            data-testid="side-notch"
            data-notch-hit="true"
            data-notch-hit-role="side"
            data-edge={edge}
            data-mode={isDictating ? `dictation_${dictationPhase}` : mode}
            data-dictation-scale={formatSideDictationScalePercent(dictMetrics.scale)}
            data-revealed={isRevealed ? 'true' : 'false'}
            initial={{ opacity: 0, x: isRight ? 20 : -20 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: isRight ? 20 : -20 }}
            transition={springTransition}
            onMouseEnter={() => {
              clearCloseTimer();
              setIsNotchHovered(true);
            }}
            onMouseLeave={scheduleClosePopover}
            className={`fixed top-[42%] z-30 -translate-y-1/2 select-none ${
              isRevealed
                ? `${isRight ? 'right-0 pl-5' : 'left-0 pr-5'} py-4`
                : isRight
                  ? 'right-0'
                  : 'left-0'
            }`}
          >
            <div className="relative flex items-center">
              {isStandbyDict ? (
                /* LATERAL DICTATION STANDBY CAPSULE (Single record trigger + discrete cancel X) */
                <motion.div
                  key="side-dict-standby"
                  data-testid="side-dictation-standby"
                  initial={
                    prefersReducedMotion
                      ? { opacity: 0 }
                      : { opacity: 0, scale: 0.92, x: isRight ? 10 : -10 }
                  }
                  animate={{ opacity: 1, scale: 1, x: 0 }}
                  exit={
                    prefersReducedMotion
                      ? { opacity: 0 }
                      : { opacity: 0, scale: 0.92, x: isRight ? 8 : -8 }
                  }
                  transition={springTransition}
                  className="relative z-[3] flex flex-col items-center"
                  style={{
                    gap: `${dictMetrics.standbyGap}px`,
                    marginRight: isRight ? `${dictMetrics.standbyEdgeMargin}px` : undefined,
                    marginLeft: !isRight ? `${dictMetrics.standbyEdgeMargin}px` : undefined,
                  }}
                >
                  <button
                    type="button"
                    onClick={onStartSideDictation}
                    aria-label={t('side.standby.recordAria')}
                    title={t('side.standby.recordTitle')}
                    className="flex items-center justify-center rounded-full border border-white/[0.15] bg-[#2C2C2E] text-white transition-all duration-150 hover:bg-[#38383C] active:scale-[0.95] focus-visible:outline-2 focus-visible:outline-white/70"
                    style={{
                      width: `${dictMetrics.standbyMicW}px`,
                      height: `${dictMetrics.standbyMicH}px`,
                    }}
                  >
                    <Mic
                      style={{
                        width: `${dictMetrics.standbyMicIconSize}px`,
                        height: `${dictMetrics.standbyMicIconSize}px`,
                      }}
                      strokeWidth={2.1}
                    />
                  </button>

                  <button
                    type="button"
                    onClick={onCancelSideDictation}
                    aria-label={t('side.cancelAria')}
                    title={t('side.cancelTitle')}
                    className="flex items-center justify-center rounded-full border border-white/[0.12] bg-black/90 text-zinc-400 transition-all duration-150 hover:border-white/[0.26] hover:text-white active:scale-[0.93] focus-visible:outline-2 focus-visible:outline-white/70"
                    style={{
                      width: `${dictMetrics.actionBtnSize}px`,
                      height: `${dictMetrics.actionBtnSize}px`,
                    }}
                  >
                    <X
                      style={{
                        width: `${dictMetrics.cancelIconSize}px`,
                        height: `${dictMetrics.cancelIconSize}px`,
                      }}
                      strokeWidth={2.2}
                    />
                  </button>
                </motion.div>
              ) : (
                <>
                  {/* Top Continuous Liquid S-Curve Concave Ear */}
                  <motion.svg
                    aria-hidden="true"
                    viewBox="0 0 28 22"
                    preserveAspectRatio="none"
                    fill="none"
                    animate={{
                      top: -(earH - 1),
                      width: earW,
                      height: earH,
                    }}
                    transition={springTransition}
                    className={`pointer-events-none absolute z-[2] ${
                      isRight ? 'right-0 -scale-x-100' : 'left-0'
                    }`}
                  >
                    <path d="M0 0V22H28C13 22 0 14 0 0Z" fill="#000000" />
                  </motion.svg>

                  {/* Bottom Continuous Liquid S-Curve Concave Ear */}
                  <motion.svg
                    aria-hidden="true"
                    viewBox="0 0 28 22"
                    preserveAspectRatio="none"
                    fill="none"
                    animate={{
                      bottom: -(earH - 1),
                      width: earW,
                      height: earH,
                    }}
                    transition={springTransition}
                    className={`pointer-events-none absolute z-[2] ${
                      isRight ? 'right-0 -scale-x-100 -scale-y-100' : 'left-0 -scale-y-100'
                    }`}
                  >
                    <path d="M0 0V22H28C13 22 0 14 0 0Z" fill="#000000" />
                  </motion.svg>

                  {/* Pure OLED Side Notch Body (auto-hides to an 8px edge lip, glides open on hover or dictation) */}
                  <motion.div
                    animate={{
                      width: targetW,
                      borderTopLeftRadius: isRight ? cornerR : 0,
                      borderBottomLeftRadius: isRight ? cornerR : 0,
                      borderTopRightRadius: isRight ? 0 : cornerR,
                      borderBottomRightRadius: isRight ? 0 : cornerR,
                    }}
                    transition={springTransition}
                    onAnimationComplete={() => {
                      if (typeof window !== 'undefined') {
                        window.dispatchEvent(new Event('notch:hit-regions-dirty'));
                      }
                    }}
                    className="relative z-[3] flex flex-col items-center overflow-hidden bg-black"
                    style={{
                      minHeight: isDictating ? dictMetrics.minHeight : isRevealed ? 122 : 62,
                      boxShadow: isRight
                        ? 'inset 1px 0 0 rgba(255,255,255,0.09)'
                        : 'inset -1px 0 0 rgba(255,255,255,0.09)',
                    }}
                  >
                    {!isRevealed ? (
                      <div className="flex h-[62px] w-full items-center justify-center">
                        <span
                          aria-hidden="true"
                          className="h-[20px] w-[2px] rounded-full bg-white/32"
                        />
                      </div>
                    ) : isDictating ? (
                      /* LATERAL DICTATION ACTIVE / CLEANUP / PASTED OLED PILL */
                      <motion.div
                        key={dictationPhase}
                        data-testid={`side-dictation-${dictationPhase}`}
                        initial={{ opacity: 0 }}
                        animate={{ opacity: 1 }}
                        transition={{ duration: 0.14 }}
                        className="flex w-full flex-col items-center justify-between"
                        style={{
                          minHeight: `${dictMetrics.minHeight}px`,
                          paddingTop: `${dictMetrics.paddingY}px`,
                          paddingBottom: `${dictMetrics.paddingY}px`,
                        }}
                      >
                        {dictationPhase === 'listening' && (
                          <>
                            <button
                              type="button"
                              onClick={onCancelSideDictation}
                              aria-label={t('side.listening.cancelAria')}
                              title={t('side.cancelTitle')}
                              className="flex items-center justify-center rounded-full bg-[#4A4640] text-white transition-all duration-150 hover:bg-[#5B564F] active:scale-[0.93] focus-visible:outline-2 focus-visible:outline-white/70"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <X
                                style={{
                                  width: `${dictMetrics.cancelIconSize}px`,
                                  height: `${dictMetrics.cancelIconSize}px`,
                                }}
                                strokeWidth={2.5}
                              />
                            </button>

                            <LateralWaveformBars
                              audioMode={audioMode}
                              micActive={micActive}
                              readMicRmsRef={readMicRmsRef}
                              reducedMotion={Boolean(prefersReducedMotion)}
                              metrics={dictMetrics}
                              ariaLabel={t('side.waveformAria')}
                            />

                            <button
                              type="button"
                              onClick={onConfirmSideDictation}
                              aria-label={t('side.listening.confirmAria')}
                              title={t('side.listening.confirmTitle')}
                              className="flex items-center justify-center rounded-full bg-white text-[#0A0A0C] transition-all duration-150 hover:bg-zinc-100 active:scale-[0.93] focus-visible:outline-2 focus-visible:outline-white/70"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <Check
                                style={{
                                  width: `${dictMetrics.confirmIconSize}px`,
                                  height: `${dictMetrics.confirmIconSize}px`,
                                }}
                                strokeWidth={2.7}
                              />
                            </button>
                          </>
                        )}

                        {dictationPhase === 'cleanup' && (
                          <>
                            <button
                              type="button"
                              onClick={onCancelSideDictation}
                              aria-label={t('side.cleanup.cancelAria')}
                              className="flex items-center justify-center rounded-full bg-[#383633] text-white/65 transition-colors hover:bg-[#4A4640] hover:text-white focus-visible:outline-2 focus-visible:outline-white/70"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <X
                                style={{
                                  width: `${dictMetrics.cancelIconSize}px`,
                                  height: `${dictMetrics.cancelIconSize}px`,
                                }}
                                strokeWidth={2.4}
                              />
                            </button>

                            <div className="flex flex-1 items-center justify-center py-2">
                              <span
                                aria-label={t('side.cleanup.spinnerAria')}
                                className="animate-spin rounded-full border-[1.8px] border-white/20 border-t-white"
                                style={{
                                  width: `${dictMetrics.spinnerSize}px`,
                                  height: `${dictMetrics.spinnerSize}px`,
                                }}
                              />
                            </div>

                            <span
                              className="flex items-center justify-center rounded-full bg-white/[0.12] text-white/35"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <Check
                                style={{
                                  width: `${dictMetrics.confirmIconSize}px`,
                                  height: `${dictMetrics.confirmIconSize}px`,
                                }}
                                strokeWidth={2.5}
                              />
                            </span>
                          </>
                        )}

                        {dictationPhase === 'pasted' && (
                          <div className="flex flex-1 flex-col items-center justify-center gap-2 py-2">
                            <motion.div
                              initial={prefersReducedMotion ? { opacity: 0 } : { scale: 0.72, opacity: 0 }}
                              animate={{ scale: 1, opacity: 1 }}
                              transition={{ type: 'spring', stiffness: 460, damping: 24 }}
                              className="flex items-center justify-center rounded-full bg-white text-[#0A0A0C] ring-2 ring-emerald-400/55"
                              style={{
                                width: `${dictMetrics.pastedBadgeSize}px`,
                                height: `${dictMetrics.pastedBadgeSize}px`,
                              }}
                            >
                              <Check
                                style={{
                                  width: `${dictMetrics.pastedIconSize}px`,
                                  height: `${dictMetrics.pastedIconSize}px`,
                                }}
                                strokeWidth={2.8}
                              />
                            </motion.div>
                          </div>
                        )}

                        {dictationPhase === 'error' && (
                          <>
                            <button
                              type="button"
                              onClick={onCancelSideDictation}
                              aria-label={t('side.error.closeAria')}
                              className="flex items-center justify-center rounded-full bg-[#383633] text-white/80 transition-colors hover:bg-[#4A4640] hover:text-white focus-visible:outline-2 focus-visible:outline-white/70"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <X
                                style={{
                                  width: `${dictMetrics.cancelIconSize}px`,
                                  height: `${dictMetrics.cancelIconSize}px`,
                                }}
                                strokeWidth={2.4}
                              />
                            </button>

                            <div className="flex flex-1 items-center justify-center py-2">
                              <AlertCircle className="h-4 w-4 text-rose-400" strokeWidth={2.2} />
                            </div>

                            <button
                              type="button"
                              onClick={onStartSideDictation}
                              aria-label={t('side.error.retryAria')}
                              title={t('common.retry')}
                              className="flex items-center justify-center rounded-full bg-white text-[#0A0A0C] transition-colors hover:bg-zinc-200 focus-visible:outline-2 focus-visible:outline-white/70"
                              style={{
                                width: `${dictMetrics.actionBtnSize}px`,
                                height: `${dictMetrics.actionBtnSize}px`,
                              }}
                            >
                              <Mic
                                style={{
                                  width: `${dictMetrics.confirmIconSize}px`,
                                  height: `${dictMetrics.confirmIconSize}px`,
                                }}
                                strokeWidth={2.4}
                              />
                            </button>
                          </>
                        )}
                      </motion.div>
                    ) : (
                      <motion.div
                        initial={{ opacity: 0 }}
                        animate={{ opacity: 1 }}
                        transition={{ duration: 0.14 }}
                        className="flex w-full flex-col items-center"
                      >
                        {/* Scroll-driven vertical module stage */}
                        <div className="w-full overflow-hidden">
                          <AnimatePresence mode="wait" initial={false}>
                            <motion.div
                              key={mode}
                              initial={
                                prefersReducedMotion
                                  ? { opacity: 0 }
                                  : { opacity: 0, y: scrollDir * 10 }
                              }
                              animate={{ opacity: 1, y: 0 }}
                              exit={
                                prefersReducedMotion
                                  ? { opacity: 0 }
                                  : { opacity: 0, y: scrollDir * -10 }
                              }
                              transition={{ duration: 0.16, ease: [0.22, 1, 0.36, 1] }}
                              className="w-full"
                            >
                          {/* MODE 1: VERTICAL VOLUME / BRIGHTNESS HUD */}
                          {mode === 'hud' && (
                            <div className="flex w-full flex-col items-center gap-1.5 py-2.5">
                              <motion.div
                                ref={sliderTrackRef}
                                role="slider"
                                tabIndex={0}
                                aria-label={
                                  hudChannel === 'volume'
                                    ? t('side.hud.volumeAria')
                                    : t('side.hud.brightnessAria')
                                }
                                aria-valuemin={0}
                                aria-valuemax={100}
                                aria-valuenow={hudValue}
                                onMouseEnter={() => {
                                  wheelAccumRef.current = 0;
                                  setIsSliderHovered(true);
                                }}
                                onMouseLeave={() => {
                                  wheelAccumRef.current = 0;
                                  setIsSliderHovered(false);
                                }}
                                onPointerDown={handleSliderPointerDown}
                                onPointerMove={handleSliderPointerMove}
                                onPointerUp={handleSliderPointerUp}
                                onKeyDown={(e) => {
                                  const step =
                                    e.key === 'ArrowUp' ? 5 : e.key === 'ArrowDown' ? -5 : 0;
                                  if (!step) return;
                                  e.preventDefault();
                                  const next = Math.max(0, Math.min(100, hudValue + step));
                                  if (hudChannel === 'volume') onChangeVolume(next);
                                  else onChangeBrightness(next);
                                }}
                                animate={
                                  prefersReducedMotion
                                    ? { scale: 1, y: 0 }
                                    : sliderLimitBounce === 'top'
                                      ? { y: -3, scaleX: 0.96, scaleY: 1.04 }
                                      : sliderLimitBounce === 'bottom'
                                        ? { y: 3, scaleX: 0.96, scaleY: 1.04 }
                                        : isSliderHovered || isDraggingSlider
                                          ? { y: 0, scaleX: 1.04, scaleY: 1.02 }
                                          : { y: 0, scaleX: 1, scaleY: 1 }
                                }
                                transition={{ type: 'spring', stiffness: 460, damping: 28, mass: 0.6 }}
                                className={`relative flex h-[98px] w-[22px] cursor-ns-resize items-end justify-center overflow-hidden rounded-[9px] bg-[#25272f] touch-none transition-shadow duration-150 focus-visible:outline-2 focus-visible:outline-white/70 ${
                                  isSliderHovered || isDraggingSlider
                                    ? 'ring-1 ring-white/30'
                                    : 'ring-0'
                                }`}
                              >
                                <div
                                  className="pointer-events-none absolute inset-x-0 bottom-0 bg-white transition-[height] duration-75"
                                  style={{ height: `${hudValue}%` }}
                                />
                                <div
                                  className={`pointer-events-none relative z-10 mb-1.5 transition-colors ${
                                    hudValue >= 22 ? 'text-zinc-700' : 'text-white/75'
                                  }`}
                                >
                                  {hudChannel === 'volume' ? (
                                    hudValue === 0 ? (
                                      <VolumeX className="h-[11px] w-[11px]" strokeWidth={2.1} />
                                    ) : (
                                      <Volume2 className="h-[11px] w-[11px]" strokeWidth={2.1} />
                                    )
                                  ) : (
                                    <Sun className="h-[11px] w-[11px]" strokeWidth={2.1} />
                                  )}
                                </div>
                              </motion.div>

                              <button
                                type="button"
                                onClick={() =>
                                  onSwitchHudChannel(
                                    hudChannel === 'volume' ? 'brightness' : 'volume'
                                  )
                                }
                                title={
                                  hudChannel === 'volume'
                                    ? t('side.hud.switchToBrightness')
                                    : t('side.hud.switchToVolume')
                                }
                                aria-label={t('side.hud.switchAria')}
                                className="flex h-[15px] w-[22px] items-center justify-center rounded-full text-white/45 transition-colors hover:text-white"
                              >
                                {hudChannel === 'volume' ? (
                                  <Sun className="h-[9.5px] w-[9.5px]" />
                                ) : (
                                  <Volume2 className="h-[9.5px] w-[9.5px]" />
                                )}
                              </button>
                            </div>
                          )}

                          {/* MODE 3: NOTCH DO-NOT-DISTURB + STAY AWAKE (NATIVE) OR SIMULATED FOCUS MODES (WEB) */}
                          {mode === 'focus' && (
                            isNativeDesktopHost ? (
                              <div className="flex w-full flex-col items-center justify-center gap-2 py-3">
                                {(() => {
                                  const isSilenced = focusMode === 'silent' || focusMode === 'sleep';
                                  return (
                                    <>
                                      <button
                                        type="button"
                                        onClick={() =>
                                          onSelectFocusMode(isSilenced ? 'work' : 'silent')
                                        }
                                        aria-label={
                                          isSilenced
                                            ? t('side.focus.dndDisableAria')
                                            : t('side.focus.dndEnableAria')
                                        }
                                        aria-pressed={isSilenced}
                                        title={t('side.focus.dndTitle')}
                                        className={`flex h-[32px] w-[24px] items-center justify-center rounded-[9px] border transition-all duration-150 focus-visible:outline-2 focus-visible:outline-white/70 ${
                                          isSilenced
                                            ? 'border-[#D9A45B]/40 bg-[#D9A45B]/16 text-[#E6B875]'
                                            : 'border-white/[0.10] bg-white/[0.06] text-zinc-300 hover:bg-white/[0.12] hover:text-white'
                                        }`}
                                      >
                                        {isSilenced ? (
                                          <BellOff className="h-[13px] w-[13px]" strokeWidth={2.1} />
                                        ) : (
                                          <Bell className="h-[13px] w-[13px]" strokeWidth={2} />
                                        )}
                                      </button>

                                      {onToggleStayAwake && (
                                        <button
                                          type="button"
                                          onClick={onToggleStayAwake}
                                          aria-label={
                                            stayAwake
                                              ? t('side.focus.stayAwakeDisableAria')
                                              : t('side.focus.stayAwakeEnableAria')
                                          }
                                          aria-pressed={stayAwake}
                                          title={t('side.focus.stayAwakeTitle')}
                                          className={`flex h-[32px] w-[24px] items-center justify-center rounded-[9px] border transition-all duration-150 focus-visible:outline-2 focus-visible:outline-white/70 ${
                                            stayAwake
                                              ? 'border-[#D9A45B]/40 bg-[#D9A45B]/16 text-[#E6B875]'
                                              : 'border-white/[0.10] bg-white/[0.06] text-zinc-300 hover:bg-white/[0.12] hover:text-white'
                                          }`}
                                        >
                                          <Coffee className="h-[13px] w-[13px]" strokeWidth={2.05} />
                                        </button>
                                      )}
                                    </>
                                  );
                                })()}
                              </div>
                            ) : (
                              <div className="flex w-full flex-col items-center gap-1.5 py-2.5">
                                {FOCUS_OPTIONS.map((opt) => {
                                  const active = opt.id === focusMode;
                                  return (
                                    <button
                                      key={opt.id}
                                      type="button"
                                      onClick={() => onSelectFocusMode(opt.id)}
                                      aria-label={t('side.focus.setAria', { label: opt.label })}
                                      aria-pressed={active}
                                      className={`flex h-[22px] w-[22px] items-center justify-center rounded-full transition-all duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                                        active
                                          ? 'scale-105 opacity-100'
                                          : 'scale-90 opacity-38 hover:opacity-80'
                                      }`}
                                      style={{ color: active ? opt.color : '#a1a1aa' }}
                                    >
                                      <FocusIcon id={opt.id} className="h-[12.5px] w-[12.5px]" />
                                    </button>
                                  );
                                })}
                              </div>
                            )
                          )}
                            </motion.div>
                          </AnimatePresence>
                        </div>
                      </motion.div>
                    )}
                  </motion.div>
                </>
              )}

              {/* ===============================================================
                  FLOATING CONTEXTUAL CALLOUTS (Only when revealed)
                  =============================================================== */}

              {/* 0. Lateral Voice Dictation Floating Readout */}
              <AnimatePresence mode="wait">
                {isDictating && (
                  <motion.div
                    key={dictationPhase}
                    initial={{ opacity: 0, x: isRight ? 6 : -6 }}
                    animate={{ opacity: 1, x: 0 }}
                    exit={{ opacity: 0, x: isRight ? 4 : -4 }}
                    transition={{ duration: 0.15 }}
                    className="pointer-events-none absolute top-1/2 -translate-y-1/2 whitespace-nowrap"
                    style={
                      isRight
                        ? { right: `${dictMetrics.calloutOffset}px` }
                        : { left: `${dictMetrics.calloutOffset}px` }
                    }
                  >
                    <span
                      className={`tabular font-semibold tracking-wide ${
                        dictationPhase === 'error'
                          ? backdrop === 'light'
                            ? 'text-rose-700'
                            : 'text-rose-300 drop-shadow-[0_1px_4px_rgba(0,0,0,0.85)]'
                          : dictationPhase === 'pasted'
                            ? backdrop === 'light'
                              ? 'text-emerald-700'
                              : 'text-emerald-300 drop-shadow-[0_1px_4px_rgba(0,0,0,0.85)]'
                            : backdrop === 'light'
                              ? 'text-slate-800'
                              : 'text-white/85 drop-shadow-[0_1px_4px_rgba(0,0,0,0.85)]'
                      }`}
                      style={{ fontSize: `${dictMetrics.calloutFontSize}px` }}
                    >
                      {dictationPhase === 'standby'
                        ? t('side.callout.standby', { shortcut: 'Alt+D' })
                        : dictationPhase === 'listening'
                          ? audioMode === 'silent' && !micActive
                            ? t('side.callout.silence')
                            : dictTimerFormatted
                          : dictationPhase === 'cleanup'
                            ? t('side.callout.cleanup')
                            : dictationPhase === 'error'
                              ? t('side.callout.error')
                              : t('side.callout.copied', { count: Math.max(1, dictWordCount) })}
                    </span>
                  </motion.div>
                )}
              </AnimatePresence>

              {/* 1. HUD Percentage Floating Label */}
              <AnimatePresence>
                {!isDictating && isRevealed && mode === 'hud' && (
                  <motion.div
                    initial={{ opacity: 0, x: isRight ? 6 : -6 }}
                    animate={{
                      opacity: 1,
                      x: 0,
                      scale: isSliderHovered || isDraggingSlider ? 1.04 : 1,
                    }}
                    exit={{ opacity: 0, x: isRight ? 4 : -4 }}
                    transition={{ duration: 0.14 }}
                    className={`pointer-events-none absolute top-1/2 -translate-y-1/2 whitespace-nowrap ${
                      isRight ? 'right-[48px]' : 'left-[48px]'
                    }`}
                  >
                    <div
                      className={`tabular text-[11px] font-semibold tracking-wide transition-opacity ${
                        backdrop === 'light'
                          ? isSliderHovered || isDraggingSlider
                            ? 'text-slate-900'
                            : 'text-slate-700'
                          : isSliderHovered || isDraggingSlider
                            ? 'text-white drop-shadow-[0_1px_5px_rgba(0,0,0,0.9)]'
                            : 'text-white/85 drop-shadow-[0_1px_5px_rgba(0,0,0,0.85)]'
                      }`}
                    >
                      {hudChannel === 'volume' ? t('side.hud.volShort') : t('side.hud.briShort')} {hudValue}%
                    </div>
                  </motion.div>
                )}
              </AnimatePresence>

              {/* 3. Focus / Do-Not-Disturb + Stay Awake Floating Label */}
              <AnimatePresence mode="wait">
                {!isDictating && isRevealed && mode === 'focus' && (
                  <motion.div
                    key={
                      isNativeDesktopHost
                        ? `${focusMode === 'silent' || focusMode === 'sleep' ? 'dnd1' : 'dnd0'}-${stayAwake ? 'aw1' : 'aw0'}`
                        : activeFocus.id
                    }
                    initial={{ opacity: 0, x: isRight ? 6 : -6 }}
                    animate={{ opacity: 1, x: 0 }}
                    exit={{ opacity: 0, x: isRight ? 4 : -4 }}
                    transition={{ duration: 0.16 }}
                    className={`pointer-events-none absolute top-1/2 -translate-y-1/2 whitespace-nowrap ${
                      isRight ? 'right-[48px]' : 'left-[48px]'
                    }`}
                  >
                    {isNativeDesktopHost ? (
                      (() => {
                        const isSilenced = focusMode === 'silent' || focusMode === 'sleep';
                        const hasAccent = isSilenced || stayAwake;
                        const label =
                          isSilenced && stayAwake
                            ? t('side.callout.native.dndAndAwake')
                            : isSilenced
                              ? t('side.callout.native.dnd')
                              : stayAwake
                                ? t('side.callout.native.awake')
                                : t('side.callout.native.active');
                        return (
                          <span
                            className={`text-[10px] font-bold tracking-[0.12em] ${
                              hasAccent
                                ? backdrop === 'light'
                                  ? 'text-amber-800'
                                  : 'text-[#E6B875] drop-shadow-[0_1px_5px_rgba(0,0,0,0.9)]'
                                : backdrop === 'light'
                                  ? 'text-slate-700'
                                  : 'text-white/85 drop-shadow-[0_1px_5px_rgba(0,0,0,0.9)]'
                            }`}
                          >
                            {label}
                          </span>
                        );
                      })()
                    ) : (
                      <span
                        className={`text-[10px] font-bold tracking-[0.12em] ${
                          backdrop === 'light'
                            ? 'text-slate-800'
                            : 'text-white/95 drop-shadow-[0_1px_5px_rgba(0,0,0,0.9)]'
                        }`}
                      >
                        {activeFocus.label}
                      </span>
                    )}
                  </motion.div>
                )}
              </AnimatePresence>
            </div>
          </motion.aside>
        </>
      )}
    </AnimatePresence>
  );
});
