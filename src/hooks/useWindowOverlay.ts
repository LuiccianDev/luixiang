import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type Dispatch,
  type MutableRefObject,
  type SetStateAction,
} from 'react';
import { VIEW_CONFIG } from '../config/data';
import type {
  FloatingDockVisibility,
  ModuleId,
  MonitorProfile,
  NotchScaleFactor,
  ShellStyle,
  SideDictationPhase,
  SideNotchEdge,
  ViewId,
} from '../config/types';
import type { PointerPositionState } from '../components/MiniNotch';
import type { SettingsTabId } from '../components/settings/types';
import {
  buildHitRegionSignature,
  collectInteractiveHitRects,
  extractTopNotchHitRects,
  listenNativeEvent,
  nativeListDisplayMonitors,
  nativeSetCompactIdleStrip,
  nativeSetDisplayMonitor,
  nativeSetHitRegions,
  nativeSetWindowFocusable,
  type MonitorChangedEvent,
  type NativeCursorPos,
  type NativeHoverEvent,
  type NativeMonitorInfo,
} from '../engine/nativeIpc';
import {
  buildDefaultMonitorProfiles,
  buildThirdMonitorProfile,
  formatNotchScalePercent,
  mergeNativeMonitorsWithProfiles,
  resolveActiveMonitorIdFromIndex,
} from '../engine/scale';
import {
  doesKeyEventMatchCameraShortcut,
  findMatchingQuickActionShortcut,
  type NotchQuickActionId,
} from '../engine/shortcuts';
import { formatLocalizedNativeError, translate, type AppLanguage } from '../i18n';

const STORAGE_DISPLAYS_KEY = 'luixiang_studio_displays_v1';

export const NATIVE_HOVER_COLLAPSE_DELAY_MS = 160;

export function shouldIgnoreStaleDomEnter(params: {
  nativeDesktop: boolean;
  fullCapture: boolean;
  nativeTopHovered: boolean;
}): boolean {
  return params.nativeDesktop && !params.fullCapture && !params.nativeTopHovered;
}

export interface OverlayHoverCleanupState {
  isHovering: boolean;
  isDockZoneHovered: boolean;
  isDockDirectHovered: boolean;
  isDockPopoverOpen: boolean;
  alertPeekActive: boolean;
}

export function resolveAtomicLeaveCleanup(
  source: 'dom' | 'native',
  currentAlertPeekActive: boolean
): OverlayHoverCleanupState {
  return {
    isHovering: false,
    isDockZoneHovered: false,
    isDockDirectHovered: false,
    isDockPopoverOpen: false,
    alertPeekActive: source === 'native' ? false : currentAlertPeekActive,
  };
}

export function shouldAutoStayExpandedForView(view: ViewId): boolean {
  return view === 'camera' || view === 'agents' || view.startsWith('dict_');
}

export function resolveCameraExitTarget(lastModule: ViewId): ViewId {
  return lastModule === 'camera' ? 'home' : lastModule;
}

export function shouldOverlayBeFocusable(params: {
  nativeDesktop: boolean;
  settingsModalOpen: boolean;
  clipboardOpen: boolean;
  isFocusLocked: boolean;
  isExpanded: boolean;
  view: ViewId;
}): boolean {
  return (
    (!params.nativeDesktop && params.settingsModalOpen) ||
    params.clipboardOpen ||
    params.isFocusLocked ||
    (params.isExpanded &&
      (params.view === 'ai' || params.view === 'todo' || params.view === 'camera'))
  );
}

export function readBrowserScreenSize(): { width: number; height: number; isExtended: boolean } {
  if (typeof window === 'undefined' || !window.screen) {
    return { width: 2560, height: 1440, isExtended: false };
  }
  const scr = window.screen as Screen & { isExtended?: boolean };
  return {
    width: scr.width || 2560,
    height: scr.height || 1440,
    isExtended: Boolean(scr.isExtended),
  };
}

function loadInitialDisplays(fallbackShellStyle: ShellStyle): {
  monitors: MonitorProfile[];
  activeMonitorId: string;
} {
  const { width, height } = readBrowserScreenSize();
  const defaults = buildDefaultMonitorProfiles(width, height, fallbackShellStyle);
  try {
    const raw = localStorage.getItem(STORAGE_DISPLAYS_KEY);
    if (!raw) return { monitors: defaults, activeMonitorId: defaults[0].id };
    const parsed = JSON.parse(raw);
    if (!parsed || !Array.isArray(parsed.monitors) || parsed.monitors.length === 0) {
      return { monitors: defaults, activeMonitorId: defaults[0].id };
    }
    const sanitized: MonitorProfile[] = parsed.monitors
      .slice(0, 3)
      .map((item: Partial<MonitorProfile>, idx: number) => {
        const isPrimary = idx === 0;
        const fallbackItem =
          idx === 0
            ? defaults[0]
            : idx === 1
              ? defaults[1]
              : buildThirdMonitorProfile(fallbackShellStyle);
        return {
          id: typeof item.id === 'string' && item.id ? item.id : fallbackItem.id,
          name: typeof item.name === 'string' && item.name ? item.name : fallbackItem.name,
          roleLabel:
            typeof item.roleLabel === 'string' && item.roleLabel
              ? item.roleLabel
              : fallbackItem.roleLabel,
          resolutionLabel: isPrimary
            ? defaults[0].resolutionLabel
            : typeof item.resolutionLabel === 'string' && item.resolutionLabel
              ? item.resolutionLabel
              : fallbackItem.resolutionLabel,
          isPrimary,
          scale:
            item.scale === 1 ||
            item.scale === 1.05 ||
            item.scale === 1.1 ||
            item.scale === 1.15 ||
            item.scale === 1.2
              ? item.scale
              : fallbackItem.scale,
          shellStyle: item.shellStyle === 'island' ? 'island' : 'notch',
        };
      });
    const activeId =
      typeof parsed.activeMonitorId === 'string' &&
      sanitized.some((m) => m.id === parsed.activeMonitorId)
        ? parsed.activeMonitorId
        : sanitized[0].id;
    return { monitors: sanitized, activeMonitorId: activeId };
  } catch {
    return { monitors: defaults, activeMonitorId: defaults[0].id };
  }
}

export interface UseWindowOverlayParams {
  nativeDesktop: boolean;
  language?: AppLanguage;
  prefersReducedMotion: boolean;
  initialShellStyle: ShellStyle;
  view: ViewId;
  lastModule: ViewId;
  visibleModules: ModuleId[];
  selectView: (v: ViewId) => void;
  stepModule: (dir: -1 | 1) => void;
  sideEnabled: boolean;
  sideEdge: SideNotchEdge;
  floatingDockVisibility: FloatingDockVisibility;
  toastMsg: string | null;
  clipboardOpen: boolean;
  setClipboardOpen: Dispatch<SetStateAction<boolean>>;
  settingsModalOpen: boolean;
  settingsDragging: boolean;
  openSettingsSurface: (tab?: SettingsTabId, options?: { triggerCalibration?: boolean }) => void;
  closeSettingsSurface: () => void;
  isPlaying: boolean;
  toggleMediaPlay: (clearEmpty?: boolean) => void;
  dictationRecording: boolean;
  dictationBusy: boolean;
  sideDictPhase: SideDictationPhase;
  askAiDictationActive?: boolean;
  onCancelAskAiDictation?: () => void;
  cameraVoiceShortcutKey: string;
  quickActionShortcuts: Record<NotchQuickActionId, string>;
  triggerCameraVoiceCommand: () => void;
  handleTogglePushToTalkDictation: () => void;
  cancelActiveDictation: () => void;
  isExpandedRef: MutableRefObject<boolean>;
  isShellTransitioningRef: MutableRefObject<boolean>;
  showToast: (msg: string) => void;
  onPulse: () => void;
}

export function useWindowOverlay({
  nativeDesktop,
  language = 'es',
  prefersReducedMotion,
  initialShellStyle,
  view,
  lastModule,
  visibleModules,
  selectView,
  stepModule,
  sideEnabled,
  sideEdge,
  floatingDockVisibility,
  toastMsg,
  clipboardOpen,
  setClipboardOpen,
  settingsModalOpen,
  settingsDragging,
  openSettingsSurface,
  closeSettingsSurface,
  isPlaying,
  toggleMediaPlay,
  dictationRecording,
  dictationBusy,
  sideDictPhase,
  askAiDictationActive = false,
  onCancelAskAiDictation,
  cameraVoiceShortcutKey,
  quickActionShortcuts,
  triggerCameraVoiceCommand,
  handleTogglePushToTalkDictation,
  cancelActiveDictation,
  isExpandedRef,
  isShellTransitioningRef,
  showToast,
  onPulse,
}: UseWindowOverlayParams) {
  const languageRef = useRef<AppLanguage>(language);
  languageRef.current = language;
  /* Inspector & Hover Auto-Collapse State */
  const [showGrid, setShowGrid] = useState(false);
  const [forceHover, setForceHover] = useState(false);
  const [isHovering, setIsHovering] = useState(false);
  const [isExpandSettled, setIsExpandSettled] = useState(false);
  const [isShellTransitioning, setIsShellTransitioning] = useState(false);
  isShellTransitioningRef.current = isShellTransitioning;
  const [isDockZoneHovered, setIsDockZoneHovered] = useState(false);
  const [isDockDirectHovered, setIsDockDirectHovered] = useState(false);
  const [isDockPopoverOpen, setIsDockPopoverOpen] = useState(false);
  const [isPinned, setIsPinned] = useState(false);
  const [isFocusLocked, setIsFocusLocked] = useState(false);
  const [alertPeekActive, setAlertPeekActive] = useState(false);
  const collapseTimerRef = useRef<number | null>(null);
  const dockLeaveTimerRef = useRef<number | null>(null);
  const expandSettleTimerRef = useRef<number | null>(null);
  const shellTransitionTimerRef = useRef<number | null>(null);
  const compactStripTimerRef = useRef<number | null>(null);
  const alertPeekTimerRef = useRef<number | null>(null);
  const nativeTopHoveredRef = useRef(false);
  const nativeLeavePendingRef = useRef(false);
  const enterSuppressionUntilRef = useRef(0);
  const viewRef = useRef(view);
  viewRef.current = view;
  const lastModuleRef = useRef(lastModule);
  lastModuleRef.current = lastModule;
  const selectViewRef = useRef(selectView);
  selectViewRef.current = selectView;
  const isHoveringRef = useRef(isHovering);
  isHoveringRef.current = isHovering;
  const isPinnedRef = useRef(isPinned);
  isPinnedRef.current = isPinned;

  const [viewportW, setViewportW] = useState(() =>
    typeof window !== 'undefined' ? window.innerWidth : 1440
  );
  const [viewportH, setViewportH] = useState(() =>
    typeof window !== 'undefined' ? window.innerHeight : 900
  );
  const isFullHeightViewport = !nativeDesktop || viewportH >= 300;
  const pointerPosRef = useRef<PointerPositionState>({
    x: 0,
    y: 0,
    active: false,
  });
  const lastUserActivityMsRef = useRef<number>(Date.now());

  const initialDisplays = useMemo(
    () => loadInitialDisplays(initialShellStyle),
    [initialShellStyle]
  );
  const [monitors, setMonitors] = useState<MonitorProfile[]>(initialDisplays.monitors);
  const [activeMonitorId, setActiveMonitorId] = useState<string>(initialDisplays.activeMonitorId);
  const activeMonitorIdRef = useRef(activeMonitorId);
  activeMonitorIdRef.current = activeMonitorId;
  const [hasExtendedScreen] = useState(() => readBrowserScreenSize().isExtended);
  const activeMonitor = useMemo(
    () => monitors.find((m) => m.id === activeMonitorId) ?? monitors[0],
    [monitors, activeMonitorId]
  );
  const shellStyle = activeMonitor.shellStyle;
  const activeNotchScale = activeMonitor.scale;
  const setShellStyle = useCallback((nextStyle: ShellStyle) => {
    setMonitors((prev) => prev.map((m) => ({ ...m, shellStyle: nextStyle })));
  }, []);

  const lastHitSigRef = useRef('');
  const lastFocusableRef = useRef<boolean | null>(null);
  const lastCompactIdleStripRef = useRef<boolean | null>(null);
  const prevSettingsModalOpenRef = useRef(settingsModalOpen);
  const cameraFocusTimerRef = useRef<number | null>(null);

  /* Persist monitor display profiles */
  useEffect(() => {
    try {
      localStorage.setItem(
        STORAGE_DISPLAYS_KEY,
        JSON.stringify({
          activeMonitorId,
          monitors,
        })
      );
    } catch {
      // ignore
    }
  }, [activeMonitorId, monitors]);

  /* Track window dimensions for safe notch clamping + passive pointer & activity timestamps */
  useEffect(() => {
    const onResize = () => {
      setViewportW(window.innerWidth);
      setViewportH(window.innerHeight);
    };
    const onPointerMove = (e: PointerEvent) => {
      pointerPosRef.current.x = e.clientX;
      pointerPosRef.current.y = e.clientY;
      pointerPosRef.current.active = true;
      lastUserActivityMsRef.current = Date.now();
    };
    const onUserActivity = () => {
      lastUserActivityMsRef.current = Date.now();
    };
    const onPointerReset = () => {
      pointerPosRef.current.active = false;
    };
    window.addEventListener('resize', onResize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    window.addEventListener('pointerdown', onUserActivity, { passive: true });
    window.addEventListener('keydown', onUserActivity, { passive: true });
    // In native desktop mode, click-through causes constant blur/mouseleave events;
    // keep gaze tracking fed by `notch:native_cursor` without resetting pointerPosRef.active.
    if (!nativeDesktop) {
      window.addEventListener('blur', onPointerReset);
      document.addEventListener('mouseleave', onPointerReset);
    }
    return () => {
      window.removeEventListener('resize', onResize);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerdown', onUserActivity);
      window.removeEventListener('keydown', onUserActivity);
      if (!nativeDesktop) {
        window.removeEventListener('blur', onPointerReset);
        document.removeEventListener('mouseleave', onPointerReset);
      }
    };
  }, [nativeDesktop]);

  /* Clean up overlay timers on unmount */
  useEffect(() => {
    return () => {
      if (collapseTimerRef.current) window.clearTimeout(collapseTimerRef.current);
      if (dockLeaveTimerRef.current) window.clearTimeout(dockLeaveTimerRef.current);
      if (expandSettleTimerRef.current) window.clearTimeout(expandSettleTimerRef.current);
      if (shellTransitionTimerRef.current) window.clearTimeout(shellTransitionTimerRef.current);
      if (compactStripTimerRef.current !== null) {
        window.clearTimeout(compactStripTimerRef.current);
      }
      if (alertPeekTimerRef.current !== null) {
        window.clearTimeout(alertPeekTimerRef.current);
      }
    };
  }, []);

  const cancelAlertPeek = useCallback(() => {
    if (alertPeekTimerRef.current !== null) {
      window.clearTimeout(alertPeekTimerRef.current);
      alertPeekTimerRef.current = null;
    }
    setAlertPeekActive(false);
  }, []);

  const clearDockLeaveTimer = useCallback(() => {
    if (dockLeaveTimerRef.current !== null) {
      window.clearTimeout(dockLeaveTimerRef.current);
      dockLeaveTimerRef.current = null;
    }
  }, []);

  const suppressHoverAndCollapse = useCallback(
    (suppressionMs = 420) => {
      enterSuppressionUntilRef.current = Date.now() + suppressionMs;
      nativeTopHoveredRef.current = false;
      nativeLeavePendingRef.current = false;
      if (collapseTimerRef.current !== null) {
        window.clearTimeout(collapseTimerRef.current);
        collapseTimerRef.current = null;
      }
      clearDockLeaveTimer();
      cancelAlertPeek();
      setIsHovering(false);
      setIsPinned(false);
      setIsDockZoneHovered(false);
      setIsDockDirectHovered(false);
      setIsDockPopoverOpen(false);
      if (typeof window !== 'undefined') {
        window.requestAnimationFrame(() => {
          window.dispatchEvent(new Event('notch:hit-regions-dirty'));
        });
      }
    },
    [cancelAlertPeek, clearDockLeaveTimer]
  );

  const triggerAlertPeek = useCallback((durationMs = 4500) => {
    if (alertPeekTimerRef.current !== null) {
      window.clearTimeout(alertPeekTimerRef.current);
    }
    setAlertPeekActive(true);
    alertPeekTimerRef.current = window.setTimeout(() => {
      alertPeekTimerRef.current = null;
      setAlertPeekActive(false);
      if (!isHoveringRef.current && !isPinnedRef.current && viewRef.current === 'notif') {
        selectViewRef.current(lastModuleRef.current);
      }
    }, durationMs);
  }, []);

  const executeQuickAction = useCallback(
    (actionId: NotchQuickActionId) => {
      switch (actionId) {
        case 'camera_voice':
          triggerCameraVoiceCommand();
          return;
        case 'open_camera':
          selectView('camera');
          showToast(translate(languageRef.current, 'toast.overlayCameraOpened'));
          return;
        case 'toggle_expand':
          setIsPinned((prev) => {
            const next = !prev;
            showToast(
              translate(
                languageRef.current,
                next ? 'toast.overlayPinned' : 'toast.overlayUnpinned'
              )
            );
            return next;
          });
          return;
        case 'play_pause': {
          const nextPlaying = !isPlaying;
          toggleMediaPlay(true);
          showToast(
            translate(
              languageRef.current,
              nextPlaying ? 'toast.overlayMusicPlaying' : 'toast.overlayMusicPaused'
            )
          );
          return;
        }
        case 'start_dictation':
          handleTogglePushToTalkDictation();
          return;
        case 'toggle_clipboard':
          setClipboardOpen((open) => !open);
          return;
      }
    },
    [
      handleTogglePushToTalkDictation,
      isPlaying,
      selectView,
      setClipboardOpen,
      showToast,
      toggleMediaPlay,
      triggerCameraVoiceCommand,
    ]
  );
  const executeQuickActionRef = useRef(executeQuickAction);
  executeQuickActionRef.current = executeQuickAction;

  /* Keyboard shortcuts */
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (document.activeElement?.getAttribute('data-recording-shortcut') === 'true') {
        return;
      }

      if (e.key === 'Escape') {
        if (clipboardOpen) {
          setClipboardOpen(false);
          return;
        }
        if (settingsModalOpen) {
          closeSettingsSurface();
          return;
        }
        if (askAiDictationActive) {
          onCancelAskAiDictation?.();
          return;
        }
        if (
          dictationRecording ||
          dictationBusy ||
          view.startsWith('dict_') ||
          sideDictPhase !== 'idle'
        ) {
          cancelActiveDictation();
          return;
        }
        if (view === 'pill') {
          enterSuppressionUntilRef.current = Date.now() + 420;
          setIsHovering(false);
          setIsPinned(false);
          selectView(lastModule);
          return;
        }
        if (view === 'queue') {
          cancelAlertPeek();
          setIsPinned(false);
          selectView(lastModule);
          return;
        }
        if (view === 'camera') {
          suppressHoverAndCollapse(260);
          selectView(resolveCameraExitTarget(lastModule));
          return;
        }
        if (isPinned) {
          setIsPinned(false);
          return;
        }
        if (!VIEW_CONFIG[view].isModule) selectView(lastModule);
        return;
      }

      if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key === ',') {
        if (e.repeat) return;
        e.preventDefault();
        if (settingsModalOpen) {
          closeSettingsSurface();
        } else {
          openSettingsSurface();
        }
        return;
      }

      if (e.ctrlKey && e.shiftKey && !e.altKey && e.key.toLowerCase() === 'c') {
        if (e.repeat) return;
        e.preventDefault();
        openSettingsSurface('audio', { triggerCalibration: true });
        return;
      }

      const matchedQuickAction = findMatchingQuickActionShortcut(e, quickActionShortcuts);
      if (matchedQuickAction) {
        if (e.repeat) return;
        e.preventDefault();
        executeQuickAction(matchedQuickAction);
        return;
      }

      if (doesKeyEventMatchCameraShortcut(e, cameraVoiceShortcutKey)) {
        if (e.repeat) return;
        e.preventDefault();
        triggerCameraVoiceCommand();
        return;
      }

      const tag = (document.activeElement?.tagName ?? '').toUpperCase();
      const isInInput =
        tag === 'INPUT' ||
        tag === 'TEXTAREA' ||
        tag === 'SELECT' ||
        (document.activeElement instanceof HTMLElement &&
          document.activeElement.isContentEditable);
      if (isInInput) return;

      if (e.key === 'd' || e.key === 'D') {
        if (e.metaKey || e.ctrlKey || e.altKey || e.repeat) return;
        e.preventDefault();
        handleTogglePushToTalkDictation();
        return;
      }

      if (e.key === 'ArrowRight') {
        e.preventDefault();
        stepModule(1);
      } else if (e.key === 'ArrowLeft') {
        e.preventDefault();
        stepModule(-1);
      } else if (e.key === ' ' && VIEW_CONFIG[view].hasAurora) {
        e.preventDefault();
        onPulse();
      } else if (e.key >= '1' && e.key <= String(Math.min(9, visibleModules.length))) {
        const mod = visibleModules[Number(e.key) - 1];
        if (mod) selectView(mod);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    view,
    lastModule,
    clipboardOpen,
    settingsModalOpen,
    sideDictPhase,
    askAiDictationActive,
    onCancelAskAiDictation,
    dictationRecording,
    dictationBusy,
    isPinned,
    cameraVoiceShortcutKey,
    quickActionShortcuts,
    visibleModules,
    executeQuickAction,
    selectView,
    stepModule,
    cancelAlertPeek,
    cancelActiveDictation,
    handleTogglePushToTalkDictation,
    triggerCameraVoiceCommand,
    suppressHoverAndCollapse,
    setClipboardOpen,
    closeSettingsSurface,
    openSettingsSurface,
    onPulse,
  ]);

  /* Hover-to-Expand, Click-to-Pin & Always Auto-Collapse Derived State */
  const nativeFullCapture = settingsDragging || clipboardOpen;
  const nativeFullCaptureRef = useRef(nativeFullCapture);
  nativeFullCaptureRef.current = nativeFullCapture;

  const isExpanded =
    isHovering ||
    isPinned ||
    forceHover ||
    isFocusLocked ||
    isDockDirectHovered ||
    isDockPopoverOpen ||
    alertPeekActive ||
    askAiDictationActive ||
    shouldAutoStayExpandedForView(view);
  isExpandedRef.current = isExpanded;

  const handleNotchPointerEnter = useCallback(() => {
    if (Date.now() < enterSuppressionUntilRef.current) {
      return;
    }
    if (
      shouldIgnoreStaleDomEnter({
        nativeDesktop,
        fullCapture: nativeFullCaptureRef.current,
        nativeTopHovered: nativeTopHoveredRef.current,
      })
    ) {
      return;
    }
    nativeLeavePendingRef.current = false;
    if (collapseTimerRef.current !== null) {
      window.clearTimeout(collapseTimerRef.current);
      collapseTimerRef.current = null;
    }
    setIsHovering(true);
  }, [nativeDesktop]);
  const activateNativePointerEnter = useCallback(() => {
    if (Date.now() < enterSuppressionUntilRef.current) {
      return;
    }
    nativeTopHoveredRef.current = true;
    nativeLeavePendingRef.current = false;
    if (collapseTimerRef.current !== null) {
      window.clearTimeout(collapseTimerRef.current);
      collapseTimerRef.current = null;
    }
    setIsHovering(true);
  }, []);
  const handleNotchPointerEnterRef = useRef(activateNativePointerEnter);
  handleNotchPointerEnterRef.current = activateNativePointerEnter;

  const handleDockZoneEnter = useCallback(() => {
    if (
      shouldIgnoreStaleDomEnter({
        nativeDesktop,
        fullCapture: nativeFullCaptureRef.current,
        nativeTopHovered: nativeTopHoveredRef.current,
      })
    ) {
      return;
    }
    clearDockLeaveTimer();
    handleNotchPointerEnter();
    setIsDockZoneHovered(true);
  }, [clearDockLeaveTimer, handleNotchPointerEnter, nativeDesktop]);

  const handleDockDirectEnter = useCallback(() => {
    if (
      shouldIgnoreStaleDomEnter({
        nativeDesktop,
        fullCapture: nativeFullCaptureRef.current,
        nativeTopHovered: nativeTopHoveredRef.current,
      })
    ) {
      return;
    }
    clearDockLeaveTimer();
    handleNotchPointerEnter();
    setIsDockZoneHovered(true);
    setIsDockDirectHovered(true);
  }, [clearDockLeaveTimer, handleNotchPointerEnter, nativeDesktop]);

  const scheduleDockZoneLeave = useCallback(() => {
    if (dockLeaveTimerRef.current !== null) return;
    dockLeaveTimerRef.current = window.setTimeout(() => {
      setIsDockZoneHovered(false);
      dockLeaveTimerRef.current = null;
    }, NATIVE_HOVER_COLLAPSE_DELAY_MS);
  }, []);

  const schedulePointerLeave = useCallback(
    (source: 'dom' | 'native') => {
      if (source === 'native') {
        nativeTopHoveredRef.current = false;
        nativeLeavePendingRef.current = true;
      }
      if (collapseTimerRef.current !== null) {
        // Idempotent: keep earliest pending collapse deadline across DOM + native leave signals.
        return;
      }
      scheduleDockZoneLeave();
      collapseTimerRef.current = window.setTimeout(() => {
        collapseTimerRef.current = null;
        const hadNativeLeave = nativeLeavePendingRef.current;
        nativeLeavePendingRef.current = false;
        clearDockLeaveTimer();
        const cleanup = resolveAtomicLeaveCleanup(
          hadNativeLeave ? 'native' : 'dom',
          false
        );
        setIsHovering(cleanup.isHovering);
        setIsDockZoneHovered(cleanup.isDockZoneHovered);
        setIsDockDirectHovered(cleanup.isDockDirectHovered);
        setIsDockPopoverOpen(cleanup.isDockPopoverOpen);
        if (!cleanup.alertPeekActive) {
          if (alertPeekTimerRef.current !== null) {
            window.clearTimeout(alertPeekTimerRef.current);
            alertPeekTimerRef.current = null;
          }
          setAlertPeekActive(false);
          if (!isPinnedRef.current && viewRef.current === 'notif') {
            selectViewRef.current(lastModuleRef.current);
          }
        }
      }, NATIVE_HOVER_COLLAPSE_DELAY_MS);
    },
    [clearDockLeaveTimer, scheduleDockZoneLeave]
  );

  const handleNotchPointerLeave = useCallback(() => {
    schedulePointerLeave('dom');
  }, [schedulePointerLeave]);
  const handleNotchPointerLeaveRef = useRef<() => void>(() => {});
  handleNotchPointerLeaveRef.current = () => {
    schedulePointerLeave('native');
  };

  const handleDockDirectLeave = useCallback(() => {
    setIsDockDirectHovered(false);
    schedulePointerLeave('dom');
  }, [schedulePointerLeave]);

  const shellMountedRef = useRef(false);
  useEffect(() => {
    if (!shellMountedRef.current) {
      shellMountedRef.current = true;
      return;
    }
    if (shellTransitionTimerRef.current) {
      window.clearTimeout(shellTransitionTimerRef.current);
      shellTransitionTimerRef.current = null;
    }
    setIsShellTransitioning(true);
    const windowMs = prefersReducedMotion ? 90 : 320;
    shellTransitionTimerRef.current = window.setTimeout(() => {
      setIsShellTransitioning(false);
      shellTransitionTimerRef.current = null;
    }, windowMs);
    return () => {
      if (shellTransitionTimerRef.current) {
        window.clearTimeout(shellTransitionTimerRef.current);
        shellTransitionTimerRef.current = null;
      }
    };
  }, [isExpanded, view, shellStyle, prefersReducedMotion]);

  useEffect(() => {
    if (expandSettleTimerRef.current) {
      window.clearTimeout(expandSettleTimerRef.current);
      expandSettleTimerRef.current = null;
    }

    if (!isExpanded) {
      clearDockLeaveTimer();
      setIsExpandSettled(false);
      setIsDockZoneHovered(false);
      setIsDockDirectHovered(false);
      setIsDockPopoverOpen(false);
      return;
    }

    const settleDelayMs = prefersReducedMotion ? 80 : 280;
    expandSettleTimerRef.current = window.setTimeout(() => {
      setIsExpandSettled(true);
      expandSettleTimerRef.current = null;
    }, settleDelayMs);

    return () => {
      if (expandSettleTimerRef.current) {
        window.clearTimeout(expandSettleTimerRef.current);
        expandSettleTimerRef.current = null;
      }
    };
  }, [isExpanded, prefersReducedMotion, clearDockLeaveTimer]);

  const handleSelectMonitor = useCallback(
    (monitorId: string) => {
      const targetIdx = monitors.findIndex((m) => m.id === monitorId);
      const target = targetIdx >= 0 ? monitors[targetIdx] : undefined;
      if (!target) return;
      setActiveMonitorId(monitorId);
      if (nativeDesktop) {
        void nativeSetDisplayMonitor(targetIdx).then((res) => {
          if (!res.ok) {
            showToast(
              formatLocalizedNativeError(
                languageRef.current,
                res.error.code,
                res.error.message,
                'toast.overlayMonitorMoveErr'
              )
            );
            return;
          }
          window.requestAnimationFrame(() => {
            window.dispatchEvent(new Event('notch:hit-regions-dirty'));
          });
        });
      }
      showToast(
        translate(languageRef.current, 'toast.overlayMonitorActive', {
          name: target.name,
          res: target.resolutionLabel,
        })
      );
    },
    [monitors, nativeDesktop, showToast]
  );

  const handleRefreshMonitors = useCallback(() => {
    if (!nativeDesktop) return;
    void nativeListDisplayMonitors().then((res) => {
      if (!res.ok) {
        showToast(
          formatLocalizedNativeError(
            languageRef.current,
            res.error.code,
            res.error.message,
            'toast.overlayMonitorDetectErr'
          )
        );
        return;
      }
      setMonitors((prev) => {
        const current = prev.find((m) => m.id === activeMonitorIdRef.current) ?? prev[0];
        const globalScale = current?.scale ?? 1;
        const globalStyle = current?.shellStyle ?? shellStyle;
        const merged = mergeNativeMonitorsWithProfiles(res.data, prev, globalStyle).map((m) => ({
          ...m,
          scale: globalScale,
          shellStyle: globalStyle,
        }));
        setActiveMonitorId((cur) =>
          merged.some((m) => m.id === cur) ? cur : resolveActiveMonitorIdFromIndex(merged, -1)
        );
        return merged;
      });
      showToast(
        res.data.length === 1
          ? translate(languageRef.current, 'toast.overlayMonitorsCountOne')
          : translate(languageRef.current, 'toast.overlayMonitorsCountMany', {
              count: res.data.length,
            })
      );
    });
  }, [nativeDesktop, shellStyle, showToast]);

  const handleSelectNotchScale = useCallback(
    (nextScale: NotchScaleFactor) => {
      setMonitors((prev) => prev.map((m) => ({ ...m, scale: nextScale })));
      showToast(
        translate(languageRef.current, 'toast.overlayScaleGlobal', {
          pct: formatNotchScalePercent(nextScale),
        })
      );
    },
    [showToast]
  );

  const handleChangeMonitorCount = useCallback(
    (count: 1 | 2 | 3) => {
      const { width, height } = readBrowserScreenSize();
      const defaults = buildDefaultMonitorProfiles(width, height, 'notch');
      setMonitors((prev) => {
        const primary = prev[0] ?? defaults[0];
        if (count === 1) {
          return [primary];
        }
        const secondary = prev[1] ?? defaults[1];
        if (count === 2) {
          return [primary, secondary];
        }
        const tertiary = prev[2] ?? buildThirdMonitorProfile(primary.shellStyle);
        return [primary, secondary, tertiary];
      });
      setActiveMonitorId((cur) => {
        if (count === 1) return monitors[0]?.id ?? defaults[0].id;
        if (count === 2 && cur === 'display-3') return monitors[0]?.id ?? defaults[0].id;
        return cur;
      });
    },
    [monitors]
  );

  /* Native overlay hotkey, hover & monitor switch listeners */
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    void Promise.all([
      listenNativeEvent<{ actionId: NotchQuickActionId }>('notch:hotkey_triggered', (payload) => {
        if (payload?.actionId) {
          executeQuickActionRef.current(payload.actionId);
        }
      }),
      listenNativeEvent<NativeHoverEvent>('notch:native_hover', (payload) => {
        if (!payload || typeof payload.hovered !== 'boolean') return;
        if (payload.hovered) {
          handleNotchPointerEnterRef.current();
        } else {
          handleNotchPointerLeaveRef.current();
        }
      }),
      listenNativeEvent<NativeCursorPos>('notch:native_cursor', (payload) => {
        if (!payload || !Number.isFinite(payload.x) || !Number.isFinite(payload.y)) return;
        pointerPosRef.current.x = payload.x;
        pointerPosRef.current.y = payload.y;
        pointerPosRef.current.active = true;
        lastUserActivityMsRef.current = Date.now();
        window.dispatchEvent(new Event('notch:pointer-move'));
      }),
      listenNativeEvent<MonitorChangedEvent>('notch:monitor_changed', (payload) => {
        if (!payload?.activeMonitor) return;
        setMonitors((prev) => {
          const current = prev.find((m) => m.id === activeMonitorIdRef.current) ?? prev[0];
          const globalScale = current?.scale ?? 1;
          const globalStyle = current?.shellStyle ?? 'notch';
          return mergeNativeMonitorsWithProfiles(
            payload.monitors ?? [payload.activeMonitor],
            prev,
            globalStyle
          ).map((m) => ({ ...m, scale: globalScale, shellStyle: globalStyle }));
        });
        setActiveMonitorId(payload.activeMonitor.id);
        activeMonitorIdRef.current = payload.activeMonitor.id;
        window.requestAnimationFrame(() => {
          window.dispatchEvent(new Event('notch:hit-regions-dirty'));
        });
      }),
    ]).then((fns) => {
      if (cancelled) {
        fns.forEach((fn) => fn());
      } else {
        unlisteners.push(...fns);
      }
    });

    return () => {
      cancelled = true;
      unlisteners.forEach((fn) => fn());
    };
  }, [nativeDesktop]);

  const viewSpec = VIEW_CONFIG[view];
  const forceDock = floatingDockVisibility === 'always';
  const canShowFloatingDock =
    isExpanded && isExpandSettled && (viewSpec.isModule || view === 'ai' || view === 'camera');
  const showFloatingDock =
    canShowFloatingDock &&
    (floatingDockVisibility === 'always' ||
      isDockZoneHovered ||
      isDockDirectHovered ||
      isDockPopoverOpen);

  // Keep text-focus lock strictly tied to text-input views so switching modules never leaves a lock.
  useEffect(() => {
    if (view !== 'ai' && view !== 'todo') {
      setIsFocusLocked(false);
    }
  }, [view]);

  /* Dynamic desktop click-through: report active interactive DOM hit-rects cleanly outside rAF */
  useEffect(() => {
    if (!nativeDesktop) return;
    let throttleTimer: number | null = null;

    const pushHitRegions = () => {
      const rects = nativeFullCapture ? [] : collectInteractiveHitRects(document);
      const topRects = nativeFullCapture ? [] : extractTopNotchHitRects(rects);
      const sig = buildHitRegionSignature(rects, nativeFullCapture);
      if (sig === lastHitSigRef.current) return;
      lastHitSigRef.current = sig;
      void nativeSetHitRegions(rects, nativeFullCapture, topRects);
    };

    const schedulePush = () => {
      if (throttleTimer !== null) return;
      throttleTimer = window.setTimeout(() => {
        throttleTimer = null;
        pushHitRegions();
      }, 40);
    };

    pushHitRegions();
    const ro = new ResizeObserver(schedulePush);
    const observed = new Set<HTMLElement>();
    const observeTargets = (): boolean => {
      const nextTargets = new Set(
        document.querySelectorAll<HTMLElement>('[data-notch-hit="true"]')
      );
      let changed = false;
      observed.forEach((el) => {
        if (!nextTargets.has(el)) {
          ro.unobserve(el);
          observed.delete(el);
          changed = true;
        }
      });
      nextTargets.forEach((el) => {
        if (!observed.has(el)) {
          ro.observe(el);
          observed.add(el);
          changed = true;
        }
      });
      return changed;
    };
    observeTargets();

    const mo = new MutationObserver(() => {
      if (observeTargets()) {
        schedulePush();
      }
    });
    mo.observe(document.body, { childList: true, subtree: true, attributes: false });
    window.addEventListener('resize', schedulePush);
    window.addEventListener('notch:hit-regions-dirty', schedulePush);

    return () => {
      if (throttleTimer !== null) window.clearTimeout(throttleTimer);
      ro.disconnect();
      observed.clear();
      mo.disconnect();
      window.removeEventListener('resize', schedulePush);
      window.removeEventListener('notch:hit-regions-dirty', schedulePush);
    };
  }, [
    nativeDesktop,
    nativeFullCapture,
    settingsModalOpen,
    isExpanded,
    view,
    sideEnabled,
    sideEdge,
    shellStyle,
    isPinned,
    floatingDockVisibility,
    showFloatingDock,
    isDockPopoverOpen,
    toastMsg,
  ]);

  /* Non-intrusive focus rule (`WS_EX_NOACTIVATE` unless an explicit text-input view, camera, or modal is open) */
  useEffect(() => {
    const settingsJustClosed = prevSettingsModalOpenRef.current && !settingsModalOpen;
    prevSettingsModalOpenRef.current = settingsModalOpen;
    if (!nativeDesktop) return;

    const focusable = shouldOverlayBeFocusable({
      nativeDesktop,
      settingsModalOpen,
      clipboardOpen,
      isFocusLocked,
      isExpanded,
      view,
    });

    if (!focusable && cameraFocusTimerRef.current !== null) {
      window.clearTimeout(cameraFocusTimerRef.current);
      cameraFocusTimerRef.current = null;
    }

    if (lastFocusableRef.current !== focusable) {
      lastFocusableRef.current = focusable;
      void nativeSetWindowFocusable(focusable);
    }

    // Wait briefly for standalone Settings window `win.destroy()` so main HWND reliably wins focus for Esc.
    if (focusable && settingsJustClosed && view === 'camera') {
      if (cameraFocusTimerRef.current !== null) {
        window.clearTimeout(cameraFocusTimerRef.current);
      }
      cameraFocusTimerRef.current = window.setTimeout(() => {
        cameraFocusTimerRef.current = null;
        void nativeSetWindowFocusable(true);
      }, 80);
    }
  }, [nativeDesktop, settingsModalOpen, clipboardOpen, isFocusLocked, isExpanded, view]);

  useEffect(() => {
    return () => {
      if (cameraFocusTimerRef.current !== null) {
        window.clearTimeout(cameraFocusTimerRef.current);
        cameraFocusTimerRef.current = null;
      }
    };
  }, []);

  /* Shrink main overlay HWND to a compact top strip when SideNotch and all overlays are idle.
     Expand to full height immediately; debounce shrinking (380ms) so exit animations finish safely. */
  const canCompactIdleStrip =
    nativeDesktop &&
    !sideEnabled &&
    sideDictPhase === 'idle' &&
    !isExpanded &&
    !isShellTransitioning &&
    !clipboardOpen &&
    !toastMsg &&
    !showFloatingDock &&
    floatingDockVisibility !== 'always' &&
    !settingsDragging;
  useEffect(() => {
    if (!nativeDesktop) return;
    if (compactStripTimerRef.current !== null) {
      window.clearTimeout(compactStripTimerRef.current);
      compactStripTimerRef.current = null;
    }

    if (!canCompactIdleStrip) {
      if (lastCompactIdleStripRef.current !== false) {
        lastCompactIdleStripRef.current = false;
        void nativeSetCompactIdleStrip(false);
      }
      return;
    }

    compactStripTimerRef.current = window.setTimeout(() => {
      compactStripTimerRef.current = null;
      if (lastCompactIdleStripRef.current !== true) {
        lastCompactIdleStripRef.current = true;
        void nativeSetCompactIdleStrip(true);
      }
    }, 380);

    return () => {
      if (compactStripTimerRef.current !== null) {
        window.clearTimeout(compactStripTimerRef.current);
        compactStripTimerRef.current = null;
      }
    };
  }, [nativeDesktop, canCompactIdleStrip]);

  useEffect(() => {
    if (!nativeDesktop || typeof window === 'undefined') return;
    const rafId = window.requestAnimationFrame(() => {
      window.dispatchEvent(new Event('notch:hit-regions-dirty'));
    });
    return () => window.cancelAnimationFrame(rafId);
  }, [nativeDesktop, isFullHeightViewport]);

  const hydrateMonitorsFromNative = useCallback(
    (
      nativeMonitors: NativeMonitorInfo[],
      displayIndex = -1,
      fallbackStyle: ShellStyle
    ): string => {
      let resolvedId = activeMonitorIdRef.current;
      if (nativeMonitors.length > 0) {
        setMonitors((prev) => {
          const current = prev.find((m) => m.id === activeMonitorIdRef.current) ?? prev[0];
          const globalScale = current?.scale ?? 1;
          const merged = mergeNativeMonitorsWithProfiles(
            nativeMonitors,
            prev,
            fallbackStyle
          ).map((m) => ({
            ...m,
            scale: globalScale,
            shellStyle: fallbackStyle,
          }));
          resolvedId = resolveActiveMonitorIdFromIndex(merged, displayIndex);
          return merged;
        });
        setActiveMonitorId(resolvedId);
        activeMonitorIdRef.current = resolvedId;
      }
      return resolvedId;
    },
    []
  );

  const applyMonitorScaleTier = useCallback(
    (_monitorId: string, scale: NotchScaleFactor) => {
      setMonitors((prev) => prev.map((m) => ({ ...m, scale })));
    },
    []
  );

  const resetMonitorsAndOverlay = useCallback(() => {
    const { width, height } = readBrowserScreenSize();
    const defaultMonitors = buildDefaultMonitorProfiles(width, height, 'notch');
    setMonitors(defaultMonitors);
    setActiveMonitorId(defaultMonitors[0].id);
    setShowGrid(false);
    setForceHover(false);
  }, []);

  return {
    showGrid,
    setShowGrid,
    forceHover,
    setForceHover,
    isHovering,
    setIsHovering,
    isExpanded,
    isExpandSettled,
    isShellTransitioning,
    canShowFloatingDock,
    showFloatingDock,
    forceDock,
    viewportW,
    viewportH,
    isFullHeightViewport,
    pointerPosRef,
    lastUserActivityMsRef,
    monitors,
    activeMonitorIdRef,
    hasExtendedScreen,
    activeMonitor,
    shellStyle,
    setShellStyle,
    activeNotchScale,
    isPinned,
    setIsPinned,
    setIsFocusLocked,
    alertPeekActive,
    triggerAlertPeek,
    cancelAlertPeek,
    suppressHoverAndCollapse,
    isDockDirectHovered,
    isDockPopoverOpen,
    setIsDockPopoverOpen,
    handleNotchPointerEnter,
    handleNotchPointerLeave,
    handleDockDirectEnter,
    handleDockDirectLeave,
    handleDockZoneEnter,
    scheduleDockZoneLeave,
    executeQuickAction,
    handleSelectMonitor,
    handleRefreshMonitors,
    handleSelectNotchScale,
    handleChangeMonitorCount,
    hydrateMonitorsFromNative,
    applyMonitorScaleTier,
    resetMonitorsAndOverlay,
  };
}
