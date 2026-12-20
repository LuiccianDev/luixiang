import {
  lazy,
  memo,
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent as ReactMouseEvent,
  type PointerEvent as ReactPointerEvent,
  type RefObject,
} from 'react';
import { Minus, X } from 'lucide-react';
import {
  captureCameraVoiceShortcutFromEvent,
  formatLiveModifierPreview,
  type NotchQuickActionId,
} from '../engine/shortcuts';
import { useI18n } from '../i18n/I18nContext';
import { SettingsAmbientCanvas } from './settings/AmbientBg';
import { PrismaticFoxLogo } from './settings/BrandLogo';
import {
  NAV_GROUPS,
  NAV_ITEMS,
  type SettingsModalProps,
  type SettingsTabId,
} from './settings/types';

export type { SettingsTabId };

const TAB_LOADERS = {
  general: () => import('./settings/GeneralTab'),
  security: () => import('./settings/SecurityTab'),
  top: () => import('./settings/TopTab'),
  side: () => import('./settings/SideTab'),
  appearance: () => import('./settings/AppearanceTab'),
  eyes: () => import('./settings/EyesTab'),
  audio: () => import('./settings/AudioSfxTab'),
  dictation: () => import('./settings/DictationTab'),
  shortcuts: () => import('./settings/ShortcutsRingTab'),
  connections: () => import('./settings/ConnectionsTab'),
  about: () => import('./settings/AboutTab'),
} as const;

const GeneralTab = lazy(() =>
  TAB_LOADERS.general().then((m) => ({ default: m.GeneralTab }))
);
const SecurityTab = lazy(() =>
  TAB_LOADERS.security().then((m) => ({ default: m.SecurityTab }))
);
const TopTab = lazy(() => TAB_LOADERS.top().then((m) => ({ default: m.TopTab })));
const SideTab = lazy(() => TAB_LOADERS.side().then((m) => ({ default: m.SideTab })));
const AppearanceTab = lazy(() =>
  TAB_LOADERS.appearance().then((m) => ({ default: m.AppearanceTab }))
);
const EyesTab = lazy(() => TAB_LOADERS.eyes().then((m) => ({ default: m.EyesTab })));
const AudioSfxTab = lazy(() =>
  TAB_LOADERS.audio().then((m) => ({ default: m.AudioSfxTab }))
);
const DictationTab = lazy(() =>
  TAB_LOADERS.dictation().then((m) => ({ default: m.DictationTab }))
);
const ShortcutsRingTab = lazy(() =>
  TAB_LOADERS.shortcuts().then((m) => ({ default: m.ShortcutsRingTab }))
);
const ConnectionsTab = lazy(() =>
  TAB_LOADERS.connections().then((m) => ({ default: m.ConnectionsTab }))
);
const AboutTab = lazy(() => TAB_LOADERS.about().then((m) => ({ default: m.AboutTab })));

export function usePrefersReducedMotion(): boolean {
  const [reduced, setReduced] = useState<boolean>(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return false;
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  });

  useEffect(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return;
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const onChange = () => setReduced(mq.matches);
    onChange();
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  }, []);

  return reduced;
}

interface SettingsSidebarProps {
  activeTab: SettingsTabId;
  isStandalone: boolean;
  sfxEnabled: boolean;
  sfxVolume: number;
  onSelectTab: (tab: SettingsTabId) => void;
  onHeaderPointerDown?: (e: ReactPointerEvent<HTMLElement>) => void;
  onHeaderPointerMove?: (e: ReactPointerEvent<HTMLElement>) => void;
  onHeaderPointerEnd?: (e: ReactPointerEvent<HTMLElement>) => void;
  onHeaderDoubleClick?: (e: ReactMouseEvent<HTMLElement>) => void;
  onClose: () => void;
}

const SettingsSidebar = memo(function SettingsSidebar({
  activeTab,
  isStandalone,
  sfxEnabled,
  sfxVolume,
  onSelectTab,
  onHeaderPointerDown,
  onHeaderPointerMove,
  onHeaderPointerEnd,
  onHeaderDoubleClick,
  onClose,
}: SettingsSidebarProps) {
  const { t } = useI18n();
  return (
    <aside className="relative z-10 flex w-full shrink-0 flex-col justify-between border-b border-white/[0.07] bg-[#07080C]/88 sm:w-[238px] sm:border-r sm:border-b-0">
      <div className="clean-scroll flex min-h-0 flex-1 flex-col p-3.5 sm:overflow-y-auto sm:p-4">
        <div
          data-testid="settings-drag-handle-sidebar"
          data-tauri-drag-region={isStandalone ? '' : undefined}
          onPointerDown={onHeaderPointerDown}
          onPointerMove={onHeaderPointerMove}
          onPointerUp={onHeaderPointerEnd}
          onPointerCancel={onHeaderPointerEnd}
          onDoubleClick={onHeaderDoubleClick}
          title={
            isStandalone
              ? t('settingsSidebar.dragMoveHint')
              : t('settingsSidebar.dragMoveCenterHint')
          }
          className="flex cursor-grab items-center justify-between px-2.5 pt-1 pb-3.5 select-none active:cursor-grabbing sm:pb-4"
        >
          <div
            className={`flex min-w-0 flex-1 items-center gap-2 ${
              isStandalone ? 'pointer-events-none' : ''
            }`}
          >
            <PrismaticFoxLogo size={18} />
            <h2
              id="settings-window-title"
              className="truncate text-[14.5px] font-semibold tracking-tight text-white"
            >
              Luixiang
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label={t('settingsSidebar.closeAria')}
            className="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60 sm:hidden"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <nav
          aria-label={t('settingsSidebar.navAria')}
          className="flex gap-1 overflow-x-auto sm:flex-col sm:gap-3.5 sm:overflow-visible"
        >
          {NAV_GROUPS.map((group) => {
            const items = NAV_ITEMS.filter((i) => i.group === group.key);
            return (
              <div key={group.key} className="flex gap-1 sm:flex-col sm:gap-0.5">
                <span className="hidden px-2.5 pb-1 text-[10px] font-semibold tracking-[0.06em] text-zinc-500 uppercase sm:block">
                  {t(group.titleKey)}
                </span>
                {items.map((item) => {
                  const Icon = item.icon;
                  const active = item.id === activeTab;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      data-testid={`settings-tab-${item.id}`}
                      onMouseEnter={() => {
                        void TAB_LOADERS[item.id]();
                      }}
                      onClick={() => onSelectTab(item.id)}
                      aria-current={active ? 'page' : undefined}
                      className={`flex shrink-0 items-center justify-between gap-2 rounded-[9px] px-2.5 py-1.5 text-left text-[12.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                        active
                          ? 'bg-white/[0.12] font-semibold text-white'
                          : 'text-zinc-400 hover:bg-white/[0.05] hover:text-zinc-100'
                      }`}
                    >
                      <span className="flex min-w-0 items-center gap-2.5">
                        <Icon
                          className={`h-[14px] w-[14px] shrink-0 ${
                            active ? 'text-white' : 'text-zinc-500'
                          }`}
                          strokeWidth={1.9}
                        />
                        <span className="truncate">{t(item.labelKey)}</span>
                      </span>
                      {item.id === 'audio' && (
                        <span className="font-mono-tech hidden shrink-0 text-[10px] text-zinc-400 sm:inline">
                          {sfxEnabled ? `${sfxVolume}%` : t('settingsSidebar.muteBadge')}
                        </span>
                      )}
                    </button>
                  );
                })}
              </div>
            );
          })}
        </nav>
      </div>
    </aside>
  );
});

export interface SettingsPanelShellProps extends SettingsModalProps {
  externalWindowRef?: RefObject<HTMLDivElement | null>;
  floatingHeaderPointerDown?: (e: ReactPointerEvent<HTMLElement>) => void;
  floatingHeaderPointerMove?: (e: ReactPointerEvent<HTMLElement>) => void;
  floatingHeaderPointerEnd?: (e: ReactPointerEvent<HTMLElement>) => void;
  floatingHeaderDoubleClick?: (e: ReactMouseEvent<HTMLElement>) => void;
}

export function SettingsPanel(props: SettingsPanelShellProps) {
  const {
    open,
    active: propActive,
    initialTab,
    monitors,
    activeMonitorId,
    hasExtendedScreen = false,
    targetPalette,
    spring,
    settingsGlowLevel,
    currentTrack,
    isPlaying,
    musicEmpty,
    musicBeatSync,
    cameraVoiceShortcutKey,
    onChangeCameraVoiceShortcutKey,
    onChangeQuickActionShortcut,
    windowMode = 'floating',
    onMinimizeWindow,
    onClose,
    externalWindowRef,
    floatingHeaderPointerDown,
    floatingHeaderPointerMove,
    floatingHeaderPointerEnd,
    floatingHeaderDoubleClick,
  } = props;

  const { t } = useI18n();
  const isStandalone = windowMode === 'standalone';
  const isActive = propActive ?? open;

  const prefersReducedMotion = usePrefersReducedMotion();
  const [activeTab, setActiveTab] = useState<SettingsTabId>(initialTab ?? 'general');
  const localWindowRef = useRef<HTMLDivElement | null>(null);
  const windowRef = externalWindowRef ?? localWindowRef;
  const scrollBodyRef = useRef<HTMLDivElement | null>(null);
  const scrollingRef = useRef(false);
  const scrollIdleTimerRef = useRef<number | null>(null);
  const windowBoundsRef = useRef<{ left: number; top: number; width: number; height: number }>({
    left: 0,
    top: 0,
    width: 960,
    height: 680,
  });
  const pointerRef = useRef<{ u: number; v: number; active: boolean }>({
    u: 0.5,
    v: 0.5,
    active: false,
  });

  useEffect(() => {
    const el = windowRef.current;
    if (!el) return;
    const syncBounds = () => {
      const rect = el.getBoundingClientRect();
      windowBoundsRef.current = {
        left: rect.left,
        top: rect.top,
        width: rect.width,
        height: rect.height,
      };
    };
    syncBounds();
    if (typeof ResizeObserver === 'undefined') return;
    const ro = new ResizeObserver(syncBounds);
    ro.observe(el);
    return () => ro.disconnect();
  }, [windowRef, open, isStandalone]);

  useEffect(() => {
    void TAB_LOADERS[activeTab]();
    if (!isActive || typeof window === 'undefined') return;
    let cancelled = false;
    const idleApi = window as Window & {
      requestIdleCallback?: (cb: () => void, opts?: { timeout: number }) => number;
      cancelIdleCallback?: (id: number) => void;
    };
    const preloadAll = () => {
      if (cancelled) return;
      (Object.keys(TAB_LOADERS) as SettingsTabId[]).forEach((key) => {
        if (key !== activeTab) {
          void TAB_LOADERS[key]();
        }
      });
    };
    if (idleApi.requestIdleCallback) {
      const id = idleApi.requestIdleCallback(preloadAll, { timeout: 900 });
      return () => {
        cancelled = true;
        idleApi.cancelIdleCallback?.(id);
      };
    }
    const timer = window.setTimeout(preloadAll, 240);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [activeTab, isActive]);

  useEffect(() => {
    return () => {
      if (scrollIdleTimerRef.current !== null) {
        window.clearTimeout(scrollIdleTimerRef.current);
      }
    };
  }, []);

  const handleHeaderDoubleClick = useCallback(
    (e: ReactMouseEvent<HTMLElement>) => {
      const target = e.target as HTMLElement | null;
      if (target?.closest('button, a, input, select, textarea, [data-no-drag="true"]')) {
        return;
      }
      if (isStandalone) {
        return;
      }
      floatingHeaderDoubleClick?.(e);
    },
    [floatingHeaderDoubleClick, isStandalone]
  );

  const [recordingShortcutTarget, setRecordingShortcutTarget] =
    useState<NotchQuickActionId | null>(null);
  const [cameraShortcutLivePreview, setCameraShortcutLivePreview] = useState<string | null>(null);

  useEffect(() => {
    if (open && initialTab) {
      setActiveTab(initialTab);
    }
    if (!open) {
      setRecordingShortcutTarget(null);
      setCameraShortcutLivePreview(null);
    }
  }, [open, initialTab]);

  useEffect(() => {
    if (!open || !isActive || !recordingShortcutTarget) return;

    const onCaptureKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();

      if (e.key === 'Escape') {
        setRecordingShortcutTarget(null);
        setCameraShortcutLivePreview(null);
        return;
      }

      const captured = captureCameraVoiceShortcutFromEvent(e);
      if (captured) {
        if (recordingShortcutTarget === 'camera_voice') {
          onChangeCameraVoiceShortcutKey(captured);
          onChangeQuickActionShortcut?.('camera_voice', captured);
        } else {
          onChangeQuickActionShortcut?.(recordingShortcutTarget, captured);
        }
        setRecordingShortcutTarget(null);
        setCameraShortcutLivePreview(null);
        return;
      }

      setCameraShortcutLivePreview(formatLiveModifierPreview(e));
    };

    const onCaptureKeyUp = (e: KeyboardEvent) => {
      setCameraShortcutLivePreview(formatLiveModifierPreview(e));
    };

    window.addEventListener('keydown', onCaptureKeyDown, { capture: true });
    window.addEventListener('keyup', onCaptureKeyUp, { capture: true });
    return () => {
      window.removeEventListener('keydown', onCaptureKeyDown, { capture: true });
      window.removeEventListener('keyup', onCaptureKeyUp, { capture: true });
    };
  }, [
    open,
    isActive,
    recordingShortcutTarget,
    onChangeCameraVoiceShortcutKey,
    onChangeQuickActionShortcut,
  ]);

  useEffect(() => {
    if (!open || !isActive) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (recordingShortcutTarget !== null) return;
      if (e.key === 'Escape') {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, isActive, onClose, recordingShortcutTarget]);

  const currentNav = useMemo(
    () => NAV_ITEMS.find((item) => item.id === activeTab) ?? NAV_ITEMS[0],
    [activeTab]
  );
  const activeMonitor = useMemo(
    () => monitors.find((m) => m.id === activeMonitorId) ?? monitors[0],
    [monitors, activeMonitorId]
  );

  const handleSelectTab = useCallback((tab: SettingsTabId) => {
    setActiveTab(tab);
    if (scrollBodyRef.current) {
      scrollBodyRef.current.scrollTop = 0;
    }
  }, []);

  const handleBodyScroll = useCallback(() => {
    scrollingRef.current = true;
    if (scrollIdleTimerRef.current !== null) {
      window.clearTimeout(scrollIdleTimerRef.current);
    }
    scrollIdleTimerRef.current = window.setTimeout(() => {
      scrollingRef.current = false;
      scrollIdleTimerRef.current = null;
    }, 110);
  }, []);

  const handlePointerMove = useCallback(
    (e: ReactPointerEvent<HTMLDivElement>) => {
      if (settingsGlowLevel <= 0.005) return;
      const b = windowBoundsRef.current;
      if (b.width < 1 || b.height < 1) return;
      const originX = isStandalone ? 0 : b.left;
      const originY = isStandalone ? 0 : b.top;
      pointerRef.current.u = Math.max(0, Math.min(1, (e.clientX - originX) / b.width));
      pointerRef.current.v = Math.max(0, Math.min(1, 1 - (e.clientY - originY) / b.height));
      pointerRef.current.active = true;
    },
    [isStandalone, settingsGlowLevel]
  );

  const handlePointerLeave = useCallback(() => {
    pointerRef.current.active = false;
  }, []);

  const silentFocusActive = props.sideFocusMode === 'silent' || props.sideFocusMode === 'sleep';

  const panelInner = (
    <>
      <SettingsAmbientCanvas
        targetPalette={targetPalette}
        intensity={settingsGlowLevel}
        refraction={spring.refraction}
        chromaticIntensity={spring.chromaticIntensity}
        reducedMotion={prefersReducedMotion}
        pointerRef={pointerRef}
        active={isActive}
        scrollingRef={scrollingRef}
        isPlaying={isPlaying}
        musicEmpty={musicEmpty}
        trackBpm={currentTrack.bpm}
        trackGroove={currentTrack.groove}
        musicBeatSync={musicBeatSync}
      />

      <SettingsSidebar
        activeTab={activeTab}
        isStandalone={isStandalone}
        sfxEnabled={props.sfxConfig.enabled}
        sfxVolume={props.sfxConfig.volume}
        onSelectTab={handleSelectTab}
        onHeaderPointerDown={floatingHeaderPointerDown}
        onHeaderPointerMove={floatingHeaderPointerMove}
        onHeaderPointerEnd={floatingHeaderPointerEnd}
        onHeaderDoubleClick={handleHeaderDoubleClick}
        onClose={onClose}
      />

      <div className="relative z-10 flex min-h-0 min-w-0 flex-1 flex-col bg-[#090B10]/86">
        <header
          data-testid="settings-drag-handle-main"
          data-tauri-drag-region={isStandalone ? '' : undefined}
          onPointerDown={floatingHeaderPointerDown}
          onPointerMove={floatingHeaderPointerMove}
          onPointerUp={floatingHeaderPointerEnd}
          onPointerCancel={floatingHeaderPointerEnd}
          onDoubleClick={handleHeaderDoubleClick}
          title={
            isStandalone
              ? t('settingsSidebar.dragMoveHint')
              : t('settingsSidebar.dragMoveCenterHint')
          }
          className="flex cursor-grab items-start justify-between gap-4 border-b border-white/[0.07] px-8 py-5.5 select-none active:cursor-grabbing"
        >
          <div
            className={`flex min-w-0 flex-1 flex-col gap-1 ${
              isStandalone ? 'pointer-events-none' : ''
            }`}
          >
            <h3 className="text-[17px] font-semibold tracking-[-0.015em] text-white">
              {t(currentNav.labelKey)}
            </h3>
            <p className="truncate text-[12.5px] text-zinc-400">{t(currentNav.subtitleKey)}</p>
          </div>
          <div className="hidden shrink-0 items-center gap-1 sm:flex">
            {isStandalone && onMinimizeWindow && (
              <button
                type="button"
                onClick={onMinimizeWindow}
                aria-label={t('settingsSidebar.minimizeAria')}
                className="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
              >
                <Minus className="h-4 w-4" />
              </button>
            )}
            <button
              type="button"
              onClick={onClose}
              aria-label={t('settingsSidebar.closeAria')}
              className="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-400 transition-colors hover:bg-white/[0.08] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </header>

        <div
          ref={scrollBodyRef}
          onScroll={handleBodyScroll}
          style={{ contain: 'layout style paint' }}
          className="clean-scroll flex-1 px-7 py-7 sm:px-10 sm:py-8"
        >
          <Suspense fallback={<div className="min-h-[360px]" aria-busy="true" />}>
            <div data-testid={`settings-panel-${activeTab}`} className="flex flex-col gap-10">
              {activeTab === 'general' && (
                <GeneralTab
                  isNativeDesktopHost={props.isNativeDesktopHost}
                  language={props.language}
                  backdrop={props.backdrop}
                  showGrid={props.showGrid}
                  autostartEnabled={props.autostartEnabled}
                  autostartBusy={props.autostartBusy}
                  cameraDevices={props.cameraDevices}
                  selectedCameraDeviceId={props.selectedCameraDeviceId}
                  refreshingDevices={props.refreshingDevices}
                  onSelectLanguage={props.onSelectLanguage}
                  onSelectBackdrop={props.onSelectBackdrop}
                  onToggleGrid={props.onToggleGrid}
                  onToggleAutostart={props.onToggleAutostart}
                  onResetPreferences={props.onResetPreferences}
                  onRefreshMediaDevices={props.onRefreshMediaDevices}
                  onSelectCameraDevice={props.onSelectCameraDevice}
                  onTestCameraPreview={props.onTestCameraPreview}
                />
              )}

              {activeTab === 'security' && (
                <SecurityTab
                  faceIdHelloEnabled={props.faceIdHelloEnabled}
                  faceIdHelloConfig={props.faceIdHelloConfig}
                  vaultRequireWindowsHello={props.vaultRequireWindowsHello}
                  helloCapability={props.helloCapability}
                  helloUnlocked={props.helloUnlocked}
                  helloVerifying={props.helloVerifying}
                  onToggleFaceIdHelloEnabled={props.onToggleFaceIdHelloEnabled}
                  onChangeFaceIdHelloConfig={props.onChangeFaceIdHelloConfig}
                  onToggleVaultRequireWindowsHello={props.onToggleVaultRequireWindowsHello}
                  onTestWindowsHello={props.onTestWindowsHello}
                  onLockWindowsHello={props.onLockWindowsHello}
                />
              )}

              {activeTab === 'top' && (
                <TopTab
                  isNativeDesktopHost={props.isNativeDesktopHost}
                  monitors={monitors}
                  activeMonitorId={activeMonitorId}
                  hasExtendedScreen={hasExtendedScreen}
                  collapsedBaseSize={props.collapsedBaseSize}
                  expandedBaseSize={props.expandedBaseSize}
                  view={props.view}
                  hiddenCarouselModules={props.hiddenCarouselModules}
                  shellStyle={props.shellStyle}
                  notchScale={props.notchScale}
                  floatingDockVisibility={props.floatingDockVisibility}
                  miniNotchIdleMode={props.miniNotchIdleMode}
                  stayAwake={props.stayAwake}
                  autoOpenOnAlert={props.autoOpenOnAlert}
                  forceHover={props.forceHover}
                  onSelectMonitor={props.onSelectMonitor}
                  onRefreshMonitors={props.onRefreshMonitors}
                  onSelectNotchScale={props.onSelectNotchScale}
                  onChangeMonitorCount={props.onChangeMonitorCount}
                  onSelectShellStyle={props.onSelectShellStyle}
                  onSelectFloatingDockVisibility={props.onSelectFloatingDockVisibility}
                  onSelectMiniNotchIdleMode={props.onSelectMiniNotchIdleMode}
                  onToggleStayAwake={props.onToggleStayAwake}
                  onToggleAutoOpenOnAlert={props.onToggleAutoOpenOnAlert}
                  onToggleHover={props.onToggleHover}
                  onSelectView={props.onSelectView}
                  onToggleCarouselModule={props.onToggleCarouselModule}
                />
              )}

              {activeTab === 'side' && (
                <SideTab
                  isNativeDesktopHost={props.isNativeDesktopHost}
                  sideEnabled={props.sideEnabled}
                  sideEdge={props.sideEdge}
                  sideMode={props.sideMode}
                  sideHudChannel={props.sideHudChannel}
                  sideVolume={props.sideVolume}
                  sideBrightness={props.sideBrightness}
                  sideFocusMode={props.sideFocusMode}
                  brightnessMonitors={props.brightnessMonitors}
                  brightnessTargetIds={props.brightnessTargetIds}
                  refreshingBrightnessMonitors={props.refreshingBrightnessMonitors}
                  onToggleSideEnabled={props.onToggleSideEnabled}
                  onSelectSideEdge={props.onSelectSideEdge}
                  onSelectSideMode={props.onSelectSideMode}
                  onSwitchSideHudChannel={props.onSwitchSideHudChannel}
                  onChangeSideVolume={props.onChangeSideVolume}
                  onChangeSideBrightness={props.onChangeSideBrightness}
                  onSelectSideFocusMode={props.onSelectSideFocusMode}
                  onRefreshBrightnessMonitors={props.onRefreshBrightnessMonitors}
                  onSelectBrightnessTargetMode={props.onSelectBrightnessTargetMode}
                  onToggleBrightnessMonitor={props.onToggleBrightnessMonitor}
                />
              )}

              {activeTab === 'appearance' && (
                <AppearanceTab
                  isNativeDesktopHost={props.isNativeDesktopHost}
                  backdrop={props.backdrop}
                  wallpaperPresetId={props.wallpaperPresetId}
                  customWallpaper={props.customWallpaper}
                  notchSurfaceOpacity={props.notchSurfaceOpacity}
                  effectiveNotchOpacity={props.effectiveNotchOpacity}
                  contrastCompensationApplied={props.contrastCompensationApplied}
                  wallpaperHarmonyMode={props.wallpaperHarmonyMode}
                  wallpaperAdaptiveProfile={props.wallpaperAdaptiveProfile}
                  activeHarmonyHex={props.activeHarmonyHex}
                  wallpaperUploadError={props.wallpaperUploadError}
                  windowsWallpaperPath={props.windowsWallpaperPath}
                  syncingWindowsWallpaper={props.syncingWindowsWallpaper}
                  applyingWindowsWallpaper={props.applyingWindowsWallpaper}
                  engineMode={props.engineMode}
                  auroraPreset={props.auroraPreset}
                  customAuroraHex={props.customAuroraHex}
                  spring={spring}
                  settingsGlowLevel={settingsGlowLevel}
                  currentTrack={currentTrack}
                  isPlaying={isPlaying}
                  musicEmpty={musicEmpty}
                  musicBeatSync={musicBeatSync}
                  highFrequencyMode={props.highFrequencyMode}
                  onSelectWallpaperPreset={props.onSelectWallpaperPreset}
                  onSelectWallpaperHarmonyMode={props.onSelectWallpaperHarmonyMode}
                  onUploadWallpaperFile={props.onUploadWallpaperFile}
                  onClearCustomWallpaper={props.onClearCustomWallpaper}
                  onChangeNotchSurfaceOpacity={props.onChangeNotchSurfaceOpacity}
                  onSyncFromWindowsWallpaper={props.onSyncFromWindowsWallpaper}
                  onApplyWallpaperToWindows={props.onApplyWallpaperToWindows}
                  onSelectEngine={props.onSelectEngine}
                  onSelectAuroraPreset={props.onSelectAuroraPreset}
                  onCustomHexChange={props.onCustomHexChange}
                  onSpringChange={props.onSpringChange}
                  onResetSpring={props.onResetSpring}
                  onChangeSettingsGlowLevel={props.onChangeSettingsGlowLevel}
                  onToggleMusicBeatSync={props.onToggleMusicBeatSync}
                  onToggleHighFrequencyMode={props.onToggleHighFrequencyMode}
                  onTogglePlay={props.onTogglePlay}
                  onTriggerPulse={props.onTriggerPulse}
                />
              )}

              {activeTab === 'eyes' && (
                <EyesTab
                  backdrop={props.backdrop}
                  wallpaperPresetId={props.wallpaperPresetId}
                  customWallpaper={props.customWallpaper}
                  wallpaperDimming={props.wallpaperDimming}
                  targetPalette={props.targetPalette}
                  eyeConfig={props.eyeConfig}
                  eyePreviewRequest={props.eyePreviewRequest}
                  silentFocusActive={silentFocusActive}
                  shellStyle={props.shellStyle}
                  onChangeEyeConfig={props.onChangeEyeConfig}
                  onToggleEyeGesture={props.onToggleEyeGesture}
                  onPreviewEyeGesture={props.onPreviewEyeGesture}
                  onResetEyeConfig={props.onResetEyeConfig}
                />
              )}

              {activeTab === 'audio' && (
                <AudioSfxTab
                  micDevices={props.micDevices}
                  selectedMicDeviceId={props.selectedMicDeviceId}
                  refreshingDevices={props.refreshingDevices}
                  micActive={props.micActive}
                  isPlaybackActive={isPlaying}
                  audioInputDsp={props.audioInputDsp}
                  dictationAudioTuning={props.dictationAudioTuning}
                  readMicRmsRef={props.readMicRmsRef}
                  sfxConfig={props.sfxConfig}
                  silentFocusActive={silentFocusActive}
                  onSelectMicDevice={props.onSelectMicDevice}
                  onRefreshMediaDevices={props.onRefreshMediaDevices}
                  onToggleMic={props.onToggleMic}
                  onEnsureMicActive={props.onEnsureMicActive}
                  onChangeAudioInputDsp={props.onChangeAudioInputDsp}
                  onChangeDictationAudioTuning={props.onChangeDictationAudioTuning}
                  onResetDictationAudioTuning={props.onResetDictationAudioTuning}
                  onChangeSfxConfig={props.onChangeSfxConfig}
                  onToggleSfxCategory={props.onToggleSfxCategory}
                  onPreviewSfx={props.onPreviewSfx}
                  onResetSfxConfig={props.onResetSfxConfig}
                />
              )}

              {activeTab === 'dictation' && (
                <DictationTab
                  dictationPlacement={props.dictationPlacement}
                  sideEdge={props.sideEdge}
                  sideDictationScale={props.sideDictationScale}
                  dictAgentMode={props.dictAgentMode}
                  dictationAutoInject={props.dictationAutoInject}
                  dictationKeepClipboardBackup={props.dictationKeepClipboardBackup}
                  dictationShortcutLabel={props.dictationShortcutLabel}
                  dictationBusy={props.dictationBusy}
                  dictationResult={props.dictationResult}
                  dictationError={props.dictationError}
                  backdrop={props.backdrop}
                  wallpaperPresetId={props.wallpaperPresetId}
                  customWallpaper={props.customWallpaper}
                  wallpaperDimming={props.wallpaperDimming}
                  shellStyle={props.shellStyle}
                  onSelectDictationPlacement={props.onSelectDictationPlacement}
                  onSelectSideDictationScale={props.onSelectSideDictationScale}
                  onSelectDictAgentMode={props.onSelectDictAgentMode}
                  onToggleDictationAutoInject={props.onToggleDictationAutoInject}
                  onToggleDictationKeepClipboardBackup={props.onToggleDictationKeepClipboardBackup}
                  onTestDictation={props.onTestDictation}
                  onUploadDictationAudio={props.onUploadDictationAudio}
                  onCopyDictationText={props.onCopyDictationText}
                  onUndoDictationPaste={props.onUndoDictationPaste}
                />
              )}

              {activeTab === 'shortcuts' && (
                <ShortcutsRingTab
                  cameraVoiceShortcutKey={cameraVoiceShortcutKey}
                  cameraVoiceListening={props.cameraVoiceListening}
                  quickActionShortcuts={props.quickActionShortcuts}
                  recordingShortcutTarget={recordingShortcutTarget}
                  cameraShortcutLivePreview={cameraShortcutLivePreview}
                  onSetRecordingShortcutTarget={setRecordingShortcutTarget}
                  onSetCameraShortcutLivePreview={setCameraShortcutLivePreview}
                  onChangeCameraVoiceShortcutKey={onChangeCameraVoiceShortcutKey}
                  onTriggerCameraVoiceCommand={props.onTriggerCameraVoiceCommand}
                  onChangeQuickActionShortcut={onChangeQuickActionShortcut}
                  onResetQuickActionShortcuts={props.onResetQuickActionShortcuts}
                  onExecuteQuickAction={props.onExecuteQuickAction}
                />
              )}

              {activeTab === 'connections' && (
                <ConnectionsTab
                  askAiProfile={props.askAiProfile}
                  vaultRequireWindowsHello={props.vaultRequireWindowsHello}
                  androidBridge={props.androidBridge}
                  mcpConfig={props.mcpConfig}
                  auditEntries={props.connectionAudit}
                  onSelectAskAiProfile={props.onSelectAskAiProfile}
                  onChangeAndroidBridge={props.onChangeAndroidBridge}
                  onToggleAndroidCapability={props.onToggleAndroidCapability}
                  onRevokeAndroidDevice={props.onRevokeAndroidDevice}
                  onChangeMcpConfig={props.onChangeMcpConfig}
                  onToggleMcpPermission={props.onToggleMcpPermission}
                  onApplyMcpPermissionPreset={props.onApplyMcpPermissionPreset}
                  onToggleMcpClientConnected={props.onToggleMcpClientConnected}
                  onRecordAndroidAudit={props.onRecordAndroidAudit}
                  onClearConnectionAudit={props.onClearConnectionAudit}
                />
              )}

              {activeTab === 'about' && (
                <AboutTab
                  activeMonitor={activeMonitor}
                  notchScale={props.notchScale}
                  shellStyle={props.shellStyle}
                  sideEnabled={props.sideEnabled}
                  sideEdge={props.sideEdge}
                />
              )}
            </div>
          </Suspense>
        </div>
      </div>
    </>
  );

  if (isStandalone) {
    return (
      <div
        ref={windowRef}
        role="dialog"
        aria-modal="false"
        aria-labelledby="settings-window-title"
        data-testid="settings-window"
        onPointerMove={handlePointerMove}
        onPointerLeave={handlePointerLeave}
        className="relative flex h-screen w-screen flex-col overflow-hidden border border-white/[0.08] bg-[#06070A] text-zinc-100 sm:flex-row"
      >
        {panelInner}
      </div>
    );
  }

  return (
    <div
      data-testid="settings-window"
      onPointerMove={handlePointerMove}
      onPointerLeave={handlePointerLeave}
      className="relative flex h-full w-full flex-col overflow-hidden rounded-[22px] sm:flex-row"
    >
      {panelInner}
    </div>
  );
}
