import { memo, useEffect, useRef, type ReactNode } from 'react';
import {
  ChevronLeft,
  ChevronRight,
} from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import type { ModuleId, ViewId } from '../config/types';
import { MODULE_ORDER } from '../config/data';
import { resolveNotchStageMetrics } from '../engine/stage';
import { type TranslationKey } from '../i18n';
import { useI18n } from '../i18n/I18nContext';
import { AudioBars } from './Thumb';

interface CarouselChromeProps {
  activeView: ViewId;
  baseWidth?: number;
  baseHeight: number;
  slideDir: number;
  forceHover: boolean;
  isPlaying: boolean;
  musicEmpty: boolean;
  clockStr: string;
  dateStr: string;
  onSelectView: (v: ViewId) => void;
  onStepModule: (dir: -1 | 1) => void;
  children: ReactNode;
}

const WHEEL_STEP_THRESHOLD = 24;
const WHEEL_COOLDOWN_MS = 260;
const WHEEL_IDLE_RESET_MS = 160;

function renderModuleTitle(
  mod: ModuleId,
  t: (key: TranslationKey) => string
): ReactNode {
  switch (mod) {
    case 'home':
      return t('carousel.module.home');
    case 'music':
      return t('carousel.module.music');
    case 'audio':
      return (
        <>
          {t('carousel.module.audioLead')}{' '}
          <span className="font-medium text-indigo-300">
            {t('carousel.module.audioAccent')}
          </span>
        </>
      );
    case 'pomodoro':
      return (
        <>
          {t('carousel.module.pomodoroLead')}{' '}
          <span className="font-medium text-indigo-300/90">
            {t('carousel.module.pomodoroAccent')}
          </span>
        </>
      );
    case 'camera':
      return (
        <>
          {t('carousel.module.cameraLead')}{' '}
          <span className="font-medium text-indigo-300">
            {t('carousel.module.cameraAccent')}
          </span>
        </>
      );
    case 'water':
      return (
        <>
          {t('carousel.module.waterLead')}{' '}
          <span className="font-medium" style={{ color: 'var(--accent-water)' }}>
            {t('carousel.module.waterAccent')}
          </span>
        </>
      );
    case 'shelf':
      return t('carousel.module.shelf');
    case 'todo':
      return (
        <>
          {t('carousel.module.todoLead')}{' '}
          <span className="font-medium" style={{ color: 'var(--accent-pos)' }}>
            {t('carousel.module.todoAccent')}
          </span>
        </>
      );
    case 'telemetry':
      return (
        <>
          {t('carousel.module.telemetryLead')}{' '}
          <span className="font-medium text-emerald-400">
            {t('carousel.module.telemetryAccent')}
          </span>
        </>
      );
  }
}

function shouldYieldWheelToInnerControl(
  target: EventTarget | null,
  boundary: HTMLElement,
  deltaX: number,
  deltaY: number
): boolean {
  let node = target instanceof HTMLElement ? target : null;
  const horizontal = Math.abs(deltaX) > Math.abs(deltaY);

  while (node && node !== boundary) {
    if (node.dataset.wheelLocal === 'true') {
      return true;
    }

    if (
      node.dataset.wheelLocal === 'vertical' &&
      !horizontal &&
      node.scrollHeight > node.clientHeight + 2
    ) {
      return true;
    }

    if (
      node.getAttribute('role') === 'slider' &&
      node.dataset.wheelAllowCarousel !== 'true'
    ) {
      return true;
    }

    const style = window.getComputedStyle(node);
    if (horizontal) {
      if (
        (style.overflowX === 'auto' || style.overflowX === 'scroll') &&
        node.scrollWidth > node.clientWidth + 2
      ) {
        return true;
      }
    } else if (
      (style.overflowY === 'auto' || style.overflowY === 'scroll') &&
      node.scrollHeight > node.clientHeight + 2
    ) {
      return true;
    }

    node = node.parentElement;
  }

  return false;
}

export const CarouselChrome = memo(function CarouselChrome({
  activeView,
  baseWidth = 504,
  baseHeight,
  slideDir,
  forceHover,
  isPlaying,
  musicEmpty,
  clockStr,
  dateStr,
  onSelectView,
  onStepModule,
  children,
}: CarouselChromeProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const onStepRef = useRef(onStepModule);
  onStepRef.current = onStepModule;
  const prefersReducedMotion = useReducedMotion();
  const { t } = useI18n();

  const activeMod: ModuleId =
    activeView === 'lyrics'
      ? 'music'
      : MODULE_ORDER.includes(activeView as ModuleId)
        ? (activeView as ModuleId)
        : 'home';

  const stageMetrics = resolveNotchStageMetrics(baseWidth, baseHeight);

  /* Smart Wheel / Trackpad Module Switching (Prioritizes internal sliders & scrollable lists) */
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    let accum = 0;
    let lastEventTs = 0;
    let lastStepTs = 0;

    const handleWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.metaKey) return;
      if (shouldYieldWheelToInnerControl(e.target, el, e.deltaX, e.deltaY)) return;

      const dominant = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
      if (Math.abs(dominant) < 1) return;

      e.preventDefault();

      const now = performance.now();
      if (now - lastStepTs < WHEEL_COOLDOWN_MS) {
        accum = 0;
        lastEventTs = now;
        return;
      }

      if (now - lastEventTs > WHEEL_IDLE_RESET_MS || (accum !== 0 && Math.sign(accum) !== Math.sign(dominant))) {
        accum = 0;
      }

      accum += dominant;
      lastEventTs = now;

      if (Math.abs(accum) >= WHEEL_STEP_THRESHOLD) {
        const dir: -1 | 1 = accum > 0 ? 1 : -1;
        accum = 0;
        lastStepTs = now;
        onStepRef.current(dir);
      }
    };

    el.addEventListener('wheel', handleWheel, { passive: false });
    return () => el.removeEventListener('wheel', handleWheel);
  }, []);

  return (
    <div ref={containerRef} className="flex h-full w-full flex-col justify-start">
      {/* Aligned Top Status Bar (34px) with subtle inset hairline aligned to 30px safe gutter */}
      <div
        className="relative z-[3] flex shrink-0 items-center"
        style={{
          height: stageMetrics.topBarHeight,
          paddingLeft: stageMetrics.horizontalSafeInset,
          paddingRight: stageMetrics.horizontalSafeInset,
        }}
      >
        <div className="flex h-full w-full items-center justify-between border-b border-white/[0.06] pt-1">
          <div
            className="flex min-w-[110px] items-center gap-1.5 text-[12px] font-semibold tracking-tight whitespace-nowrap"
            style={{ color: 'var(--text-1)' }}
          >
            {renderModuleTitle(activeMod, t)}
          </div>

          <div className="tabular flex items-center gap-1.5 text-[11px]">
            <span style={{ color: 'var(--text-2)' }}>{dateStr}</span>
            <span className="font-semibold" style={{ color: 'var(--text-1)' }}>
              {clockStr}
            </span>
          </div>

          <div className="flex min-w-[110px] items-center justify-end gap-2">
            <button
              type="button"
              onClick={() => onSelectView('music')}
              aria-label={t('carousel.openMusicAria')}
            >
              <AudioBars paused={!isPlaying || musicEmpty} />
            </button>
          </div>
        </div>
      </div>

      {/* Main Content Stage — Bounded inside widened 30px lateral safe gutters & 14px bottom clearance */}
      <div
        data-testid="notch-carousel-stage"
        className="relative z-[3] flex shrink-0 items-center"
        style={{ height: stageMetrics.lockedStageHeight }}
      >
        <div
          className="group/edge-l absolute top-0 bottom-0 left-0 z-10 flex items-center justify-center"
          style={{ width: stageMetrics.horizontalSafeInset }}
        >
          <button
            type="button"
            onClick={() => onStepModule(-1)}
            aria-label={t('carousel.prevModuleAria')}
            className={`flex h-[22px] w-[22px] items-center justify-center rounded-full transition-all hover:bg-white/10 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-white/60 ${
              forceHover ? 'opacity-100' : 'opacity-0 group-hover/edge-l:opacity-100'
            }`}
            style={{ color: 'var(--text-2)' }}
          >
            <ChevronLeft className="h-3 w-3" />
          </button>
        </div>

        <div
          className="h-full w-full overflow-hidden"
          style={{
            paddingLeft: stageMetrics.horizontalSafeInset,
            paddingRight: stageMetrics.horizontalSafeInset,
            paddingTop: stageMetrics.stageVerticalPadding,
            paddingBottom: stageMetrics.stageVerticalPadding,
          }}
        >
          <AnimatePresence mode="wait" initial={false}>
            <motion.div
              key={activeView}
              initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, x: slideDir * 12 }}
              animate={{ opacity: 1, x: 0 }}
              exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, x: slideDir * -12 }}
              transition={{ duration: prefersReducedMotion ? 0.1 : 0.18, ease: [0.22, 1, 0.36, 1] }}
              className="h-full w-full"
            >
              {children}
            </motion.div>
          </AnimatePresence>
        </div>

        <div
          className="group/edge-r absolute top-0 right-0 bottom-0 z-10 flex items-center justify-center"
          style={{ width: stageMetrics.horizontalSafeInset }}
        >
          <button
            type="button"
            onClick={() => onStepModule(1)}
            aria-label={t('carousel.nextModuleAria')}
            className={`flex h-[22px] w-[22px] items-center justify-center rounded-full transition-all hover:bg-white/10 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-white/60 ${
              forceHover ? 'opacity-100' : 'opacity-0 group-hover/edge-r:opacity-100'
            }`}
            style={{ color: 'var(--text-2)' }}
          >
            <ChevronRight className="h-3 w-3" />
          </button>
        </div>
      </div>

      {/* Explicit Bottom Safe Clearance above 29px inner corner arc */}
      <div
        aria-hidden="true"
        className="pointer-events-none shrink-0"
        style={{ height: stageMetrics.bottomSafeClearance }}
      />
    </div>
  );
});
