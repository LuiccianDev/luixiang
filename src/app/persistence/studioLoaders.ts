import type {
  AuroraPresetId,
  DictationPlacement,
  FloatingDockVisibility,
  GlowEngineMode,
  MiniNotchIdleMode,
  ModuleId,
  NotchEyeConfig,
  ShellStyle,
  SideDictationScale,
  SideNotchEdge,
  SideNotchFocusId,
  SideNotchMode,
  SpringParams,
} from '../../config/types';
import { MODULE_ORDER } from '../../config/data';
import {
  DEFAULT_DICTATION_PLACEMENT,
  normalizeDictationPlacement,
} from '../../engine/dictation';
import {
  DEFAULT_NOTCH_EYE_CONFIG,
  normalizeNotchEyeConfig,
} from '../../engine/eyes';
import {
  DEFAULT_SPRING_PARAMS,
  normalizeAuroraPresetId,
  normalizeHexColor,
  normalizeSpringParams,
} from '../../engine/glow';
import { normalizeSideDictationScale } from '../../engine/scale';
import {
  DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
  DEFAULT_QUICK_ACTION_SHORTCUTS,
  normalizeCameraVoiceShortcutKey,
  normalizeQuickActionShortcuts,
  type NotchQuickActionId,
} from '../../engine/shortcuts';
import {
  DEFAULT_HIDDEN_CAROUSEL_MODULES,
  normalizeHiddenCarouselModules,
} from '../../engine/stage';
import {
  clampNotchOpacity,
  clampWallpaperDimming,
  type CustomWallpaperData,
  type WallpaperHarmonyMode,
  type WallpaperPresetId,
} from '../../engine/wallpaper';
import {
  STORAGE_CUSTOM_WALLPAPER_KEY,
  STORAGE_ENGINE_KEY,
  STORAGE_EYE_CONFIG_KEY,
  STORAGE_SIDE_NOTCH_KEY,
  STORAGE_SPRING_PARAMS_KEY,
  STORAGE_WALLPAPER_PREFS_KEY,
  type WallpaperPrefsSource,
} from './storageKeys';

export function loadInitialSpringParams(): SpringParams {
  try {
    const raw = localStorage.getItem(STORAGE_SPRING_PARAMS_KEY);
    if (!raw) return { ...DEFAULT_SPRING_PARAMS };
    return normalizeSpringParams(JSON.parse(raw));
  } catch {
    return { ...DEFAULT_SPRING_PARAMS };
  }
}

export function loadInitialEyeConfig(): NotchEyeConfig {
  try {
    const raw = localStorage.getItem(STORAGE_EYE_CONFIG_KEY);
    if (!raw) return DEFAULT_NOTCH_EYE_CONFIG;
    return normalizeNotchEyeConfig(JSON.parse(raw));
  } catch {
    return DEFAULT_NOTCH_EYE_CONFIG;
  }
}

export function loadInitialSideNotch(): {
  enabled: boolean;
  edge: SideNotchEdge;
  mode: SideNotchMode;
  focusMode: SideNotchFocusId;
  dictationPlacement: DictationPlacement;
  sideDictationScale: SideDictationScale;
  settingsGlowLevel: number;
  musicBeatSync: boolean;
  highFrequencyMode: boolean;
  cameraVoiceShortcutKey: string;
  quickActionShortcuts: Record<NotchQuickActionId, string>;
  shellStyle: ShellStyle;
  floatingDockVisibility: FloatingDockVisibility;
  miniNotchIdleMode: MiniNotchIdleMode;
  hiddenCarouselModules: ModuleId[];
} {
  try {
    const raw = localStorage.getItem(STORAGE_SIDE_NOTCH_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      const edge: SideNotchEdge = parsed.edge === 'left' ? 'left' : 'right';
      const validModes: SideNotchMode[] = ['hud', 'focus'];
      const mode: SideNotchMode = validModes.includes(parsed.mode) ? parsed.mode : 'hud';
      const validFocusModes: SideNotchFocusId[] = ['silent', 'sleep', 'work', 'personal'];
      const focusMode: SideNotchFocusId = validFocusModes.includes(parsed.focusMode)
        ? parsed.focusMode
        : 'work';
      const dictationPlacement: DictationPlacement = normalizeDictationPlacement(
        parsed.dictationPlacement
      );
      const sideDictationScale = normalizeSideDictationScale(parsed.sideDictationScale);
      const settingsGlowLevel =
        typeof parsed.settingsGlowLevel === 'number' &&
        Number.isFinite(parsed.settingsGlowLevel)
          ? Math.max(0, Math.min(1, parsed.settingsGlowLevel))
          : 0.38;
      const musicBeatSync =
        typeof parsed.musicBeatSync === 'boolean' ? parsed.musicBeatSync : true;
      const highFrequencyMode =
        typeof parsed.highFrequencyMode === 'boolean' ? parsed.highFrequencyMode : false;
      const cameraVoiceShortcutKey = normalizeCameraVoiceShortcutKey(
        parsed.cameraVoiceShortcutKey
      );
      const quickActionShortcuts = normalizeQuickActionShortcuts(
        parsed.quickActionShortcuts,
        cameraVoiceShortcutKey
      );
      const shellStyle: ShellStyle = parsed.shellStyle === 'island' ? 'island' : 'notch';
      const floatingDockVisibility: FloatingDockVisibility =
        parsed.dockHoverDefaultV2 === true && parsed.floatingDockVisibility === 'always'
          ? 'always'
          : 'hover';
      const miniNotchIdleMode: MiniNotchIdleMode =
        parsed.miniNotchIdleMode === 'ambient_eyes' ? 'ambient_eyes' : 'auto';
      const hiddenCarouselModules = normalizeHiddenCarouselModules(
        parsed.hiddenCarouselModules,
        MODULE_ORDER
      );
      return {
        enabled: typeof parsed.enabled === 'boolean' ? parsed.enabled : true,
        edge,
        mode,
        focusMode,
        dictationPlacement,
        sideDictationScale,
        settingsGlowLevel,
        musicBeatSync,
        highFrequencyMode,
        cameraVoiceShortcutKey: quickActionShortcuts.camera_voice,
        quickActionShortcuts,
        shellStyle,
        floatingDockVisibility,
        miniNotchIdleMode,
        hiddenCarouselModules,
      };
    }
  } catch {
    // ignore
  }
  return {
    enabled: true,
    edge: 'right',
    mode: 'hud',
    focusMode: 'work',
    dictationPlacement: DEFAULT_DICTATION_PLACEMENT,
    sideDictationScale: 1,
    settingsGlowLevel: 0.38,
    musicBeatSync: true,
    highFrequencyMode: false,
    cameraVoiceShortcutKey: DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
    quickActionShortcuts: { ...DEFAULT_QUICK_ACTION_SHORTCUTS },
    shellStyle: 'notch',
    floatingDockVisibility: 'hover',
    miniNotchIdleMode: 'auto',
    hiddenCarouselModules: [...DEFAULT_HIDDEN_CAROUSEL_MODULES],
  };
}

export function loadInitialEngine(): GlowEngineMode {
  try {
    const raw = localStorage.getItem(STORAGE_ENGINE_KEY) as GlowEngineMode | null;
    if (raw === 'webgl' || raw === 'canvas' || raw === 'css') return raw;
  } catch {
    // ignore
  }
  return 'webgl';
}

export function loadInitialWallpaperStudio(): {
  presetId: WallpaperPresetId;
  dimmingPct: number;
  notchOpacityPct: number;
  harmonyMode: WallpaperHarmonyMode;
  customWallpaper: CustomWallpaperData | null;
  source: WallpaperPrefsSource | null;
  auroraPreset: AuroraPresetId;
  customAuroraHex: string;
} {
  let presetId: WallpaperPresetId = 'crimson';
  let dimmingPct = 14;
  let notchOpacityPct = 100;
  let harmonyMode: WallpaperHarmonyMode = 'adaptive';
  let customWallpaper: CustomWallpaperData | null = null;
  let source: WallpaperPrefsSource | null = null;
  let auroraPreset: AuroraPresetId = 'iridescent';
  let customAuroraHex = '#E879F9';

  try {
    const rawCustom = localStorage.getItem(STORAGE_CUSTOM_WALLPAPER_KEY);
    if (rawCustom) {
      const parsed = JSON.parse(rawCustom);
      if (parsed && typeof parsed.url === 'string' && typeof parsed.name === 'string') {
        customWallpaper = {
          url: parsed.url,
          name: parsed.name,
          width: typeof parsed.width === 'number' ? parsed.width : 0,
          height: typeof parsed.height === 'number' ? parsed.height : 0,
          sizeBytes: typeof parsed.sizeBytes === 'number' ? parsed.sizeBytes : 0,
          isObjectUrl: false,
        };
      }
    }
  } catch {
    // ignore storage errors
  }

  try {
    const raw = localStorage.getItem(STORAGE_WALLPAPER_PREFS_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (
        parsed?.presetId === 'crimson' ||
        parsed?.presetId === 'vice' ||
        parsed?.presetId === 'daylight' ||
        parsed?.presetId === 'graphite' ||
        (parsed?.presetId === 'custom' && customWallpaper)
      ) {
        presetId = parsed.presetId;
      }
      if (typeof parsed?.dimmingPct === 'number') {
        dimmingPct = clampWallpaperDimming(parsed.dimmingPct);
      }
      if (typeof parsed?.notchOpacityPct === 'number') {
        notchOpacityPct = clampNotchOpacity(parsed.notchOpacityPct);
      }
      if (
        parsed?.harmonyMode === 'adaptive' ||
        parsed?.harmonyMode === 'neutral' ||
        parsed?.harmonyMode === 'manual'
      ) {
        harmonyMode = parsed.harmonyMode;
      }
      if (
        parsed?.source === 'windows' ||
        parsed?.source === 'preset' ||
        parsed?.source === 'custom_file'
      ) {
        source = parsed.source;
      } else if (parsed?.presetId) {
        source = parsed.presetId === 'custom' && customWallpaper ? 'custom_file' : 'preset';
      }
      auroraPreset = normalizeAuroraPresetId(parsed?.auroraPreset);
      customAuroraHex = normalizeHexColor(parsed?.customAuroraHex, '#E879F9');
    }
  } catch {
    // ignore storage errors
  }

  return {
    presetId,
    dimmingPct,
    notchOpacityPct,
    harmonyMode,
    customWallpaper,
    source,
    auroraPreset,
    customAuroraHex,
  };
}
