import type { MutableRefObject } from 'react';
import {
  Eye,
  Info,
  KeyRound,
  Keyboard,
  Mic,
  Monitor,
  Palette,
  PanelRight,
  ShieldCheck,
  SlidersHorizontal,
  Volume2,
} from 'lucide-react';
import type {
  AskAiModelProfile,
  AudioInputDspConfig,
  AuroraPresetId,
  BackdropMode,
  DictAgentMode,
  DictationAudioTuning,
  DictationPlacement,
  DictationSessionResult,
  FaceIdHelloConfig,
  FloatingDockVisibility,
  GlowEngineMode,
  HelloCapabilityInfo,
  MediaInputDeviceOption,
  MiniNotchIdleMode,
  ModuleId,
  MonitorProfile,
  NotchEyeConfig,
  NotchEyeGestureId,
  NotchEyePreviewRequest,
  NotchScaleFactor,
  NotchSfxConfig,
  RgbTuple,
  SfxCategoryId,
  SfxEventId,
  ShellStyle,
  SideDictationScale,
  SideNotchEdge,
  SideNotchFocusId,
  SideNotchMode,
  SpringParams,
  TrackItem,
  ViewId,
} from '../../config/types';
import type { TranslationKey } from '../../i18n/en';
import type { AppLanguage } from '../../i18n/types';
import type { NotchQuickActionId } from '../../engine/shortcuts';
import type { BrightnessMonitorDto } from '../../engine/nativeIpc';
import type {
  AndroidBridgeConfig,
  AndroidSyncCapabilityId,
  AuditOutcome,
  ConnectionAuditEntry,
  McpClientId,
  McpPermissionId,
  McpPermissionPresetId,
  McpServerConfig,
} from '../../engine/connections';
import type {
  CustomWallpaperData,
  WallpaperAdaptiveProfile,
  WallpaperHarmonyMode,
  WallpaperPresetId,
} from '../../engine/wallpaper';

export type SettingsTrackSummary = Pick<
  TrackItem,
  'title' | 'artist' | 'bpm' | 'groove' | 'art'
>;

export type SettingsTabId =
  | 'general'
  | 'security'
  | 'top'
  | 'side'
  | 'appearance'
  | 'eyes'
  | 'audio'
  | 'dictation'
  | 'shortcuts'
  | 'connections'
  | 'about';

export type SettingsGroupKey = 'system' | 'notch' | 'voice' | 'integrations';

export interface SettingsModalProps {
  open: boolean;
  initialTab?: SettingsTabId;
  language: AppLanguage;
  /* General & Security */
  backdrop: BackdropMode;
  wallpaperPresetId: WallpaperPresetId;
  customWallpaper: CustomWallpaperData | null;
  wallpaperDimming: number;
  notchSurfaceOpacity: number;
  effectiveNotchOpacity: number;
  contrastCompensationApplied: boolean;
  wallpaperHarmonyMode: WallpaperHarmonyMode;
  wallpaperAdaptiveProfile: WallpaperAdaptiveProfile;
  activeHarmonyHex?: [string, string, string, string, string];
  wallpaperUploadError: string | null;
  showGrid: boolean;
  autostartEnabled: boolean;
  autostartBusy: boolean;
  windowsWallpaperPath: string | null;
  syncingWindowsWallpaper: boolean;
  applyingWindowsWallpaper: boolean;
  /* Displays & Top Notch */
  isNativeDesktopHost?: boolean;
  monitors: MonitorProfile[];
  activeMonitorId: string;
  hasExtendedScreen?: boolean;
  collapsedBaseSize: { w: number; h: number };
  expandedBaseSize: { w: number; h: number; label: string };
  view: ViewId;
  hiddenCarouselModules: ModuleId[];
  shellStyle: ShellStyle;
  notchScale: NotchScaleFactor;
  floatingDockVisibility: FloatingDockVisibility;
  miniNotchIdleMode: MiniNotchIdleMode;
  stayAwake: boolean;
  autoOpenOnAlert: boolean;
  forceHover: boolean;
  forceDock: boolean;
  isPlaying: boolean;
  /* Side Notch */
  sideEnabled: boolean;
  sideEdge: SideNotchEdge;
  sideMode: SideNotchMode;
  sideHudChannel: 'volume' | 'brightness';
  sideVolume: number;
  sideBrightness: number;
  sideFocusMode: SideNotchFocusId;
  brightnessMonitors: BrightnessMonitorDto[];
  brightnessTargetIds: string[] | null;
  refreshingBrightnessMonitors: boolean;
  /* Dictation & Audio */
  dictationPlacement: DictationPlacement;
  sideDictationScale: SideDictationScale;
  micActive: boolean;
  dictAgentMode: DictAgentMode;
  dictationAutoInject: boolean;
  dictationKeepClipboardBackup: boolean;
  dictationShortcutLabel: string;
  dictationBusy: boolean;
  dictationResult: DictationSessionResult | null;
  dictationError: string | null;
  dictationAudioTuning: DictationAudioTuning;
  calibrationTriggerSeq?: number;
  /* WebGL Glow, Physics & Eyes */
  engineMode: GlowEngineMode;
  auroraPreset: AuroraPresetId;
  customAuroraHex: string;
  targetPalette: RgbTuple[];
  spring: SpringParams;
  settingsGlowLevel: number;
  currentTrack: SettingsTrackSummary;
  musicEmpty: boolean;
  musicBeatSync: boolean;
  highFrequencyMode: boolean;
  /* Hardware Input Devices & Windows Hello Security */
  micDevices: MediaInputDeviceOption[];
  cameraDevices: MediaInputDeviceOption[];
  selectedMicDeviceId: string;
  selectedCameraDeviceId: string;
  refreshingDevices: boolean;
  audioInputDsp: AudioInputDspConfig;
  readMicRmsRef: MutableRefObject<() => number>;
  faceIdHelloEnabled: boolean;
  faceIdHelloConfig: FaceIdHelloConfig;
  vaultRequireWindowsHello: boolean;
  helloCapability: HelloCapabilityInfo;
  helloUnlocked: boolean;
  helloVerifying: boolean;
  cameraVoiceShortcutKey: string;
  cameraVoiceListening: boolean;
  quickActionShortcuts?: Record<NotchQuickActionId, string>;
  /* Sound & Glass Marimba SFX */
  sfxConfig: NotchSfxConfig;
  /* Expressive Resting Eyes & Gestures */
  eyeConfig: NotchEyeConfig;
  eyePreviewRequest: NotchEyePreviewRequest | null;
  /* Unified Connections (AI Vault, DeskDeck Android Bridge, Local MCP & Audit) */
  askAiProfile: AskAiModelProfile;
  androidBridge: AndroidBridgeConfig;
  mcpConfig: McpServerConfig;
  connectionAudit: ConnectionAuditEntry[];
  /* Handlers */
  onChangeEyeConfig: (patch: Partial<NotchEyeConfig>) => void;
  onToggleEyeGesture: (gesture: NotchEyeGestureId) => void;
  onPreviewEyeGesture: (gesture: NotchEyeGestureId | 'auto') => void;
  onResetEyeConfig: () => void;
  onChangeSfxConfig: (patch: Partial<NotchSfxConfig>) => void;
  onToggleSfxCategory: (category: SfxCategoryId) => void;
  onPreviewSfx: (eventId: SfxEventId) => void;
  onResetSfxConfig: () => void;
  onSelectMicDevice: (deviceId: string) => void;
  onSelectCameraDevice: (deviceId: string) => void;
  onRefreshMediaDevices: () => void;
  onChangeAudioInputDsp: (patch: Partial<AudioInputDspConfig>) => void;
  onToggleFaceIdHelloEnabled: () => void;
  onChangeFaceIdHelloConfig: (patch: Partial<FaceIdHelloConfig>) => void;
  onToggleVaultRequireWindowsHello: () => void;
  onTestWindowsHello: () => void;
  onLockWindowsHello: () => void;
  onSelectMonitor: (id: string) => void;
  onRefreshMonitors?: () => void;
  onSelectNotchScale: (scale: NotchScaleFactor) => void;
  onChangeMonitorCount: (count: 1 | 2 | 3) => void;
  onSelectBackdrop: (b: BackdropMode) => void;
  onSelectWallpaperPreset: (presetId: WallpaperPresetId) => void;
  onSelectWallpaperHarmonyMode: (mode: WallpaperHarmonyMode) => void;
  onUploadWallpaperFile: (file: File) => void;
  onClearCustomWallpaper: () => void;
  onChangeWallpaperDimming: (val: number) => void;
  onChangeNotchSurfaceOpacity: (val: number) => void;
  onToggleGrid: () => void;
  onToggleAutostart: () => void;
  onSyncFromWindowsWallpaper: () => void;
  onApplyWallpaperToWindows: () => void;
  onResetPreferences: () => void;
  onSelectShellStyle: (s: ShellStyle) => void;
  onSelectFloatingDockVisibility: (v: FloatingDockVisibility) => void;
  onSelectMiniNotchIdleMode: (mode: MiniNotchIdleMode) => void;
  onToggleStayAwake: () => void;
  onToggleAutoOpenOnAlert: () => void;
  onToggleHover: () => void;
  onToggleDock: () => void;
  onTogglePlay: () => void;
  onSelectView: (v: ViewId) => void;
  onSelectLanguage: (lang: AppLanguage) => void;
  onTestCameraPreview: () => void;
  onToggleCarouselModule: (id: ModuleId) => void;
  onToggleSideEnabled: () => void;
  onSelectSideEdge: (edge: SideNotchEdge) => void;
  onSelectSideMode: (mode: SideNotchMode) => void;
  onSwitchSideHudChannel: (ch: 'volume' | 'brightness') => void;
  onChangeSideVolume: (val: number) => void;
  onChangeSideBrightness: (val: number) => void;
  onSelectSideFocusMode: (focus: SideNotchFocusId) => void;
  onRefreshBrightnessMonitors: () => void;
  onSelectBrightnessTargetMode: (mode: 'all' | 'primary') => void;
  onToggleBrightnessMonitor: (monitorId: string) => void;
  onSelectDictationPlacement: (placement: DictationPlacement) => void;
  onSelectSideDictationScale: (scale: SideDictationScale) => void;
  onToggleMic: () => void;
  onEnsureMicActive: () => Promise<boolean>;
  onSelectDictAgentMode: (m: DictAgentMode) => void;
  onToggleDictationAutoInject: (enabled: boolean) => void;
  onToggleDictationKeepClipboardBackup: (enabled: boolean) => void;
  onChangeDictationAudioTuning: (patch: Partial<DictationAudioTuning>) => void;
  onResetDictationAudioTuning: () => void;
  onTestDictation: () => void;
  onUploadDictationAudio: (file: File) => void;
  onCopyDictationText: (text: string) => void;
  onUndoDictationPaste: () => void;
  onSelectEngine: (m: GlowEngineMode) => void;
  onSelectAuroraPreset: (p: AuroraPresetId) => void;
  onCustomHexChange: (hex: string) => void;
  onSpringChange: (patch: Partial<SpringParams>) => void;
  onResetSpring: () => void;
  onChangeSettingsGlowLevel: (val: number) => void;
  onToggleMusicBeatSync: () => void;
  onToggleHighFrequencyMode: () => void;
  onChangeCameraVoiceShortcutKey: (letter: string) => void;
  onTriggerCameraVoiceCommand: () => void;
  onChangeQuickActionShortcut?: (actionId: NotchQuickActionId, shortcut: string) => void;
  onResetQuickActionShortcuts?: () => void;
  onExecuteQuickAction?: (actionId: NotchQuickActionId) => void;
  onChangeAndroidBridge: (patch: Partial<AndroidBridgeConfig>) => void;
  onToggleAndroidCapability: (id: AndroidSyncCapabilityId) => void;
  onRevokeAndroidDevice: (deviceId: string) => void;
  onChangeMcpConfig: (patch: Partial<McpServerConfig>) => void;
  onToggleMcpPermission: (id: McpPermissionId) => {
    blockedReason: string | null;
    autoDisabled: McpPermissionId[];
  };
  onApplyMcpPermissionPreset: (presetId: McpPermissionPresetId) => void;
  onToggleMcpClientConnected: (clientId: McpClientId) => void;
  onRecordAndroidAudit: (action: string, outcome: AuditOutcome, client: string) => void;
  onClearConnectionAudit: () => void;
  onSelectAskAiProfile: (profile: AskAiModelProfile) => void;
  onTriggerPulse: () => void;
  windowMode?: 'floating' | 'standalone';
  active?: boolean;
  onStartWindowDrag?: () => void;
  onMinimizeWindow?: () => void;
  onDraggingChange?: (dragging: boolean) => void;
  onClose: () => void;
}

export const NAV_GROUPS: Array<{
  key: SettingsGroupKey;
  title: string;
  titleKey: TranslationKey;
}> = [
  { key: 'system', title: 'Sistema', titleKey: 'settingsSidebar.group.system' },
  { key: 'notch', title: 'Notch', titleKey: 'settingsSidebar.group.notch' },
  { key: 'voice', title: 'Voz y Controles', titleKey: 'settingsSidebar.group.voice' },
  { key: 'integrations', title: 'Integraciones', titleKey: 'settingsSidebar.group.integrations' },
];

export const NAV_ITEMS: Array<{
  id: SettingsTabId;
  group: SettingsGroupKey;
  label: string;
  labelKey: TranslationKey;
  subtitle: string;
  subtitleKey: TranslationKey;
  icon: typeof SlidersHorizontal;
}> = [
  {
    id: 'general',
    group: 'system',
    label: 'General',
    labelKey: 'settingsSidebar.tab.general.label',
    subtitle: 'Arranque con Windows, cámara facial y restauración de preferencias.',
    subtitleKey: 'settingsSidebar.tab.general.subtitle',
    icon: SlidersHorizontal,
  },
  {
    id: 'security',
    group: 'system',
    label: 'Seguridad',
    labelKey: 'settingsSidebar.tab.security.label',
    subtitle: 'Windows Hello, protección del Portapapeles privado, Bóveda DPAPI y auto-bloqueo.',
    subtitleKey: 'settingsSidebar.tab.security.subtitle',
    icon: ShieldCheck,
  },
  {
    id: 'top',
    group: 'notch',
    label: 'Notch Superior',
    labelKey: 'settingsSidebar.tab.top.label',
    subtitle: 'Carcasa OLED o Isla Flotante, dock inferior y módulos visibles en el carrusel.',
    subtitleKey: 'settingsSidebar.tab.top.subtitle',
    icon: Monitor,
  },
  {
    id: 'side',
    group: 'notch',
    label: 'Notch Lateral',
    labelKey: 'settingsSidebar.tab.side.label',
    subtitle: 'Anclaje en borde del monitor, HUD de volumen/brillo y silencio del Notch.',
    subtitleKey: 'settingsSidebar.tab.side.subtitle',
    icon: PanelRight,
  },
  {
    id: 'appearance',
    group: 'notch',
    label: 'Apariencia y Luz',
    labelKey: 'settingsSidebar.tab.appearance.label',
    subtitle: 'Fondo de Windows, opacidad, Living Glow WebGL/CSS, paleta cromática y física spring.',
    subtitleKey: 'settingsSidebar.tab.appearance.subtitle',
    icon: Palette,
  },
  {
    id: 'eyes',
    group: 'notch',
    label: 'Ojos y Gestos',
    labelKey: 'settingsSidebar.tab.eyes.label',
    subtitle: 'Personalidad, seguimiento al cursor, pupilas, reacciones automáticas y sueño.',
    subtitleKey: 'settingsSidebar.tab.eyes.subtitle',
    icon: Eye,
  },
  {
    id: 'audio',
    group: 'voice',
    label: 'Audio y SFX',
    labelKey: 'settingsSidebar.tab.audio.label',
    subtitle: 'Selector de micrófono, filtros DSP, calibración dBFS y sonidos Glass Marimba.',
    subtitleKey: 'settingsSidebar.tab.audio.subtitle',
    icon: Volume2,
  },
  {
    id: 'dictation',
    group: 'voice',
    label: 'Dictado',
    labelKey: 'settingsSidebar.tab.dictation.label',
    subtitle: 'Limpieza Gemini SMART, ubicación superior o lateral, tamaño, prueba de audio y scratchpad.',
    subtitleKey: 'settingsSidebar.tab.dictation.subtitle',
    icon: Mic,
  },
  {
    id: 'shortcuts',
    group: 'voice',
    label: 'Atajos',
    labelKey: 'settingsSidebar.tab.shortcuts.label',
    subtitle: 'Combinaciones globales personalizables y teclas rápidas de navegación.',
    subtitleKey: 'settingsSidebar.tab.shortcuts.subtitle',
    icon: Keyboard,
  },
  {
    id: 'connections',
    group: 'integrations',
    label: 'Conexiones',
    labelKey: 'settingsSidebar.tab.connections.label',
    subtitle: 'Bóveda IA (DPAPI), Android Bridge (DeskDeck) y servidor MCP 100 % local.',
    subtitleKey: 'settingsSidebar.tab.connections.subtitle',
    icon: KeyRound,
  },
  {
    id: 'about',
    group: 'integrations',
    label: 'Acerca de',
    labelKey: 'settingsSidebar.tab.about.label',
    subtitle: 'Información de la aplicación, compilación, stack nativo y configuración activa.',
    subtitleKey: 'settingsSidebar.tab.about.subtitle',
    icon: Info,
  },
];

export const TOP_MODULES: Array<{ id: ViewId; label: string; labelKey: TranslationKey }> = [
  { id: 'home', label: 'Home', labelKey: 'settings.module.home' },
  { id: 'music', label: 'Música', labelKey: 'settings.module.music' },
  { id: 'audio', label: 'Mezclador de Audio', labelKey: 'settings.module.audio' },
  { id: 'pomodoro', label: 'Pomodoro', labelKey: 'settings.module.pomodoro' },
  { id: 'camera', label: 'Face Camera', labelKey: 'settings.module.camera' },
  { id: 'shelf', label: 'File Tray', labelKey: 'settings.module.shelf' },
  { id: 'telemetry', label: 'System Stats', labelKey: 'settings.module.telemetry' },
  { id: 'todo', label: 'Tareas', labelKey: 'settings.module.todo' },
  { id: 'water', label: 'Agua', labelKey: 'settings.module.water' },
  { id: 'ai', label: 'Ask AI', labelKey: 'settings.module.ai' },
];

export const SYSTEM_NAVIGATION_SHORTCUTS: Array<{
  keys: string;
  desc: string;
  descKey: TranslationKey;
}> = [
  {
    keys: '← / →',
    desc: 'Recorrer los módulos del notch superior',
    descKey: 'settings.shortcuts.nav.arrows',
  },
  {
    keys: '1 – 9',
    desc: 'Saltar directamente a un módulo principal',
    descKey: 'settings.shortcuts.nav.numbers',
  },
  {
    keys: 'Space',
    desc: 'Disparar pulso spring en vistas con luz viva',
    descKey: 'settings.shortcuts.nav.space',
  },
  {
    keys: 'Esc',
    desc: 'Cancelar dictado, salir de cámara o cerrar panel activo',
    descKey: 'settings.shortcuts.nav.esc',
  },
];

export const PALETTE_SWATCHES: Array<{
  id: Exclude<AuroraPresetId, 'custom'>;
  label: string;
  labelKey: TranslationKey;
  dots: [string, string, string];
}> = [
  {
    id: 'iridescent',
    label: 'Iridiscente',
    labelKey: 'settings.appearance.palette.iridescent',
    dots: ['#60A5FA', '#818CF8', '#A78BFA'],
  },
  {
    id: 'theme',
    label: 'Acento',
    labelKey: 'settings.appearance.palette.theme',
    dots: ['#3B82F6', '#60A5FA', '#818CF8'],
  },
  {
    id: 'ice',
    label: 'Cian',
    labelKey: 'settings.appearance.palette.ice',
    dots: ['#22D3EE', '#38BDF8', '#A5F3FC'],
  },
  {
    id: 'mono',
    label: 'Mono',
    labelKey: 'settings.appearance.palette.mono',
    dots: ['#E4E4E7', '#A1A1AA', '#71717A'],
  },
];

export const APP_VERSION: string =
  typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '0.1.0';

export const PRODUCT_INFO_ROWS: Array<{
  label: string;
  value: string;
  labelKey: TranslationKey;
  valueKey?: TranslationKey;
}> = [
  {
    label: 'Desarrollador',
    value: 'Luixiang Studio',
    labelKey: 'settings.about.row.developer',
    valueKey: 'settings.about.row.developerVal',
  },
  {
    label: 'Versión',
    value: APP_VERSION,
    labelKey: 'settings.about.row.version',
  },
  {
    label: 'Compilación',
    value: '2026.12 · Canal Estable',
    labelKey: 'settings.about.row.build',
    valueKey: 'settings.about.row.buildVal',
  },
  {
    label: 'Compatibilidad',
    value: 'Windows 10 / 11 · Escritorio Multimonitor',
    labelKey: 'settings.about.row.compat',
    valueKey: 'settings.about.row.compatVal',
  },
  {
    label: 'Licencia',
    value: 'Uso personal y profesional (MIT)',
    labelKey: 'settings.about.row.license',
    valueKey: 'settings.about.row.licenseVal',
  },
];

export const RELEASE_HIGHLIGHTS: Array<{
  title: string;
  tag: string;
  detail: string;
  titleKey: TranslationKey;
  tagKey: TranslationKey;
  detailKey: TranslationKey;
}> = [
  {
    title: 'Carcasa adaptable y escalado multimonitor',
    tag: 'Notch e Isla (100%–120%)',
    detail:
      'Alterna entre Notch anclado sin borde exterior o Isla Flotante despegada con 5 niveles de escala proporcional por pantalla.',
    titleKey: 'settings.about.hl.1.title',
    tagKey: 'settings.about.hl.1.tag',
    detailKey: 'settings.about.hl.1.detail',
  },
  {
    title: 'Atajos globales personalizables',
    tag: 'Win32 RegisterHotKey',
    detail:
      'Graba atajos globales propios sin colisiones para cámara, dictado, expansión, música y portapapeles.',
    titleKey: 'settings.about.hl.2.title',
    tagKey: 'settings.about.hl.2.tag',
    detailKey: 'settings.about.hl.2.detail',
  },
  {
    title: 'Bóveda DPAPI, IA Nativa y Windows Hello',
    tag: 'Rust + Gemini + SQLite',
    detail:
      'Dictado SMART y Ask AI ejecutados desde Rust leyendo credenciales DPAPI con verificación nativa UserConsentVerifier.',
    titleKey: 'settings.about.hl.3.title',
    tagKey: 'settings.about.hl.3.tag',
    detailKey: 'settings.about.hl.3.detail',
  },
  {
    title: 'Living Glow adaptativo y hibernación inteligente',
    tag: 'WebGL2 + 0 FPS en reposo',
    detail:
      'Sincronización real al reproductor Windows GSMTC y snapshot estático tras 12 s en reposo silencioso.',
    titleKey: 'settings.about.hl.4.title',
    tagKey: 'settings.about.hl.4.tag',
    detailKey: 'settings.about.hl.4.detail',
  },
];
