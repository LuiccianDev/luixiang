import type { SettingsModalProps, SettingsTabId } from '../components/settings/types';

export type SettingsSnapshotPayload = Omit<
  SettingsModalProps,
  | 'open'
  | 'initialTab'
  | 'customWallpaper'
  | 'readMicRmsRef'
  | 'windowMode'
  | 'active'
  | 'onStartWindowDrag'
  | 'onMinimizeWindow'
  | 'onDraggingChange'
  | 'onClose'
  | `on${string}`
> & {
  hasCustomWallpaper: boolean;
};

export interface BridgeUploadedFile {
  name: string;
  type: string;
  dataUrl: string;
}

export type SettingsBridgeAction =
  | { type: 'changeEyeConfig'; patch: Parameters<SettingsModalProps['onChangeEyeConfig']>[0] }
  | { type: 'toggleEyeGesture'; gesture: Parameters<SettingsModalProps['onToggleEyeGesture']>[0] }
  | { type: 'previewEyeGesture'; gesture: Parameters<SettingsModalProps['onPreviewEyeGesture']>[0] }
  | { type: 'resetEyeConfig' }
  | { type: 'changeSfxConfig'; patch: Parameters<SettingsModalProps['onChangeSfxConfig']>[0] }
  | { type: 'toggleSfxCategory'; category: Parameters<SettingsModalProps['onToggleSfxCategory']>[0] }
  | { type: 'previewSfx'; eventId: Parameters<SettingsModalProps['onPreviewSfx']>[0] }
  | { type: 'resetSfxConfig' }
  | { type: 'selectMicDevice'; deviceId: string }
  | { type: 'selectCameraDevice'; deviceId: string }
  | { type: 'refreshMediaDevices' }
  | { type: 'changeAudioInputDsp'; patch: Parameters<SettingsModalProps['onChangeAudioInputDsp']>[0] }
  | { type: 'toggleFaceIdHelloEnabled' }
  | { type: 'changeFaceIdHelloConfig'; patch: Parameters<SettingsModalProps['onChangeFaceIdHelloConfig']>[0] }
  | { type: 'toggleVaultRequireWindowsHello' }
  | { type: 'testWindowsHello' }
  | { type: 'lockWindowsHello' }
  | { type: 'selectMonitor'; id: string }
  | { type: 'refreshMonitors' }
  | { type: 'selectNotchScale'; scale: Parameters<SettingsModalProps['onSelectNotchScale']>[0] }
  | { type: 'changeMonitorCount'; count: Parameters<SettingsModalProps['onChangeMonitorCount']>[0] }
  | { type: 'selectBackdrop'; backdrop: Parameters<SettingsModalProps['onSelectBackdrop']>[0] }
  | { type: 'selectWallpaperPreset'; presetId: Parameters<SettingsModalProps['onSelectWallpaperPreset']>[0] }
  | { type: 'selectWallpaperHarmonyMode'; mode: Parameters<SettingsModalProps['onSelectWallpaperHarmonyMode']>[0] }
  | { type: 'uploadWallpaperFile'; file: BridgeUploadedFile }
  | { type: 'clearCustomWallpaper' }
  | { type: 'changeWallpaperDimming'; value: number }
  | { type: 'changeNotchSurfaceOpacity'; value: number }
  | { type: 'toggleGrid' }
  | { type: 'toggleAutostart' }
  | { type: 'syncFromWindowsWallpaper' }
  | { type: 'applyWallpaperToWindows' }
  | { type: 'resetPreferences' }
  | { type: 'selectShellStyle'; style: Parameters<SettingsModalProps['onSelectShellStyle']>[0] }
  | { type: 'selectFloatingDockVisibility'; visibility: Parameters<SettingsModalProps['onSelectFloatingDockVisibility']>[0] }
  | { type: 'selectMiniNotchIdleMode'; mode: Parameters<SettingsModalProps['onSelectMiniNotchIdleMode']>[0] }
  | { type: 'toggleStayAwake' }
  | { type: 'toggleAutoOpenOnAlert' }
  | { type: 'toggleHover' }
  | { type: 'toggleDock' }
  | { type: 'togglePlay' }
  | { type: 'selectView'; view: Parameters<SettingsModalProps['onSelectView']>[0] }
  | { type: 'selectLanguage'; language: Parameters<SettingsModalProps['onSelectLanguage']>[0] }
  | { type: 'testCameraPreview' }
  | { type: 'toggleCarouselModule'; id: Parameters<SettingsModalProps['onToggleCarouselModule']>[0] }
  | { type: 'toggleSideEnabled' }
  | { type: 'selectSideEdge'; edge: Parameters<SettingsModalProps['onSelectSideEdge']>[0] }
  | { type: 'selectSideMode'; mode: Parameters<SettingsModalProps['onSelectSideMode']>[0] }
  | { type: 'switchSideHudChannel'; channel: 'volume' | 'brightness' }
  | { type: 'changeSideVolume'; value: number }
  | { type: 'changeSideBrightness'; value: number }
  | { type: 'selectSideFocusMode'; focus: Parameters<SettingsModalProps['onSelectSideFocusMode']>[0] }
  | { type: 'refreshBrightnessMonitors' }
  | { type: 'selectBrightnessTargetMode'; mode: 'all' | 'primary' }
  | { type: 'toggleBrightnessMonitor'; monitorId: string }
  | { type: 'selectDictationPlacement'; placement: Parameters<SettingsModalProps['onSelectDictationPlacement']>[0] }
  | { type: 'selectSideDictationScale'; scale: Parameters<SettingsModalProps['onSelectSideDictationScale']>[0] }
  | { type: 'toggleMic' }
  | { type: 'ensureMicActive'; requestId: string }
  | { type: 'selectDictAgentMode'; mode: Parameters<SettingsModalProps['onSelectDictAgentMode']>[0] }
  | { type: 'toggleDictationAutoInject'; enabled: boolean }
  | { type: 'toggleDictationKeepClipboardBackup'; enabled: boolean }
  | { type: 'changeDictationAudioTuning'; patch: Parameters<SettingsModalProps['onChangeDictationAudioTuning']>[0] }
  | { type: 'resetDictationAudioTuning' }
  | { type: 'testDictation' }
  | { type: 'uploadDictationAudio'; file: BridgeUploadedFile }
  | { type: 'copyDictationText'; text: string }
  | { type: 'undoDictationPaste' }
  | { type: 'selectEngine'; engine: Parameters<SettingsModalProps['onSelectEngine']>[0] }
  | { type: 'selectAuroraPreset'; preset: Parameters<SettingsModalProps['onSelectAuroraPreset']>[0] }
  | { type: 'customHexChange'; hex: string }
  | { type: 'springChange'; patch: Parameters<SettingsModalProps['onSpringChange']>[0] }
  | { type: 'resetSpring' }
  | { type: 'changeSettingsGlowLevel'; value: number }
  | { type: 'toggleMusicBeatSync' }
  | { type: 'toggleHighFrequencyMode' }
  | { type: 'changeCameraVoiceShortcutKey'; letter: string }
  | { type: 'triggerCameraVoiceCommand' }
  | {
      type: 'changeQuickActionShortcut';
      actionId: Parameters<NonNullable<SettingsModalProps['onChangeQuickActionShortcut']>>[0];
      shortcut: string;
    }
  | { type: 'resetQuickActionShortcuts' }
  | {
      type: 'executeQuickAction';
      actionId: Parameters<NonNullable<SettingsModalProps['onExecuteQuickAction']>>[0];
    }
  | { type: 'changeAndroidBridge'; patch: Parameters<SettingsModalProps['onChangeAndroidBridge']>[0] }
  | { type: 'toggleAndroidCapability'; id: Parameters<SettingsModalProps['onToggleAndroidCapability']>[0] }
  | { type: 'revokeAndroidDevice'; deviceId: string }
  | { type: 'changeMcpConfig'; patch: Parameters<SettingsModalProps['onChangeMcpConfig']>[0] }
  | { type: 'toggleMcpPermission'; id: Parameters<SettingsModalProps['onToggleMcpPermission']>[0] }
  | { type: 'applyMcpPermissionPreset'; presetId: Parameters<SettingsModalProps['onApplyMcpPermissionPreset']>[0] }
  | { type: 'toggleMcpClientConnected'; clientId: Parameters<SettingsModalProps['onToggleMcpClientConnected']>[0] }
  | {
      type: 'recordAndroidAudit';
      action: string;
      outcome: Parameters<SettingsModalProps['onRecordAndroidAudit']>[1];
      client: string;
    }
  | { type: 'clearConnectionAudit' }
  | { type: 'selectAskAiProfile'; profile: SettingsModalProps['askAiProfile'] }
  | { type: 'triggerPulse' };

const LEGACY_TAB_ALIAS_MAP: Record<string, SettingsTabId> = {
  general: 'general',
  plugins: 'general',
  security: 'security',
  top: 'top',
  side: 'side',
  appearance: 'appearance',
  wallpaper: 'appearance',
  glow: 'appearance',
  eyes: 'eyes',
  audio: 'audio',
  sfx: 'audio',
  dictation: 'dictation',
  shortcuts: 'shortcuts',
  ring: 'shortcuts',
  connections: 'connections',
  about: 'about',
};

export function normalizeSettingsTabId(raw: unknown): SettingsTabId {
  if (typeof raw !== 'string') return 'general';
  return LEGACY_TAB_ALIAS_MAP[raw.trim()] ?? 'general';
}

export function parseSettingsWindowParams(search: string): {
  isStandalone: boolean;
  initialTab: SettingsTabId;
  triggerCalibration: boolean;
  startHidden: boolean;
} {
  const params = new URLSearchParams(search);
  const isStandalone = params.get('window') === 'settings';
  const initialTab: SettingsTabId = normalizeSettingsTabId(params.get('tab'));
  const triggerCalibration = params.get('calibrate') === '1';
  const startHidden = params.get('hidden') === '1';
  return { isStandalone, initialTab, triggerCalibration, startHidden };
}

export function applyOptimisticSettingsAction(
  snapshot: SettingsSnapshotPayload,
  action: SettingsBridgeAction
): SettingsSnapshotPayload {
  switch (action.type) {
    case 'changeSettingsGlowLevel':
      return { ...snapshot, settingsGlowLevel: action.value };
    case 'changeNotchSurfaceOpacity':
      return {
        ...snapshot,
        notchSurfaceOpacity: action.value,
        effectiveNotchOpacity: action.value,
      };
    case 'changeWallpaperDimming':
      return { ...snapshot, wallpaperDimming: action.value };
    case 'changeSideVolume':
      return { ...snapshot, sideVolume: action.value };
    case 'changeSideBrightness':
      return { ...snapshot, sideBrightness: action.value };
    case 'springChange':
      return { ...snapshot, spring: { ...snapshot.spring, ...action.patch } };
    case 'resetSpring':
      return {
        ...snapshot,
        spring: {
          stiffness: 180,
          damping: 14,
          intensity: 1.0,
          refraction: 0.55,
          chromaticIntensity: 0.5,
        },
      };
    case 'changeDictationAudioTuning':
      return {
        ...snapshot,
        dictationAudioTuning: { ...snapshot.dictationAudioTuning, ...action.patch },
      };
    case 'changeAudioInputDsp':
      return {
        ...snapshot,
        audioInputDsp: { ...snapshot.audioInputDsp, ...action.patch },
      };
    case 'changeEyeConfig':
      return { ...snapshot, eyeConfig: { ...snapshot.eyeConfig, ...action.patch } };
    case 'toggleEyeGesture':
      return {
        ...snapshot,
        eyeConfig: {
          ...snapshot.eyeConfig,
          gestures: {
            ...snapshot.eyeConfig.gestures,
            [action.gesture]: !snapshot.eyeConfig.gestures[action.gesture],
          },
        },
      };
    case 'changeSfxConfig':
      return { ...snapshot, sfxConfig: { ...snapshot.sfxConfig, ...action.patch } };
    case 'toggleSfxCategory':
      return {
        ...snapshot,
        sfxConfig: {
          ...snapshot.sfxConfig,
          categories: {
            ...snapshot.sfxConfig.categories,
            [action.category]: !snapshot.sfxConfig.categories[action.category],
          },
        },
      };
    case 'toggleMusicBeatSync':
      return { ...snapshot, musicBeatSync: !snapshot.musicBeatSync };
    case 'toggleHighFrequencyMode':
      return { ...snapshot, highFrequencyMode: !snapshot.highFrequencyMode };
    case 'toggleGrid':
      return { ...snapshot, showGrid: !snapshot.showGrid };
    case 'toggleSideEnabled':
      return { ...snapshot, sideEnabled: !snapshot.sideEnabled };
    case 'selectShellStyle':
      return { ...snapshot, shellStyle: action.style };
    case 'selectFloatingDockVisibility':
      return {
        ...snapshot,
        floatingDockVisibility: action.visibility,
        forceDock: action.visibility === 'always',
      };
    case 'selectMiniNotchIdleMode':
      return { ...snapshot, miniNotchIdleMode: action.mode };
    case 'selectSideEdge':
      return { ...snapshot, sideEdge: action.edge };
    case 'selectSideMode':
      return { ...snapshot, sideMode: action.mode };
    case 'selectSideFocusMode':
      return { ...snapshot, sideFocusMode: action.focus };
    case 'selectEngine':
      return { ...snapshot, engineMode: action.engine };
    case 'selectAuroraPreset':
      return { ...snapshot, auroraPreset: action.preset, wallpaperHarmonyMode: 'manual' };
    case 'selectWallpaperHarmonyMode':
      return { ...snapshot, wallpaperHarmonyMode: action.mode };
    case 'selectBackdrop':
      return { ...snapshot, backdrop: action.backdrop };
    case 'selectWallpaperPreset':
      return { ...snapshot, wallpaperPresetId: action.presetId, backdrop: 'wallpaper' };
    case 'selectNotchScale':
      return { ...snapshot, notchScale: action.scale };
    case 'selectDictAgentMode':
      return { ...snapshot, dictAgentMode: action.mode };
    case 'toggleDictationAutoInject':
      return { ...snapshot, dictationAutoInject: action.enabled };
    case 'toggleDictationKeepClipboardBackup':
      return { ...snapshot, dictationKeepClipboardBackup: action.enabled };
    case 'selectDictationPlacement':
      return { ...snapshot, dictationPlacement: action.placement };
    case 'selectSideDictationScale':
      return { ...snapshot, sideDictationScale: action.scale };
    case 'toggleStayAwake':
      return { ...snapshot, stayAwake: !snapshot.stayAwake };
    case 'toggleHover':
      return { ...snapshot, forceHover: !snapshot.forceHover };
    case 'toggleDock': {
      const nextVisibility = snapshot.floatingDockVisibility === 'always' ? 'hover' : 'always';
      return {
        ...snapshot,
        floatingDockVisibility: nextVisibility,
        forceDock: nextVisibility === 'always',
      };
    }
    case 'togglePlay':
      return { ...snapshot, isPlaying: !snapshot.isPlaying };
    case 'toggleMic':
      return { ...snapshot, micActive: !snapshot.micActive };
    case 'selectMonitor':
      return { ...snapshot, activeMonitorId: action.id };
    case 'toggleCarouselModule': {
      if (action.id === 'home') return snapshot;
      const hidden = snapshot.hiddenCarouselModules.includes(action.id)
        ? snapshot.hiddenCarouselModules.filter((id) => id !== action.id)
        : [...snapshot.hiddenCarouselModules, action.id];
      return { ...snapshot, hiddenCarouselModules: hidden };
    }
    case 'changeAndroidBridge':
      return { ...snapshot, androidBridge: { ...snapshot.androidBridge, ...action.patch } };
    case 'toggleAndroidCapability':
      return {
        ...snapshot,
        androidBridge: {
          ...snapshot.androidBridge,
          capabilities: {
            ...snapshot.androidBridge.capabilities,
            [action.id]: !snapshot.androidBridge.capabilities[action.id],
          },
        },
      };
    case 'changeMcpConfig':
      return { ...snapshot, mcpConfig: { ...snapshot.mcpConfig, ...action.patch } };
    case 'changeFaceIdHelloConfig':
      return {
        ...snapshot,
        faceIdHelloConfig: { ...snapshot.faceIdHelloConfig, ...action.patch },
      };
    case 'toggleFaceIdHelloEnabled':
      return { ...snapshot, faceIdHelloEnabled: !snapshot.faceIdHelloEnabled };
    case 'toggleVaultRequireWindowsHello':
      return {
        ...snapshot,
        vaultRequireWindowsHello: !snapshot.vaultRequireWindowsHello,
      };
    case 'selectAskAiProfile':
      return { ...snapshot, askAiProfile: action.profile };
    case 'selectLanguage':
      return { ...snapshot, language: action.language };
    default:
      return snapshot;
  }
}

export function encodeFileToBridgePayload(file: File): Promise<BridgeUploadedFile> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        resolve({
          name: file.name,
          type: file.type || 'application/octet-stream',
          dataUrl: reader.result,
        });
      } else {
        reject(new Error('No se pudo leer el archivo seleccionado'));
      }
    };
    reader.onerror = () => reject(new Error('No se pudo leer el archivo seleccionado'));
    reader.readAsDataURL(file);
  });
}

export async function decodeBridgePayloadToFile(payload: BridgeUploadedFile): Promise<File> {
  const res = await fetch(payload.dataUrl);
  const blob = await res.blob();
  return new File([blob], payload.name, { type: payload.type || blob.type });
}
