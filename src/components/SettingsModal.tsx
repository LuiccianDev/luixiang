import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type MouseEvent as ReactMouseEvent,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import {
  clampFloatingWindowPosition,
  computeCenteredWindowPosition,
  type FloatingWindowPoint,
} from '../engine/stage';
import { SettingsPanel } from './SettingsPanel';
import type { SettingsModalProps, SettingsTabId } from './settings/types';

export type { SettingsTabId };

export function SettingsModal(props: SettingsModalProps) {
  const { open, onDraggingChange } = props;
  const prefersReducedMotion = useReducedMotion();
  const windowRef = useRef<HTMLDivElement | null>(null);

  const getEstimatedWindowSize = useCallback(() => {
    if (typeof window === 'undefined') return { width: 940, height: 680 };
    const el = windowRef.current;
    if (el) {
      const rect = el.getBoundingClientRect();
      if (rect.width >= 200 && rect.height >= 200) {
        return { width: rect.width, height: rect.height };
      }
    }
    return {
      width: Math.min(940, Math.max(320, window.innerWidth - 24)),
      height: Math.min(680, Math.max(320, Math.round(window.innerHeight * 0.9))),
    };
  }, []);

  const [windowPos, setWindowPos] = useState<FloatingWindowPoint | null>(() => {
    if (typeof window === 'undefined') return null;
    return computeCenteredWindowPosition(
      { width: window.innerWidth, height: window.innerHeight },
      {
        width: Math.min(940, Math.max(320, window.innerWidth - 24)),
        height: Math.min(680, Math.max(320, Math.round(window.innerHeight * 0.9))),
      }
    );
  });

  const dragStateRef = useRef<{
    pointerId: number;
    startClientX: number;
    startClientY: number;
    startX: number;
    startY: number;
    width: number;
    height: number;
  } | null>(null);
  const [isDraggingWindow, setIsDraggingWindow] = useState(false);

  const notifyHitRegionsDirty = useCallback(() => {
    if (typeof window === 'undefined') return;
    window.requestAnimationFrame(() => {
      window.dispatchEvent(new Event('notch:hit-regions-dirty'));
    });
  }, []);

  useEffect(() => {
    if (props.windowMode === 'standalone') return;
    if (!open) {
      dragStateRef.current = null;
      setIsDraggingWindow(false);
      onDraggingChange?.(false);
      notifyHitRegionsDirty();
      return;
    }

    if (typeof window !== 'undefined') {
      const viewport = { width: window.innerWidth, height: window.innerHeight };
      const size = getEstimatedWindowSize();
      setWindowPos((prev) =>
        prev
          ? clampFloatingWindowPosition(prev, viewport, size)
          : computeCenteredWindowPosition(viewport, size)
      );
    }
    notifyHitRegionsDirty();
  }, [props.windowMode, open, getEstimatedWindowSize, notifyHitRegionsDirty, onDraggingChange]);

  useEffect(() => {
    if (props.windowMode === 'standalone' || !open || typeof window === 'undefined') return;
    const handleResize = () => {
      const viewport = { width: window.innerWidth, height: window.innerHeight };
      const size = getEstimatedWindowSize();
      setWindowPos((prev) =>
        prev
          ? clampFloatingWindowPosition(prev, viewport, size)
          : computeCenteredWindowPosition(viewport, size)
      );
      notifyHitRegionsDirty();
    };
    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, [props.windowMode, open, getEstimatedWindowSize, notifyHitRegionsDirty]);

  const handleHeaderPointerDown = useCallback(
    (e: ReactPointerEvent<HTMLElement>) => {
      if (e.pointerType === 'mouse' && e.button !== 0) return;
      const target = e.target as HTMLElement | null;
      if (target?.closest('button, a, input, select, textarea, [data-no-drag="true"]')) {
        return;
      }
      const winEl = windowRef.current;
      if (!winEl) return;
      const rect = winEl.getBoundingClientRect();
      dragStateRef.current = {
        pointerId: e.pointerId,
        startClientX: e.clientX,
        startClientY: e.clientY,
        startX: rect.left,
        startY: rect.top,
        width: rect.width,
        height: rect.height,
      };
      setIsDraggingWindow(true);
      onDraggingChange?.(true);
      e.currentTarget.setPointerCapture(e.pointerId);
      e.preventDefault();
    },
    [onDraggingChange]
  );

  const handleHeaderPointerMove = useCallback((e: ReactPointerEvent<HTMLElement>) => {
    const drag = dragStateRef.current;
    if (!drag || drag.pointerId !== e.pointerId) return;
    const next = clampFloatingWindowPosition(
      {
        x: drag.startX + (e.clientX - drag.startClientX),
        y: drag.startY + (e.clientY - drag.startClientY),
      },
      { width: window.innerWidth, height: window.innerHeight },
      { width: drag.width, height: drag.height }
    );
    setWindowPos(next);
  }, []);

  const handleHeaderPointerEnd = useCallback(
    (e: ReactPointerEvent<HTMLElement>) => {
      const drag = dragStateRef.current;
      if (!drag || drag.pointerId !== e.pointerId) return;
      dragStateRef.current = null;
      setIsDraggingWindow(false);
      onDraggingChange?.(false);
      if (e.currentTarget.hasPointerCapture(e.pointerId)) {
        e.currentTarget.releasePointerCapture(e.pointerId);
      }
      notifyHitRegionsDirty();
    },
    [notifyHitRegionsDirty, onDraggingChange]
  );

  const handleHeaderDoubleClick = useCallback(
    (e: ReactMouseEvent<HTMLElement>) => {
      const target = e.target as HTMLElement | null;
      if (target?.closest('button, a, input, select, textarea, [data-no-drag="true"]')) {
        return;
      }
      if (typeof window === 'undefined') return;
      const size = getEstimatedWindowSize();
      setWindowPos(
        computeCenteredWindowPosition(
          { width: window.innerWidth, height: window.innerHeight },
          size
        )
      );
      notifyHitRegionsDirty();
    },
    [getEstimatedWindowSize, notifyHitRegionsDirty]
  );

  if (props.windowMode === 'standalone') {
    return <SettingsPanel {...props} />;
  }

  const fallbackCenter =
    typeof window !== 'undefined'
      ? computeCenteredWindowPosition(
          { width: window.innerWidth, height: window.innerHeight },
          {
            width: Math.min(940, Math.max(320, window.innerWidth - 24)),
            height: Math.min(680, Math.max(320, Math.round(window.innerHeight * 0.9))),
          }
        )
      : { x: 170, y: 36 };
  const resolvedPos = windowPos ?? fallbackCenter;

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          role="dialog"
          aria-modal="false"
          aria-labelledby="settings-window-title"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.16 }}
          className="pointer-events-none fixed inset-0 z-50"
        >
          <motion.div
            ref={windowRef}
            data-notch-hit={open ? 'true' : undefined}
            data-notch-hit-role="overlay"
            initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 12, scale: 0.985 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 8, scale: 0.985 }}
            transition={{ duration: 0.18, ease: [0.16, 1, 0.3, 1] }}
            style={{ left: resolvedPos.x, top: resolvedPos.y }}
            className={`fixed flex h-[min(680px,90vh)] w-[min(940px,calc(100vw-24px))] flex-col overflow-hidden rounded-[22px] border border-white/[0.11] bg-[#06070A] text-zinc-100 shadow-[0_32px_90px_rgba(0,0,0,0.72)] sm:flex-row ${
              open ? 'pointer-events-auto' : 'pointer-events-none'
            } ${isDraggingWindow ? 'select-none' : ''}`}
          >
            <SettingsPanel
              {...props}
              externalWindowRef={windowRef}
              floatingHeaderPointerDown={handleHeaderPointerDown}
              floatingHeaderPointerMove={handleHeaderPointerMove}
              floatingHeaderPointerEnd={handleHeaderPointerEnd}
              floatingHeaderDoubleClick={handleHeaderDoubleClick}
            />
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
