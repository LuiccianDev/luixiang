import { memo } from 'react';
import { Coffee, Timer } from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { formatMmSs } from '../config/data';
import { useI18n } from '../i18n/I18nContext';

interface ConcurrentBubblesProps {
  visible: boolean;
  pomoActive: boolean;
  pomoSec: number;
  pomoTotalSec: number;
  stayAwake: boolean;
  isIsland?: boolean;
  earSize?: number;
  surfaceFill?: string;
  onOpenPomodoro: () => void;
  onToggleStayAwake: () => void;
}

const DETACH_SPRING_X = {
  type: 'spring' as const,
  stiffness: 620,
  damping: 30,
  mass: 0.52,
};

const DROPLET_MORPH_TRANSITION = {
  duration: 0.23,
  times: [0, 0.42, 0.76, 1],
  ease: [0.22, 1, 0.36, 1] as [number, number, number, number],
};

const DROPLET_EXIT_TRANSITION = {
  duration: 0.15,
  times: [0, 0.45, 1],
  ease: [0.32, 0, 0.67, 0] as [number, number, number, number],
};

const MENISCUS_ENTER_TRANSITION = {
  duration: 0.195,
  times: [0, 0.22, 0.56, 0.82, 1],
  ease: [0.22, 1, 0.36, 1] as [number, number, number, number],
};

const MENISCUS_EXIT_TRANSITION = {
  duration: 0.15,
  times: [0, 0.35, 0.72, 1],
  ease: [0.32, 0, 0.67, 0] as [number, number, number, number],
};

const ICON_ENTER_TRANSITION = {
  duration: 0.15,
  delay: 0.03,
  ease: [0.16, 1, 0.3, 1] as [number, number, number, number],
};

/**
 * Concave hourglass liquid bridge (metaball meniscus) spanning the gap between the
 * notch lateral wall and a detaching bubble. Stretches under surface tension, pinches
 * to a thin thread, and snaps cleanly away without blurring the bubble icon or hairline border.
 */
const MENISCUS_PATH =
  'M 0 0 C 8 0, 9 9.5, 12 9.5 C 15 9.5, 16 0, 24 0 L 24 26 C 16 26, 15 16.5, 12 16.5 C 9 16.5, 8 26, 0 26 Z';

function LiquidMeniscusBridge({
  side,
  gapPx,
  fill,
}: {
  side: 'left' | 'right';
  gapPx: number;
  fill: string;
}) {
  const overlapPx = 7;
  const bridgeWidth = gapPx + overlapPx * 2;
  const isLeft = side === 'left';

  return (
    <motion.svg
      aria-hidden="true"
      data-testid={`liquid-meniscus-${side}`}
      viewBox="0 0 24 26"
      preserveAspectRatio="none"
      fill="none"
      style={{
        width: bridgeWidth,
        height: 26,
        ...(isLeft
          ? { right: `calc(100% - ${overlapPx}px)`, transformOrigin: 'right center' }
          : { left: `calc(100% - ${overlapPx}px)`, transformOrigin: 'left center' }),
      }}
      initial={{ opacity: 0, scaleX: 0.25, scaleY: 1.08 }}
      animate={{
        opacity: [0, 1, 0.96, 0.45, 0],
        scaleX: [0.25, 0.85, 1.06, 0.92, 0.45],
        scaleY: [1.08, 0.92, 0.42, 0.08, 0],
        transition: MENISCUS_ENTER_TRANSITION,
      }}
      exit={{
        opacity: [0, 0.92, 0.98, 0],
        scaleX: [0.5, 1.04, 0.72, 0.2],
        scaleY: [0.08, 0.55, 1.0, 0.9],
        transition: MENISCUS_EXIT_TRANSITION,
      }}
      className="transform-gpu pointer-events-none absolute inset-y-0 z-[9] my-auto"
    >
      <path d={MENISCUS_PATH} fill={fill} />
    </motion.svg>
  );
}

export const ConcurrentBubbles = memo(function ConcurrentBubbles({
  visible,
  pomoActive,
  pomoSec,
  stayAwake,
  isIsland = false,
  surfaceFill = '#000000',
  onOpenPomodoro,
  onToggleStayAwake,
}: ConcurrentBubblesProps) {
  const prefersReducedMotion = useReducedMotion();
  const { t } = useI18n();
  const showLeft = visible && pomoActive;
  const showRight = visible && stayAwake;

  // Compact spacing close to the notch shell (10px in anchored Notch, 8px in Floating Island)
  const horizontalOffsetPx = isIsland ? 8 : 10;
  const detachTravelPx = horizontalOffsetPx + 14;
  const notifyHitRegionsDirty = () => {
    if (typeof window !== 'undefined') {
      window.dispatchEvent(new Event('notch:hit-regions-dirty'));
    }
  };

  return (
    <>
      {/* Left Detached Pure-OLED Live Activity Bubble: Pomodoro (Liquid Droplet Pinch-Off) */}
      <AnimatePresence>
        {showLeft && !prefersReducedMotion && (
          <LiquidMeniscusBridge
            key="liquid-meniscus-left"
            side="left"
            gapPx={horizontalOffsetPx}
            fill={surfaceFill}
          />
        )}
        {showLeft && (
          <motion.button
            key="concurrent-bubble-left"
            type="button"
            data-testid="concurrent-bubble-left"
            data-notch-hit="true"
            data-notch-hit-role="overlay"
            onAnimationComplete={notifyHitRegionsDirty}
            onClick={onOpenPomodoro}
            title={t('bubbles.pomodoro.title', { time: formatMmSs(pomoSec) })}
            aria-label={t('bubbles.pomodoro.aria', { time: formatMmSs(pomoSec) })}
            style={{
              right: `calc(100% + ${horizontalOffsetPx}px)`,
              transformOrigin: 'center right',
            }}
            initial={
              prefersReducedMotion
                ? { opacity: 0 }
                : {
                    opacity: 0,
                    x: detachTravelPx,
                    scaleX: 0.68,
                    scaleY: 0.84,
                  }
            }
            animate={
              prefersReducedMotion
                ? { opacity: 1, transition: { duration: 0.12 } }
                : {
                    opacity: 1,
                    x: 0,
                    scaleX: [0.68, 1.15, 0.96, 1],
                    scaleY: [0.84, 0.87, 1.04, 1],
                    transition: {
                      x: DETACH_SPRING_X,
                      opacity: { duration: 0.11, ease: [0.16, 1, 0.3, 1] },
                      scaleX: DROPLET_MORPH_TRANSITION,
                      scaleY: DROPLET_MORPH_TRANSITION,
                    },
                  }
            }
            exit={
              prefersReducedMotion
                ? { opacity: 0, transition: { duration: 0.1 } }
                : {
                    opacity: [1, 0.96, 0],
                    x: detachTravelPx - 1,
                    scaleX: [1, 1.12, 0.72],
                    scaleY: [1, 0.88, 0.82],
                    transition: {
                      x: { duration: 0.15, ease: [0.32, 0, 0.67, 0] },
                      opacity: DROPLET_EXIT_TRANSITION,
                      scaleX: DROPLET_EXIT_TRANSITION,
                      scaleY: DROPLET_EXIT_TRANSITION,
                    },
                  }
            }
            whileHover={
              prefersReducedMotion
                ? undefined
                : { scale: 1.07, transition: { duration: 0.12, ease: [0.16, 1, 0.3, 1] } }
            }
            whileTap={
              prefersReducedMotion
                ? undefined
                : { scale: 0.93, transition: { duration: 0.08 } }
            }
            className="transform-gpu absolute inset-y-0 z-10 my-auto flex h-[32px] w-[32px] items-center justify-center rounded-full border border-white/[0.14] bg-[#050507] text-white shadow-[0_6px_18px_rgba(0,0,0,0.52)] transition-colors duration-150 hover:border-white/[0.28] hover:bg-[#0D0F14] focus-visible:outline-2 focus-visible:outline-white/70"
          >
            <motion.span
              className="flex items-center justify-center"
              initial={prefersReducedMotion ? false : { opacity: 0, scale: 0.78 }}
              animate={{ opacity: 1, scale: 1 }}
              transition={prefersReducedMotion ? { duration: 0 } : ICON_ENTER_TRANSITION}
            >
              <Timer
                className="h-[13.5px] w-[13.5px] text-white"
                strokeWidth={2}
                aria-hidden="true"
              />
            </motion.span>
          </motion.button>
        )}
      </AnimatePresence>

      {/* Right Detached Pure-OLED Live Activity Bubble: Stay Awake (Liquid Droplet Pinch-Off) */}
      <AnimatePresence>
        {showRight && !prefersReducedMotion && (
          <LiquidMeniscusBridge
            key="liquid-meniscus-right"
            side="right"
            gapPx={horizontalOffsetPx}
            fill={surfaceFill}
          />
        )}
        {showRight && (
          <motion.button
            key="concurrent-bubble-right"
            type="button"
            data-testid="concurrent-bubble-right"
            data-notch-hit="true"
            data-notch-hit-role="overlay"
            onAnimationComplete={notifyHitRegionsDirty}
            onClick={onToggleStayAwake}
            title={t('bubbles.stayAwake.title')}
            aria-label={t('bubbles.stayAwake.aria')}
            style={{
              left: `calc(100% + ${horizontalOffsetPx}px)`,
              transformOrigin: 'center left',
            }}
            initial={
              prefersReducedMotion
                ? { opacity: 0 }
                : {
                    opacity: 0,
                    x: -detachTravelPx,
                    scaleX: 0.68,
                    scaleY: 0.84,
                  }
            }
            animate={
              prefersReducedMotion
                ? { opacity: 1, transition: { duration: 0.12 } }
                : {
                    opacity: 1,
                    x: 0,
                    scaleX: [0.68, 1.15, 0.96, 1],
                    scaleY: [0.84, 0.87, 1.04, 1],
                    transition: {
                      x: DETACH_SPRING_X,
                      opacity: { duration: 0.11, ease: [0.16, 1, 0.3, 1] },
                      scaleX: DROPLET_MORPH_TRANSITION,
                      scaleY: DROPLET_MORPH_TRANSITION,
                    },
                  }
            }
            exit={
              prefersReducedMotion
                ? { opacity: 0, transition: { duration: 0.1 } }
                : {
                    opacity: [1, 0.96, 0],
                    x: -(detachTravelPx - 1),
                    scaleX: [1, 1.12, 0.72],
                    scaleY: [1, 0.88, 0.82],
                    transition: {
                      x: { duration: 0.15, ease: [0.32, 0, 0.67, 0] },
                      opacity: DROPLET_EXIT_TRANSITION,
                      scaleX: DROPLET_EXIT_TRANSITION,
                      scaleY: DROPLET_EXIT_TRANSITION,
                    },
                  }
            }
            whileHover={
              prefersReducedMotion
                ? undefined
                : { scale: 1.07, transition: { duration: 0.12, ease: [0.16, 1, 0.3, 1] } }
            }
            whileTap={
              prefersReducedMotion
                ? undefined
                : { scale: 0.93, transition: { duration: 0.08 } }
            }
            className="transform-gpu absolute inset-y-0 z-10 my-auto flex h-[32px] w-[32px] items-center justify-center rounded-full border border-white/[0.14] bg-[#050507] text-white shadow-[0_6px_18px_rgba(0,0,0,0.52)] transition-colors duration-150 hover:border-white/[0.28] hover:bg-[#0D0F14] focus-visible:outline-2 focus-visible:outline-white/70"
          >
            <motion.span
              className="flex items-center justify-center"
              initial={prefersReducedMotion ? false : { opacity: 0, scale: 0.78 }}
              animate={{ opacity: 1, scale: 1 }}
              transition={prefersReducedMotion ? { duration: 0 } : ICON_ENTER_TRANSITION}
            >
              <Coffee
                className="h-[13.5px] w-[13.5px] text-white"
                strokeWidth={2}
                aria-hidden="true"
              />
            </motion.span>
          </motion.button>
        )}
      </AnimatePresence>
    </>
  );
});
