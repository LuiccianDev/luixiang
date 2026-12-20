import { memo, useEffect, useRef, useState } from 'react';
import {
  Activity,
  Camera,
  CheckSquare,
  ClipboardList,
  Clock,
  Droplets,
  Home,
  Inbox,
  LayoutGrid,
  Music,
  Settings,
  SlidersHorizontal,
  Sparkles,
} from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import type { ViewId } from '../config/types';
import type { TranslationKey } from '../i18n';
import { useI18n } from '../i18n/I18nContext';

interface FloatingDockIslandProps {
  visible: boolean;
  activeView: ViewId;
  trayCount: number;
  clipboardOpen: boolean;
  onSelectView: (v: ViewId) => void;
  onToggleClipboard: () => void;
  onOpenSettings: () => void;
  onPointerEnter: () => void;
  onPointerLeave: () => void;
  moreOpenExternal?: boolean;
  onMoreOpenChange?: (open: boolean) => void;
}

interface PopoverModuleItem {
  id: ViewId;
  labelKey: TranslationKey;
  icon: typeof Music;
}

const SECONDARY_MODULES: PopoverModuleItem[] = [
  { id: 'camera', labelKey: 'dock.mod.camera', icon: Camera },
  { id: 'music', labelKey: 'dock.mod.music', icon: Music },
  { id: 'audio', labelKey: 'dock.mod.audio', icon: SlidersHorizontal },
  { id: 'pomodoro', labelKey: 'dock.mod.pomodoro', icon: Clock },
  { id: 'telemetry', labelKey: 'dock.mod.telemetry', icon: Activity },
  { id: 'todo', labelKey: 'dock.mod.todo', icon: CheckSquare },
  { id: 'water', labelKey: 'dock.mod.water', icon: Droplets },
];

export const FloatingDockIsland = memo(function FloatingDockIsland({
  visible,
  activeView,
  trayCount,
  clipboardOpen,
  onSelectView,
  onToggleClipboard,
  onOpenSettings,
  onPointerEnter,
  onPointerLeave,
  moreOpenExternal,
  onMoreOpenChange,
}: FloatingDockIslandProps) {
  const prefersReducedMotion = useReducedMotion();
  const { t } = useI18n();
  const [moreOpen, setMoreOpen] = useState(false);
  const navRef = useRef<HTMLDivElement | null>(null);

  const normalizedView: ViewId = activeView === 'lyrics' ? 'music' : activeView;
  const isHomeActive = normalizedView === 'home';
  const isTrayActive = normalizedView === 'shelf';
  const isAiActive = normalizedView === 'ai';
  const isSecondaryActive = SECONDARY_MODULES.some((m) => m.id === normalizedView);

  /* Notify parent when popover state changes so hover-only dock stays open while menu is active */
  useEffect(() => {
    onMoreOpenChange?.(moreOpen);
  }, [moreOpen, onMoreOpenChange]);

  /* Close popover when the dock hides or parent atomically clears hover state */
  useEffect(() => {
    if (!visible || moreOpenExternal === false) setMoreOpen(false);
  }, [visible, moreOpenExternal]);

  /* Close popover on outside click or Escape */
  useEffect(() => {
    if (!moreOpen) return;

    const handlePointerDown = (e: PointerEvent) => {
      if (navRef.current && !navRef.current.contains(e.target as Node)) {
        setMoreOpen(false);
      }
    };

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        setMoreOpen(false);
      }
    };

    window.addEventListener('pointerdown', handlePointerDown);
    window.addEventListener('keydown', handleKeyDown, true);
    return () => {
      window.removeEventListener('pointerdown', handlePointerDown);
      window.removeEventListener('keydown', handleKeyDown, true);
    };
  }, [moreOpen]);

  return (
    <AnimatePresence>
      {visible && (
        <motion.div
          ref={navRef}
          data-notch-hit="true"
          data-notch-hit-role="dock"
          onMouseEnter={onPointerEnter}
          onMouseLeave={onPointerLeave}
          onAnimationComplete={() => {
            window.dispatchEvent(new Event('notch:hit-regions-dirty'));
          }}
          initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: -6, scale: 0.95 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: -5, scale: 0.95 }}
          transition={
            prefersReducedMotion
              ? { duration: 0.14 }
              : { type: 'spring', stiffness: 420, damping: 32, mass: 0.72 }
          }
          className="pointer-events-auto relative z-20 pt-[8px]"
        >
          <nav
            aria-label={t('dock.navAria')}
            data-testid="floating-dock-island"
            className="relative inline-flex h-[36px] items-center rounded-full border border-white/[0.10] bg-black px-2.5 shadow-[0_10px_24px_rgba(0,0,0,0.52)]"
          >
            {/* Left Group: 3 Core Anchors (Home, Tray with compact inline count, More Modules) */}
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onSelectView('home');
              }}
              aria-label={t('dock.home')}
              aria-current={isHomeActive ? 'page' : undefined}
              className={`relative flex h-[28px] w-[28px] shrink-0 items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                isHomeActive ? 'text-white' : 'text-white/42 hover:text-white/85'
              }`}
            >
              <Home className="h-[15px] w-[15px]" strokeWidth={isHomeActive ? 2.25 : 1.7} />
              {isHomeActive && (
                <span
                  aria-hidden="true"
                  className="absolute bottom-[1px] left-1/2 h-[2.5px] w-[2.5px] -translate-x-1/2 rounded-full bg-white"
                />
              )}
            </button>

            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onSelectView('shelf');
              }}
              aria-label={trayCount > 0 ? t('dock.trayCountAria', { count: trayCount }) : t('dock.tray')}
              aria-current={isTrayActive ? 'page' : undefined}
              className={`relative flex h-[28px] shrink-0 items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                trayCount > 0 ? 'gap-1 px-1.5' : 'w-[28px]'
              } ${isTrayActive ? 'text-white' : 'text-white/42 hover:text-white/85'}`}
            >
              <Inbox className="h-[15px] w-[15px] shrink-0" strokeWidth={isTrayActive ? 2.25 : 1.7} />
              {trayCount > 0 && (
                <span
                  aria-hidden="true"
                  className={`tabular text-[11px] leading-none font-semibold ${
                    isTrayActive ? 'text-white' : 'text-white/60'
                  }`}
                >
                  {trayCount}
                </span>
              )}
              {isTrayActive && (
                <span
                  aria-hidden="true"
                  className="absolute bottom-[1px] left-1/2 h-[2.5px] w-[2.5px] -translate-x-1/2 rounded-full bg-white"
                />
              )}
            </button>

            <button
              type="button"
              onClick={() => setMoreOpen((open) => !open)}
              aria-label={t('dock.moreAria')}
              aria-expanded={moreOpen}
              aria-haspopup="menu"
              className={`relative flex h-[28px] w-[28px] shrink-0 items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                moreOpen || isSecondaryActive
                  ? 'text-white'
                  : 'text-white/42 hover:text-white/85'
              }`}
            >
              <LayoutGrid
                className="h-[15px] w-[15px]"
                strokeWidth={moreOpen || isSecondaryActive ? 2.25 : 1.7}
              />
              {(moreOpen || isSecondaryActive) && (
                <span
                  aria-hidden="true"
                  className="absolute bottom-[1px] left-1/2 h-[2.5px] w-[2.5px] -translate-x-1/2 rounded-full bg-white"
                />
              )}
            </button>
          </div>

          {/* Subtle Vertical Hairline Divider */}
          <span aria-hidden="true" className="mx-2 h-[14px] w-px bg-white/[0.12]" />

          {/* Right Group: Quick Surfaces (Ask AI, Visual Clipboard) */}
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onSelectView('ai');
              }}
              title={t('dock.askAi')}
              aria-label={t('dock.askAi')}
              aria-current={isAiActive ? 'page' : undefined}
              className={`relative flex h-[28px] w-[28px] shrink-0 items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                isAiActive ? 'text-white' : 'text-white/42 hover:text-white/85'
              }`}
            >
              <Sparkles
                className="h-[15px] w-[15px]"
                strokeWidth={isAiActive ? 2.25 : 1.7}
              />
              {isAiActive && (
                <span
                  aria-hidden="true"
                  className="absolute bottom-[1px] left-1/2 h-[2.5px] w-[2.5px] -translate-x-1/2 rounded-full bg-white"
                />
              )}
            </button>

            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onToggleClipboard();
              }}
              title={t('dock.clipboardTitle')}
              aria-label={t('dock.clipboardTitle')}
              aria-pressed={clipboardOpen}
              className={`relative flex h-[28px] w-[28px] shrink-0 items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                clipboardOpen ? 'text-white' : 'text-white/42 hover:text-white/85'
              }`}
            >
              <ClipboardList
                className="h-[15px] w-[15px]"
                strokeWidth={clipboardOpen ? 2.25 : 1.7}
              />
              {clipboardOpen && (
                <span
                  aria-hidden="true"
                  className="absolute bottom-[1px] left-1/2 h-[2.5px] w-[2.5px] -translate-x-1/2 rounded-full bg-white"
                />
              )}
            </button>
          </div>

          {/* Compact Pure-OLED Quick Modules Popover (zero-gap pt-[8px] bridge prevents hover drop) */}
          <AnimatePresence>
            {moreOpen && (
              <motion.div
                data-notch-hit="true"
                data-notch-hit-role="dock"
                onAnimationComplete={() => {
                  window.dispatchEvent(new Event('notch:hit-regions-dirty'));
                }}
                initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: -4, scale: 0.96 }}
                animate={{ opacity: 1, y: 0, scale: 1 }}
                exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: -3, scale: 0.97 }}
                transition={{ duration: 0.14, ease: [0.16, 1, 0.3, 1] }}
                className="absolute top-full left-1/2 z-30 -translate-x-1/2 pt-[8px]"
              >
                <div
                  role="menu"
                  aria-label={t('dock.menuAria')}
                  data-testid="floating-dock-more-popover"
                  data-notch-hit="true"
                  data-notch-hit-role="dock"
                  className="w-[252px] rounded-[18px] border border-white/[0.11] bg-black p-2 shadow-[0_18px_48px_rgba(0,0,0,0.75)]"
                >
                  <div className="grid grid-cols-2 gap-1">
                    {SECONDARY_MODULES.map((mod, idx) => {
                      const Icon = mod.icon;
                      const active = normalizedView === mod.id;
                      const isTrailingOddItem =
                        idx === SECONDARY_MODULES.length - 1 &&
                        SECONDARY_MODULES.length % 2 === 1;
                      return (
                        <button
                          key={mod.id}
                          type="button"
                          role="menuitem"
                          onClick={() => {
                            setMoreOpen(false);
                            onSelectView(mod.id);
                          }}
                          className={`flex items-center gap-2 rounded-[10px] px-2.5 py-1.5 text-left text-[11.5px] font-medium whitespace-nowrap transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-white/60 ${
                            isTrailingOddItem ? 'col-span-2 justify-center' : ''
                          } ${
                            active
                              ? 'bg-white/[0.16] text-white'
                              : 'text-zinc-300 hover:bg-white/[0.07] hover:text-white'
                          }`}
                        >
                          <Icon
                            className={`h-[14px] w-[14px] shrink-0 ${
                              active ? 'text-white' : 'text-zinc-400'
                            }`}
                            strokeWidth={active ? 2.1 : 1.85}
                          />
                          <span className="truncate">{t(mod.labelKey)}</span>
                        </button>
                      );
                    })}
                  </div>

                  <div className="my-1.5 h-px w-full bg-white/[0.08]" />

                  <button
                    type="button"
                    role="menuitem"
                    onClick={() => {
                      setMoreOpen(false);
                      onOpenSettings();
                    }}
                    className="flex w-full items-center justify-between rounded-[10px] px-2.5 py-1.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-400 transition-colors duration-150 hover:bg-white/[0.07] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <span className="flex items-center gap-2">
                      <Settings className="h-[14px] w-[14px]" strokeWidth={1.85} />
                      <span>{t('dock.settings')}</span>
                    </span>
                    <span className="text-[10px] text-zinc-500">{t('dock.preferences')}</span>
                  </button>
                </div>
              </motion.div>
            )}
          </AnimatePresence>
          </nav>
        </motion.div>
      )}
    </AnimatePresence>
  );
});
