// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest';
import {
  applyOptimisticSettingsAction,
  decodeBridgePayloadToFile,
  encodeFileToBridgePayload,
  normalizeSettingsTabId,
  parseSettingsWindowParams,
  type SettingsSnapshotPayload,
} from './settingsBridge';
import { DEFAULT_NOTCH_EYE_CONFIG } from './eyes';
import { DEFAULT_SPRING_PARAMS } from './glow';
import { createDefaultAndroidBridgeConfig, createDefaultMcpServerConfig } from './connections';

function createMockSnapshot(): SettingsSnapshotPayload {
  return {
    settingsGlowLevel: 0.38,
    notchSurfaceOpacity: 100,
    effectiveNotchOpacity: 100,
    wallpaperDimming: 14,
    sideVolume: 64,
    sideBrightness: 78,
    spring: { ...DEFAULT_SPRING_PARAMS },
    dictationAudioTuning: {
      inputGain: 1,
      silenceThreshold: 0.02,
      autoStopSilenceMs: 1800,
      noiseFloorDbfs: -48,
      profile: 'balanced',
    },
    audioInputDsp: {
      noiseSuppression: true,
      echoCancellation: true,
      autoGainControl: true,
    },
    eyeConfig: {
      ...DEFAULT_NOTCH_EYE_CONFIG,
      gestures: { ...DEFAULT_NOTCH_EYE_CONFIG.gestures },
    },
    sfxConfig: {
      enabled: true,
      volume: 0.7,
      preset: 'glass_marimba',
      respectSilentFocus: true,
      categories: {
        navigation: true,
        actions: true,
        dictation: true,
        alerts: true,
        media: true,
      },
    },
    musicBeatSync: true,
    highFrequencyMode: false,
    showGrid: false,
    sideEnabled: true,
    shellStyle: 'notch',
    floatingDockVisibility: 'hover',
    forceDock: false,
    miniNotchIdleMode: 'auto',
    sideEdge: 'right',
    sideMode: 'hud',
    sideFocusMode: 'work',
    engineMode: 'webgl',
    auroraPreset: 'iridescent',
    wallpaperHarmonyMode: 'adaptive',
    backdrop: 'wallpaper',
    wallpaperPresetId: 'crimson',
    notchScale: 1,
    dictAgentMode: 'Agent (auto)',
    dictationAutoInject: true,
    dictationKeepClipboardBackup: true,
    dictationPlacement: 'top',
    sideDictationScale: 1,
    stayAwake: false,
    forceHover: false,
    isPlaying: false,
    micActive: false,
    activeMonitorId: 'monitor-1',
    hiddenCarouselModules: ['camera'],
    androidBridge: createDefaultAndroidBridgeConfig(),
    mcpConfig: createDefaultMcpServerConfig(),
    faceIdHelloConfig: {
      protectClipboard: false,
      confirmCriticalActions: true,
      autoLockMinutes: 5,
    },
    faceIdHelloEnabled: false,
    vaultRequireWindowsHello: true,
    askAiProfile: 'balanced',
    language: 'es',
    hasCustomWallpaper: false,
  } as unknown as SettingsSnapshotPayload;
}

describe('settingsBridge', () => {
  it('normalizes legacy tab aliases and parses standalone window params', () => {
    expect(normalizeSettingsTabId('plugins')).toBe('general');
    expect(normalizeSettingsTabId('wallpaper')).toBe('appearance');
    expect(normalizeSettingsTabId('ring')).toBe('shortcuts');
    expect(normalizeSettingsTabId('sfx')).toBe('audio');
    expect(normalizeSettingsTabId('unknown_tab')).toBe('general');
    expect(normalizeSettingsTabId(null)).toBe('general');

    expect(parseSettingsWindowParams('?window=settings&tab=glow&calibrate=1&hidden=1')).toEqual({
      isStandalone: true,
      initialTab: 'appearance',
      triggerCalibration: true,
      startHidden: true,
    });
  });

  it('applies optimistic actions across sliders, toggles, carousel visibility, and nested configs', () => {
    const base = createMockSnapshot();

    const withOpacity = applyOptimisticSettingsAction(base, {
      type: 'changeNotchSurfaceOpacity',
      value: 82,
    });
    expect(withOpacity.notchSurfaceOpacity).toBe(82);
    expect(withOpacity.effectiveNotchOpacity).toBe(82);

    const toggledDock = applyOptimisticSettingsAction(base, { type: 'toggleDock' });
    expect(toggledDock.floatingDockVisibility).toBe('always');
    expect(toggledDock.forceDock).toBe(true);

    const auroraManual = applyOptimisticSettingsAction(base, {
      type: 'selectAuroraPreset',
      preset: 'ice',
    });
    expect(auroraManual.auroraPreset).toBe('ice');
    expect(auroraManual.wallpaperHarmonyMode).toBe('manual');

    // Home module cannot be hidden
    expect(
      applyOptimisticSettingsAction(base, { type: 'toggleCarouselModule', id: 'home' })
    ).toBe(base);

    // Camera is hidden initially -> toggling removes it from hiddenCarouselModules
    const unhiddenCam = applyOptimisticSettingsAction(base, {
      type: 'toggleCarouselModule',
      id: 'camera',
    });
    expect(unhiddenCam.hiddenCarouselModules).not.toContain('camera');

    const resetSpring = applyOptimisticSettingsAction(
      { ...base, spring: { ...base.spring, stiffness: 300 } },
      { type: 'resetSpring' }
    );
    expect(resetSpring.spring.stiffness).toBe(180);

    const toggledGesture = applyOptimisticSettingsAction(base, {
      type: 'toggleEyeGesture',
      gesture: 'wink',
    });
    expect(toggledGesture.eyeConfig.gestures.wink).toBe(!base.eyeConfig.gestures.wink);

    const toggledCap = applyOptimisticSettingsAction(base, {
      type: 'toggleAndroidCapability',
      id: 'media_lyrics',
    });
    expect(toggledCap.androidBridge.capabilities.media_lyrics).toBe(
      !base.androidBridge.capabilities.media_lyrics
    );
  });

  it('encodes a File to a data URL bridge payload and decodes it back to a File', async () => {
    const sample = new File(['hello-luixiang'], 'clip.txt', { type: 'text/plain' });
    const encoded = await encodeFileToBridgePayload(sample);
    expect(encoded.name).toBe('clip.txt');
    expect(encoded.type).toBe('text/plain');
    expect(encoded.dataUrl.startsWith('data:text/plain;base64,')).toBe(true);

    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(
      new Response(new Blob(['hello-luixiang'], { type: 'text/plain' }))
    );

    const decoded = await decodeBridgePayloadToFile(encoded);
    expect(fetchSpy).toHaveBeenCalledWith(encoded.dataUrl);
    expect(decoded.name).toBe('clip.txt');
    expect(decoded.type).toBe('text/plain');
  });
});
