export type ThemeId = 'oled' | 'liquid_glass';

export type BackdropMode = 'dark' | 'light' | 'wallpaper';

export type GlowEngineMode = 'webgl' | 'canvas' | 'css';

export type AudioSimMode = 'auto' | 'loud' | 'silent';

export type AuroraPresetId = 'iridescent' | 'theme' | 'ice' | 'mono' | 'custom';

export type DictAgentMode = 'Agent (auto)' | 'Parakeet ASR' | 'Clean Notes';

export type AiAgentMode = 'Agent' | 'Concise' | 'Rust Spec';
export type AskAiModelProfile = 'fast' | 'balanced';

export type ShellStyle = 'notch' | 'island';

export type NotchScaleFactor = 1 | 1.05 | 1.1 | 1.15 | 1.2;

export interface MonitorProfile {
  id: string;
  name: string;
  roleLabel: string;
  resolutionLabel: string;
  isPrimary: boolean;
  scale: NotchScaleFactor;
  shellStyle: ShellStyle;
}

export type FloatingDockVisibility = 'always' | 'hover';

export type ModuleId =
  | 'home'
  | 'music'
  | 'audio'
  | 'pomodoro'
  | 'camera'
  | 'water'
  | 'shelf'
  | 'todo'
  | 'telemetry';

export type ViewId =
  | ModuleId
  | 'lyrics'
  | 'ai'
  | 'dict_listening'
  | 'dict_compact'
  | 'dict_cleanup'
  | 'dict_pasted'
  | 'notif'
  | 'queue'
  | 'agents'
  | 'pill';

export interface ViewSpec {
  id: ViewId;
  label: string;
  w: number;
  h: number;
  r: number;
  timerMs: number;
  isModule: boolean;
  hasAurora: boolean;
  maxLift: number;
}

export type MusicGrooveId = 'synthwave' | 'chill' | 'driving' | 'ambient';

export interface LyricLineItem {
  timestampMs: number;
  text: string;
}

export type LyricsStatus = 'idle' | 'loading' | 'synced' | 'plain' | 'unavailable';

export interface TrackItem {
  id: string;
  title: string;
  artist: string;
  duration: number;
  bpm: number;
  groove: MusicGrooveId;
  palette: [string, string, string, string, string];
  art: [string, string, string];
  lyrics: string[];
  artworkDataUrl?: string;
  dominantColorHex?: string;
  sourceApp?: string;
  syncedLyrics?: LyricLineItem[];
  lyricsStatus?: LyricsStatus;
}

export interface NotificationItem {
  id: number;
  storedId?: string;
  source?: string;
  level?: 'info' | 'success' | 'warning' | 'error' | string;
  title: string;
  body: string;
  time: string;
  dot: string;
  action: 'Copy' | 'Open';
  copy: string | null;
  openTarget?: string | null;
  createdAtMs?: number;
}

export interface ShelfFileItem {
  id: string;
  name: string;
  ext: string;
  size?: string;
  kind?: string;
  content?: string;
  rawFile?: File;
}

export interface SyncedNoteItem {
  noteId: string;
  title: string;
  body: string;
  pinned: boolean;
  updatedAtMs: number;
}

export interface ClipboardItem {
  id: number;
  text: string;
  time: string;
}

export type RichClipboardKind = 'text' | 'color' | 'link' | 'image' | 'code';

export interface RichClipboardCard {
  id: number;
  entryId?: string;
  kind: RichClipboardKind;
  title: string;
  content: string;
  sourceApp: string;
  time: string;
  pinned?: boolean;
  colorHex?: string;
  imageGradient?: [string, string, string];
  imageDataUrl?: string;
}

export interface AppAudioSession {
  id: string;
  name: string;
  channel: 'output' | 'input';
  volume: number;
  muted: boolean;
  accent: string;
  glyph: 'music' | 'call' | 'browser' | 'podcast' | 'mic';
}

export interface TodoItem {
  id: string;
  text: string;
  done: boolean;
}

export interface WaterHourBucket {
  h: string;
  ml: number;
}

export interface SpringParams {
  stiffness: number;
  damping: number;
  intensity: number;
  refraction: number;
  chromaticIntensity: number;
}

export type GlowTransitionPhase = 'idle' | 'opening' | 'closing';

export type WebGLEnginePhase = 'idle' | 'expanding' | 'collapsing';

export interface WebGLTransitionCertSummary {
  direction: 'open' | 'close';
  scenario: string;
  avgFps: number;
  minFps: number;
  avgFrameMs: number;
  worstFrameMs: number;
  webglFps: number;
  drawCount: number;
  texReallocs: number;
  certified60Fps: boolean;
}

export interface WebGLFluidEngineMetrics {
  fps: number;
  avgFrameMs: number;
  worstFrameMs: number;
  drawCount: number;
  fboWidth: number;
  fboHeight: number;
  depthWidth: number;
  depthHeight: number;
  texReallocs: number;
  phase: WebGLEnginePhase;
  isQuarterResLocked: boolean;
  lastExpand: WebGLTransitionCertSummary | null;
  lastClose: WebGLTransitionCertSummary | null;
}

export interface GlowReadout {
  fps: number;
  webglFps: number;
  frameMs: number;
  maxFrameMs: number;
  amp: number;
  vel: number;
  offscreenRes: string;
  backendLabel: string;
  phase: GlowTransitionPhase;
  texReallocs: number;
  lastExpandSummary: WebGLTransitionCertSummary | null;
  lastTransitionDirection: 'open' | 'close' | null;
  lastTransitionScenario: string | null;
  lastTransitionAvgFps: number | null;
  lastTransitionMinFps: number | null;
  lastTransitionWorstMs: number | null;
  lastTransitionWebglFrames: number;
}

export type RgbTuple = [number, number, number];

export type MiniNotchMode = 'ambient_eyes' | 'media_clock';

export type MiniNotchIdleMode = 'auto' | 'ambient_eyes';

export interface MiniNotchSpec {
  mode: MiniNotchMode;
  w: number;
  h: number;
  r: number;
  maxLift: number;
  baseAmp: number;
  coreGlowScale: number;
}

export interface LivingGlowUniforms {
  width: number;
  height: number;
  cornerRadius: number;
  time: number;
  amp: number;
  maxLift: number;
  intensity: number;
  coreGlow: number;
  refraction: number;
  chromaticIntensity: number;
  pointerX: number;
  pointerY: number;
  pointerInfluence: number;
  expandAmount: number;
  lobeLifts: [number, number, number, number, number];
  colorsNorm: Float32Array;
}

export type SideNotchEdge = 'left' | 'right';

export type SideNotchMode = 'hud' | 'focus';

export type SideNotchFocusId = 'silent' | 'sleep' | 'work' | 'personal';

export type DictationPlacement = 'top_pill' | 'top_card' | 'side';

export type LocalSpeechPreviewStatus = 'idle' | 'listening' | 'unsupported' | 'error';

export interface LocalSpeechPreviewState {
  status: LocalSpeechPreviewStatus;
  finalText: string;
  interimText: string;
}

export type SideDictationPhase =
  | 'idle'
  | 'standby'
  | 'listening'
  | 'cleanup'
  | 'pasted'
  | 'error';

export type SideDictationScale = 0.8 | 0.9 | 1;

export type DictationSource = 'microphone' | 'file';

export interface DictationDeliveryResult {
  copiedToClipboard: boolean;
  savedToHistory: boolean;
  insertedIntoField: boolean;
  targetFieldLabel?: string;
}

export interface DictationSessionResult {
  text: string;
  agentMode: DictAgentMode;
  durationSec: number;
  wordCount: number;
  source: DictationSource;
  fileName?: string;
  model: string;
  delivery: DictationDeliveryResult;
  canUndoPaste: boolean;
}

export type MediaDeviceFormFactor = 'system' | 'integrated' | 'external';

export interface MediaInputDeviceOption {
  deviceId: string;
  kind: 'audioinput' | 'videoinput';
  label: string;
  formFactor: MediaDeviceFormFactor;
  hasPermissionLabel: boolean;
}

export type AudioInputCategoryFilter = 'all' | 'integrated' | 'external';

export interface AudioInputDspConfig {
  echoCancellation: boolean;
  noiseSuppression: boolean;
  autoGainControl: boolean;
}

export interface FaceIdHelloConfig {
  protectClipboard: boolean;
  confirmCriticalActions: boolean;
  autoLockMinutes: 0 | 2 | 5 | 15;
}

export interface HelloCapabilityInfo {
  available: boolean;
  mode: 'native_hello' | 'prototype_fallback';
  providerLabel: string;
  detail: string;
}

export type ConversionFamily = 'image' | 'document' | 'audio';

export interface SelectedDesktopFile {
  id: string;
  name: string;
  size: number;
  family: ConversionFamily;
  rawFile?: File | null;
  sampleKind?: 'image' | 'word' | 'audio';
}

export interface RadialConversionSector {
  id: string;
  format: string;
  label: string;
  subtitle: string;
  angleDeg: number;
  recommended?: boolean;
  actionKind: 'convert_download' | 'convert_tray';
}

export type ActionRingPresetId =
  | 'element_capture'
  | 'window_snap'
  | 'voice_transcribe'
  | 'face_camera'
  | 'stay_awake'
  | 'color_picker'
  | 'full_capture'
  | 'clipboard_history'
  | 'ask_ai'
  | 'low_power'
  | 'upload_file'
  | 'open_tray';

export interface ActionRingConfig {
  ringCount: 1 | 2 | 3;
  holdToRun: boolean;
  openUnderPointer: boolean;
  ring2Actions: ActionRingPresetId[];
  ring3Actions: ActionRingPresetId[];
}

export type FaceTrackingStatus = 'centered' | 'out_of_view';

export interface FaceFrameAnalysis {
  status: FaceTrackingStatus;
  offsetNorm: number;
  centroidX: number;
  centroidY: number;
  headline: string;
  subtitle: string;
}

export type SfxCategoryId =
  | 'moduleOpen'
  | 'notifications'
  | 'actionRing'
  | 'dictation'
  | 'clipboard'
  | 'battery';

export type SfxEventId =
  | 'module_open'
  | 'notification'
  | 'action_ring'
  | 'dictation_start'
  | 'dictation_done'
  | 'clipboard_open'
  | 'battery_charge'
  | 'battery_low'
  | 'pomodoro_done'
  | 'download_done'
  | 'hello_verified'
  | 'music_track';

export interface NotchSfxConfig {
  enabled: boolean;
  volume: number; // 0..100
  respectSilentFocus: boolean;
  categories: Record<SfxCategoryId, boolean>;
}

export type NotchEyeGestureId =
  | 'wink'
  | 'happy'
  | 'curious'
  | 'sleepy'
  | 'starry';

export type NotchEyeMoodState =
  | 'idle'
  | 'blink'
  | 'double_blink'
  | NotchEyeGestureId;

export type NotchEyePersonality = 'calm' | 'balanced' | 'playful';

export type NotchEyeStyleMode = 'oled_white' | 'wallpaper_tint';

export interface NotchEyeConfig {
  enabled: boolean;
  personality: NotchEyePersonality;
  gazeTracking: boolean;
  doubleBlinkEnabled: boolean;
  idleSleepSec: number; // 10..120
  autoContextReactions: boolean;
  styleMode: NotchEyeStyleMode;
  gestures: Record<NotchEyeGestureId, boolean>;
}

export interface NotchEyePreviewRequest {
  id: number;
  gesture: NotchEyeGestureId | 'auto';
  sticky?: boolean;
}

export type DictationSilencePreset = 'soft' | 'balanced' | 'strict' | 'custom';

export type DictationAutoStopDelayMs = 1500 | 2500 | 4000;

export interface DictationAudioTuning {
  silencePreset: DictationSilencePreset;
  silenceThresholdDb: number;
  blockSilentClips: boolean;
  autoStopOnSilence: boolean;
  autoStopSilenceMs: DictationAutoStopDelayMs;
  manualGainDb: number;
}
