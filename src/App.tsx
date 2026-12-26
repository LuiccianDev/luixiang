import {
  lazy,
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type Dispatch,
  type MouseEvent as ReactMouseEvent,
  type SetStateAction,
} from 'react';
import { AnimatePresence, domAnimation, LazyMotion, m, useReducedMotion } from 'motion/react';
import type {
  AppAudioSession,
  AskAiModelProfile,
  AudioSimMode,
  AuroraPresetId,
  BackdropMode,
  ClipboardItem,
  DictationPlacement,
  FloatingDockVisibility,
  GlowEngineMode,
  MiniNotchIdleMode,
  MiniNotchMode,
  ModuleId,
  NotchEyeConfig,
  NotchEyeGestureId,
  NotchEyePreviewRequest,
  NotchSfxConfig,
  NotificationItem,
  RichClipboardCard,
  SfxCategoryId,
  SfxEventId,
  ShelfFileItem,
  ShellStyle,
  SideDictationPhase,
  SideDictationScale,
  SideNotchEdge,
  SideNotchFocusId,
  SideNotchMode,
  SpringParams,
  SyncedNoteItem,
  ThemeId,
  TodoItem,
  ViewId,
  WaterHourBucket,
} from './config/types';
import {
  AURORA_PRESETS,
  INITIAL_APP_AUDIO_SESSIONS,
  INITIAL_CLIPBOARD,
  INITIAL_QUEUE,
  INITIAL_RICH_CLIPBOARD,
  INITIAL_WATER_HOURLY,
  MODULE_ORDER,
  THEME_AURORA,
  VIEW_CONFIG,
} from './config/data';
import {
  assignQuickActionShortcut,
  DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
  DEFAULT_QUICK_ACTION_SHORTCUTS,
  formatCameraVoiceShortcutLabel,
  normalizeCameraVoiceShortcutKey,
  normalizeQuickActionShortcuts,
  type NotchQuickActionId,
} from './engine/shortcuts';
import {
  formatNotchScalePercent,
  normalizeNotchScale,
  normalizeSideDictationScale,
  resolveScaledNotchMetrics,
} from './engine/scale';
import {
  DEFAULT_SPRING_PARAMS,
  hasActiveSyncedLyrics,
  normalizeSpringParams,
  resolveMiniNotchMode,
  resolveMiniNotchSpec,
} from './engine/glow';
import { DEFAULT_DICTATION_PLACEMENT } from './engine/dictation';
import {
  decodeBridgePayloadToFile,
  normalizeSettingsTabId,
  type SettingsBridgeAction,
  type SettingsSnapshotPayload,
} from './engine/settingsBridge';
import { NOTCH_STAGE_SAFE_ZONE } from './engine/stage';
import {
  isNativeDesktop,
  listenNativeEvent,
  nativeClipboardDelete,
  nativeClipboardSetPinned,
  nativeCloseSettingsWindow,
  nativeGetBrightness,
  nativeGetAutostart,
  nativeGetSettings,
  nativeGetWindowsWallpaper,
  nativeListAudioSessions,
  nativeListBrightnessMonitors,
  nativeListClipboard,
  nativeListDisplayMonitors,
  nativeNotesDelete,
  nativeNotesList,
  nativeNotesUpsert,
  nativeOpenSettingsWindow,
  nativeClearNotifications,
  nativeDeleteNotification,
  nativeListNotifications,
  nativeOpenNotificationTarget,
  nativePatchSettings,
  nativeRelaySettingsEvent,
  nativeRevealMainWindow,
  nativeSetAudioSession,
  nativeSetAutostart,
  nativeSetBrightness,
  nativeSetCursorGazeEnabled,
  nativeSetStayAwake,
  nativeSetWindowsWallpaper,
  nativeShelfDelete,
  nativeShelfList,
  nativeShelfUpsert,
  nativeSyncHotkeys,
  nativeTodosDelete,
  nativeTodosList,
  nativeTodosUpsert,
  nativeWaterAdd,
  nativeWaterGetToday,
  nativeWaterReset,
  notificationDotForLevel,
  shouldAutoOpenNotchOnAlert,
  type BridgeAudioOutputSelectedEvent,
  type BridgeMacroActionEvent,
  type BridgeNotchControlEvent,
  type BridgeNoteDeletedEvent,
  type BridgeNoteUpsertEvent,
  type BridgeObsToggledEvent,
  type BridgePomodoroControlEvent,
  type BridgePowerProfileSetEvent,
  type BridgeRuleToggledEvent,
  type BridgeShelfPushEvent,
  type BridgeStayAwakeEvent,
  type BrightnessMonitorDto,
  type ClipboardCapturedEvent,
  type DisplayBrightnessDto,
  type McpItemsDeletedEvent,
  type McpNotchNotifyEvent,
  type McpNotchStatusBannerEvent,
  type McpRingPresetTriggeredEvent,
  type McpSettingsPatchedEvent,
  type McpShelfUpdatedEvent,
  type McpTodoCreatedEvent,
  type McpWaterLoggedEvent,
  type NotchSettingsWindowOpenedEvent,
  type WasapiSessionDto,
} from './engine/nativeIpc';
import { buildNotchConcaveEarGeometry } from './engine/perimeter';
import { useConnectionsRuntime } from './hooks/useConnectionsRuntime';
import { useDictationRuntime } from './hooks/useDictationRuntime';
import { useMediaRuntime } from './hooks/useMediaRuntime';
import { resolveCameraExitTarget, useWindowOverlay } from './hooks/useWindowOverlay';
import {
  DEFAULT_HIDDEN_CAROUSEL_MODULES,
  normalizeHiddenCarouselModules,
  resolveVisibleCarouselModules,
} from './engine/stage';
import {
  DEFAULT_NOTCH_SFX_CONFIG,
  loadInitialNotchSfxConfig,
  normalizeNotchSfxConfig,
  playNotchSfx,
  prewarmNotchSfxAudioContext,
  SFX_STORAGE_KEY,
} from './engine/sfx';
import {
  DEFAULT_NOTCH_EYE_CONFIG,
  getGestureDurationMs,
  normalizeNotchEyeConfig,
  resolveNotchEyeColor,
} from './engine/eyes';
import {
  buildWallpaperAdaptiveProfile,
  clampNotchOpacity,
  clampWallpaperDimming,
  formatResolutionLabel,
  getPresetFallbackSample,
  resolveHarmonicNotchPalette,
  resolveNotchSurfaceStyle,
  resolveWallpaperStageBackground,
  sampleWallpaperImageUrl,
  validateWallpaperFile,
  type CustomWallpaperData,
  type WallpaperColorSample,
  type WallpaperHarmonyMode,
  type WallpaperPresetId,
} from './engine/wallpaper';
import { formatByteSize } from './engine/plugins';
import type { CameraSnapshotPayload } from './components/modules/Camera';
import { CarouselChrome } from './components/Carousel';
import { ConcurrentBubbles } from './components/Bubbles';
import { DesktopMusicGlowBackdrop } from './components/Backdrop';
import { FloatingDockIsland } from './components/Dock';
import { LivingGlowLayer } from './components/GlowLayer';
import { MiniNotchContent } from './components/MiniNotch';
import {
  formatLocalizedNativeError,
  getIntlLocale,
  isLocaleLoaded,
  loadLocaleMessages,
  normalizeAppLanguage,
  resolveInitialLanguage,
  STORAGE_LANGUAGE_KEY,
  translate,
  type AppLanguage,
  type TranslationKey,
} from './i18n';
import { I18nProvider } from './i18n/I18nContext';
import type { NotchEyeContextSignal } from './components/ExpressiveEyes';
import { NotchInnerRimGlow } from './components/RimGlow';
import { PerimeterTimerSvg } from './components/TimerRing';
import type { SettingsTabId, SettingsTrackSummary } from './components/settings/types';

const LazyControlStudioDeck = lazy(() =>
  import('./components/StudioBar').then((m) => ({ default: m.ControlStudioDeck }))
);
const LazyNotchPopups = lazy(() =>
  import('./components/Popups').then((m) => ({ default: m.NotchPopups }))
);
const LazySideNotch = lazy(() =>
  import('./components/SideNotch').then((m) => ({ default: m.SideNotch }))
);
const LazyAskAiView = lazy(() =>
  import('./components/modules/AskAi').then((m) => ({ default: m.AskAiView }))
);
const LazyAudioMixerModule = lazy(() =>
  import('./components/modules/Audio').then((m) => ({ default: m.AudioMixerModule }))
);
const LazyFaceCameraModule = lazy(() =>
  import('./components/modules/Camera').then((m) => ({ default: m.FaceCameraModule }))
);
const LazyHomeSplitModule = lazy(() =>
  import('./components/modules/Home').then((m) => ({ default: m.HomeSplitModule }))
);
const LazyMediaModules = lazy(() =>
  import('./components/modules/Media').then((m) => ({ default: m.MediaModules }))
);
const LazyPomodoroModule = lazy(() =>
  import('./components/modules/Tasks').then((m) => ({ default: m.PomodoroModule }))
);
const LazyShelfModule = lazy(() =>
  import('./components/modules/Tasks').then((m) => ({ default: m.ShelfModule }))
);
const LazyTodoModule = lazy(() =>
  import('./components/modules/Tasks').then((m) => ({ default: m.TodoModule }))
);
const LazyWaterModule = lazy(() =>
  import('./components/modules/Tasks').then((m) => ({ default: m.WaterModule }))
);
const LazyClipboardStrip = lazy(() =>
  import('./components/Clipboard').then((m) => ({ default: m.ClipboardStrip }))
);
const LazySettingsModal = lazy(() =>
  import('./components/SettingsModal').then((m) => ({ default: m.SettingsModal }))
);

import { clampPercent, mapWasapiSessionDto } from './app/utils/audioMappers';
import {
  downloadBlobFile,
  imageDataUrlToPngBlob,
  measureImageDimensions,
  resolveWallpaperPayloadForWindows,
  writePngBlobToSystemClipboard,
} from './app/utils/imageTools';
import { useEverOpened } from './app/hooks/useEverOpened';
import { scheduleTrailingDispatch } from './app/hooks/useTrailingDispatch';
import { isTextEntryFocusTarget } from './app/hooks/useKeyboardGuards';
import {
  MAX_PERSISTABLE_CUSTOM_BYTES,
  STORAGE_CUSTOM_WALLPAPER_KEY,
  STORAGE_ENGINE_KEY,
  STORAGE_EYE_CONFIG_KEY,
  STORAGE_SIDE_NOTCH_KEY,
  STORAGE_SPRING_PARAMS_KEY,
  STORAGE_WALLPAPER_PREFS_KEY,
  type WallpaperPrefsSource,
} from './app/persistence/storageKeys';
import {
  loadInitialEngine,
  loadInitialEyeConfig,
  loadInitialSideNotch,
  loadInitialSpringParams,
  loadInitialWallpaperStudio,
} from './app/persistence/studioLoaders';
import { TelemetryPanel } from './app/components/TelemetryPanel';
import { useClock } from './app/hooks/useClock';
import { usePomodoroRuntime } from './app/hooks/usePomodoroRuntime';
import { useAskAiRuntime } from './app/hooks/useAskAiRuntime';
import { generateEntityId } from './app/utils/idGenerator';


export default function App() {
  /* Core Stage & Appearance State (Pure OLED Notch + Dynamic Contrast Testing) */
  const nativeDesktop = useMemo(() => isNativeDesktop(), []);
  const [language, setLanguage] = useState<AppLanguage>(() => resolveInitialLanguage());
  const languageRef = useRef<AppLanguage>(language);
  languageRef.current = language;
  const languageSwitchSeqRef = useRef(0);
  const intlLocale = getIntlLocale(language);
  const commitLanguage = useCallback((nextLang: AppLanguage) => {
    const seq = ++languageSwitchSeqRef.current;
    if (isLocaleLoaded(nextLang)) {
      setLanguage(nextLang);
      return;
    }
    void loadLocaleMessages(nextLang).then(() => {
      if (languageSwitchSeqRef.current === seq) {
        setLanguage(nextLang);
      }
    });
  }, []);
  const handleSelectLanguage = useCallback(
    (nextLang: AppLanguage) => {
      try {
        localStorage.setItem(STORAGE_LANGUAGE_KEY, nextLang);
      } catch {
        // ignore storage quota errors
      }
      if (nativeDesktop) {
        void nativePatchSettings({ language: nextLang });
      }
      commitLanguage(nextLang);
    },
    [commitLanguage, nativeDesktop]
  );
  const theme: ThemeId = 'oled';
  const [backdrop, setBackdrop] = useState<BackdropMode>('wallpaper');
  const [initialWallpaperStudio] = useState(loadInitialWallpaperStudio);
  const [wallpaperPresetId, setWallpaperPresetId] = useState<WallpaperPresetId>(
    initialWallpaperStudio.presetId
  );
  const [customWallpaper, setCustomWallpaper] = useState<CustomWallpaperData | null>(
    initialWallpaperStudio.customWallpaper
  );
  const [wallpaperDimming, setWallpaperDimming] = useState<number>(
    initialWallpaperStudio.dimmingPct
  );
  const [notchSurfaceOpacity, setNotchSurfaceOpacity] = useState<number>(
    initialWallpaperStudio.notchOpacityPct
  );
  const [wallpaperHarmonyMode, setWallpaperHarmonyMode] = useState<WallpaperHarmonyMode>(
    initialWallpaperStudio.harmonyMode
  );
  const [wallpaperSource, setWallpaperSource] = useState<WallpaperPrefsSource | null>(
    initialWallpaperStudio.source
  );
  const wallpaperSourceRef = useRef<WallpaperPrefsSource | null>(wallpaperSource);
  wallpaperSourceRef.current = wallpaperSource;
  const [sampledWallpaperData, setSampledWallpaperData] = useState<{
    url: string;
    sample: WallpaperColorSample;
  } | null>(null);
  const [wallpaperUploadError, setWallpaperUploadError] = useState<string | null>(null);
  const customWallpaperUrlRef = useRef<string | null>(null);
  const [autostartEnabled, setAutostartEnabled] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [windowsWallpaperPath, setWindowsWallpaperPath] = useState<string | null>(null);
  const [syncingWindowsWallpaper, setSyncingWindowsWallpaper] = useState(false);
  const [applyingWindowsWallpaper, setApplyingWindowsWallpaper] = useState(false);
  const [view, setView] = useState<ViewId>('music');
  const viewRef = useRef(view);
  viewRef.current = view;
  const [lastModule, setLastModule] = useState<ViewId>('music');
  const lastModuleRef = useRef(lastModule);
  lastModuleRef.current = lastModule;
  const [slideDir, setSlideDir] = useState(1);

  const prefersReducedMotion = useReducedMotion();
  const initialSide = useMemo(loadInitialSideNotch, []);
  const isShellTransitioningRef = useRef(false);
  const isExpandedRef = useRef(false);
  const keepLyricsAliveRef = useRef(false);
  const selectViewRef = useRef<(v: ViewId) => void>(() => {});
  const setIsPinnedRef = useRef<Dispatch<SetStateAction<boolean>>>(() => {});
  const setPinnedSafe = useCallback<Dispatch<SetStateAction<boolean>>>(
    (v) => setIsPinnedRef.current(v),
    []
  );
  const [settingsModalOpen, setSettingsModalOpen] = useState(false);
  const [settingsDragging, setSettingsDragging] = useState(false);
  const [settingsInitialTab, setSettingsInitialTab] = useState<SettingsTabId>('general');
  const [calibrationTriggerSeq, setCalibrationTriggerSeq] = useState(0);
  const openSettingsSurface = useCallback(
    (tab?: SettingsTabId, options?: { triggerCalibration?: boolean }) => {
      const targetTab = tab ?? settingsInitialTab;
      if (tab) {
        setSettingsInitialTab(tab);
      }
      if (options?.triggerCalibration) {
        setCalibrationTriggerSeq((seq) => seq + 1);
      }
      setSettingsModalOpen(true);
      if (nativeDesktop) {
        void nativeOpenSettingsWindow(targetTab, options?.triggerCalibration);
      }
    },
    [nativeDesktop, settingsInitialTab]
  );
  const closeSettingsSurface = useCallback(() => {
    setSettingsDragging(false);
    setSettingsModalOpen(false);
    if (nativeDesktop) {
      void nativeCloseSettingsWindow();
    }
  }, [nativeDesktop]);
  const [sfxConfig, setSfxConfig] = useState<NotchSfxConfig>(loadInitialNotchSfxConfig);
  const [eyeConfig, setEyeConfig] = useState<NotchEyeConfig>(loadInitialEyeConfig);
  const [eyePreviewRequest, setEyePreviewRequest] = useState<NotchEyePreviewRequest | null>(null);
  const [activeStudioEyePreview, setActiveStudioEyePreview] = useState<NotchEyeGestureId | 'auto'>('auto');
  const [eyeContextSignal, setEyeContextSignal] = useState<NotchEyeContextSignal | null>(null);
  const eyePreviewSeqRef = useRef(0);
  const eyeContextSeqRef = useRef(0);
  const eyePreviewTimerRef = useRef<number | null>(null);
  const [clipboardOpen, setClipboardOpen] = useState(false);
  const clipboardLoaded = useEverOpened(clipboardOpen);
  const settingsLoaded = useEverOpened(settingsModalOpen);
  const cameraBlobMapRef = useRef<Map<number, Blob>>(new Map());
  const shelfFileInputRef = useRef<HTMLInputElement | null>(null);

  /* Living Glow & Spring Lab State */
  const [engineMode, setEngineMode] = useState<GlowEngineMode>(loadInitialEngine);
  const [audioMode, setAudioMode] = useState<AudioSimMode>('auto');
  const [auroraPreset, setAuroraPreset] = useState<AuroraPresetId>(
    initialWallpaperStudio.auroraPreset
  );
  const [customAuroraHex, setCustomAuroraHex] = useState(
    initialWallpaperStudio.customAuroraHex
  );
  const [spring, setSpring] = useState<SpringParams>(loadInitialSpringParams);
  const [pulseSignal, setPulseSignal] = useState(0);
  const triggerPulse = useCallback(() => setPulseSignal((n) => n + 1), []);
  const [aiTypingSignal, setAiTypingSignal] = useState(0);
  const triggerAiTyping = useCallback(() => setAiTypingSignal((n) => n + 1), []);

  /* Perimeter Timer State */
  const [replaySignal, setReplaySignal] = useState(0);

  /* Live Clock (isolated hook) */
  const { todayLocalDateKey, dateStr, clockStr } = useClock(intlLocale);

  /* Music & Lyrics (native desktop starts idle "Not Playing" until SMTC reports live media) */
  const {
    nativeNowPlaying,
    trackIdx,
    musicEmpty,
    setMusicEmpty,
    isPlaying,
    setIsPlaying,
    elapsed,
    lyricIdx,
    currentTrack,
    handleSwitchTrack,
    toggleMediaPlay,
    seekMedia,
    selectMediaLyric,
    toggleMasterMute,
    selectTrackPreset,
  } = useMediaRuntime({
    nativeDesktop,
    isExpandedRef,
    keepLyricsAliveRef,
    isShellTransitioningRef,
    onPulse: triggerPulse,
  });
  const handleToggleHomePlay = useCallback(() => toggleMediaPlay(true), [toggleMediaPlay]);
  const handleToggleMediaPlay = useCallback(() => toggleMediaPlay(false), [toggleMediaPlay]);

  const sfxConfigRef = useRef(sfxConfig);
  sfxConfigRef.current = sfxConfig;

  /* Per-App Audio Mixer (WASAPI) & Stay Awake */
  const [audioSessions, setAudioSessions] = useState<AppAudioSession[]>(
    INITIAL_APP_AUDIO_SESSIONS
  );
  const [stayAwake, setStayAwake] = useState(false);

  /* Water (persisted in SQLite `hydration_daily` on native desktop, demo values in web studio) */
  const [waterMl, setWaterMl] = useState(() => (nativeDesktop ? 0 : 800));
  const [waterGoal, setWaterGoal] = useState(1500);
  const [waterChart, setWaterChart] = useState<'ring' | 'hourly'>('ring');
  const [waterHourly, setWaterHourly] = useState<WaterHourBucket[]>(() =>
    nativeDesktop
      ? INITIAL_WATER_HOURLY.map((b) => ({ ...b, ml: 0 }))
      : INITIAL_WATER_HOURLY
  );

  /* Shelf & Visual Clipboard */
  const [shelfTab, setShelfTab] = useState<'files' | 'clipboard'>('files');
  const [shelfFiles, setShelfFiles] = useState<ShelfFileItem[]>([]);
  const [clipboard, setClipboard] = useState<ClipboardItem[]>(() =>
    nativeDesktop ? [] : INITIAL_CLIPBOARD
  );
  const [richClipboard, setRichClipboard] = useState<RichClipboardCard[]>(() =>
    nativeDesktop ? [] : INITIAL_RICH_CLIPBOARD
  );

  /* Todos (persisted in SQLite `todos`) & Bidirectional Notes (SQLite <-> DeskDeck Android) */
  const [todos, setTodos] = useState<TodoItem[]>([]);
  const pendingTodos = useMemo(() => todos.filter((t) => !t.done), [todos]);
  const [todoEmptyPreview, setTodoEmptyPreview] = useState(false);
  const [syncedNotes, setSyncedNotes] = useState<SyncedNoteItem[]>([]);

  /* Popups, Live Activities & Ask AI */
  const [queue, setQueue] = useState<NotificationItem[]>(INITIAL_QUEUE);
  const [autoOpenOnAlert, setAutoOpenOnAlert] = useState(true);
  const autoOpenOnAlertRef = useRef(autoOpenOnAlert);
  autoOpenOnAlertRef.current = autoOpenOnAlert;
  const [askAiProfile, setAskAiProfile] = useState<AskAiModelProfile>('fast');

  /* Floating Dock & Side Notch State */
  const [floatingDockVisibility, setFloatingDockVisibility] =
    useState<FloatingDockVisibility>(initialSide.floatingDockVisibility);
  const [miniNotchIdleMode, setMiniNotchIdleMode] = useState<MiniNotchIdleMode>(
    initialSide.miniNotchIdleMode
  );
  const [hiddenCarouselModules, setHiddenCarouselModules] = useState<ModuleId[]>(
    initialSide.hiddenCarouselModules
  );
  const visibleModules = useMemo(
    () => resolveVisibleCarouselModules(MODULE_ORDER, hiddenCarouselModules, nativeDesktop),
    [hiddenCarouselModules, nativeDesktop]
  );
  const handleToggleCarouselModule = useCallback((id: ModuleId) => {
    if (id === 'home') return;
    setHiddenCarouselModules((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id]
    );
  }, []);
  const [sideEnabled, setSideEnabled] = useState(initialSide.enabled);
  const [sideEdge, setSideEdge] = useState<SideNotchEdge>(initialSide.edge);
  const [sideMode, setSideMode] = useState<SideNotchMode>(initialSide.mode);
  const [dictationPlacement, setDictationPlacement] = useState<DictationPlacement>(
    initialSide.dictationPlacement
  );
  const [sideDictationScale, setSideDictationScale] = useState<SideDictationScale>(
    initialSide.sideDictationScale
  );
  const [settingsGlowLevel, setSettingsGlowLevel] = useState<number>(
    initialSide.settingsGlowLevel
  );
  const [musicBeatSync, setMusicBeatSync] = useState<boolean>(
    initialSide.musicBeatSync
  );
  const [highFrequencyMode, setHighFrequencyMode] = useState<boolean>(
    initialSide.highFrequencyMode
  );
  const [cameraVoiceShortcutKey, setCameraVoiceShortcutKey] = useState<string>(
    initialSide.cameraVoiceShortcutKey
  );
  const [quickActionShortcuts, setQuickActionShortcuts] = useState<
    Record<NotchQuickActionId, string>
  >(initialSide.quickActionShortcuts);
  const [sideDictPhase, setSideDictPhase] = useState<SideDictationPhase>('idle');
  const [sideVolume, setSideVolume] = useState(64);
  const [sideBrightness, setSideBrightness] = useState(78);
  const [brightnessMonitors, setBrightnessMonitors] = useState<BrightnessMonitorDto[]>([]);
  const [brightnessTargetIds, setBrightnessTargetIds] = useState<string[] | null>(null);
  const [refreshingBrightnessMonitors, setRefreshingBrightnessMonitors] = useState(false);
  const brightnessTargetIdsRef = useRef<string[] | null>(brightnessTargetIds);
  brightnessTargetIdsRef.current = brightnessTargetIds;
  const [sideHudChannel, setSideHudChannel] = useState<'volume' | 'brightness'>('volume');
  const [sideFocusMode, setSideFocusMode] = useState<SideNotchFocusId>(initialSide.focusMode);
  const lastSideVolumeEditAtRef = useRef<number>(0);
  const lastSideBrightnessEditAtRef = useRef<number>(0);
  const sideVolumeThrottleTimerRef = useRef<number | null>(null);
  const pendingSideVolumeRef = useRef<number | null>(null);
  const sideBrightnessThrottleTimerRef = useRef<number | null>(null);
  const pendingSideBrightnessRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (sideVolumeThrottleTimerRef.current !== null) {
        window.clearTimeout(sideVolumeThrottleTimerRef.current);
        sideVolumeThrottleTimerRef.current = null;
      }
      if (sideBrightnessThrottleTimerRef.current !== null) {
        window.clearTimeout(sideBrightnessThrottleTimerRef.current);
        sideBrightnessThrottleTimerRef.current = null;
      }
    };
  }, []);

  const applyNativeAudioSessions = useCallback((sessions: WasapiSessionDto[]) => {
    const mapped = sessions.map(mapWasapiSessionDto);
    const recentlyEditedVolume = Date.now() - lastSideVolumeEditAtRef.current < 300;
    setAudioSessions((prev) => {
      if (!recentlyEditedVolume) return mapped;
      const prevMaster = prev.find((s) => s.id === 'master');
      if (!prevMaster) return mapped;
      return mapped.map((s) => (s.id === 'master' ? prevMaster : s));
    });
    if (!recentlyEditedVolume) {
      const master = sessions.find((s) => s.id === 'master');
      if (master) {
        setSideVolume(master.muted ? 0 : clampPercent(master.volume));
      }
    }
  }, []);

  const applyNativeBrightness = useCallback((dto: DisplayBrightnessDto) => {
    if (!dto.supported) return;
    if (Date.now() - lastSideBrightnessEditAtRef.current < 300) return;
    setSideBrightness(clampPercent(dto.percent));
  }, []);

  const handleSwitchSideHudChannel = useCallback(
    (ch: 'volume' | 'brightness') => {
      setSideHudChannel(ch);
      if (nativeDesktop && ch === 'brightness') {
        void nativeGetBrightness().then((res) => {
          if (res.ok && res.data.supported) {
            applyNativeBrightness(res.data);
          }
        });
      }
    },
    [nativeDesktop, applyNativeBrightness]
  );

  const handleChangeSideVolume = useCallback(
    (val: number) => {
      const next = clampPercent(val);
      lastSideVolumeEditAtRef.current = Date.now();
      setSideVolume(next);
      setAudioSessions((prev) =>
        prev.map((s) =>
          s.id === 'master' ? { ...s, volume: next, muted: next === 0 } : s
        )
      );
      if (nativeDesktop) {
        scheduleTrailingDispatch(
          sideVolumeThrottleTimerRef,
          pendingSideVolumeRef,
          next,
          45,
          (latest) => {
            void nativeSetAudioSession('master', {
              volume: latest,
              muted: latest === 0,
            });
          }
        );
      }
    },
    [nativeDesktop]
  );

  const handleChangeSideBrightness = useCallback(
    (val: number) => {
      const next = clampPercent(val);
      lastSideBrightnessEditAtRef.current = Date.now();
      setSideBrightness(next);
      if (nativeDesktop) {
        scheduleTrailingDispatch(
          sideBrightnessThrottleTimerRef,
          pendingSideBrightnessRef,
          next,
          50,
          (latest) => {
            void nativeSetBrightness(latest, brightnessTargetIdsRef.current).then((res) => {
              if (!res.ok) {
                console.warn('[Luixiang] hw_set_brightness failed:', res.error);
              }
            });
          }
        );
      }
    },
    [nativeDesktop]
  );

  const handleRefreshBrightnessMonitors = useCallback(() => {
    if (!nativeDesktop) return;
    setRefreshingBrightnessMonitors(true);
    void nativeListBrightnessMonitors(true)
      .then((res) => {
        if (!res.ok) return;
        setBrightnessMonitors(res.data);
        if (Date.now() - lastSideBrightnessEditAtRef.current < 300) return;
        const activeTargets = brightnessTargetIdsRef.current;
        const activeSupported = res.data.find(
          (m) =>
            m.supported &&
            m.percent !== null &&
            (activeTargets === null || activeTargets.includes(m.id))
        );
        if (activeSupported && activeSupported.percent !== null) {
          setSideBrightness(clampPercent(activeSupported.percent));
        }
      })
      .finally(() => {
        setRefreshingBrightnessMonitors(false);
      });
  }, [nativeDesktop]);

  const handleSelectBrightnessTargetMode = useCallback(
    (mode: 'all' | 'primary') => {
      if (mode === 'all') {
        setBrightnessTargetIds(null);
        return;
      }
      const supported = brightnessMonitors.filter((m) => m.supported);
      const primary = supported.find((m) => m.isPrimary) ?? supported[0];
      if (!primary) return;
      setBrightnessTargetIds([primary.id]);
    },
    [brightnessMonitors]
  );

  const handleToggleBrightnessMonitor = useCallback(
    (monitorId: string) => {
      const target = brightnessMonitors.find((m) => m.id === monitorId);
      if (!target || !target.supported) return;
      const supportedIds = brightnessMonitors.filter((m) => m.supported).map((m) => m.id);
      setBrightnessTargetIds((prev) => {
        const current =
          prev === null ? supportedIds : prev.filter((id) => supportedIds.includes(id));
        const exists = current.includes(monitorId);
        const next = exists
          ? current.filter((id) => id !== monitorId)
          : [...current, monitorId];
        if (supportedIds.length > 0 && supportedIds.every((id) => next.includes(id))) {
          return null;
        }
        return next;
      });
    },
    [brightnessMonitors]
  );

  /* Toast & Copy Feedback */
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToastMsg(null), 1800);
  }, []);

  const triggerEyeContextReaction = useCallback((mood: NotchEyeGestureId) => {
    eyeContextSeqRef.current += 1;
    setEyeContextSignal({ id: eyeContextSeqRef.current, mood });
  }, []);

  /* Ask AI Runtime (Native Rust -> Gemini API via DPAPI vault) */
  const {
    aiMode,
    setAiMode,
    aiAgentMode,
    aiLastPrompt,
    aiAnswer,
    aiUsedModel,
    aiErrorMsg,
    aiErrorIsVault,
    aiDraft,
    setAiDraft,
    aiInputFocused,
    setAiInputFocused,
    stopAiStream,
    handleDraftChange: handleAiDraftChange,
    handleSubmitPrompt: handleAiSubmitPrompt,
    handleClear: handleAiClear,
    handleCycleAgent: handleAiCycleAgent,
  } = useAskAiRuntime({
    nativeDesktop,
    askAiProfile,
    languageRef,
    showToast,
    triggerEyeContextReaction,
    onTypingSignal: triggerAiTyping,
    onPulseSignal: triggerPulse,
  });

  const {
    micActive,
    micDevices,
    cameraDevices,
    selectedMicDeviceId,
    selectedCameraDeviceId,
    refreshingDevices,
    audioInputDsp,
    setAudioInputDsp,
    dictationAudioTuning,
    readMicRmsRef,
    dictElapsedSec,
    dictAgentMode,
    setDictAgentMode,
    dictationAutoInject,
    setDictationAutoInject,
    dictationKeepClipboardBackup,
    setDictationKeepClipboardBackup,
    dictationRecording,
    dictationBusy,
    pttMuted,
    askAiDictationPhase,
    dictationSource,
    dictationFileName,
    dictationResult,
    dictationError,
    localSpeechPreview,
    cameraVoiceListening,
    clearDictFlow,
    stopRealMic,
    enumerateHardwareInputs,
    handleChangeDictationAudioTuning,
    handleChangeAudioInputDsp,
    handleResetDictationAudioTuning,
    ensureRealMicActive,
    toggleRealMic,
    handleSelectMicDevice,
    handleSelectCameraDevice,
    resetSelectedCameraToDefault,
    stopAndTranscribeDictation,
    abortTopDictationIfActive,
    cancelSideDictation,
    cancelAskAiDictation,
    cancelActiveDictation,
    togglePttMute,
    ensureLocalSpeechPreviewForCard,
    startPushToTalkDictation,
    handleTogglePushToTalkDictation,
    handleUploadDictationAudio,
    handleUndoDictationPaste,
    handleCycleDictAgent,
    handleSelectDictationPlacement,
    triggerCameraVoiceCommand,
    resetDictationPreferences,
  } = useDictationRuntime({
    language,
    view,
    lastModule,
    setView,
    selectViewRef,
    audioMode,
    setAudioMode,
    dictationPlacement,
    setDictationPlacement,
    sideDictPhase,
    setSideDictPhase,
    setClipboard,
    setRichClipboard,
    settingsModalOpen,
    closeSettingsSurface,
    cameraVoiceShortcutKey,
    showToast,
    triggerEyeContextReaction,
    onAskAiTranscript: (text) => {
      if (!text) return;
      setAiDraft((prev) => {
        const trimmed = prev.trim();
        return trimmed ? `${trimmed} ${text}` : text;
      });
      setAiMode((cur) => (cur === 'answered' ? 'idle' : cur));
      setAiTypingSignal((n) => n + 1);
    },
    onPulse: triggerPulse,
  });

  const {
    faceIdHelloEnabled,
    faceIdHelloConfig,
    vaultRequireWindowsHello,
    helloCapability,
    helloUnlocked,
    setHelloUnlocked,
    helloVerifying,
    isClipboardLockedByHello,
    isHelloClipboardGuardActive,
    runWindowsHelloVerification,
    androidBridge,
    mcpConfig,
    connectionAudit,
    activeAgentPrompt,
    hydrateConnectionsFromSettings,
    toggleFaceIdHelloEnabled,
    changeFaceIdHelloConfig,
    toggleVaultRequireWindowsHello,
    testWindowsHello,
    lockWindowsHello,
    changeAndroidBridge,
    toggleAndroidCapability,
    revokeAndroidDevice,
    changeMcpConfig,
    toggleMcpPermission,
    applyMcpPreset,
    toggleMcpClientConnected,
    recordAndroidAudit,
    clearConnectionAudit,
    respondAgentPrompt,
    resetConnectionsSecurity,
  } = useConnectionsRuntime({
    nativeDesktop,
    language,
    view,
    lastModule,
    clipboardOpen,
    viewRef,
    lastModuleRef,
    setView,
    selectViewRef,
    setIsPinned: setPinnedSafe,
    showToast,
  });

  /* View navigation */
  const selectView = useCallback(
    (next: ViewId) => {
      if (dictationPlacement === 'side' && (next === 'dict_listening' || next === 'dict_compact')) {
        clearDictFlow();
        setSideDictPhase((prev) => (prev === 'idle' ? 'standby' : prev));
        return;
      }

      if (!next.startsWith('dict_')) {
        abortTopDictationIfActive();
        if (next !== 'ai' && askAiDictationPhase !== 'idle') {
          cancelAskAiDictation();
        }
      }
      setView((prev) => {
        const prevIdx = visibleModules.indexOf(
          (prev === 'lyrics' ? 'music' : prev) as (typeof visibleModules)[number]
        );
        const nextIdx = visibleModules.indexOf(
          (next === 'lyrics' ? 'music' : next) as (typeof visibleModules)[number]
        );
        if (prevIdx !== -1 && nextIdx !== -1 && prevIdx !== nextIdx) {
          setSlideDir(nextIdx > prevIdx ? 1 : -1);
        }
        return next;
      });
      if (VIEW_CONFIG[next].isModule && next !== 'camera') {
        setLastModule(next === 'lyrics' ? 'music' : next);
      }
      if (next === 'queue') {
        setQueue((q) => (q.length === 0 ? INITIAL_QUEUE : q));
      }
    },
    [
      abortTopDictationIfActive,
      askAiDictationPhase,
      cancelAskAiDictation,
      clearDictFlow,
      dictationPlacement,
      visibleModules,
    ]
  );
  selectViewRef.current = selectView;

  const stepModule = useCallback(
    (dir: -1 | 1) => {
      const cur = view === 'lyrics' ? 'music' : view;
      const idx = visibleModules.indexOf(cur as (typeof visibleModules)[number]);
      const baseIdx = idx === -1 ? 0 : idx;
      setSlideDir(dir);
      const target =
        visibleModules[(baseIdx + dir + visibleModules.length) % visibleModules.length];
      selectView(target);
    },
    [view, selectView, visibleModules]
  );

  const {
    showGrid,
    setShowGrid,
    forceHover,
    setForceHover,
    isHovering,
    setIsHovering,
    isExpanded,
    isShellTransitioning,
    canShowFloatingDock,
    showFloatingDock,
    forceDock,
    viewportW,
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
  } = useWindowOverlay({
    nativeDesktop,
    language,
    prefersReducedMotion: Boolean(prefersReducedMotion),
    initialShellStyle: initialSide.shellStyle,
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
    askAiDictationActive: askAiDictationPhase !== 'idle',
    onCancelAskAiDictation: cancelAskAiDictation,
    cameraVoiceShortcutKey,
    quickActionShortcuts,
    triggerCameraVoiceCommand,
    handleTogglePushToTalkDictation,
    cancelActiveDictation,
    isExpandedRef,
    isShellTransitioningRef,
    showToast,
    onPulse: triggerPulse,
  });
  setIsPinnedRef.current = setIsPinned;
  const sideNotchLoaded = useEverOpened(
    (sideEnabled || sideDictPhase !== 'idle') && isFullHeightViewport
  );

  const handlePreviewEyeGesture = useCallback(
    (gesture: NotchEyeGestureId | 'auto', opts?: { fromStudio?: boolean }) => {
      if (eyePreviewTimerRef.current) {
        window.clearTimeout(eyePreviewTimerRef.current);
        eyePreviewTimerRef.current = null;
      }
      eyePreviewSeqRef.current += 1;
      setEyePreviewRequest({ id: eyePreviewSeqRef.current, gesture });
      setActiveStudioEyePreview(gesture);

      if (opts?.fromStudio && gesture !== 'auto') {
        setForceHover(false);
        setIsPinned(false);
        setIsHovering(false);
        setIsPlaying(false);
      }

      if (gesture !== 'auto') {
        const durMs = getGestureDurationMs(gesture);
        eyePreviewTimerRef.current = window.setTimeout(() => {
          setActiveStudioEyePreview('auto');
          eyePreviewTimerRef.current = null;
        }, durMs + 120);
      }
    },
    []
  );

  const copyText = useCallback(
    (text: string, key: string | null, msg: string) => {
      if (navigator.clipboard?.writeText) {
        navigator.clipboard.writeText(text).catch(() => {});
      }
      if (key) {
        setCopiedKey(key);
        window.setTimeout(() => {
          setCopiedKey((prev) => (prev === key ? null : prev));
        }, 1400);
      }
      setClipboard((prev) => {
        if (prev[0]?.text === text) return prev;
        return [{ id: Date.now(), text, time: 'now' }, ...prev.slice(0, 7)];
      });
      setRichClipboard((prev) => {
        if (prev[0]?.content === text) return prev;
        const trimmed = text.trim();
        const isHex = /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{3})$/.test(trimmed);
        const isLink = /^https?:\/\//i.test(trimmed);
        const card: RichClipboardCard = {
          id: Date.now(),
          kind: isHex ? 'color' : isLink ? 'link' : 'text',
          title: isHex
            ? trimmed.toUpperCase()
            : isLink
              ? translate(languageRef.current, 'toast.clipboardLinkTitle')
              : translate(languageRef.current, 'toast.clipboardTextTitle'),
          content: text,
          sourceApp: 'Luixiang',
          time: translate(languageRef.current, 'toast.clipboardNow'),
          colorHex: isHex ? trimmed.toUpperCase() : undefined,
        };
        return [card, ...prev.slice(0, 11)];
      });
      showToast(msg);
    },
    [showToast]
  );

  const handleCopyClipboardImage = useCallback(
    async (card: RichClipboardCard) => {
      let pngBlob = cameraBlobMapRef.current.get(card.id) ?? null;
      if (!pngBlob && card.imageDataUrl) {
        pngBlob = await imageDataUrlToPngBlob(card.imageDataUrl);
        if (pngBlob) {
          cameraBlobMapRef.current.set(card.id, pngBlob);
        }
      }
      if (!pngBlob) {
        copyText(
          card.content,
          `rich-clip-${card.id}`,
          translate(languageRef.current, 'toast.clipboardCopiedItem', { title: card.title })
        );
        return;
      }
      const key = `rich-clip-${card.id}`;
      const copied = await writePngBlobToSystemClipboard(pngBlob);
      if (copied) {
        setCopiedKey(key);
        window.setTimeout(() => {
          setCopiedKey((prev) => (prev === key ? null : prev));
        }, 1400);
        showToast(
          translate(languageRef.current, 'toast.clipboardImageCopied', { title: card.title })
        );
      } else {
        downloadBlobFile(pngBlob, card.content || 'captura_luixiang.png');
        showToast(
          translate(languageRef.current, 'toast.clipboardImageDownloaded', { title: card.title })
        );
      }
    },
    [copyText, showToast]
  );

  const handleStageShelfFiles = useCallback(
    (items: Array<{ name: string; ext: string; size?: string; rawFile?: File }>) => {
      const staged: ShelfFileItem[] = items.map((it) => ({
        id: generateEntityId('sh'),
        name: it.name,
        ext: it.ext,
        size: it.size,
        rawFile: it.rawFile,
      }));
      setShelfFiles((prev) => [...staged, ...prev]);
      if (nativeDesktop) {
        for (const item of staged) {
          void nativeShelfUpsert({
            itemId: item.id,
            kind: item.ext.toLowerCase(),
            title: item.name,
            refValue: item.name,
          });
        }
      }
      showToast(
        translate(languageRef.current, 'toast.shelfAdded', {
          name: items[0]?.name ?? translate(languageRef.current, 'shelf.addFile'),
        })
      );
    },
    [nativeDesktop, showToast]
  );

  /* Persist Glow engine mode */

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_ENGINE_KEY, engineMode);
    } catch {
      // ignore
    }
  }, [engineMode]);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_EYE_CONFIG_KEY, JSON.stringify(eyeConfig));
    } catch {
      // ignore
    }
  }, [eyeConfig]);

  useEffect(() => {
    return () => {
      if (eyePreviewTimerRef.current) {
        window.clearTimeout(eyePreviewTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    try {
      localStorage.setItem(
        STORAGE_SIDE_NOTCH_KEY,
        JSON.stringify({
          enabled: sideEnabled,
          edge: sideEdge,
          mode: sideMode,
          focusMode: sideFocusMode,
          dictationPlacement,
          sideDictationScale,
          settingsGlowLevel,
          musicBeatSync,
          highFrequencyMode,
          cameraVoiceShortcutKey,
          quickActionShortcuts,
          shellStyle,
          floatingDockVisibility,
          miniNotchIdleMode,
          hiddenCarouselModules,
          dockHoverDefaultV2: true,
        })
      );
    } catch {
      // ignore
    }
  }, [
    sideEnabled,
    sideEdge,
    sideMode,
    sideFocusMode,
    dictationPlacement,
    sideDictationScale,
    settingsGlowLevel,
    musicBeatSync,
    highFrequencyMode,
    cameraVoiceShortcutKey,
    quickActionShortcuts,
    shellStyle,
    floatingDockVisibility,
    miniNotchIdleMode,
    hiddenCarouselModules,
  ]);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_SPRING_PARAMS_KEY, JSON.stringify(spring));
    } catch {
      // ignore
    }
  }, [spring]);



  const canShowLyricsPill = hasActiveSyncedLyrics({
    isPlaying,
    musicEmpty,
    lyricsCount: currentTrack.lyrics.length,
    lyricsStatus: currentTrack.lyricsStatus,
    nativeDesktop,
  });
  const isLyricsPillSurface =
    !isExpanded && canShowLyricsPill && (view === 'pill' || view === 'lyrics');
  const isExpandingFromPill = view === 'pill' && isExpanded && canShowLyricsPill;
  const effectiveNotchView: ViewId = isExpandingFromPill
    ? 'lyrics'
    : isLyricsPillSurface
      ? 'pill'
      : view;
  keepLyricsAliveRef.current =
    isExpanded || isLyricsPillSurface || (view === 'pill' && canShowLyricsPill);

  useEffect(() => {
    if (view === 'lyrics' && !isExpanded && canShowLyricsPill) {
      setView('pill');
    } else if (view === 'pill' && isExpanded && canShowLyricsPill) {
      setView('lyrics');
    } else if (view === 'pill' && !canShowLyricsPill) {
      setView('music');
    }
  }, [view, isExpanded, canShowLyricsPill]);

  useEffect(() => {
    if (!nativeDesktop || typeof window === 'undefined') return;
    const rafId = window.requestAnimationFrame(() => {
      window.dispatchEvent(new Event('notch:hit-regions-dirty'));
    });
    return () => window.cancelAnimationFrame(rafId);
  }, [nativeDesktop, effectiveNotchView]);

  const collapsedMiniMode: MiniNotchMode | null =
    isExpanded || isLyricsPillSurface
      ? null
      : resolveMiniNotchMode(isPlaying, musicEmpty, miniNotchIdleMode);
  const miniSpec = collapsedMiniMode ? resolveMiniNotchSpec(collapsedMiniMode) : null;

  /* Reveal hidden native overlay window cleanly after first transparent paint (without blocking on paused rAF) */
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    let dispatched = false;
    let raf1 = 0;
    let raf2 = 0;
    let timerId: number | null = null;

    const triggerReveal = () => {
      if (cancelled || dispatched) return;
      dispatched = true;
      if (timerId !== null) {
        window.clearTimeout(timerId);
        timerId = null;
      }
      if (raf1) {
        window.cancelAnimationFrame(raf1);
        raf1 = 0;
      }
      if (raf2) {
        window.cancelAnimationFrame(raf2);
        raf2 = 0;
      }
      void nativeRevealMainWindow();
    };

    raf1 = window.requestAnimationFrame(() => {
      raf1 = 0;
      if (cancelled) return;
      raf2 = window.requestAnimationFrame(() => {
        raf2 = 0;
        triggerReveal();
      });
    });

    // If WebView2 suspends rAF while `visible: false`, trigger cleanly right after React's initial commit.
    timerId = window.setTimeout(triggerReveal, 32);

    return () => {
      cancelled = true;
      if (raf1) window.cancelAnimationFrame(raf1);
      if (raf2) window.cancelAnimationFrame(raf2);
      if (timerId !== null) window.clearTimeout(timerId);
    };
  }, [nativeDesktop]);

  /* Emit native global cursor coordinates only when Mini-Notch eyes are visible and gazeTracking is active */
  const lastSentCursorGazeRef = useRef<boolean | null>(null);
  const cursorGazeActive =
    nativeDesktop &&
    !isLyricsPillSurface &&
    collapsedMiniMode === 'ambient_eyes' &&
    eyeConfig.gazeTracking &&
    !prefersReducedMotion;
  useEffect(() => {
    if (!nativeDesktop) return;
    if (lastSentCursorGazeRef.current === cursorGazeActive) return;
    lastSentCursorGazeRef.current = cursorGazeActive;
    void nativeSetCursorGazeEnabled(cursorGazeActive);
  }, [nativeDesktop, cursorGazeActive]);



  /* Pre-warm shared Web AudioContext on first user gesture so first hover SFX has zero startup lag */
  useEffect(() => {
    if (!sfxConfig.enabled || sfxConfig.volume <= 0 || typeof window === 'undefined') {
      return;
    }
    const warm = () => {
      prewarmNotchSfxAudioContext(sfxConfig);
      window.removeEventListener('pointerdown', warm);
      window.removeEventListener('keydown', warm);
    };
    window.addEventListener('pointerdown', warm, { passive: true, once: true });
    window.addEventListener('keydown', warm, { passive: true, once: true });
    return () => {
      window.removeEventListener('pointerdown', warm);
      window.removeEventListener('keydown', warm);
    };
  }, [sfxConfig.enabled, sfxConfig.volume]);

  /* Persist SFX preferences and fire Glass Marimba audio cues on genuine state transitions */
  useEffect(() => {
    try {
      localStorage.setItem(SFX_STORAGE_KEY, JSON.stringify(sfxConfig));
    } catch {
      // ignore storage quota errors
    }
  }, [sfxConfig]);

  const sfxMountedRef = useRef(false);
  const prevSfxExpandedRef = useRef(isExpanded);
  const prevSfxViewRef = useRef(view);
  const prevSfxClipboardRef = useRef(clipboardOpen);
  const prevSfxSideDictRef = useRef(sideDictPhase);

  const isSilentFocusActive = sideFocusMode === 'silent' || sideFocusMode === 'sleep';
  const isSilentFocusActiveRef = useRef(isSilentFocusActive);
  isSilentFocusActiveRef.current = isSilentFocusActive;
  const triggerAlertPeekRef = useRef(triggerAlertPeek);
  triggerAlertPeekRef.current = triggerAlertPeek;

  /* Pomodoro Runtime (Tactile Amber Horizontal Ruler Dial + DeskDeck Bridge Sync) */
  const {
    pomoDurationMin,
    pomoPhase,
    pomoSoundOn,
    pomoSec,
    pomoRunning,
    setPomoRunning,
    toggleRun: togglePomoRun,
    reset: resetPomo,
    setPhase: setPomoPhaseAction,
    setDurationMin: setPomoDurationMinAction,
    toggleSound: togglePomoSound,
    applyBridgeControl: applyBridgePomodoroControl,
  } = usePomodoroRuntime({
    nativeDesktop,
    languageRef,
    sfxConfigRef,
    isSilentFocusActiveRef,
    showToast,
    triggerEyeContextReaction,
  });

  useEffect(() => {
    if (!sfxMountedRef.current) {
      sfxMountedRef.current = true;
      prevSfxExpandedRef.current = isExpanded;
      prevSfxViewRef.current = view;
      prevSfxClipboardRef.current = clipboardOpen;
      prevSfxSideDictRef.current = sideDictPhase;
      return;
    }

    const wasExpanded = prevSfxExpandedRef.current;
    const prevView = prevSfxViewRef.current;
    const wasClipboardOpen = prevSfxClipboardRef.current;
    const prevSideDict = prevSfxSideDictRef.current;

    prevSfxExpandedRef.current = isExpanded;
    prevSfxViewRef.current = view;
    prevSfxClipboardRef.current = clipboardOpen;
    prevSfxSideDictRef.current = sideDictPhase;

    const opts = { silentFocusActive: isSilentFocusActive };
    const viewChanged = view !== prevView;
    let eventToPlay: SfxEventId | null = null;

    if (!wasClipboardOpen && clipboardOpen) {
      eventToPlay = 'clipboard_open';
    } else if (sideDictPhase !== prevSideDict) {
      if (sideDictPhase === 'listening') {
        eventToPlay = 'dictation_start';
      } else if (sideDictPhase === 'pasted') {
        eventToPlay = 'dictation_done';
      }
    } else if (viewChanged) {
      if (view === 'notif' || view === 'queue' || view === 'agents') {
        eventToPlay = 'notification';
      } else if (
        view === 'dict_listening' ||
        (view === 'dict_compact' && prevView !== 'dict_listening')
      ) {
        eventToPlay = 'dictation_start';
      } else if (view === 'dict_pasted' && !dictationError) {
        eventToPlay = 'dictation_done';
      }
    }

    if (!eventToPlay && !wasExpanded && isExpanded && view !== 'pill' && prevView !== 'pill') {
      eventToPlay = 'module_open';
    }

    if (!eventToPlay) return;
    const scheduledEvent = eventToPlay;
    let rafInner = 0;
    const rafOuter = window.requestAnimationFrame(() => {
      rafInner = window.requestAnimationFrame(() => {
        playNotchSfx(scheduledEvent, sfxConfig, opts);
      });
    });
    return () => {
      window.cancelAnimationFrame(rafOuter);
      if (rafInner) window.cancelAnimationFrame(rafInner);
    };
  }, [
    clipboardOpen,
    dictationError,
    isExpanded,
    isSilentFocusActive,
    sfxConfig,
    sideDictPhase,
    view,
  ]);

  /* Wallpaper Backdrop + Real-Time Top-Zone Color & Luminance Profile */
  const wallpaperResolved = useMemo(
    () =>
      resolveWallpaperStageBackground({
        presetId: wallpaperPresetId,
        customWallpaper,
        dimmingPct: wallpaperDimming,
      }),
    [wallpaperPresetId, customWallpaper, wallpaperDimming]
  );

  useEffect(() => {
    const imgUrl = wallpaperResolved.activeImageUrl;
    if (!imgUrl) return;

    let cancelled = false;
    void sampleWallpaperImageUrl(imgUrl).then((sample) => {
      if (!cancelled && sample) {
        setSampledWallpaperData({ url: imgUrl, sample });
      }
    });
    return () => {
      cancelled = true;
    };
  }, [wallpaperResolved.activeImageUrl]);

  const wallpaperAdaptiveProfile = useMemo(() => {
    const matchedSample =
      backdrop === 'dark'
        ? getPresetFallbackSample('graphite')
        : backdrop === 'light'
          ? getPresetFallbackSample('daylight')
          : wallpaperResolved.activeImageUrl &&
              sampledWallpaperData?.url === wallpaperResolved.activeImageUrl
            ? sampledWallpaperData.sample
            : getPresetFallbackSample(wallpaperPresetId);
    return buildWallpaperAdaptiveProfile(matchedSample, wallpaperDimming);
  }, [
    backdrop,
    wallpaperResolved.activeImageUrl,
    sampledWallpaperData,
    wallpaperPresetId,
    wallpaperDimming,
  ]);

  /* Active palette resolution (5-lobe RGB tuples: Active Music playback -> Wallpaper / Neutral Harmony -> Manual Aurora) */
  const { targetPalette, settingsPalette, activeHarmonyHex, paletteSource } = useMemo(
    () =>
      resolveHarmonicNotchPalette({
        collapsedMiniMode,
        view,
        backdrop,
        wallpaperHarmonyMode,
        wallpaperAdaptiveProfile,
        isPlaying,
        musicEmpty,
        musicBeatSync,
        trackPaletteHex: currentTrack.palette,
        auroraPreset,
        customAuroraHex,
        themePaletteHex: THEME_AURORA[theme],
        auroraPresetsHex: AURORA_PRESETS,
      }),
    [
      collapsedMiniMode,
      view,
      backdrop,
      wallpaperHarmonyMode,
      wallpaperAdaptiveProfile,
      isPlaying,
      musicEmpty,
      musicBeatSync,
      currentTrack,
      auroraPreset,
      customAuroraHex,
      theme,
    ]
  );

  const handleResetPreferences = useCallback(() => {
    cancelActiveDictation();
    resetMonitorsAndOverlay();
    if (customWallpaperUrlRef.current) {
      URL.revokeObjectURL(customWallpaperUrlRef.current);
      customWallpaperUrlRef.current = null;
    }
    setCustomWallpaper(null);
    setWallpaperSource('preset');
    setBackdrop('wallpaper');
    setWallpaperPresetId('crimson');
    setWallpaperDimming(14);
    setNotchSurfaceOpacity(100);
    setWallpaperHarmonyMode('adaptive');
    setWallpaperUploadError(null);
    try {
      localStorage.removeItem(STORAGE_CUSTOM_WALLPAPER_KEY);
    } catch {
      // ignore
    }
    setFloatingDockVisibility('hover');
    setMiniNotchIdleMode('auto');
    setAutoOpenOnAlert(true);
    setHiddenCarouselModules([...DEFAULT_HIDDEN_CAROUSEL_MODULES]);
    setStayAwake(false);
    setSideEnabled(true);
    setSideEdge('right');
    setSideMode('hud');
    setSideHudChannel('volume');
    setSideFocusMode('work');
    setDictationPlacement(DEFAULT_DICTATION_PLACEMENT);
    setSideDictationScale(1);
    setSideDictPhase('idle');
    setAudioMode('auto');
    setEngineMode('webgl');
    setAuroraPreset('iridescent');
    setCustomAuroraHex('#E879F9');
    setSettingsGlowLevel(0.38);
    setMusicBeatSync(true);
    setHighFrequencyMode(false);
    const defaultShortcuts = { ...DEFAULT_QUICK_ACTION_SHORTCUTS };
    setQuickActionShortcuts(defaultShortcuts);
    setCameraVoiceShortcutKey(DEFAULT_CAMERA_VOICE_SHORTCUT_KEY);
    if (nativeDesktop) {
      void nativeSyncHotkeys(defaultShortcuts);
    }
    setSfxConfig(normalizeNotchSfxConfig(DEFAULT_NOTCH_SFX_CONFIG));
    setSpring({ ...DEFAULT_SPRING_PARAMS });
    resetDictationPreferences();
    resetConnectionsSecurity();
    setAskAiProfile('fast');
    setEyeConfig(normalizeNotchEyeConfig(DEFAULT_NOTCH_EYE_CONFIG));
    setEyePreviewRequest(null);
    setActiveStudioEyePreview('auto');
    showToast(translate(languageRef.current, 'toast.prefsReset'));
  }, [
    cancelActiveDictation,
    nativeDesktop,
    resetDictationPreferences,
    resetConnectionsSecurity,
    resetMonitorsAndOverlay,
    showToast,
  ]);

  /* Persist Wallpaper & Dynamic Contrast Preferences */
  useEffect(() => {
    try {
      localStorage.setItem(
        STORAGE_WALLPAPER_PREFS_KEY,
        JSON.stringify({
          presetId: wallpaperPresetId,
          dimmingPct: wallpaperDimming,
          notchOpacityPct: notchSurfaceOpacity,
          harmonyMode: wallpaperHarmonyMode,
          source: wallpaperSource,
          auroraPreset,
          customAuroraHex,
        })
      );
    } catch {
      // ignore quota errors
    }
  }, [
    wallpaperPresetId,
    wallpaperDimming,
    notchSurfaceOpacity,
    wallpaperHarmonyMode,
    wallpaperSource,
    auroraPreset,
    customAuroraHex,
  ]);

  useEffect(() => {
    return () => {
      if (customWallpaperUrlRef.current) {
        URL.revokeObjectURL(customWallpaperUrlRef.current);
      }
    };
  }, []);

  const handleSelectWallpaperPreset = useCallback(
    (presetId: WallpaperPresetId) => {
      if (presetId === 'custom' && !customWallpaper) return;
      setWallpaperSource(presetId === 'custom' ? 'custom_file' : 'preset');
      setWallpaperPresetId(presetId);
      setBackdrop('wallpaper');
      setWallpaperUploadError(null);
      setPulseSignal((n) => n + 1);
    },
    [customWallpaper]
  );

  const handleSelectWallpaperHarmonyMode = useCallback((mode: WallpaperHarmonyMode) => {
    setWallpaperHarmonyMode(mode);
    setPulseSignal((n) => n + 1);
  }, []);

  const handleUploadWallpaperFile = useCallback(
    (file: File) => {
      const validation = validateWallpaperFile(file, languageRef.current);
      if (!validation.valid) {
        const msg = validation.error ?? translate(languageRef.current, 'wallpaper.err.load');
        setWallpaperUploadError(msg);
        showToast(msg);
        return;
      }

      setWallpaperUploadError(null);
      const objectUrl = URL.createObjectURL(file);
      const img = new Image();

      img.onload = () => {
        const naturalW = img.naturalWidth;
        const naturalH = img.naturalHeight;

        const commitWallpaper = (finalUrl: string, isObjectUrl: boolean) => {
          if (
            customWallpaperUrlRef.current &&
            customWallpaperUrlRef.current !== finalUrl
          ) {
            URL.revokeObjectURL(customWallpaperUrlRef.current);
          }
          customWallpaperUrlRef.current = isObjectUrl ? finalUrl : null;

          const entry: CustomWallpaperData = {
            url: finalUrl,
            name: file.name,
            width: naturalW,
            height: naturalH,
            sizeBytes: file.size,
            isObjectUrl,
          };
          setCustomWallpaper(entry);
          setWallpaperSource('custom_file');
          setWallpaperPresetId('custom');
          setBackdrop('wallpaper');
          setPulseSignal((n) => n + 1);

          if (!isObjectUrl) {
            try {
              localStorage.setItem(STORAGE_CUSTOM_WALLPAPER_KEY, JSON.stringify(entry));
            } catch {
              // ignore quota errors for large base64 strings
            }
          } else {
            try {
              localStorage.removeItem(STORAGE_CUSTOM_WALLPAPER_KEY);
            } catch {
              // ignore
            }
          }

          showToast(
            translate(languageRef.current, 'toast.wallpaperLoaded', {
              res: formatResolutionLabel(naturalW, naturalH),
            })
          );
        };

        if (file.size <= MAX_PERSISTABLE_CUSTOM_BYTES) {
          const reader = new FileReader();
          reader.onload = () => {
            if (typeof reader.result === 'string') {
              URL.revokeObjectURL(objectUrl);
              commitWallpaper(reader.result, false);
            } else {
              commitWallpaper(objectUrl, true);
            }
          };
          reader.onerror = () => commitWallpaper(objectUrl, true);
          reader.readAsDataURL(file);
        } else {
          // Keep full native 4K/8K fidelity in memory via lossless Object URL
          commitWallpaper(objectUrl, true);
        }
      };

      img.onerror = () => {
        URL.revokeObjectURL(objectUrl);
        const msg = translate(languageRef.current, 'wallpaper.err.decode');
        setWallpaperUploadError(msg);
        showToast(msg);
      };

      img.src = objectUrl;
    },
    [showToast]
  );

  const handleClearCustomWallpaper = useCallback(() => {
    if (customWallpaperUrlRef.current) {
      URL.revokeObjectURL(customWallpaperUrlRef.current);
      customWallpaperUrlRef.current = null;
    }
    setCustomWallpaper(null);
    setWallpaperUploadError(null);
    setWallpaperSource('preset');
    setWallpaperPresetId((prev) => (prev === 'custom' ? 'crimson' : prev));
    try {
      localStorage.removeItem(STORAGE_CUSTOM_WALLPAPER_KEY);
    } catch {
      // ignore
    }
    showToast(translate(languageRef.current, 'toast.customWallpaperRemoved'));
  }, [showToast]);

  const handleSyncFromWindowsWallpaper = useCallback(
    async (silent = false) => {
      if (!nativeDesktop) return;
      setSyncingWindowsWallpaper(true);
      try {
        const res = await nativeGetWindowsWallpaper();
        if (!res.ok) {
          if (!silent) {
            showToast(
              formatLocalizedNativeError(
                languageRef.current,
                res.error.code,
                res.error.message,
                'toast.wallpaperReadError'
              )
            );
          }
          return;
        }
        const dto = res.data;
        setWindowsWallpaperPath(dto.path || null);
        if (
          silent &&
          (wallpaperSourceRef.current === 'preset' || wallpaperSourceRef.current === 'custom_file')
        ) {
          return;
        }
        if (dto.dataUrl) {
          const [sample, dims] = await Promise.all([
            sampleWallpaperImageUrl(dto.dataUrl),
            measureImageDimensions(dto.dataUrl),
          ]);
          if (sample) {
            setSampledWallpaperData({ url: dto.dataUrl, sample });
          }
          const fileName = dto.path.split(/[\\/]/).pop()?.trim() || 'Windows Wallpaper';
          const approxBytes = Math.round((dto.dataUrl.length * 3) / 4);
          if (customWallpaperUrlRef.current) {
            URL.revokeObjectURL(customWallpaperUrlRef.current);
            customWallpaperUrlRef.current = null;
          }
          setCustomWallpaper({
            url: dto.dataUrl,
            name: fileName,
            width: dims.width,
            height: dims.height,
            sizeBytes: approxBytes,
            isObjectUrl: false,
          });
          setWallpaperSource('windows');
          setWallpaperPresetId('custom');
          setBackdrop('wallpaper');
          setWallpaperUploadError(null);
          setPulseSignal((n) => n + 1);
          if (!silent) {
            showToast(translate(languageRef.current, 'toast.wallpaperSynced'));
          }
        } else if (!silent) {
          showToast(
            translate(
              languageRef.current,
              dto.path ? 'toast.wallpaperDetectedNoPreview' : 'toast.wallpaperNoneActive'
            )
          );
        }
      } finally {
        setSyncingWindowsWallpaper(false);
      }
    },
    [nativeDesktop, showToast]
  );

  const handleApplyWallpaperToWindows = useCallback(async () => {
    if (!nativeDesktop) return;
    setApplyingWindowsWallpaper(true);
    try {
      const { dataUrl, name } = await resolveWallpaperPayloadForWindows(
        wallpaperPresetId,
        customWallpaper
      );
      const res = await nativeSetWindowsWallpaper(dataUrl, name);
      if (res.ok) {
        setWindowsWallpaperPath(res.data.path || null);
        showToast(translate(languageRef.current, 'toast.wallpaperApplied'));
      } else {
        showToast(
          formatLocalizedNativeError(
            languageRef.current,
            res.error.code,
            res.error.message,
            'toast.wallpaperApplyError'
          )
        );
      }
    } catch {
      showToast(translate(languageRef.current, 'toast.wallpaperPrepareError'));
    } finally {
      setApplyingWindowsWallpaper(false);
    }
  }, [nativeDesktop, wallpaperPresetId, customWallpaper, showToast]);

  const handleToggleAutostart = useCallback(async () => {
    if (!nativeDesktop || autostartBusy) return;
    const nextEnabled = !autostartEnabled;
    setAutostartBusy(true);
    try {
      const res = await nativeSetAutostart(nextEnabled);
      if (res.ok) {
        setAutostartEnabled(res.data.enabled);
        showToast(
          translate(
            languageRef.current,
            res.data.enabled ? 'toast.autostartOn' : 'toast.autostartOff'
          )
        );
      } else {
        showToast(
          formatLocalizedNativeError(
            languageRef.current,
            res.error.code,
            res.error.message,
            'toast.autostartError'
          )
        );
      }
    } finally {
      setAutostartBusy(false);
    }
  }, [nativeDesktop, autostartBusy, autostartEnabled, showToast]);

  /* Concurrent Bubbles Preview ("Two at once") + Action Ring + Audio/Live Activity Handlers */
  const handlePreviewTwoAtOnce = useCallback(() => {
    const bubblesActive = !forceHover && (pomoRunning || stayAwake);
    if (bubblesActive) {
      setPomoRunning(false);
      setStayAwake(false);
      showToast(translate(languageRef.current, 'toast.bubblesTwoOff'));
      return;
    }
    setMusicEmpty(false);
    setIsPlaying(true);
    setPomoRunning(true);
    setStayAwake(true);
    setForceHover(false);
    setIsPinned(false);
    setIsHovering(false);
    showToast(translate(languageRef.current, 'toast.bubblesTwoOn'));
  }, [forceHover, pomoRunning, stayAwake, showToast]);

  /* Dimensions for active view or collapsed Mini-Notch (proportionally scaled per monitor) */
  const viewSpec = VIEW_CONFIG[effectiveNotchView];
  const expandedBaseWidth = Math.min(viewSpec.w, Math.max(264, viewportW - 36));
  const expandedBaseHeight = effectiveNotchView === 'ai' ? 212 : viewSpec.h;
  const isIsland = shellStyle === 'island';

  const baseWidth = miniSpec ? miniSpec.w : expandedBaseWidth;
  const baseHeight = miniSpec ? miniSpec.h : expandedBaseHeight;
  const baseRadius = miniSpec ? miniSpec.r : viewSpec.r;
  const baseEarSize = miniSpec
    ? collapsedMiniMode === 'ambient_eyes'
      ? 14
      : 16
    : baseHeight <= 64
      ? 16
      : 20;

  const scaledNotch = useMemo(
    () =>
      resolveScaledNotchMetrics({
        baseWidth,
        baseHeight,
        baseRadius,
        baseEarSize,
        scale: activeNotchScale,
        viewportWidth: viewportW,
        isIsland,
        isCollapsedMini: Boolean(miniSpec),
      }),
    [baseWidth, baseHeight, baseRadius, baseEarSize, activeNotchScale, viewportW, isIsland, miniSpec]
  );

  const effectiveNotchScale = scaledNotch.effectiveScale;
  const notchWidth = scaledNotch.width;
  const notchHeight = scaledNotch.height;
  const notchRadius = scaledNotch.radius;
  const topCornerRadius = scaledNotch.topCornerRadius;
  const innerNotchRadius = scaledNotch.innerRadius;
  const innerTopCornerRadius = scaledNotch.innerTopCornerRadius;
  const earSize = scaledNotch.earSize;
  const earGeometry = useMemo(() => buildNotchConcaveEarGeometry(earSize), [earSize]);

  const handleNotchMouseMove = useCallback(
    (e: ReactMouseEvent<HTMLDivElement>) => {
      if (!canShowFloatingDock || isShellTransitioning) return;
      const rect = e.currentTarget.getBoundingClientRect();
      if (rect.height < notchHeight - 16) return;
      const distFromBottom = rect.bottom - e.clientY;
      if (distFromBottom <= 28 * effectiveNotchScale) {
        handleDockZoneEnter();
      } else if (
        distFromBottom > 46 * effectiveNotchScale &&
        !isDockDirectHovered &&
        !isDockPopoverOpen
      ) {
        scheduleDockZoneLeave();
      }
    },
    [
      canShowFloatingDock,
      isShellTransitioning,
      notchHeight,
      effectiveNotchScale,
      handleDockZoneEnter,
      isDockDirectHovered,
      isDockPopoverOpen,
      scheduleDockZoneLeave,
    ]
  );

  const shellTransition = useMemo(() => {
    if (prefersReducedMotion) {
      return { duration: 0.1, ease: 'easeOut' as const };
    }
    return { type: 'spring' as const, stiffness: 640, damping: 38, mass: 0.62 };
  }, [prefersReducedMotion]);

  const cycleProbeTimerRef = useRef<number | null>(null);
  useEffect(() => {
    return () => {
      if (cycleProbeTimerRef.current) {
        window.clearTimeout(cycleProbeTimerRef.current);
      }
    };
  }, []);

  const handleRunTransitionCycle = useCallback(() => {
    if (cycleProbeTimerRef.current) {
      window.clearTimeout(cycleProbeTimerRef.current);
      cycleProbeTimerRef.current = null;
    }
    setForceHover(true);
    cycleProbeTimerRef.current = window.setTimeout(() => {
      setForceHover(false);
      cycleProbeTimerRef.current = null;
    }, 540);
  }, []);



  const viewForStudioRef = useRef(view);
  viewForStudioRef.current = view;
  const DICTATION_TOAST_MS = 3000;
  const DICTATION_ABSORB_MS = 280;
  const effectivePopupTimerMs = view === 'dict_pasted' ? 0 : viewSpec.timerMs;
  const [dictCountdownSec, setDictCountdownSec] = useState(3);
  const [dictCountdownAbsorbing, setDictCountdownAbsorbing] = useState(false);
  const [dictCountdownDraining, setDictCountdownDraining] = useState(false);

  const dismissAutoClosingPopup = useCallback(() => {
    cancelAlertPeek();
    setIsPinned(false);
    setForceHover(false);
    setIsHovering(false);
    selectView(lastModule);
  }, [cancelAlertPeek, lastModule, selectView, setForceHover, setIsHovering, setIsPinned]);

  const handlePerimeterTimerStatus = useCallback(
    (status: { text: string; closed: boolean }) => {
      if (!status.closed) return;
      const activeView = viewForStudioRef.current;
      if (activeView === 'notif') {
        dismissAutoClosingPopup();
      }
    },
    [dismissAutoClosingPopup]
  );

  /* Detached 3-2-1 countdown satellite bubble -> swallow back into Notch -> collapse */
  useEffect(() => {
    if (view !== 'dict_pasted' || dictationError) {
      setDictCountdownAbsorbing(false);
      setDictCountdownDraining(false);
      return;
    }
    setDictCountdownSec(3);
    setDictCountdownAbsorbing(false);
    setDictCountdownDraining(false);

    const rafId = window.requestAnimationFrame(() => {
      setDictCountdownDraining(true);
    });
    const tick2 = window.setTimeout(() => setDictCountdownSec(2), 1000);
    const tick1 = window.setTimeout(() => setDictCountdownSec(1), 2000);
    const absorbId = window.setTimeout(() => {
      setDictCountdownAbsorbing(true);
    }, DICTATION_TOAST_MS - DICTATION_ABSORB_MS);
    const closeId = window.setTimeout(() => {
      if (viewForStudioRef.current === 'dict_pasted') {
        dismissAutoClosingPopup();
      }
    }, DICTATION_TOAST_MS);

    return () => {
      window.cancelAnimationFrame(rafId);
      window.clearTimeout(tick2);
      window.clearTimeout(tick1);
      window.clearTimeout(absorbId);
      window.clearTimeout(closeId);
    };
  }, [view, dictationError, dictationResult, dismissAutoClosingPopup]);
  const micActiveForStudioRef = useRef(micActive);
  micActiveForStudioRef.current = micActive;
  const stopRealMicForStudioRef = useRef(stopRealMic);
  stopRealMicForStudioRef.current = stopRealMic;
  const toggleRealMicForStudioRef = useRef(toggleRealMic);
  toggleRealMicForStudioRef.current = toggleRealMic;

  const studioHandlers = useMemo(
    () => ({
      onSelectShellStyle: (style: ShellStyle) => {
        setShellStyle(style);
        showToast(
          translate(
            languageRef.current,
            style === 'island' ? 'toast.shellIsland' : 'toast.shellNotch'
          )
        );
      },
      onOpenWallpaperSettings: () => {
        openSettingsSurface('appearance');
      },
      onToggleGrid: () => setShowGrid((g) => !g),
      onToggleHover: () => setForceHover((h) => !h),
      onToggleDock: () =>
        setFloatingDockVisibility((v) => (v === 'always' ? 'hover' : 'always')),
      onTogglePlay: () => {
        toggleMediaPlay(true);
      },
      onToggleStayAwake: () => {
        setStayAwake((s) => {
          const next = !s;
          showToast(
            translate(
              languageRef.current,
              next ? 'toast.stayAwakeActive' : 'toast.stayAwakeOff'
            )
          );
          return next;
        });
      },
      onToggleClipboard: () => setClipboardOpen((o) => !o),
      onOpenSettings: () => openSettingsSurface(),
      onSelectAudioMode: (m: AudioSimMode) => {
        if (micActiveForStudioRef.current) stopRealMicForStudioRef.current();
        setAudioMode(m);
      },
      onTriggerPulse: () => setPulseSignal((n) => n + 1),
      onToggleMic: () => {
        void toggleRealMicForStudioRef.current();
      },
      onSelectAuroraPreset: (preset: AuroraPresetId) => {
        setAuroraPreset(preset);
        setWallpaperHarmonyMode('manual');
        setPulseSignal((n) => n + 1);
      },
      onCustomHexChange: (hex: string) => {
        setCustomAuroraHex(hex);
        setAuroraPreset('custom');
        setWallpaperHarmonyMode('manual');
      },
      onSelectTrack: (idx: number) => {
        selectTrackPreset(idx);
      },
      onSpringChange: (patch: Partial<SpringParams>) =>
        setSpring((s) => ({ ...s, ...patch })),
      onReplayTimer: () => {
        if (!VIEW_CONFIG[viewForStudioRef.current].timerMs) {
          selectView('notif');
        } else {
          setReplaySignal((n) => n + 1);
        }
      },
      onToggleSideEnabled: () => setSideEnabled((e) => !e),
      onSelectSideEdge: (edge: SideNotchEdge) => {
        setSideEnabled(true);
        setSideEdge(edge);
      },
      onSelectSideMode: (m: SideNotchMode) => {
        setSideEnabled(true);
        setSideMode(m);
      },
      onPreviewEyeGesture: (gesture: NotchEyeGestureId | 'auto') => {
        handlePreviewEyeGesture(gesture, { fromStudio: true });
      },
      onOpenEyeSettings: () => {
        openSettingsSurface('eyes');
      },
    }),
    [handlePreviewEyeGesture, openSettingsSurface, selectView, showToast]
  );

  const notchSurfaceStyle = useMemo(
    () =>
      resolveNotchSurfaceStyle(notchSurfaceOpacity, {
        harmonyMode: wallpaperHarmonyMode,
        profile: wallpaperAdaptiveProfile,
        isWallpaperBackdrop: backdrop === 'wallpaper',
        shellStyle,
      }),
    [notchSurfaceOpacity, wallpaperHarmonyMode, wallpaperAdaptiveProfile, backdrop, shellStyle]
  );

  const isBrightWallpaperStage =
    backdrop === 'wallpaper' && wallpaperAdaptiveProfile.contrastTier === 'bright';

  const nativeHydratedRef = useRef(false);
  const shellStyleRef = useRef(shellStyle);
  shellStyleRef.current = shellStyle;
  const setShellStyleRef = useRef(setShellStyle);
  setShellStyleRef.current = setShellStyle;
  const toggleDictationRef = useRef(handleTogglePushToTalkDictation);
  toggleDictationRef.current = handleTogglePushToTalkDictation;
  const stayAwakeFromBridgeRef = useRef(false);
  const applyBridgePomodoroControlRef = useRef(applyBridgePomodoroControl);
  applyBridgePomodoroControlRef.current = applyBridgePomodoroControl;
  const triggerEyeContextReactionRef = useRef(triggerEyeContextReaction);
  triggerEyeContextReactionRef.current = triggerEyeContextReaction;
  const mcpSyntheticIdSeqRef = useRef(0);

  // Hydrate persisted config & subscribe to native Windows settings & modules
  useEffect(() => {
    if (!nativeDesktop) return;
    document.documentElement.dataset.nativeDesktop = 'true';
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    void Promise.all([nativeGetSettings(), nativeListDisplayMonitors()]).then(
      ([res, monRes]) => {
        if (cancelled) return;
        const nativeMonitors = monRes.ok ? monRes.data : [];
        const displayIdx = res.ok ? (res.data.shell.displayIndex ?? -1) : -1;
        const fallbackStyle =
          res.ok && res.data.shell.style === 'island' ? 'island' : 'notch';
        const nextActiveId = hydrateMonitorsFromNative(
          nativeMonitors,
          displayIdx,
          fallbackStyle
        );
        if (res.ok) {
          const cfg = res.data;
          const persistedLang = normalizeAppLanguage(cfg.language);
          if (persistedLang) {
            try {
              localStorage.setItem(STORAGE_LANGUAGE_KEY, persistedLang);
            } catch {
              // ignore storage errors
            }
            commitLanguage(persistedLang);
          } else {
            void nativePatchSettings({ language: languageRef.current });
          }
          if (cfg.shell.style === 'notch' || cfg.shell.style === 'island') {
            setShellStyle(cfg.shell.style);
          }
          if (cfg.shell.sideNotchEdge === 'left' || cfg.shell.sideNotchEdge === 'right') {
            setSideEdge(cfg.shell.sideNotchEdge);
          }
          if (typeof cfg.shell.sideNotchEnabled === 'boolean') {
            setSideEnabled(cfg.shell.sideNotchEnabled);
          }
          if (typeof cfg.shell.autoOpenOnAlert === 'boolean') {
            setAutoOpenOnAlert(cfg.shell.autoOpenOnAlert);
          }
          if (typeof cfg.shell.scaleTier === 'number' && Number.isFinite(cfg.shell.scaleTier)) {
            const normalizedScale = normalizeNotchScale(
              cfg.shell.scaleTier > 10 ? cfg.shell.scaleTier / 100 : cfg.shell.scaleTier
            );
            applyMonitorScaleTier(nextActiveId, normalizedScale);
          }
          if (
            typeof cfg.shell.sideDictationScale === 'number' &&
            Number.isFinite(cfg.shell.sideDictationScale)
          ) {
            setSideDictationScale(
              normalizeSideDictationScale(
                cfg.shell.sideDictationScale > 10
                  ? cfg.shell.sideDictationScale / 100
                  : cfg.shell.sideDictationScale
              )
            );
          }
          setHighFrequencyMode(Boolean(cfg.shell.highFrequencyMode));
          setMusicBeatSync(Boolean(cfg.shell.musicBeatSync));
          setBrightnessTargetIds(
            Array.isArray(cfg.shell.brightnessTargetIds)
              ? cfg.shell.brightnessTargetIds.filter((id): id is string => typeof id === 'string')
              : null
          );
          if (Array.isArray(cfg.shell.hiddenCarouselModules)) {
            setHiddenCarouselModules(
              normalizeHiddenCarouselModules(cfg.shell.hiddenCarouselModules, MODULE_ORDER)
            );
          }
          if (cfg.shortcuts) {
            setQuickActionShortcuts(normalizeQuickActionShortcuts(cfg.shortcuts));
          }
          if (cfg.vaultPolicy?.askAiProfile === 'balanced' || cfg.vaultPolicy?.askAiProfile === 'fast') {
            setAskAiProfile(cfg.vaultPolicy.askAiProfile);
          }
          hydrateConnectionsFromSettings(cfg);
          if (cfg.audioInputDsp) {
            setAudioInputDsp((prev) => ({
              echoCancellation:
                typeof cfg.audioInputDsp?.echoCancellation === 'boolean'
                  ? cfg.audioInputDsp.echoCancellation
                  : prev.echoCancellation,
              noiseSuppression:
                typeof cfg.audioInputDsp?.noiseSuppression === 'boolean'
                  ? cfg.audioInputDsp.noiseSuppression
                  : prev.noiseSuppression,
              autoGainControl:
                typeof cfg.audioInputDsp?.autoGainControl === 'boolean'
                  ? cfg.audioInputDsp.autoGainControl
                  : prev.autoGainControl,
            }));
          }
        }
        nativeHydratedRef.current = true;
      }
    );

    void Promise.all([
      listenNativeEvent<NotchSettingsWindowOpenedEvent>(
        'notch:settings_window_opened',
        (payload) => {
          if (typeof payload?.initialTab === 'string' && payload.initialTab.trim().length > 0) {
            setSettingsInitialTab(normalizeSettingsTabId(payload.initialTab));
          }
          setSettingsModalOpen(true);
        }
      ),
      listenNativeEvent<Record<string, never>>('notch:settings_window_closed', () => {
        lastSentWallpaperRef.current = undefined;
        setSettingsDragging(false);
        setSettingsModalOpen(false);
      }),
      listenNativeEvent<ClipboardCapturedEvent>('clipboard:entry_added', (payload) => {
        if (!payload?.preview) return;
        const clock = new Date(payload.capturedAtMs || Date.now()).toLocaleTimeString(
          getIntlLocale(languageRef.current),
          {
            hour: '2-digit',
            minute: '2-digit',
          }
        );
        const card: RichClipboardCard = {
          id: payload.capturedAtMs || Date.now(),
          entryId: payload.entryId,
          kind: payload.kind,
          title: payload.title,
          content: payload.preview,
          sourceApp: payload.sourceApp || 'Windows',
          time: clock,
          colorHex: payload.kind === 'color' ? payload.preview.trim() : undefined,
        };
        setRichClipboard((prev) => [card, ...prev.filter((c) => c.content !== card.content)].slice(0, 40));
        setClipboard((prev) => [
          { id: card.id, text: card.content, time: clock },
          ...prev.filter((c) => c.text !== card.content).slice(0, 7),
        ]);
      }),
      listenNativeEvent<BridgeStayAwakeEvent>('bridge:stay_awake_set', (payload) => {
        if (!payload || typeof payload.enabled !== 'boolean') return;
        stayAwakeFromBridgeRef.current = true;
        setStayAwake(payload.enabled);
        showToast(
          payload.enabled
            ? translate(languageRef.current, 'toast.stayAwakeAndroidOn', {
                min: payload.durationMinutes ?? 60,
              })
            : translate(languageRef.current, 'toast.stayAwakeAndroidOff')
        );
      }),
      listenNativeEvent<BridgeNoteUpsertEvent>('bridge:note_upsert', (payload) => {
        if (!payload?.noteId) return;
        const incoming: SyncedNoteItem = {
          noteId: payload.noteId,
          title: payload.title || translate(languageRef.current, 'todo.quickNoteFallback'),
          body: payload.body || '',
          pinned: Boolean(payload.pinned),
          updatedAtMs: payload.updatedAtMs ?? Date.now(),
        };
        setSyncedNotes((prev) =>
          [incoming, ...prev.filter((n) => n.noteId !== incoming.noteId)].sort((a, b) =>
            a.pinned !== b.pinned ? (a.pinned ? -1 : 1) : b.updatedAtMs - a.updatedAtMs
          )
        );
        showToast(
          translate(languageRef.current, 'toast.androidNoteSynced', { title: incoming.title })
        );
      }),
      listenNativeEvent<BridgeNoteDeletedEvent>('bridge:note_deleted', (payload) => {
        if (!payload?.noteId) return;
        setSyncedNotes((prev) => prev.filter((n) => n.noteId !== payload.noteId));
      }),
      listenNativeEvent<BridgePomodoroControlEvent>('bridge:pomodoro_control', (payload) => {
        applyBridgePomodoroControlRef.current(payload);
      }),
      listenNativeEvent<BridgeShelfPushEvent>('bridge:shelf_push', (payload) => {
        if (!payload) return;
        const name = payload.title?.trim() || payload.content?.trim() || 'Shared item';
        const parts = name.split('.');
        const rawExt = parts.length > 1 ? parts[parts.length - 1].trim() : '';
        const looksLikeExt =
          rawExt.length > 0 && rawExt.length <= 5 && !name.includes('://');
        const ext = looksLikeExt
          ? rawExt.toUpperCase()
          : (payload.kind?.trim() || 'LINK').toUpperCase().slice(0, 4);
        const canonicalId = payload.itemId || generateEntityId('sh');
        const nextItem: ShelfFileItem = {
          id: canonicalId,
          name,
          ext,
          size: 'Android',
          kind: payload.kind,
          content: payload.content,
        };
        setShelfFiles((prev) => [
          nextItem,
          ...prev.filter((f) => f.id !== canonicalId),
        ]);
        showToast(translate(languageRef.current, 'toast.androidShelfAdded', { name }));
      }),
      listenNativeEvent<BridgeNotchControlEvent>('bridge:notch_control', (payload) => {
        if (!payload?.action) return;
        if (payload.action === 'open_view') {
          const candidate = payload.viewId?.trim();
          if (candidate && Object.prototype.hasOwnProperty.call(VIEW_CONFIG, candidate)) {
            selectViewRef.current(candidate as ViewId);
          }
          setIsPinned(true);
        } else if (payload.action === 'collapse') {
          setIsPinned(false);
        } else if (payload.action === 'toggle_shell_style') {
          const nextStyle: ShellStyle = shellStyleRef.current === 'island' ? 'notch' : 'island';
          setShellStyleRef.current(nextStyle);
          showToast(
            translate(
              languageRef.current,
              nextStyle === 'island' ? 'toast.shellIsland' : 'toast.shellNotch'
            )
          );
        } else if (payload.action === 'start_dictation') {
          toggleDictationRef.current();
        } else if (payload.action === 'toggle_clipboard') {
          setClipboardOpen((open) => !open);
        }
      }),
      listenNativeEvent<BridgeAudioOutputSelectedEvent>(
        'bridge:audio_output_selected',
        (payload) => {
          const device = payload?.outputDevice?.trim();
          if (!device) return;
          showToast(
            translate(languageRef.current, 'toast.bridgeAudioOutputSelected', { device })
          );
        }
      ),
      listenNativeEvent<BridgeMacroActionEvent>('bridge:macro_action', (payload) => {
        if (!payload) return;
        const label = payload.label?.trim() || payload.actionType?.trim() || payload.id?.trim();
        if (!label) return;
        triggerEyeContextReactionRef.current('happy');
        showToast(translate(languageRef.current, 'toast.bridgeMacroAction', { label }));
      }),
      listenNativeEvent<BridgeObsToggledEvent>('bridge:obs_toggled', (payload) => {
        if (!payload || typeof payload.onAir !== 'boolean') return;
        triggerEyeContextReactionRef.current(payload.onAir ? 'curious' : 'happy');
        showToast(
          translate(
            languageRef.current,
            payload.onAir ? 'toast.bridgeObsOnAir' : 'toast.bridgeObsOffAir'
          )
        );
      }),
      listenNativeEvent<BridgeRuleToggledEvent>('bridge:rule_toggled', (payload) => {
        const ruleId = payload?.ruleId?.trim();
        if (!ruleId || typeof payload.active !== 'boolean') return;
        showToast(
          translate(
            languageRef.current,
            payload.active ? 'toast.bridgeRuleEnabled' : 'toast.bridgeRuleDisabled',
            { ruleId }
          )
        );
      }),
      listenNativeEvent<BridgePowerProfileSetEvent>('bridge:power_profile_set', (payload) => {
        const profile = payload?.profile?.trim();
        if (!profile) return;
        showToast(translate(languageRef.current, 'toast.bridgePowerProfileSet', { profile }));
      }),
      listenNativeEvent<McpRingPresetTriggeredEvent>('mcp:ring_preset_triggered', (payload) => {
        const presetId = payload?.presetId?.trim();
        if (!presetId) return;
        const label = payload.label?.trim() || presetId;
        if (presetId === 'face_camera') {
          selectViewRef.current('camera');
          setIsPinned(true);
        } else if (presetId === 'clipboard_history') {
          setClipboardOpen((open) => !open);
        } else if (presetId === 'ask_ai') {
          selectViewRef.current('ai');
          setIsPinned(true);
        } else if (presetId === 'open_tray') {
          selectViewRef.current('shelf');
          setIsPinned(true);
        } else if (presetId === 'stay_awake') {
          setStayAwake((prev) => !prev);
        } else if (presetId === 'voice_transcribe') {
          toggleDictationRef.current();
        }
        triggerEyeContextReactionRef.current('happy');
        showToast(translate(languageRef.current, 'toast.mcpRingPresetTriggered', { label }));
      }),
      listenNativeEvent<McpTodoCreatedEvent>('mcp:todo_created', (payload) => {
        const todo = payload?.todo;
        if (!todo?.todoId) return;
        let updatedExisting = false;
        setTodos((prev) => {
          const hasMatch = prev.some((t) => t.id === todo.todoId);
          if (hasMatch) {
            updatedExisting = true;
            return prev.map((t) =>
              t.id === todo.todoId ? { ...t, text: todo.text, done: todo.done } : t
            );
          }
          return [{ id: todo.todoId, text: todo.text, done: todo.done }, ...prev];
        });
        setTodoEmptyPreview(false);
        showToast(
          translate(
            languageRef.current,
            updatedExisting ? 'toast.mcpTodoUpdated' : 'toast.mcpTodoCreated',
            { text: todo.text }
          )
        );
      }),
      listenNativeEvent<McpShelfUpdatedEvent>('mcp:shelf_updated', (payload) => {
        if (!payload) return;
        if (payload.action === 'clear') {
          setShelfFiles([]);
          showToast(translate(languageRef.current, 'toast.mcpShelfCleared'));
          return;
        }
        if (payload.action === 'delete') {
          setShelfFiles((prev) => prev.filter((f) => f.id !== payload.itemId));
          return;
        }
        if (payload.action === 'add' && payload.item) {
          const item = payload.item;
          const name = item.title?.trim() || item.refValue?.trim() || 'MCP Item';
          const sourceForExt = item.refValue?.trim() || name;
          const parts = sourceForExt.split('.');
          const rawExt = parts.length > 1 ? parts[parts.length - 1].trim() : '';
          const looksLikeExt =
            rawExt.length > 0 && rawExt.length <= 5 && !sourceForExt.includes('://');
          const ext = looksLikeExt
            ? rawExt.toUpperCase()
            : (item.kind?.trim() || 'MCP').toUpperCase().slice(0, 4);
          setShelfFiles((prev) => {
            if (prev.some((f) => f.id === item.itemId)) {
              return prev.map((f) => (f.id === item.itemId ? { ...f, name, ext } : f));
            }
            return [{ id: item.itemId, name, ext, size: 'MCP' }, ...prev];
          });
          showToast(translate(languageRef.current, 'toast.mcpShelfAdded', { name }));
        }
      }),
      listenNativeEvent<McpItemsDeletedEvent>('mcp:items_deleted', (payload) => {
        if (!payload?.deleted || !payload.id) return;
        if (payload.kind === 'todo') {
          setTodos((prev) => prev.filter((t) => t.id !== payload.id));
        } else if (payload.kind === 'shelf') {
          setShelfFiles((prev) => prev.filter((f) => f.id !== payload.id));
        }
      }),
      listenNativeEvent<McpNotchNotifyEvent>('mcp:notch_notify', (payload) => {
        if (!payload?.title && !payload?.message) return;
        const dot = notificationDotForLevel(payload.level);
        const createdAtMs =
          typeof payload.createdAtMs === 'number' && Number.isFinite(payload.createdAtMs)
            ? payload.createdAtMs
            : Date.now();
        const clock = new Date(createdAtMs).toLocaleTimeString(
          getIntlLocale(languageRef.current),
          {
            hour: '2-digit',
            minute: '2-digit',
          }
        );
        mcpSyntheticIdSeqRef.current += 1;
        const itemId = createdAtMs * 100 + (mcpSyntheticIdSeqRef.current % 100);
        const openTarget = payload.openTarget?.trim() || null;
        const copyVal =
          payload.copyText?.trim() || payload.message || payload.title || null;
        const nextItem: NotificationItem = {
          id: itemId,
          storedId: payload.id,
          source: payload.source || 'MCP',
          level: payload.level || 'info',
          title: payload.title || 'MCP',
          body: payload.message || '',
          time: clock,
          dot,
          action: openTarget ? 'Open' : 'Copy',
          copy: copyVal,
          openTarget,
          createdAtMs,
        };
        setQueue((prev) => {
          const deduped = payload.id
            ? prev.filter((item) => item.storedId !== payload.id)
            : prev;
          return [nextItem, ...deduped.slice(0, 49)];
        });
        triggerEyeContextReactionRef.current(payload.level === 'error' ? 'curious' : 'happy');
        const shouldAutoOpen = shouldAutoOpenNotchOnAlert({
          autoOpenOnAlert: autoOpenOnAlertRef.current,
          isSilentFocusActive: isSilentFocusActiveRef.current,
          currentView: viewRef.current,
        });
        if (shouldAutoOpen) {
          selectViewRef.current('notif');
          triggerAlertPeekRef.current(4500);
        }
        showToast(
          payload.title && payload.message
            ? `${payload.title}: ${payload.message}`
            : payload.title || payload.message
        );
      }),
      listenNativeEvent<McpNotchStatusBannerEvent>('mcp:notch_status_banner', (payload) => {
        if (!payload?.text) return;
        const bannerText = payload.badge?.trim()
          ? `${payload.badge.trim()} · ${payload.text}`
          : payload.text;
        setToastMsg(bannerText);
        if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
        const durationMs = Math.min(120, Math.max(2, payload.durationSec || 10)) * 1000;
        toastTimerRef.current = window.setTimeout(() => setToastMsg(null), durationMs);
      }),
      listenNativeEvent<McpWaterLoggedEvent>('mcp:water_logged', (payload) => {
        if (!payload) return;
        if (payload.day) {
          setWaterMl(payload.day.totalMl);
          setWaterGoal(payload.day.goalMl || 1500);
          if (Array.isArray(payload.day.hourly) && payload.day.hourly.length > 0) {
            setWaterHourly(payload.day.hourly);
          }
          showToast(
            translate(
              languageRef.current,
              payload.reset ? 'toast.mcpWaterReset' : 'toast.mcpWaterAdded',
              { delta: payload.amountMl }
            )
          );
          return;
        }
        if (payload.reset) {
          setWaterMl(0);
          setWaterHourly(INITIAL_WATER_HOURLY.map((b) => ({ ...b, ml: 0 })));
          showToast(translate(languageRef.current, 'toast.mcpWaterReset'));
          return;
        }
        const delta = payload.amountMl > 0 ? payload.amountMl : payload.totalMl;
        if (delta <= 0) return;
        setWaterMl((ml) => Math.min(10000, ml + delta));
        setWaterHourly((prev) => {
          const next = prev.map((b) => ({ ...b }));
          const slot = next.find((b) => b.ml === 0) ?? next[next.length - 1];
          if (slot) {
            slot.ml = Math.min(4000, slot.ml + delta);
          }
          return next;
        });
        showToast(translate(languageRef.current, 'toast.mcpWaterAdded', { delta }));
      }),
      listenNativeEvent<McpSettingsPatchedEvent>('mcp:settings_patched', (payload) => {
        if (payload?.askAiProfile === 'fast' || payload?.askAiProfile === 'balanced') {
          setAskAiProfile(payload.askAiProfile);
        }
        const shell = payload?.shell;
        if (!shell) return;
        if (shell.style === 'notch' || shell.style === 'island') {
          setShellStyleRef.current(shell.style);
        }
        if (shell.sideNotchEdge === 'left' || shell.sideNotchEdge === 'right') {
          setSideEdge(shell.sideNotchEdge);
        }
        if (typeof shell.highFrequencyMode === 'boolean') {
          setHighFrequencyMode(shell.highFrequencyMode);
        }
        if (typeof shell.musicBeatSync === 'boolean') {
          setMusicBeatSync(shell.musicBeatSync);
        }
        if (typeof shell.scaleTier === 'number' && Number.isFinite(shell.scaleTier)) {
          const normalizedScale = normalizeNotchScale(
            shell.scaleTier > 10 ? shell.scaleTier / 100 : shell.scaleTier
          );
          applyMonitorScaleTier(activeMonitorIdRef.current, normalizedScale);
        }
        if (
          typeof shell.sideDictationScale === 'number' &&
          Number.isFinite(shell.sideDictationScale)
        ) {
          setSideDictationScale(
            normalizeSideDictationScale(
              shell.sideDictationScale > 10
                ? shell.sideDictationScale / 100
                : shell.sideDictationScale
            )
          );
        }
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
  }, [nativeDesktop, showToast]);

  // Sync Windows Stay Awake (`StayAwakeManager` dedicated thread + broadcast to Android)
  useEffect(() => {
    if (!nativeDesktop) return;
    if (stayAwakeFromBridgeRef.current) {
      stayAwakeFromBridgeRef.current = false;
      return;
    }
    void nativeSetStayAwake(stayAwake);
  }, [nativeDesktop, stayAwake]);



  // Hydrate persisted SQLite clipboard history, synced notes, shelf items, and todos on native desktop boot
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    void nativeListClipboard(40).then((res) => {
      if (cancelled || !res.ok) return;
      const mappedCards: RichClipboardCard[] = res.data.map((entry, idx) => ({
        id: entry.capturedAtMs * 100 + (idx % 100),
        entryId: entry.entryId,
        kind:
          entry.kind === 'link' || entry.kind === 'color' || entry.kind === 'code'
            ? entry.kind
            : 'text',
        title:
          entry.kind === 'link'
            ? 'Enlace'
            : entry.kind === 'color'
              ? 'Color HEX'
              : entry.kind === 'code'
                ? 'Código'
                : 'Portapapeles',
        content: entry.preview,
        sourceApp: 'Windows',
        time: new Date(entry.capturedAtMs || Date.now()).toLocaleTimeString(
          getIntlLocale(languageRef.current),
          {
            hour: '2-digit',
            minute: '2-digit',
          }
        ),
        pinned: entry.pinned,
        colorHex: entry.kind === 'color' ? entry.preview.trim() : undefined,
      }));
      setRichClipboard((prev) => {
        const sessionImages = prev.filter((c) => c.kind === 'image' && Boolean(c.imageDataUrl));
        const mappedIds = new Set(mappedCards.map((c) => c.id));
        const preserved = sessionImages.filter((c) => !mappedIds.has(c.id));
        return [...preserved, ...mappedCards].slice(0, 40);
      });
      setClipboard(
        mappedCards.slice(0, 8).map((c) => ({
          id: c.id,
          text: c.content,
          time: c.time,
        }))
      );
    });
    void nativeNotesList().then((res) => {
      if (cancelled || !res.ok) return;
      setSyncedNotes(res.data);
    });
    void nativeShelfList().then((res) => {
      if (cancelled || !res.ok) return;
      const mapped: ShelfFileItem[] = res.data.map((item) => ({
        id: item.itemId,
        name: item.title || item.refValue,
        ext: (item.kind || 'LINK').toUpperCase().slice(0, 4),
        size: 'Sync',
        kind: item.kind,
        content: item.refValue,
      }));
      setShelfFiles(mapped);
    });
    void nativeTodosList().then((res) => {
      if (cancelled || !res.ok) return;
      const mappedTodos: TodoItem[] = res.data.map((item) => ({
        id: item.todoId,
        text: item.text,
        done: item.done,
      }));
      setTodos(mappedTodos);
    });
    void nativeListNotifications(50).then((res) => {
      if (cancelled || !res.ok) return;
      const mappedQueue: NotificationItem[] = res.data.map((item, idx) => {
        const createdAtMs = item.createdAtMs || Date.now();
        const clock = new Date(createdAtMs).toLocaleTimeString(
          getIntlLocale(languageRef.current),
          {
            hour: '2-digit',
            minute: '2-digit',
          }
        );
        const openTarget = item.openTarget?.trim() || null;
        return {
          id: createdAtMs * 100 + (idx % 100),
          storedId: item.id,
          source: item.source || 'MCP',
          level: item.level || 'info',
          title: item.title,
          body: item.message,
          time: clock,
          dot: notificationDotForLevel(item.level),
          action: openTarget ? 'Open' : 'Copy',
          copy: item.copyText?.trim() || item.message || item.title || null,
          openTarget,
          createdAtMs,
        };
      });
      setQueue(mappedQueue);
    });
    return () => {
      cancelled = true;
    };
  }, [nativeDesktop]);

  // Hydrate WASAPI audio sessions + display brightness and subscribe to live push events on native desktop
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    void nativeListAudioSessions().then((res) => {
      if (!cancelled && res.ok) {
        applyNativeAudioSessions(res.data);
      }
    });

    void nativeGetBrightness().then((res) => {
      if (!cancelled && res.ok && res.data.supported) {
        applyNativeBrightness(res.data);
      }
    });

    void nativeListBrightnessMonitors(false).then((res) => {
      if (!cancelled && res.ok) {
        setBrightnessMonitors(res.data);
      }
    });

    void Promise.all([
      listenNativeEvent<WasapiSessionDto[]>('audio:updated', (payload) => {
        if (!cancelled && Array.isArray(payload)) {
          applyNativeAudioSessions(payload);
        }
      }),
      listenNativeEvent<DisplayBrightnessDto>('brightness:updated', (payload) => {
        if (!cancelled && payload) {
          applyNativeBrightness(payload);
        }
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
  }, [nativeDesktop, applyNativeAudioSessions, applyNativeBrightness]);

  // Live WASAPI audio sessions only while Audio Mixer view is expanded and visible
  useEffect(() => {
    if (!nativeDesktop || view !== 'audio' || !isExpanded) return;
    let cancelled = false;
    const refresh = () => {
      if (typeof document !== 'undefined' && document.hidden) return;
      void nativeListAudioSessions().then((res) => {
        if (cancelled || !res.ok) return;
        applyNativeAudioSessions(res.data);
      });
    };
    refresh();
    const id = window.setInterval(refresh, 2500);
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, [nativeDesktop, view, isExpanded, applyNativeAudioSessions]);

  // Hydrate Windows autostart status & desktop wallpaper palette on native host mount
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    void nativeGetAutostart().then((res) => {
      if (!cancelled && res.ok) {
        setAutostartEnabled(res.data.enabled);
      }
    });
    void handleSyncFromWindowsWallpaper(true);
    return () => {
      cancelled = true;
    };
    // Run once on native mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [nativeDesktop]);

  // Persist shell display preferences atomically to `%APPDATA%\Luixiang\config.json`
  useEffect(() => {
    if (!nativeDesktop || !nativeHydratedRef.current) return;
    void nativePatchSettings({
      shell: {
        style: shellStyle,
        theme,
        scaleTier: Math.round(activeNotchScale * 100),
        sideNotchEdge: sideEdge,
        sideNotchEnabled: sideEnabled,
        sideDictationScale: Math.round(sideDictationScale * 100),
        autoOpenOnAlert,
        highFrequencyMode,
        musicBeatSync,
        brightnessTargetIds,
        hiddenCarouselModules,
      },
    });
  }, [
    nativeDesktop,
    shellStyle,
    theme,
    activeNotchScale,
    sideEdge,
    sideEnabled,
    sideDictationScale,
    autoOpenOnAlert,
    highFrequencyMode,
    musicBeatSync,
    brightnessTargetIds,
    hiddenCarouselModules,
  ]);

  // Hydrate daily hydration from SQLite (`hydration_daily`) on native desktop boot and at local midnight rollover
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    void nativeWaterGetToday().then((res) => {
      if (cancelled || !res.ok) return;
      setWaterMl(res.data.totalMl);
      setWaterGoal(res.data.goalMl || 1500);
      if (Array.isArray(res.data.hourly) && res.data.hourly.length > 0) {
        setWaterHourly(res.data.hourly);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [nativeDesktop, todayLocalDateKey]);

  // Persist Audio DSP, Windows Hello, and Ask AI profile atomically to `%APPDATA%\Luixiang\config.json`
  useEffect(() => {
    if (!nativeDesktop || !nativeHydratedRef.current) return;
    void nativePatchSettings({
      audioInputDsp,
      faceIdHelloConfig,
      vaultPolicy: {
        askAiProfile,
        requireWindowsHello: vaultRequireWindowsHello,
      },
    });
  }, [nativeDesktop, audioInputDsp, faceIdHelloConfig, askAiProfile, vaultRequireWindowsHello]);

  const settingsTrackSummary = useMemo<SettingsTrackSummary>(
    () => ({
      title: currentTrack.title,
      artist: currentTrack.artist,
      bpm: currentTrack.bpm,
      groove: currentTrack.groove,
      art: currentTrack.art,
    }),
    [
      currentTrack.title,
      currentTrack.artist,
      currentTrack.bpm,
      currentTrack.groove,
      currentTrack.art,
    ]
  );

  const settingsSnapshot = useMemo<SettingsSnapshotPayload | null>(
    () => {
      if (nativeDesktop && !settingsModalOpen) return null;
      return {
        isNativeDesktopHost: nativeDesktop,
      language,
      monitors,
      activeMonitorId: activeMonitor.id,
      hasExtendedScreen,
      collapsedBaseSize: resolveMiniNotchSpec(
        resolveMiniNotchMode(isPlaying, musicEmpty, miniNotchIdleMode)
      ),
      expandedBaseSize: {
        w: expandedBaseWidth,
        h: expandedBaseHeight,
        label: viewSpec.label,
      },
      backdrop,
      wallpaperPresetId,
      hasCustomWallpaper: Boolean(customWallpaper),
      wallpaperDimming,
      notchSurfaceOpacity,
      effectiveNotchOpacity: notchSurfaceStyle.effectiveOpacityPct,
      contrastCompensationApplied: notchSurfaceStyle.contrastCompensationApplied,
      wallpaperHarmonyMode,
      wallpaperAdaptiveProfile,
      activeHarmonyHex,
      wallpaperUploadError,
      showGrid,
      autostartEnabled,
      autostartBusy,
      windowsWallpaperPath,
      syncingWindowsWallpaper,
      applyingWindowsWallpaper,
      view,
      hiddenCarouselModules,
      shellStyle,
      notchScale: activeNotchScale,
      floatingDockVisibility,
      miniNotchIdleMode,
      stayAwake,
      autoOpenOnAlert,
      forceHover,
      forceDock,
      isPlaying,
      sideEnabled,
      sideEdge,
      sideMode,
      sideHudChannel,
      sideVolume,
      sideBrightness,
      sideFocusMode,
      brightnessMonitors,
      brightnessTargetIds,
      refreshingBrightnessMonitors,
      dictationPlacement,
      sideDictationScale,
      micActive: micActive || dictationRecording,
      dictAgentMode,
      dictationAutoInject,
      dictationKeepClipboardBackup,
      dictationShortcutLabel: quickActionShortcuts.start_dictation ?? 'Alt+D',
      dictationBusy,
      dictationResult,
      dictationError,
      dictationAudioTuning,
      calibrationTriggerSeq,
      engineMode,
      auroraPreset,
      customAuroraHex,
      targetPalette: settingsPalette,
      spring,
      settingsGlowLevel,
      currentTrack: settingsTrackSummary,
      musicEmpty,
      musicBeatSync,
      highFrequencyMode,
      micDevices,
      cameraDevices,
      selectedMicDeviceId,
      selectedCameraDeviceId,
      refreshingDevices,
      audioInputDsp,
      faceIdHelloEnabled,
      faceIdHelloConfig,
      vaultRequireWindowsHello,
      helloCapability,
      helloUnlocked,
      helloVerifying,
      cameraVoiceShortcutKey,
      cameraVoiceListening,
      quickActionShortcuts,
      sfxConfig,
      eyeConfig,
      eyePreviewRequest,
      askAiProfile,
      androidBridge,
      mcpConfig,
      connectionAudit,
      };
    },
    [
      settingsModalOpen,
      nativeDesktop,
      language,
      monitors,
      activeMonitor.id,
      hasExtendedScreen,
      isPlaying,
      musicEmpty,
      expandedBaseWidth,
      expandedBaseHeight,
      viewSpec.label,
      backdrop,
      wallpaperPresetId,
      customWallpaper,
      wallpaperDimming,
      notchSurfaceOpacity,
      notchSurfaceStyle.effectiveOpacityPct,
      notchSurfaceStyle.contrastCompensationApplied,
      wallpaperHarmonyMode,
      wallpaperAdaptiveProfile,
      activeHarmonyHex,
      wallpaperUploadError,
      showGrid,
      autostartEnabled,
      autostartBusy,
      windowsWallpaperPath,
      syncingWindowsWallpaper,
      applyingWindowsWallpaper,
      view,
      hiddenCarouselModules,
      shellStyle,
      activeNotchScale,
      floatingDockVisibility,
      miniNotchIdleMode,
      stayAwake,
      autoOpenOnAlert,
      forceHover,
      forceDock,
      sideEnabled,
      sideEdge,
      sideMode,
      sideHudChannel,
      sideVolume,
      sideBrightness,
      sideFocusMode,
      brightnessMonitors,
      brightnessTargetIds,
      refreshingBrightnessMonitors,
      dictationPlacement,
      sideDictationScale,
      micActive,
      dictationRecording,
      dictAgentMode,
      dictationAutoInject,
      dictationKeepClipboardBackup,
      quickActionShortcuts,
      dictationBusy,
      dictationResult,
      dictationError,
      dictationAudioTuning,
      calibrationTriggerSeq,
      engineMode,
      auroraPreset,
      customAuroraHex,
      settingsPalette,
      spring,
      settingsGlowLevel,
      settingsTrackSummary,
      musicBeatSync,
      highFrequencyMode,
      micDevices,
      cameraDevices,
      selectedMicDeviceId,
      selectedCameraDeviceId,
      refreshingDevices,
      audioInputDsp,
      faceIdHelloEnabled,
      faceIdHelloConfig,
      vaultRequireWindowsHello,
      helloCapability,
      helloUnlocked,
      helloVerifying,
      cameraVoiceShortcutKey,
      cameraVoiceListening,
      sfxConfig,
      eyeConfig,
      eyePreviewRequest,
      askAiProfile,
      androidBridge,
      mcpConfig,
      connectionAudit,
    ]
  );

  const settingsCallbacks = {
    onChangeEyeConfig: (patch: Partial<NotchEyeConfig>) =>
      setEyeConfig((prev) => normalizeNotchEyeConfig({ ...prev, ...patch })),
    onToggleEyeGesture: (gesture: NotchEyeGestureId) =>
      setEyeConfig((prev) => ({
        ...prev,
        gestures: {
          ...prev.gestures,
          [gesture]: !prev.gestures[gesture],
        },
      })),
    onPreviewEyeGesture: (gesture: NotchEyeGestureId | 'auto') => {
      handlePreviewEyeGesture(gesture, { fromStudio: false });
    },
    onResetEyeConfig: () => {
      setEyeConfig(normalizeNotchEyeConfig(DEFAULT_NOTCH_EYE_CONFIG));
      setEyePreviewRequest(null);
      setActiveStudioEyePreview('auto');
      showToast(translate(languageRef.current, 'toast.eyesReset'));
    },
    onChangeSfxConfig: (patch: Partial<NotchSfxConfig>) =>
      setSfxConfig((prev) => normalizeNotchSfxConfig({ ...prev, ...patch })),
    onToggleSfxCategory: (category: SfxCategoryId) =>
      setSfxConfig((prev) => ({
        ...prev,
        categories: {
          ...prev.categories,
          [category]: !prev.categories[category],
        },
      })),
    onPreviewSfx: (eventId: SfxEventId) => {
      playNotchSfx(eventId, sfxConfig, {
        silentFocusActive: isSilentFocusActive,
        bypassSilentFocus: true,
        bypassCooldown: true,
      });
    },
    onResetSfxConfig: () => {
      setSfxConfig(normalizeNotchSfxConfig(DEFAULT_NOTCH_SFX_CONFIG));
      showToast(translate(languageRef.current, 'toast.sfxReset'));
    },
    onSelectMicDevice: handleSelectMicDevice,
    onSelectCameraDevice: handleSelectCameraDevice,
    onRefreshMediaDevices: () => {
      void enumerateHardwareInputs(true);
    },
    onChangeAudioInputDsp: handleChangeAudioInputDsp,
    onToggleFaceIdHelloEnabled: toggleFaceIdHelloEnabled,
    onChangeFaceIdHelloConfig: changeFaceIdHelloConfig,
    onToggleVaultRequireWindowsHello: toggleVaultRequireWindowsHello,
    onTestWindowsHello: testWindowsHello,
    onLockWindowsHello: lockWindowsHello,
    onSelectMonitor: handleSelectMonitor,
    onRefreshMonitors: handleRefreshMonitors,
    onSelectNotchScale: handleSelectNotchScale,
    onChangeMonitorCount: handleChangeMonitorCount,
    onSelectBackdrop: setBackdrop,
    onSelectWallpaperPreset: handleSelectWallpaperPreset,
    onSelectWallpaperHarmonyMode: handleSelectWallpaperHarmonyMode,
    onUploadWallpaperFile: handleUploadWallpaperFile,
    onClearCustomWallpaper: handleClearCustomWallpaper,
    onChangeWallpaperDimming: (val: number) => setWallpaperDimming(clampWallpaperDimming(val)),
    onChangeNotchSurfaceOpacity: (val: number) =>
      setNotchSurfaceOpacity(clampNotchOpacity(val)),
    onToggleGrid: () => setShowGrid((g) => !g),
    onToggleAutostart: () => {
      void handleToggleAutostart();
    },
    onSyncFromWindowsWallpaper: () => {
      void handleSyncFromWindowsWallpaper(false);
    },
    onApplyWallpaperToWindows: () => {
      void handleApplyWallpaperToWindows();
    },
    onResetPreferences: handleResetPreferences,
    onSelectShellStyle: setShellStyle,
    onSelectFloatingDockVisibility: setFloatingDockVisibility,
    onSelectMiniNotchIdleMode: setMiniNotchIdleMode,
    onToggleStayAwake: () => setStayAwake((s) => !s),
    onToggleAutoOpenOnAlert: () => setAutoOpenOnAlert((prev) => !prev),
    onToggleHover: () => setForceHover((h) => !h),
    onToggleDock: () =>
      setFloatingDockVisibility((v) => (v === 'always' ? 'hover' : 'always')),
    onTogglePlay: () => {
      toggleMediaPlay(true);
    },
    onSelectView: selectView,
    onSelectLanguage: handleSelectLanguage,
    onTestCameraPreview: () => {
      closeSettingsSurface();
      selectView('camera');
    },
    onToggleCarouselModule: handleToggleCarouselModule,
    onToggleSideEnabled: () => setSideEnabled((e) => !e),
    onSelectSideEdge: setSideEdge,
    onSelectSideMode: (m: SideNotchMode) => {
      setSideEnabled(true);
      setSideMode(m);
    },
    onSwitchSideHudChannel: handleSwitchSideHudChannel,
    onChangeSideVolume: handleChangeSideVolume,
    onChangeSideBrightness: handleChangeSideBrightness,
    onSelectSideFocusMode: (f: SideNotchFocusId) => {
      if (nativeDesktop) {
        const silenced = f === 'silent' || f === 'sleep';
        setSideFocusMode(silenced ? 'silent' : 'work');
        showToast(
          translate(
            languageRef.current,
            silenced ? 'toast.sideDndOn' : 'toast.sideDndOff'
          )
        );
      } else {
        setSideFocusMode(f);
        showToast(
          translate(languageRef.current, 'toast.sideFocusMode', { mode: f.toUpperCase() })
        );
      }
    },
    onRefreshBrightnessMonitors: handleRefreshBrightnessMonitors,
    onSelectBrightnessTargetMode: handleSelectBrightnessTargetMode,
    onToggleBrightnessMonitor: handleToggleBrightnessMonitor,
    onSelectDictationPlacement: handleSelectDictationPlacement,
    onSelectSideDictationScale: setSideDictationScale,
    onToggleMic: toggleRealMic,
    onEnsureMicActive: ensureRealMicActive,
    onSelectDictAgentMode: setDictAgentMode,
    onToggleDictationAutoInject: setDictationAutoInject,
    onToggleDictationKeepClipboardBackup: setDictationKeepClipboardBackup,
    onChangeDictationAudioTuning: handleChangeDictationAudioTuning,
    onResetDictationAudioTuning: handleResetDictationAudioTuning,
    onTestDictation: () => {
      closeSettingsSurface();
      handleTogglePushToTalkDictation();
    },
    onUploadDictationAudio: (file: File) => {
      void handleUploadDictationAudio(file);
    },
    onCopyDictationText: (text: string) => {
      copyText(text, 'dict-copy', translate(languageRef.current, 'toast.dictCopiedText'));
    },
    onUndoDictationPaste: handleUndoDictationPaste,
    onSelectEngine: setEngineMode,
    onSelectAuroraPreset: (preset: AuroraPresetId) => {
      setAuroraPreset(preset);
      setWallpaperHarmonyMode('manual');
      setPulseSignal((n) => n + 1);
    },
    onCustomHexChange: (hex: string) => {
      setCustomAuroraHex(hex);
      setAuroraPreset('custom');
      setWallpaperHarmonyMode('manual');
    },
    onSpringChange: (patch: Partial<SpringParams>) =>
      setSpring((s) => normalizeSpringParams({ ...s, ...patch })),
    onResetSpring: () => {
      setSpring({ ...DEFAULT_SPRING_PARAMS });
      showToast(translate(languageRef.current, 'toast.springReset'));
    },
    onChangeSettingsGlowLevel: setSettingsGlowLevel,
    onToggleMusicBeatSync: () => {
      setMusicBeatSync((prev) => {
        const next = !prev;
        showToast(
          translate(
            languageRef.current,
            next ? 'toast.beatSyncOn' : 'toast.beatSyncOff',
            { bpm: currentTrack.bpm }
          )
        );
        return next;
      });
    },
    onToggleHighFrequencyMode: () => {
      setHighFrequencyMode((prev) => {
        const next = !prev;
        showToast(
          translate(
            languageRef.current,
            next ? 'toast.highFreqOn' : 'toast.highFreqOff'
          )
        );
        return next;
      });
    },
    onChangeCameraVoiceShortcutKey: (letter: string) => {
      const normalized = normalizeCameraVoiceShortcutKey(letter);
      setCameraVoiceShortcutKey(normalized);
      setQuickActionShortcuts(
        (prev) => assignQuickActionShortcut(prev, 'camera_voice', normalized).updated
      );
      showToast(
        translate(languageRef.current, 'toast.cameraVoiceShortcut', {
          shortcut: formatCameraVoiceShortcutLabel(normalized),
        })
      );
    },
    onTriggerCameraVoiceCommand: triggerCameraVoiceCommand,
    onChangeQuickActionShortcut: (actionId: NotchQuickActionId, shortcut: string) => {
      setQuickActionShortcuts((prev) => {
        const { updated, swappedWith } = assignQuickActionShortcut(prev, actionId, shortcut);
        if (actionId === 'camera_voice' || swappedWith === 'camera_voice') {
          setCameraVoiceShortcutKey(updated.camera_voice);
        }
        const actionTitle = translate(
          languageRef.current,
          `settings.shortcuts.action.${actionId}.title` as TranslationKey
        );
        const swappedTitle = swappedWith
          ? translate(
              languageRef.current,
              `settings.shortcuts.action.${swappedWith}.title` as TranslationKey
            )
          : null;
        showToast(
          swappedTitle
            ? translate(languageRef.current, 'toast.shortcutSwapped', {
                title: actionTitle,
                shortcut: updated[actionId],
                other: swappedTitle,
              })
            : translate(languageRef.current, 'toast.shortcutAssigned', {
                title: actionTitle,
                shortcut: updated[actionId],
              })
        );
        if (nativeDesktop) {
          void nativeSyncHotkeys(updated);
        }
        return updated;
      });
    },
    onResetQuickActionShortcuts: () => {
      const defaults = { ...DEFAULT_QUICK_ACTION_SHORTCUTS };
      setQuickActionShortcuts(defaults);
      setCameraVoiceShortcutKey(DEFAULT_CAMERA_VOICE_SHORTCUT_KEY);
      if (nativeDesktop) {
        void nativeSyncHotkeys(defaults);
      }
      showToast(translate(languageRef.current, 'toast.shortcutsReset'));
    },
    onExecuteQuickAction: (actionId: NotchQuickActionId) => {
      if (actionId !== 'camera_voice') {
        closeSettingsSurface();
      }
      executeQuickAction(actionId);
    },
    onChangeAndroidBridge: changeAndroidBridge,
    onToggleAndroidCapability: toggleAndroidCapability,
    onRevokeAndroidDevice: revokeAndroidDevice,
    onChangeMcpConfig: changeMcpConfig,
    onToggleMcpPermission: toggleMcpPermission,
    onApplyMcpPermissionPreset: applyMcpPreset,
    onToggleMcpClientConnected: toggleMcpClientConnected,
    onRecordAndroidAudit: recordAndroidAudit,
    onClearConnectionAudit: clearConnectionAudit,
    onSelectAskAiProfile: (profile: AskAiModelProfile) => {
      setAskAiProfile(profile);
    },
    onTriggerPulse: () => setPulseSignal((n) => n + 1),
  };

  const settingsSyncRefs = useRef({
    snapshot: settingsSnapshot,
    customWallpaper,
    callbacks: settingsCallbacks,
  });
  settingsSyncRefs.current = {
    snapshot: settingsSnapshot,
    customWallpaper,
    callbacks: settingsCallbacks,
  };
  const lastSentWallpaperRef = useRef<CustomWallpaperData | null | undefined>(undefined);

  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    void Promise.all([
      listenNativeEvent<Record<string, never>>('settings:request_snapshot', () => {
        if (cancelled) return;
        const { snapshot, customWallpaper: wp } = settingsSyncRefs.current;
        if (!snapshot) {
          setSettingsModalOpen(true);
          return;
        }
        lastSentWallpaperRef.current = wp;
        void nativeRelaySettingsEvent('settings', 'settings:snapshot', snapshot);
        void nativeRelaySettingsEvent('settings', 'settings:wallpaper_data', {
          customWallpaper: wp,
        });
      }),
      listenNativeEvent<SettingsBridgeAction>('settings:action', (action) => {
        if (cancelled || !action?.type) return;
        const { callbacks } = settingsSyncRefs.current;
        switch (action.type) {
          case 'changeEyeConfig':
            callbacks.onChangeEyeConfig(action.patch);
            break;
          case 'toggleEyeGesture':
            callbacks.onToggleEyeGesture(action.gesture);
            break;
          case 'previewEyeGesture':
            callbacks.onPreviewEyeGesture(action.gesture);
            break;
          case 'resetEyeConfig':
            callbacks.onResetEyeConfig();
            break;
          case 'changeSfxConfig':
            callbacks.onChangeSfxConfig(action.patch);
            break;
          case 'toggleSfxCategory':
            callbacks.onToggleSfxCategory(action.category);
            break;
          case 'previewSfx':
            callbacks.onPreviewSfx(action.eventId);
            break;
          case 'resetSfxConfig':
            callbacks.onResetSfxConfig();
            break;
          case 'selectMicDevice':
            callbacks.onSelectMicDevice(action.deviceId);
            break;
          case 'selectCameraDevice':
            callbacks.onSelectCameraDevice(action.deviceId);
            break;
          case 'refreshMediaDevices':
            callbacks.onRefreshMediaDevices();
            break;
          case 'changeAudioInputDsp':
            callbacks.onChangeAudioInputDsp(action.patch);
            break;
          case 'toggleFaceIdHelloEnabled':
            callbacks.onToggleFaceIdHelloEnabled();
            break;
          case 'changeFaceIdHelloConfig':
            callbacks.onChangeFaceIdHelloConfig(action.patch);
            break;
          case 'toggleVaultRequireWindowsHello':
            callbacks.onToggleVaultRequireWindowsHello();
            break;
          case 'testWindowsHello':
            callbacks.onTestWindowsHello();
            break;
          case 'lockWindowsHello':
            callbacks.onLockWindowsHello();
            break;
          case 'selectMonitor':
            callbacks.onSelectMonitor(action.id);
            break;
          case 'refreshMonitors':
            callbacks.onRefreshMonitors();
            break;
          case 'selectNotchScale':
            callbacks.onSelectNotchScale(action.scale);
            break;
          case 'changeMonitorCount':
            callbacks.onChangeMonitorCount(action.count);
            break;
          case 'selectBackdrop':
            callbacks.onSelectBackdrop(action.backdrop);
            break;
          case 'selectWallpaperPreset':
            callbacks.onSelectWallpaperPreset(action.presetId);
            break;
          case 'selectWallpaperHarmonyMode':
            callbacks.onSelectWallpaperHarmonyMode(action.mode);
            break;
          case 'uploadWallpaperFile':
            void decodeBridgePayloadToFile(action.file).then((f) =>
              callbacks.onUploadWallpaperFile(f)
            );
            break;
          case 'clearCustomWallpaper':
            callbacks.onClearCustomWallpaper();
            break;
          case 'changeWallpaperDimming':
            callbacks.onChangeWallpaperDimming(action.value);
            break;
          case 'changeNotchSurfaceOpacity':
            callbacks.onChangeNotchSurfaceOpacity(action.value);
            break;
          case 'toggleGrid':
            callbacks.onToggleGrid();
            break;
          case 'toggleAutostart':
            callbacks.onToggleAutostart();
            break;
          case 'syncFromWindowsWallpaper':
            callbacks.onSyncFromWindowsWallpaper();
            break;
          case 'applyWallpaperToWindows':
            callbacks.onApplyWallpaperToWindows();
            break;
          case 'resetPreferences':
            callbacks.onResetPreferences();
            break;
          case 'selectShellStyle':
            callbacks.onSelectShellStyle(action.style);
            break;
          case 'selectFloatingDockVisibility':
            callbacks.onSelectFloatingDockVisibility(action.visibility);
            break;
          case 'selectMiniNotchIdleMode':
            callbacks.onSelectMiniNotchIdleMode(action.mode);
            break;
          case 'toggleStayAwake':
            callbacks.onToggleStayAwake();
            break;
          case 'toggleAutoOpenOnAlert':
            callbacks.onToggleAutoOpenOnAlert();
            break;
          case 'toggleHover':
            callbacks.onToggleHover();
            break;
          case 'toggleDock':
            callbacks.onToggleDock();
            break;
          case 'togglePlay':
            callbacks.onTogglePlay();
            break;
          case 'selectView':
            callbacks.onSelectView(action.view);
            break;
          case 'selectLanguage':
            callbacks.onSelectLanguage(action.language);
            break;
          case 'testCameraPreview':
            callbacks.onTestCameraPreview();
            break;
          case 'toggleCarouselModule':
            callbacks.onToggleCarouselModule(action.id);
            break;
          case 'toggleSideEnabled':
            callbacks.onToggleSideEnabled();
            break;
          case 'selectSideEdge':
            callbacks.onSelectSideEdge(action.edge);
            break;
          case 'selectSideMode':
            callbacks.onSelectSideMode(action.mode);
            break;
          case 'switchSideHudChannel':
            callbacks.onSwitchSideHudChannel(action.channel);
            break;
          case 'changeSideVolume':
            callbacks.onChangeSideVolume(action.value);
            break;
          case 'changeSideBrightness':
            callbacks.onChangeSideBrightness(action.value);
            break;
          case 'selectSideFocusMode':
            callbacks.onSelectSideFocusMode(action.focus);
            break;
          case 'refreshBrightnessMonitors':
            callbacks.onRefreshBrightnessMonitors();
            break;
          case 'selectBrightnessTargetMode':
            callbacks.onSelectBrightnessTargetMode(action.mode);
            break;
          case 'toggleBrightnessMonitor':
            callbacks.onToggleBrightnessMonitor(action.monitorId);
            break;
          case 'selectDictationPlacement':
            callbacks.onSelectDictationPlacement(action.placement);
            break;
          case 'selectSideDictationScale':
            callbacks.onSelectSideDictationScale(action.scale);
            break;
          case 'toggleMic':
            callbacks.onToggleMic();
            break;
          case 'ensureMicActive':
            void callbacks.onEnsureMicActive().then((ok) => {
              void nativeRelaySettingsEvent('settings', 'settings:action_result', {
                requestId: action.requestId,
                value: ok,
              });
            });
            break;
          case 'selectDictAgentMode':
            callbacks.onSelectDictAgentMode(action.mode);
            break;
          case 'toggleDictationAutoInject':
            callbacks.onToggleDictationAutoInject(action.enabled);
            break;
          case 'toggleDictationKeepClipboardBackup':
            callbacks.onToggleDictationKeepClipboardBackup(action.enabled);
            break;
          case 'changeDictationAudioTuning':
            callbacks.onChangeDictationAudioTuning(action.patch);
            break;
          case 'resetDictationAudioTuning':
            callbacks.onResetDictationAudioTuning();
            break;
          case 'testDictation':
            callbacks.onTestDictation();
            break;
          case 'uploadDictationAudio':
            void decodeBridgePayloadToFile(action.file).then((f) =>
              callbacks.onUploadDictationAudio(f)
            );
            break;
          case 'copyDictationText':
            callbacks.onCopyDictationText(action.text);
            break;
          case 'undoDictationPaste':
            callbacks.onUndoDictationPaste();
            break;
          case 'selectEngine':
            callbacks.onSelectEngine(action.engine);
            break;
          case 'selectAuroraPreset':
            callbacks.onSelectAuroraPreset(action.preset);
            break;
          case 'customHexChange':
            callbacks.onCustomHexChange(action.hex);
            break;
          case 'springChange':
            callbacks.onSpringChange(action.patch);
            break;
          case 'resetSpring':
            callbacks.onResetSpring();
            break;
          case 'changeSettingsGlowLevel':
            callbacks.onChangeSettingsGlowLevel(action.value);
            break;
          case 'toggleMusicBeatSync':
            callbacks.onToggleMusicBeatSync();
            break;
          case 'toggleHighFrequencyMode':
            callbacks.onToggleHighFrequencyMode();
            break;
          case 'changeCameraVoiceShortcutKey':
            callbacks.onChangeCameraVoiceShortcutKey(action.letter);
            break;
          case 'triggerCameraVoiceCommand':
            callbacks.onTriggerCameraVoiceCommand();
            break;
          case 'changeQuickActionShortcut':
            callbacks.onChangeQuickActionShortcut(action.actionId, action.shortcut);
            break;
          case 'resetQuickActionShortcuts':
            callbacks.onResetQuickActionShortcuts();
            break;
          case 'executeQuickAction':
            callbacks.onExecuteQuickAction(action.actionId);
            break;
          case 'changeAndroidBridge':
            callbacks.onChangeAndroidBridge(action.patch);
            break;
          case 'toggleAndroidCapability':
            callbacks.onToggleAndroidCapability(action.id);
            break;
          case 'revokeAndroidDevice':
            callbacks.onRevokeAndroidDevice(action.deviceId);
            break;
          case 'changeMcpConfig':
            callbacks.onChangeMcpConfig(action.patch);
            break;
          case 'toggleMcpPermission':
            callbacks.onToggleMcpPermission(action.id);
            break;
          case 'applyMcpPermissionPreset':
            callbacks.onApplyMcpPermissionPreset(action.presetId);
            break;
          case 'toggleMcpClientConnected':
            callbacks.onToggleMcpClientConnected(action.clientId);
            break;
          case 'recordAndroidAudit':
            callbacks.onRecordAndroidAudit(action.action, action.outcome, action.client);
            break;
          case 'clearConnectionAudit':
            callbacks.onClearConnectionAudit();
            break;
          case 'selectAskAiProfile':
            callbacks.onSelectAskAiProfile(action.profile);
            break;
          case 'triggerPulse':
            callbacks.onTriggerPulse();
            break;
        }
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

  useEffect(() => {
    if (!nativeDesktop || !settingsModalOpen || !settingsSnapshot) return;
    const timer = window.setTimeout(() => {
      void nativeRelaySettingsEvent('settings', 'settings:snapshot', settingsSnapshot);
    }, 32);
    return () => window.clearTimeout(timer);
  }, [nativeDesktop, settingsModalOpen, settingsSnapshot]);

  useEffect(() => {
    if (!nativeDesktop || !settingsModalOpen) return;
    if (lastSentWallpaperRef.current === customWallpaper) return;
    lastSentWallpaperRef.current = customWallpaper;
    void nativeRelaySettingsEvent('settings', 'settings:wallpaper_data', { customWallpaper });
  }, [nativeDesktop, settingsModalOpen, customWallpaper]);

  useEffect(() => {
    if (!nativeDesktop || !settingsModalOpen || !(micActive || dictationRecording)) return;
    const id = window.setInterval(() => {
      void nativeRelaySettingsEvent('settings', 'settings:mic_rms', {
        rms: readMicRmsRef.current(),
      });
    }, 80);
    return () => window.clearInterval(id);
  }, [nativeDesktop, settingsModalOpen, micActive, dictationRecording]);

  const stageBackgroundImage = useMemo(() => {
    if (backdrop === 'wallpaper') {
      return wallpaperResolved.backgroundImage;
    }
    return backdrop === 'dark'
      ? 'radial-gradient(ellipse 70% 45% at 18% 78%, rgba(99, 102, 241, 0.08), transparent 60%), radial-gradient(ellipse 60% 45% at 82% 78%, rgba(56, 189, 248, 0.06), transparent 60%)'
      : 'radial-gradient(ellipse 70% 45% at 22% 78%, rgba(124, 111, 246, 0.12), transparent 60%), radial-gradient(ellipse 65% 45% at 80% 78%, rgba(56, 189, 248, 0.12), transparent 60%)';
  }, [backdrop, wallpaperResolved.backgroundImage]);

  return (
    <LazyMotion features={domAnimation} strict>
    <I18nProvider language={language}>
    <div
      data-theme={theme}
      data-backdrop={backdrop}
      data-wallpaper-preset={wallpaperPresetId}
      data-wallpaper-harmony={wallpaperHarmonyMode}
      data-wallpaper-contrast={wallpaperAdaptiveProfile.contrastTier}
      data-wallpaper-accent={wallpaperAdaptiveProfile.accentHex}
      data-wallpaper-source={wallpaperAdaptiveProfile.source}
      data-notch-opacity={notchSurfaceStyle.opacityPct}
      data-notch-effective-opacity={notchSurfaceStyle.effectiveOpacityPct}
      data-music-beat-sync={musicBeatSync ? 'true' : 'false'}
      data-music-bpm={String(currentTrack.bpm)}
      className="relative flex min-h-screen w-full flex-col justify-between overflow-x-hidden"
    >
      {/* Static isolated GPU wallpaper / stage atmosphere layer (Web Studio only; native desktop stays transparent) */}
      {!nativeDesktop && (
        <div
          aria-hidden="true"
          className="pointer-events-none fixed inset-0 z-0 transform-gpu transition-colors duration-300"
          style={{
            contain: 'strict',
            willChange: 'transform',
            backfaceVisibility: 'hidden',
            backgroundColor:
              backdrop === 'light' ? 'var(--desktop-light)' : 'var(--desktop-dark)',
            backgroundImage: stageBackgroundImage,
            backgroundSize:
              backdrop === 'wallpaper' && wallpaperResolved.isImageLayer ? 'cover' : undefined,
            backgroundPosition:
              backdrop === 'wallpaper' && wallpaperResolved.isImageLayer ? 'center' : undefined,
            backgroundRepeat:
              backdrop === 'wallpaper' && wallpaperResolved.isImageLayer ? 'no-repeat' : undefined,
          }}
        />
      )}

      {/* Beat-Synchronized Desktop Living Glow Atmosphere (Web Studio only) */}
      {!nativeDesktop && (
        <DesktopMusicGlowBackdrop
          track={currentTrack}
          isPlaying={isPlaying}
          musicEmpty={musicEmpty}
          enabled={musicBeatSync}
          intensity={spring.intensity}
          backdrop={backdrop}
          isTransitioning={isShellTransitioning}
        />
      )}

      {/* =====================================================================
          TOP MONITOR BEZEL & ANCHORED NOTCH / FLOATING ISLAND + DOCK ISLAND
          ===================================================================== */}
      <header className="pointer-events-none fixed inset-x-0 top-0 z-30 flex w-full flex-col items-center">
        <div
          className="h-[2px] w-full transition-opacity duration-300"
          style={{
            background: notchSurfaceStyle.earFill,
            opacity: isIsland ? 0.22 : 1,
          }}
        />

        <m.div
          data-notch-hit="true"
          data-notch-hit-role="top"
          animate={{ marginTop: isIsland ? 10 : 0 }}
          transition={shellTransition}
          className="pointer-events-auto relative inline-flex justify-center"
        >
          {/* Detached Pure-OLED Concurrent Bubbles ("Two at once") flanking collapsed pill */}
          <ConcurrentBubbles
            visible={collapsedMiniMode !== null}
            pomoActive={pomoRunning}
            pomoSec={pomoSec}
            pomoTotalSec={pomoDurationMin * 60}
            stayAwake={stayAwake}
            isIsland={isIsland}
            earSize={earSize}
            surfaceFill={notchSurfaceStyle.earFill}
            onOpenPomodoro={() => {
              selectView('pomodoro');
              triggerAlertPeek(4500);
            }}
            onToggleStayAwake={() => {
              setStayAwake(false);
              showToast(translate(languageRef.current, 'toast.stayAwakeOff'));
            }}
          />

          {/* Detached Pure-OLED Dictation 3-2-1 Countdown Bubble (detaches right, swallowed back into Notch) */}
          <AnimatePresence>
            {view === 'dict_pasted' && !dictationError && (
              <m.div
                key={`dict-bubble-${dictationResult?.durationSec ?? 0}-${dictationResult?.wordCount ?? 0}`}
                data-testid="dictation-countdown-bubble"
                initial={prefersReducedMotion ? { opacity: 0 } : { x: -24, scale: 0.42, opacity: 0 }}
                animate={
                  dictCountdownAbsorbing
                    ? prefersReducedMotion
                      ? { opacity: 0 }
                      : { x: -24, scale: 0.36, opacity: 0 }
                    : prefersReducedMotion
                      ? { opacity: 1 }
                      : { x: 10, scale: 1, opacity: 1 }
                }
                exit={prefersReducedMotion ? { opacity: 0 } : { x: -24, scale: 0.36, opacity: 0 }}
                transition={
                  dictCountdownAbsorbing
                    ? { duration: 0.26, ease: [0.4, 0, 0.2, 1] }
                    : { type: 'spring', stiffness: 460, damping: 30, mass: 0.72 }
                }
                onClick={dismissAutoClosingPopup}
                className="pointer-events-auto absolute top-1/2 left-full z-20 flex h-[36px] w-[36px] -translate-y-1/2 cursor-pointer items-center justify-center rounded-full shadow-[0_8px_24px_rgba(0,0,0,0.45)]"
                style={{
                  background: notchSurfaceStyle.earFill,
                  border: isIsland ? '1px solid rgba(255,255,255,0.10)' : '1px solid rgba(255,255,255,0.06)',
                }}
              >
                <svg className="h-[26px] w-[26px] -rotate-90" viewBox="0 0 26 26" fill="none" aria-hidden="true">
                  <circle
                    cx="13"
                    cy="13"
                    r="10.5"
                    stroke="rgba(255,255,255,0.12)"
                    strokeWidth="1.5"
                  />
                  <circle
                    cx="13"
                    cy="13"
                    r="10.5"
                    stroke="rgba(255,255,255,0.72)"
                    strokeWidth="1.5"
                    strokeLinecap="round"
                    strokeDasharray={65.97}
                    strokeDashoffset={dictCountdownDraining ? 65.97 : 0}
                    style={{
                      transition: dictCountdownDraining
                        ? `stroke-dashoffset ${DICTATION_TOAST_MS - DICTATION_ABSORB_MS}ms linear`
                        : 'none',
                    }}
                  />
                </svg>
                <span className="font-mono-tech absolute text-[11px] font-semibold leading-none text-white/90 tabular-nums">
                  {dictCountdownSec}
                </span>
              </m.div>
            )}
          </AnimatePresence>

          <m.div
            data-testid="notch-shell"
            data-view={view}
            data-shell-style={shellStyle}
            data-notch-scale={formatNotchScalePercent(activeNotchScale)}
            data-active-monitor={activeMonitor.id}
            data-theme-active={theme}
            data-expanded={isExpanded ? 'true' : 'false'}
            data-transitioning={isShellTransitioning ? 'true' : 'false'}
            data-pinned={isPinned ? 'true' : 'false'}
            data-mini-mode={collapsedMiniMode ?? 'none'}
            onMouseEnter={handleNotchPointerEnter}
            onMouseMove={handleNotchMouseMove}
            onMouseLeave={handleNotchPointerLeave}
            onFocusCapture={(e) => {
              if (isTextEntryFocusTarget(e.target)) {
                setIsFocusLocked(true);
              }
            }}
            onBlurCapture={(e) => {
              const next = e.relatedTarget as HTMLElement | null;
              if (!next || !e.currentTarget.contains(next) || !isTextEntryFocusTarget(next)) {
                setIsFocusLocked(false);
              }
            }}
            onAnimationComplete={() => {
              window.dispatchEvent(new Event('notch:hit-regions-dirty'));
            }}
            animate={{
              width: notchWidth,
              height: notchHeight,
              borderTopLeftRadius: topCornerRadius,
              borderTopRightRadius: topCornerRadius,
              borderBottomLeftRadius: notchRadius,
              borderBottomRightRadius: notchRadius,
            }}
            transition={shellTransition}
            className={`notch-shell relative z-20 overflow-visible ${
              isIsland ? 'border' : 'border-0'
            } ${forceHover ? 'force-hover' : ''}`}
            style={{
              backgroundColor: notchSurfaceStyle.backgroundColor,
              backgroundImage: isExpanded ? 'var(--notch-sheen)' : 'none',
              backdropFilter:
                isShellTransitioning || notchSurfaceStyle.blurPx <= 0
                  ? 'none'
                  : `blur(${notchSurfaceStyle.blurPx}px) saturate(${notchSurfaceStyle.saturatePct}%)`,
              WebkitBackdropFilter:
                isShellTransitioning || notchSurfaceStyle.blurPx <= 0
                  ? 'none'
                  : `blur(${notchSurfaceStyle.blurPx}px) saturate(${notchSurfaceStyle.saturatePct}%)`,
              borderColor: isIsland ? notchSurfaceStyle.borderColor : 'transparent',
            }}
          >
            {/* Seamless Concave Top Outer Shoulders (anchored Notch mode only, symmetric outward paths + GPU scale-only) */}
            {!isIsland && (
              <>
                <svg
                  data-testid="notch-ear-left"
                  className="pointer-events-none absolute top-0 z-[26] transform-gpu transition-transform duration-200"
                  style={{
                    left: -earGeometry.baseSize,
                    width: earGeometry.baseSize,
                    height: earGeometry.baseSize,
                    transformOrigin: earGeometry.leftTransformOrigin,
                    transform: earGeometry.transform,
                  }}
                  viewBox={earGeometry.viewBox}
                  shapeRendering="geometricPrecision"
                  fill="none"
                  aria-hidden="true"
                >
                  <path
                    d={earGeometry.leftPath}
                    style={{ fill: notchSurfaceStyle.earFill, transition: 'fill 0.2s ease' }}
                  />
                </svg>
                <svg
                  data-testid="notch-ear-right"
                  className="pointer-events-none absolute top-0 z-[26] transform-gpu transition-transform duration-200"
                  style={{
                    right: -earGeometry.baseSize,
                    width: earGeometry.baseSize,
                    height: earGeometry.baseSize,
                    transformOrigin: earGeometry.rightTransformOrigin,
                    transform: earGeometry.transform,
                  }}
                  viewBox={earGeometry.viewBox}
                  shapeRendering="geometricPrecision"
                  fill="none"
                  aria-hidden="true"
                >
                  <path
                    d={earGeometry.rightPath}
                    style={{ fill: notchSurfaceStyle.earFill, transition: 'fill 0.2s ease' }}
                  />
                </svg>
              </>
            )}

            {/* Symmetric SVG Perimeter Retracting Timer (expanded views only) */}
            {isExpanded && (
              <PerimeterTimerSvg
                width={notchWidth}
                height={notchHeight}
                radius={notchRadius}
                topRadius={topCornerRadius}
                isIsland={isIsland}
                timerMs={effectivePopupTimerMs}
                view={view}
                accentHex={
                  wallpaperHarmonyMode === 'neutral'
                    ? activeHarmonyHex[2]
                    : wallpaperAdaptiveProfile.accentHex
                }
                paletteHex={activeHarmonyHex}
                isHovering={isHovering}
                forceHover={forceHover}
                replaySignal={replaySignal}
                onStatusChange={handlePerimeterTimerStatus}
              />
            )}

            {/* Strictly Clipped Inner Notch Container (inherits animated corner radii without duplicate JS spring) */}
            <div
              data-testid="notch-inner-clip"
              className="notch-inner-clip relative flex h-full w-full flex-col overflow-hidden"
              style={{ borderRadius: 'inherit' }}
            >
              {/* Living Glow Engine (Expanded Views + Collapsed Mini-Notch Horizon) */}
              <LivingGlowLayer
                view={effectiveNotchView}
                collapsedMiniMode={collapsedMiniMode}
                isExpanded={isExpanded}
                cornerRadius={innerNotchRadius}
                engineMode={engineMode}
                audioMode={audioMode}
                isPlaying={isPlaying}
                musicEmpty={musicEmpty}
                trackBpm={currentTrack.bpm}
                trackGroove={currentTrack.groove}
                musicBeatSync={musicBeatSync}
                aiMode={aiMode}
                aiComposing={view === 'ai' && (aiInputFocused || aiDraft.trim().length > 0)}
                aiTypingSignal={aiTypingSignal}
                paletteSource={paletteSource}
                micActive={micActive}
                readMicRmsRef={readMicRmsRef}
                pointerPosRef={pointerPosRef}
                targetPalette={targetPalette}
                spring={spring}
                pulseSignal={pulseSignal}
                targetWidth={notchWidth}
                targetHeight={notchHeight}
                envelopeWidth={Math.max(notchWidth, Math.round(expandedBaseWidth * effectiveNotchScale))}
                envelopeHeight={Math.max(notchHeight, Math.round(expandedBaseHeight * effectiveNotchScale))}
                isTransitioning={isShellTransitioning}
                shellStyle={shellStyle}
              />

              {/* Subtle Dynamic Inner-Border Specular Sheen (High-Frequency Mode & Active Music) */}
              <NotchInnerRimGlow
                width={notchWidth}
                height={notchHeight}
                radius={innerNotchRadius}
                topRadius={innerTopCornerRadius}
                isIsland={isIsland}
                isPlaying={isPlaying}
                musicEmpty={musicEmpty}
                trackBpm={currentTrack.bpm}
                trackGroove={currentTrack.groove}
                highFrequencyMode={highFrequencyMode}
                audioMode={audioMode}
                micActive={micActive}
                readMicRmsRef={readMicRmsRef}
                targetPalette={targetPalette}
                intensity={spring.intensity}
                isTransitioning={isShellTransitioning}
              />

              {/* Foreground UI Layer (scales proportionally with selected notch tier, isolated GPU layer) */}
              <div
                className="relative z-[3] flex shrink-0 flex-col transform-gpu"
                style={{
                  width: baseWidth,
                  height: baseHeight,
                  willChange: 'transform, opacity',
                  transform: effectiveNotchScale !== 1 ? `scale(${effectiveNotchScale})` : 'translateZ(0)',
                  transformOrigin: 'top left',
                }}
              >
                {collapsedMiniMode ? (
                  <MiniNotchContent
                    mode={collapsedMiniMode}
                    clockStr={clockStr}
                    track={currentTrack}
                    pointerPosRef={pointerPosRef}
                    eyeConfig={eyeConfig}
                    eyeColor={resolveNotchEyeColor(eyeConfig.styleMode, targetPalette)}
                    lastActivityMsRef={lastUserActivityMsRef}
                    silentFocusActive={isSilentFocusActive}
                    eyePreviewRequest={eyePreviewRequest}
                    eyeContextSignal={eyeContextSignal}
                  />
                ) : effectiveNotchView === 'ai' ? (
                  <Suspense fallback={<div className="h-full w-full" aria-hidden="true" />}>
                    <LazyAskAiView
                    mode={aiMode}
                    agentMode={aiAgentMode}
                    modelProfile={askAiProfile}
                    usedModel={aiUsedModel}
                    errorMessage={aiErrorMsg}
                    isVaultError={aiErrorIsVault}
                    lastPrompt={aiLastPrompt}
                    answer={aiAnswer}
                    draft={aiDraft}
                    copiedKey={copiedKey}
                    paletteRgb={targetPalette}
                    voicePhase={askAiDictationPhase}
                    voiceElapsedSec={dictElapsedSec}
                    onFocusChange={setAiInputFocused}
                    onDraftChange={handleAiDraftChange}
                    onSubmitPrompt={handleAiSubmitPrompt}
                    onStopStream={stopAiStream}
                    onClear={handleAiClear}
                    onCycleAgent={handleAiCycleAgent}
                    onStartVoiceInput={() => {
                      void startPushToTalkDictation({ inlineTarget: 'ask_ai' });
                    }}
                    onCancelVoiceInput={cancelAskAiDictation}
                    onOpenConnectionsSettings={() => openSettingsSurface('connections')}
                    onCopy={copyText}
                    onClose={() => {
                      cancelAskAiDictation();
                      setIsPinned(false);
                      selectView(lastModule);
                    }}
                  />
                  </Suspense>
                ) : effectiveNotchView === 'camera' ? (
                  <Suspense fallback={<div className="h-full w-full" aria-hidden="true" />}>
                    <LazyFaceCameraModule
                    selectedCameraDeviceId={selectedCameraDeviceId}
                    selectedCameraLabel={
                      cameraDevices.find((d) => d.deviceId === selectedCameraDeviceId)?.label
                    }
                    onCameraPermissionGranted={() => {
                      void enumerateHardwareInputs(false);
                    }}
                    onFallbackToDefaultCamera={resetSelectedCameraToDefault}
                    onCaptureSnapshot={async (payload: CameraSnapshotPayload) => {
                      const cardId = Date.now();
                      const stamp = new Date(cardId)
                        .toISOString()
                        .replace(/[:.]/g, '-')
                        .slice(0, 19);
                      const fileName = `luixiang_camera_${stamp}.png`;
                      const pngBlob =
                        payload.blob ??
                        (payload.dataUrl ? await imageDataUrlToPngBlob(payload.dataUrl) : null);
                      if (!pngBlob) {
                        showToast(translate(languageRef.current, 'toast.cameraInvalidFrame'));
                        return;
                      }
                      cameraBlobMapRef.current.set(cardId, pngBlob);
                      const copied = await writePngBlobToSystemClipboard(pngBlob);
                      if (copied) {
                        showToast(translate(languageRef.current, 'toast.cameraPngCopied'));
                      } else {
                        downloadBlobFile(pngBlob, fileName);
                        showToast(translate(languageRef.current, 'toast.cameraPngDownloaded'));
                      }
                      const clock = new Date(cardId).toLocaleTimeString(intlLocale, {
                        hour: '2-digit',
                        minute: '2-digit',
                      });
                      setRichClipboard((prev) => {
                        const next = [
                          {
                            id: cardId,
                            kind: 'image' as const,
                            title: `${payload.title} (${payload.width}×${payload.height})`,
                            content: fileName,
                            sourceApp: 'Face Camera',
                            time: clock,
                            imageDataUrl: payload.dataUrl ?? undefined,
                          },
                          ...prev.slice(0, 39),
                        ];
                        const keepIds = new Set(next.map((c) => c.id));
                        for (const existingId of cameraBlobMapRef.current.keys()) {
                          if (!keepIds.has(existingId)) {
                            cameraBlobMapRef.current.delete(existingId);
                          }
                        }
                        return next;
                      });
                    }}
                    onClose={() => {
                      suppressHoverAndCollapse(260);
                      selectView(resolveCameraExitTarget(lastModule));
                    }}
                    onToast={showToast}
                  />
                  </Suspense>
                ) : viewSpec.isModule ? (
                  <CarouselChrome
                    activeView={effectiveNotchView}
                    baseWidth={viewSpec.w}
                    baseHeight={viewSpec.h}
                    slideDir={slideDir}
                    forceHover={forceHover}
                    isPlaying={isPlaying}
                    musicEmpty={musicEmpty}
                    clockStr={clockStr}
                    dateStr={dateStr}
                    onSelectView={selectView}
                    onStepModule={stepModule}
                  >
                    <Suspense fallback={<div className="h-full w-full" aria-hidden="true" />}>
                    {effectiveNotchView === 'home' && (
                      <LazyHomeSplitModule
                        track={currentTrack}
                        isPlaying={isPlaying}
                        elapsed={elapsed}
                        pomoSec={pomoSec}
                        pomoRunning={pomoRunning}
                        pendingTodos={pendingTodos}
                        trayCount={shelfFiles.length}
                        onTogglePlay={handleToggleHomePlay}
                        onSwitchTrack={handleSwitchTrack}
                        onSeek={seekMedia}
                        onSelectView={selectView}
                        onTriggerDictation={handleTogglePushToTalkDictation}
                      />
                    )}
                    {(effectiveNotchView === 'music' || effectiveNotchView === 'lyrics') && (
                      <LazyMediaModules
                        mode={effectiveNotchView}
                        track={currentTrack}
                        musicEmpty={musicEmpty}
                        isPlaying={isPlaying}
                        elapsed={elapsed}
                        lyricIdx={lyricIdx}
                        volume={nativeDesktop ? nativeNowPlaying?.volume : undefined}
                        isMuted={nativeDesktop ? nativeNowPlaying?.isMuted : undefined}
                        onToggleMute={
                          nativeDesktop ? toggleMasterMute : undefined
                        }
                        onTogglePlay={handleToggleMediaPlay}
                        onSwitchTrack={handleSwitchTrack}
                        onSeek={seekMedia}
                        onSelectLyric={selectMediaLyric}
                        onSelectView={selectView}
                      />
                    )}
                    {view === 'audio' && (
                      <LazyAudioMixerModule
                        sessions={audioSessions}
                        onChangeVolume={(id, volume) => {
                          if (id === 'master') {
                            handleChangeSideVolume(volume);
                            return;
                          }
                          if (nativeDesktop) {
                            void nativeSetAudioSession(id, { volume, muted: volume === 0 });
                          }
                          setAudioSessions((prev) =>
                            prev.map((s) =>
                              s.id === id ? { ...s, volume, muted: volume === 0 } : s
                            )
                          );
                        }}
                        onToggleMute={(id) => {
                          const target = audioSessions.find((s) => s.id === id);
                          if (!target) return;
                          const nextMuted = !target.muted;
                          if (id === 'master') {
                            lastSideVolumeEditAtRef.current = Date.now();
                            setSideVolume(nextMuted ? 0 : clampPercent(target.volume));
                          }
                          if (nativeDesktop) {
                            void nativeSetAudioSession(id, { muted: nextMuted });
                          }
                          setAudioSessions((prev) =>
                            prev.map((s) =>
                              s.id === id ? { ...s, muted: nextMuted } : s
                            )
                          );
                        }}
                        onResetChannel={(channel) => {
                          const channelSessions = audioSessions.filter(
                            (s) => s.channel === channel
                          );
                          if (channelSessions.some((s) => s.id === 'master')) {
                            lastSideVolumeEditAtRef.current = Date.now();
                            setSideVolume(100);
                          }
                          if (nativeDesktop) {
                            channelSessions.forEach((s) => {
                              void nativeSetAudioSession(s.id, { volume: 100, muted: false });
                            });
                          }
                          setAudioSessions((prev) =>
                            prev.map((s) =>
                              s.channel === channel
                                ? { ...s, volume: 100, muted: false }
                                : s
                            )
                          );
                          showToast(
                            translate(
                              languageRef.current,
                              channel === 'output'
                                ? 'toast.wasapiReset'
                                : 'toast.micsGainReset'
                            )
                          );
                        }}
                      />
                    )}
                    {view === 'pomodoro' && (
                      <LazyPomodoroModule
                        pomoSec={pomoSec}
                        pomoDurationMin={pomoDurationMin}
                        pomoPhase={pomoPhase}
                        pomoRunning={pomoRunning}
                        pomoSoundOn={pomoSoundOn}
                        onToggleRun={togglePomoRun}
                        onReset={resetPomo}
                        onSetPhase={setPomoPhaseAction}
                        onSetDurationMin={setPomoDurationMinAction}
                        onToggleSound={togglePomoSound}
                      />
                    )}
                    {view === 'water' && (
                      <LazyWaterModule
                        waterMl={waterMl}
                        waterGoal={waterGoal}
                        waterChart={waterChart}
                        waterHourly={waterHourly}
                        onDrink={(amount = 250) => {
                          if (nativeDesktop) {
                            const hourSlot = String(new Date().getHours()).padStart(2, '0');
                            void nativeWaterAdd({
                              amountMl: amount,
                              hourSlot,
                              goalMl: waterGoal,
                            }).then((res) => {
                              if (!res.ok) return;
                              setWaterMl(res.data.totalMl);
                              setWaterGoal(res.data.goalMl || waterGoal);
                              if (res.data.hourly.length > 0) {
                                setWaterHourly(res.data.hourly);
                              }
                            });
                            return;
                          }
                          setWaterMl((ml) => Math.min(10000, ml + amount));
                          setWaterHourly((prev) => {
                            const next = prev.map((b) => ({ ...b }));
                            const slot = next.find((b) => b.ml === 0) ?? next[next.length - 1];
                            if (slot) {
                              slot.ml = Math.min(4000, slot.ml + amount);
                            }
                            return next;
                          });
                        }}
                        onReset={() => {
                          if (nativeDesktop) {
                            void nativeWaterReset(waterGoal).then((res) => {
                              if (!res.ok) return;
                              setWaterMl(res.data.totalMl);
                              setWaterGoal(res.data.goalMl || waterGoal);
                              if (res.data.hourly.length > 0) {
                                setWaterHourly(res.data.hourly);
                              }
                            });
                            return;
                          }
                          setWaterMl(0);
                          setWaterHourly(INITIAL_WATER_HOURLY.map((b) => ({ ...b, ml: 0 })));
                        }}
                        onSwitchChart={setWaterChart}
                      />
                    )}
                    {view === 'shelf' && (
                      <LazyShelfModule
                        isNativeDesktopHost={nativeDesktop}
                        shelfTab={shelfTab}
                        files={shelfFiles}
                        clipboard={clipboard}
                        copiedKey={copiedKey}
                        onSwitchTab={setShelfTab}
                        onAddFiles={handleStageShelfFiles}
                        onRequestPickFiles={() => shelfFileInputRef.current?.click()}
                        onRemoveFile={(id) => {
                          setShelfFiles((prev) => prev.filter((f) => f.id !== id));
                          if (nativeDesktop) {
                            void nativeShelfDelete(id);
                          }
                        }}
                        onCopy={copyText}
                        onToast={showToast}
                      />
                    )}
                    {view === 'todo' && (
                      <LazyTodoModule
                        isNativeDesktopHost={nativeDesktop}
                        todos={todos}
                        todoEmptyPreview={todoEmptyPreview}
                        onToggleEmptyPreview={() => setTodoEmptyPreview((e) => !e)}
                        onAddTodo={(text) => {
                          const cleanText = text.trim();
                          if (!cleanText) return;
                          setTodoEmptyPreview(false);
                          const id = generateEntityId('todo');
                          setTodos((prev) => [{ id, text: cleanText, done: false }, ...prev]);
                          if (nativeDesktop) {
                            void nativeTodosUpsert({ todoId: id, text: cleanText, done: false });
                          }
                        }}
                        onToggleTodo={(id) => {
                          const target = todos.find((t) => t.id === id);
                          if (!target) return;
                          const nextDone = !target.done;
                          setTodos((prev) =>
                            prev.map((t) => (t.id === id ? { ...t, done: nextDone } : t))
                          );
                          if (nextDone) {
                            triggerEyeContextReaction('happy');
                          }
                          if (nativeDesktop) {
                            void nativeTodosUpsert({
                              todoId: id,
                              text: target.text,
                              done: nextDone,
                            });
                          }
                        }}
                        onDeleteTodo={(id) => {
                          setTodos((prev) => prev.filter((t) => t.id !== id));
                          if (nativeDesktop) {
                            void nativeTodosDelete(id);
                          }
                        }}
                        notes={syncedNotes}
                        onAddNote={(title, body) => {
                          const noteId = `note-${Date.now().toString(36)}`;
                          const nextNote: SyncedNoteItem = {
                            noteId,
                            title,
                            body,
                            pinned: false,
                            updatedAtMs: Date.now(),
                          };
                          setSyncedNotes((prev) => [nextNote, ...prev]);
                          if (nativeDesktop) {
                            void nativeNotesUpsert({
                              noteId,
                              title,
                              body,
                              pinned: false,
                            }).then((res) => {
                              if (res.ok) setSyncedNotes(res.data);
                            });
                          }
                          showToast(
                            translate(languageRef.current, 'toast.notesSaved', { title })
                          );
                        }}
                        onToggleNotePin={(noteId) => {
                          const target = syncedNotes.find((n) => n.noteId === noteId);
                          if (!target) return;
                          const nextPinned = !target.pinned;
                          setSyncedNotes((prev) =>
                            prev
                              .map((n) =>
                                n.noteId === noteId
                                  ? { ...n, pinned: nextPinned, updatedAtMs: Date.now() }
                                  : n
                              )
                              .sort((a, b) =>
                                a.pinned !== b.pinned
                                  ? a.pinned
                                    ? -1
                                    : 1
                                  : b.updatedAtMs - a.updatedAtMs
                              )
                          );
                          if (nativeDesktop) {
                            void nativeNotesUpsert({
                              noteId: target.noteId,
                              title: target.title,
                              body: target.body,
                              pinned: nextPinned,
                            }).then((res) => {
                              if (res.ok) setSyncedNotes(res.data);
                            });
                          }
                        }}
                        onDeleteNote={(noteId) => {
                          setSyncedNotes((prev) => prev.filter((n) => n.noteId !== noteId));
                          if (nativeDesktop) {
                            void nativeNotesDelete(noteId).then((res) => {
                              if (res.ok) setSyncedNotes(res.data);
                            });
                          }
                        }}
                      />
                    )}
                    {view === 'telemetry' && (
                      <TelemetryPanel
                        active={isExpanded && view === 'telemetry'}
                        nativeDesktop={nativeDesktop}
                      />
                    )}
                    </Suspense>
                  </CarouselChrome>
                ) : (
                  <Suspense fallback={<div className="h-full w-full" aria-hidden="true" />}>
                    <LazyNotchPopups
                    view={effectiveNotchView}
                    lastModule={lastModule}
                    audioMode={audioMode}
                    micActive={micActive || dictationRecording}
                    dictMuted={pttMuted}
                    readMicRmsRef={readMicRmsRef}
                    dictElapsedSec={dictElapsedSec}
                    dictAgentMode={dictAgentMode}
                    dictationSource={dictationSource}
                    dictationFileName={dictationFileName}
                    dictationResult={dictationResult}
                    dictationError={dictationError}
                    localSpeechPreview={localSpeechPreview}
                    copiedKey={copiedKey}
                    queue={queue}
                    track={currentTrack}
                    lyricIdx={lyricIdx}
                    isPlaying={isPlaying}
                    onSelectView={selectView}
                    onExpandDictCompact={() => {
                      ensureLocalSpeechPreviewForCard();
                      selectView('dict_listening');
                    }}
                    onStopDictation={stopAndTranscribeDictation}
                    onCancelDictation={cancelActiveDictation}
                    onRetryDictation={() => {
                      void startPushToTalkDictation({
                        targetPlacement:
                          dictationPlacement === 'side'
                            ? DEFAULT_DICTATION_PLACEMENT
                            : dictationPlacement,
                      });
                    }}
                    onUploadDictationAudio={(file) => {
                      void handleUploadDictationAudio(file);
                    }}
                    onUndoDictationPaste={handleUndoDictationPaste}
                    onToggleDictMute={togglePttMute}
                    onCycleDictAgent={handleCycleDictAgent}
                    onCopy={copyText}
                    onDismissNotif={(id) => {
                      const target = queue.find((item) => item.id === id);
                      setQueue((prev) => prev.filter((item) => item.id !== id));
                      if (nativeDesktop && target?.storedId) {
                        void nativeDeleteNotification(target.storedId);
                      }
                    }}
                    onClearQueue={() => {
                      setQueue([]);
                      if (nativeDesktop) {
                        void nativeClearNotifications();
                      }
                    }}
                    onCloseNotif={() => {
                      cancelAlertPeek();
                      setIsPinned(false);
                      selectView(lastModule);
                    }}
                    onCloseQueue={() => {
                      cancelAlertPeek();
                      setIsPinned(false);
                      selectView(lastModule);
                    }}
                    onDismissAgent={() => {
                      setIsPinned(false);
                      selectView(lastModule);
                    }}
                    onOpenNotifTarget={(item) => {
                      const target = item.openTarget?.trim();
                      if (!target) return;
                      if (nativeDesktop) {
                        void nativeOpenNotificationTarget(target).then((res) => {
                          if (!res.ok) {
                            showToast(
                              formatLocalizedNativeError(
                                languageRef.current,
                                res.error.code,
                                res.error.message,
                                'toast.shelfOpenError'
                              )
                            );
                          } else {
                            showToast(
                              translate(
                                languageRef.current,
                                res.data.kind === 'url'
                                  ? 'toast.openLink'
                                  : 'toast.showInExplorer',
                                { title: item.title }
                              )
                            );
                          }
                        });
                      } else if (/^https?:\/\//i.test(target)) {
                        window.open(target, '_blank', 'noopener,noreferrer');
                      } else {
                        showToast(translate(languageRef.current, 'toast.shelfDesktopOnly'));
                      }
                    }}
                    activeAgentPrompt={activeAgentPrompt}
                    onRespondAgentPrompt={respondAgentPrompt}
                  />
                  </Suspense>
                )}
              </div>
            </div>

            {/* 8px UI Grid & Synchronized Safe Gutter Inspector Overlay */}
            {showGrid && (
              <div
                data-testid="grid-inspector-overlay"
                aria-hidden="true"
                className="grid-inspector-bg pointer-events-none absolute inset-0 z-40"
                style={{
                  borderTopLeftRadius: topCornerRadius,
                  borderTopRightRadius: topCornerRadius,
                  borderBottomLeftRadius: notchRadius,
                  borderBottomRightRadius: notchRadius,
                }}
              >
                {viewSpec.isModule && view !== 'camera' && (
                  <>
                    <div
                      className="absolute left-0 flex items-center justify-center border-r border-dashed border-indigo-400/50 bg-indigo-400/12"
                      style={{
                        top: Math.round(NOTCH_STAGE_SAFE_ZONE.topBarHeight * effectiveNotchScale),
                        bottom: Math.round(NOTCH_STAGE_SAFE_ZONE.bottomSafeClearance * effectiveNotchScale),
                        width: Math.round(NOTCH_STAGE_SAFE_ZONE.horizontalSafeInset * effectiveNotchScale),
                      }}
                    >
                      <span className="font-mono-tech -rotate-90 text-[8px] whitespace-nowrap text-indigo-300">
                        Safe {NOTCH_STAGE_SAFE_ZONE.horizontalSafeInset}px
                      </span>
                    </div>
                    <div
                      className="absolute right-0 flex items-center justify-center border-l border-dashed border-indigo-400/50 bg-indigo-400/12"
                      style={{
                        top: Math.round(NOTCH_STAGE_SAFE_ZONE.topBarHeight * effectiveNotchScale),
                        bottom: Math.round(NOTCH_STAGE_SAFE_ZONE.bottomSafeClearance * effectiveNotchScale),
                        width: Math.round(NOTCH_STAGE_SAFE_ZONE.horizontalSafeInset * effectiveNotchScale),
                      }}
                    >
                      <span className="font-mono-tech rotate-90 text-[8px] whitespace-nowrap text-indigo-300">
                        Safe {NOTCH_STAGE_SAFE_ZONE.horizontalSafeInset}px
                      </span>
                    </div>
                    <div
                      className="absolute inset-x-0 bottom-0 flex items-center justify-center border-t border-dashed border-indigo-400/40 bg-indigo-400/8"
                      style={{
                        height: Math.round(NOTCH_STAGE_SAFE_ZONE.bottomSafeClearance * effectiveNotchScale),
                      }}
                    >
                      <span className="font-mono-tech text-[7.5px] whitespace-nowrap text-indigo-300/90">
                        Clear {NOTCH_STAGE_SAFE_ZONE.bottomSafeClearance}px
                      </span>
                    </div>
                  </>
                )}
                <div className="font-mono-tech absolute -bottom-7 left-1/2 -translate-x-1/2 rounded-full border border-white/15 bg-[#0b0c10] px-2.5 py-0.5 text-[10px] whitespace-nowrap text-slate-200">
                  {notchWidth} × {notchHeight}px · R={notchRadius} · {isIsland ? 'Isla' : 'Notch'}
                </div>
              </div>
            )}
          </m.div>

          {/* Narrow bridge strictly between expanded notch and visible Dock so cursor glides onto Dock without collapsing */}
          {showFloatingDock && (
            <div
              aria-hidden="true"
              data-testid="dock-hover-bridge"
              data-notch-hit="true"
              data-notch-hit-role="dock"
              onMouseEnter={handleDockDirectEnter}
              onMouseLeave={handleDockDirectLeave}
              className="absolute -bottom-[10px] left-1/2 z-20 h-[12px] w-[340px] -translate-x-1/2"
            />
          )}
        </m.div>

        {/* Decoupled Floating Island Dock centered 8px below the expanded shell (hover-only after expansion settles) */}
        <FloatingDockIsland
          visible={showFloatingDock}
          activeView={view}
          trayCount={shelfFiles.length}
          clipboardOpen={clipboardOpen}
          onSelectView={selectView}
          onToggleClipboard={() => setClipboardOpen((o) => !o)}
          onOpenSettings={() => openSettingsSurface()}
          onPointerEnter={handleDockDirectEnter}
          onPointerLeave={handleDockDirectLeave}
          moreOpenExternal={isDockPopoverOpen}
          onMoreOpenChange={setIsDockPopoverOpen}
        />
      </header>

      {/* =====================================================================
          CLEAN SIMULATED DESKTOP STAGE
          ===================================================================== */}
      <main
        className={`${nativeDesktop ? 'pointer-events-none' : 'pointer-events-auto'} relative z-10 flex flex-1 flex-col items-center justify-center px-6 pt-[42px] pb-4`}
      >
        {!nativeDesktop && backdrop !== 'wallpaper' && (
          <div
            className={`flex flex-col items-center gap-2 text-center transition-colors ${
              backdrop === 'dark' ? 'text-zinc-500' : 'text-slate-600'
            }`}
          >
            <p className="text-[12px] font-medium tracking-tight">
              Luixiang Desktop Notch · {activeMonitor.name} · {formatNotchScalePercent(activeNotchScale)} ·{' '}
              {isIsland ? 'Isla Flotante' : 'Notch Superior'} ·{' '}
              {collapsedMiniMode === 'ambient_eyes'
                ? 'Mini-Notch (Reposo)'
                : collapsedMiniMode === 'media_clock'
                  ? 'Mini-Notch (Música + Reloj)'
                  : viewSpec.label}
              {isPinned ? ' · Fijado' : ''}
            </p>
            <p className="font-mono-tech text-[11px] opacity-80">
              Hover para abrir · ←/→ Módulos · D Dictado · Ctrl+Shift+V Portapapeles · Esc Cerrar
            </p>
          </div>
        )}
      </main>

      {/* Floating Toast */}
      <AnimatePresence>
        {toastMsg && (
          <m.div
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 8 }}
            transition={{ duration: 0.18 }}
            role="status"
            className="pointer-events-none fixed bottom-[236px] left-1/2 z-50 flex -translate-x-1/2 items-center rounded-full border border-white/[0.12] bg-[#0f1116]/96 px-3.5 py-1.5 text-[11.5px] font-medium text-white shadow-[0_10px_24px_rgba(0,0,0,0.45)]"
          >
            <span>{toastMsg}</span>
          </m.div>
        )}
      </AnimatePresence>

      {/* =====================================================================
          EDGE-ANCHORED SIDE NOTCH (LEFT / RIGHT SWITCHABLE COMPANION)
          ===================================================================== */}
      {sideNotchLoaded && (
        <Suspense fallback={null}>
          <LazySideNotch
            isNativeDesktopHost={nativeDesktop}
            enabled={sideEnabled}
            viewportReady={isFullHeightViewport}
            edge={sideEdge}
            mode={sideMode}
            backdrop={isBrightWallpaperStage ? 'light' : backdrop}
            forceHover={forceHover}
            volume={sideVolume}
            brightness={sideBrightness}
            hudChannel={sideHudChannel}
            focusMode={sideFocusMode}
            stayAwake={stayAwake}
            dictationPhase={sideDictPhase}
            dictationScale={sideDictationScale}
            audioMode={audioMode}
            micActive={micActive || dictationRecording}
            readMicRmsRef={readMicRmsRef}
            dictElapsedSec={dictElapsedSec}
            dictWordCount={dictationResult?.wordCount ?? 1}
            onSelectMode={(m) => {
              setSideEnabled(true);
              setSideMode(m);
            }}
            onChangeVolume={handleChangeSideVolume}
            onChangeBrightness={handleChangeSideBrightness}
            onSwitchHudChannel={handleSwitchSideHudChannel}
            onSelectFocusMode={(f) => {
              if (nativeDesktop) {
                const silenced = f === 'silent' || f === 'sleep';
                setSideFocusMode(silenced ? 'silent' : 'work');
                showToast(
                  translate(
                    languageRef.current,
                    silenced ? 'toast.sideDndOn' : 'toast.sideDndOff'
                  )
                );
              } else {
                setSideFocusMode(f);
                showToast(
                  translate(languageRef.current, 'toast.sideFocusMode', { mode: f.toUpperCase() })
                );
              }
            }}
            onToggleStayAwake={() => {
              setStayAwake((prev) => {
                const next = !prev;
                showToast(
                  translate(
                    languageRef.current,
                    next ? 'toast.stayAwakePausedDesc' : 'toast.stayAwakeOff'
                  )
                );
                return next;
              });
            }}
            onStartSideDictation={() => {
              void startPushToTalkDictation({ targetPlacement: 'side' });
            }}
            onCancelSideDictation={cancelSideDictation}
            onConfirmSideDictation={stopAndTranscribeDictation}
          />
        </Suspense>
      )}

      {/* =====================================================================
          BOTTOM FLOATING CONTROL STUDIO DECK (Web Studio only)
          ===================================================================== */}
      {!nativeDesktop && (
        <Suspense fallback={null}>
          <LazyControlStudioDeck
            view={view}
            shellStyle={shellStyle}
            backdrop={backdrop}
            showGrid={showGrid}
            forceHover={forceHover}
            forceDock={forceDock}
            isPlaying={isPlaying}
            stayAwake={stayAwake}
            pomoRunning={pomoRunning}
            clipboardOpen={clipboardOpen}
            collapsedMiniMode={collapsedMiniMode}
            engineMode={engineMode}
            audioMode={audioMode}
            micActive={micActive}
            auroraPreset={auroraPreset}
            customAuroraHex={customAuroraHex}
            trackIdx={trackIdx}
            spring={spring}
            sideEnabled={sideEnabled}
            sideEdge={sideEdge}
            sideMode={sideMode}
            dictationPlacement={dictationPlacement}
            sideDictPhase={sideDictPhase}
            onSelectView={selectView}
            onSelectShellStyle={studioHandlers.onSelectShellStyle}
            onSelectBackdrop={setBackdrop}
            wallpaperLabel={wallpaperResolved.activeLabel}
            onUploadWallpaperFile={handleUploadWallpaperFile}
            onOpenWallpaperSettings={studioHandlers.onOpenWallpaperSettings}
            onToggleGrid={studioHandlers.onToggleGrid}
            onToggleHover={studioHandlers.onToggleHover}
            onToggleDock={studioHandlers.onToggleDock}
            onTogglePlay={studioHandlers.onTogglePlay}
            onToggleStayAwake={studioHandlers.onToggleStayAwake}
            onPreviewTwoAtOnce={handlePreviewTwoAtOnce}
            onToggleClipboard={studioHandlers.onToggleClipboard}
            onOpenSettings={studioHandlers.onOpenSettings}
            onSelectEngine={setEngineMode}
            onSelectAudioMode={studioHandlers.onSelectAudioMode}
            onTriggerPulse={studioHandlers.onTriggerPulse}
            onToggleMic={studioHandlers.onToggleMic}
            onRunDictFlow={handleTogglePushToTalkDictation}
            onSelectAuroraPreset={studioHandlers.onSelectAuroraPreset}
            onCustomHexChange={studioHandlers.onCustomHexChange}
            onSelectTrack={studioHandlers.onSelectTrack}
            onSpringChange={studioHandlers.onSpringChange}
            onRunTransitionCycle={handleRunTransitionCycle}
            onReplayTimer={studioHandlers.onReplayTimer}
            onToggleSideEnabled={studioHandlers.onToggleSideEnabled}
            onSelectSideEdge={studioHandlers.onSelectSideEdge}
            onSelectSideMode={studioHandlers.onSelectSideMode}
            eyeConfig={eyeConfig}
            activeEyePreview={activeStudioEyePreview}
            onPreviewEyeGesture={studioHandlers.onPreviewEyeGesture}
            onOpenEyeSettings={studioHandlers.onOpenEyeSettings}
          />
        </Suspense>
      )}

      {/* Bottom Visual Clipboard Strip (Ctrl+Shift+V) */}
      {clipboardLoaded && (
        <Suspense fallback={null}>
          <LazyClipboardStrip
            open={clipboardOpen}
            items={richClipboard}
            copiedKey={copiedKey}
            lockedByHello={isClipboardLockedByHello}
            helloVerifying={helloVerifying}
            helloGuardEnabled={isHelloClipboardGuardActive}
            onUnlockWithHello={() => {
              void runWindowsHelloVerification(
                translate(languageRef.current, 'toast.unlockClipboardReason')
              );
            }}
            onLockWithHello={() => {
              setHelloUnlocked(false);
              showToast(translate(languageRef.current, 'toast.clipboardLocked'));
            }}
            onCopy={copyText}
            onCopyImage={(card) => {
              void handleCopyClipboardImage(card);
            }}
            onTogglePin={(id) => {
              const target = richClipboard.find((c) => c.id === id);
              const nextPinned = !target?.pinned;
              setRichClipboard((prev) =>
                prev.map((c) => (c.id === id ? { ...c, pinned: !c.pinned } : c))
              );
              if (nativeDesktop && target?.entryId) {
                void nativeClipboardSetPinned(target.entryId, nextPinned);
              }
            }}
            onDelete={(id) => {
              const target = richClipboard.find((c) => c.id === id);
              cameraBlobMapRef.current.delete(id);
              setRichClipboard((prev) => prev.filter((c) => c.id !== id));
              if (target) {
                setClipboard((prev) => prev.filter((c) => c.id !== id && c.text !== target.content));
              }
              if (nativeDesktop && target?.entryId) {
                void nativeClipboardDelete(target.entryId);
              }
            }}
            onClose={() => setClipboardOpen(false)}
          />
        </Suspense>
      )}

      {/* Persistent hidden file input for File Tray so shell collapse never drops native picker selection */}
      <input
        ref={shelfFileInputRef}
        type="file"
        multiple
        className="hidden"
        onChange={(e) => {
          const picked = Array.from(e.target.files ?? []);
          if (picked.length > 0) {
            handleStageShelfFiles(
              picked.map((f) => {
                const parts = f.name.split('.');
                const ext =
                  parts.length > 1 ? parts[parts.length - 1].toUpperCase().slice(0, 4) : 'FILE';
                return {
                  name: f.name,
                  ext,
                  size: formatByteSize(f.size),
                  rawFile: f,
                };
              })
            );
          }
          e.target.value = '';
        }}
      />

      {/* Desktop Configuration Window (browser/floating fallback; native desktop opens standalone Tauri window) */}
      {!nativeDesktop && settingsLoaded && settingsSnapshot && (
        <Suspense fallback={null}>
          <LazySettingsModal
            {...settingsSnapshot}
            {...settingsCallbacks}
            open={settingsModalOpen}
            initialTab={settingsInitialTab}
            customWallpaper={customWallpaper}
            readMicRmsRef={readMicRmsRef}
            onDraggingChange={setSettingsDragging}
            onClose={closeSettingsSurface}
          />
        </Suspense>
      )}
    </div>
    </I18nProvider>
    </LazyMotion>
  );
}
