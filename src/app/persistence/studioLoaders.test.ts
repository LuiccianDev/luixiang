import { describe, expect, it } from 'vitest';
import {
  loadInitialEngine,
  loadInitialEyeConfig,
  loadInitialSideNotch,
  loadInitialSpringParams,
  loadInitialWallpaperStudio,
} from './studioLoaders';
import {
  STORAGE_CUSTOM_WALLPAPER_KEY,
  STORAGE_ENGINE_KEY,
  STORAGE_EYE_CONFIG_KEY,
  STORAGE_SIDE_NOTCH_KEY,
  STORAGE_SPRING_PARAMS_KEY,
  STORAGE_WALLPAPER_PREFS_KEY,
} from './storageKeys';
import { DEFAULT_NOTCH_EYE_CONFIG } from '../../engine/eyes';
import { DEFAULT_SPRING_PARAMS } from '../../engine/glow';

describe('studioLoaders', () => {
  it('returns defaults when localStorage is empty', () => {
    expect(loadInitialSpringParams()).toEqual(DEFAULT_SPRING_PARAMS);
    expect(loadInitialEyeConfig()).toEqual(DEFAULT_NOTCH_EYE_CONFIG);
    expect(loadInitialEngine()).toBe('webgl');

    const side = loadInitialSideNotch();
    expect(side.enabled).toBe(true);
    expect(side.edge).toBe('right');
    expect(side.mode).toBe('hud');
    expect(side.focusMode).toBe('work');
    expect(side.shellStyle).toBe('notch');
    expect(side.floatingDockVisibility).toBe('hover');
    expect(side.miniNotchIdleMode).toBe('auto');

    const wallpaper = loadInitialWallpaperStudio();
    expect(wallpaper).toEqual({
      presetId: 'crimson',
      dimmingPct: 14,
      notchOpacityPct: 100,
      harmonyMode: 'adaptive',
      customWallpaper: null,
      source: null,
      auroraPreset: 'iridescent',
      customAuroraHex: '#E879F9',
    });
  });

  it('normalizes persisted spring params and recovers from invalid JSON', () => {
    localStorage.setItem(
      STORAGE_SPRING_PARAMS_KEY,
      JSON.stringify({
        stiffness: 9999,
        damping: -5,
        intensity: 1.5,
        refraction: 0.4,
        chromaticIntensity: 0.8,
      })
    );
    const loaded = loadInitialSpringParams();
    expect(loaded.stiffness).toBe(420);
    expect(loaded.damping).toBe(4);
    expect(loaded.refraction).toBe(0.4);

    localStorage.setItem(STORAGE_SPRING_PARAMS_KEY, '{broken json');
    expect(loadInitialSpringParams()).toEqual(DEFAULT_SPRING_PARAMS);
  });

  it('loads and normalizes eye config and engine mode safely', () => {
    localStorage.setItem(
      STORAGE_EYE_CONFIG_KEY,
      JSON.stringify({ enabled: false, mood: 'curious', sizeScale: 1.1 })
    );
    const eye = loadInitialEyeConfig();
    expect(eye.enabled).toBe(false);

    localStorage.setItem(STORAGE_EYE_CONFIG_KEY, 'not-json');
    expect(loadInitialEyeConfig()).toEqual(DEFAULT_NOTCH_EYE_CONFIG);

    localStorage.setItem(STORAGE_ENGINE_KEY, 'canvas');
    expect(loadInitialEngine()).toBe('canvas');

    localStorage.setItem(STORAGE_ENGINE_KEY, 'invalid-engine');
    expect(loadInitialEngine()).toBe('webgl');
  });

  it('loads side notch preferences with clamping, validation, and dockHoverDefaultV2 migration', () => {
    localStorage.setItem(
      STORAGE_SIDE_NOTCH_KEY,
      JSON.stringify({
        enabled: false,
        edge: 'left',
        mode: 'focus',
        focusMode: 'sleep',
        settingsGlowLevel: 5,
        musicBeatSync: false,
        highFrequencyMode: true,
        shellStyle: 'island',
        floatingDockVisibility: 'always',
        dockHoverDefaultV2: true,
        miniNotchIdleMode: 'ambient_eyes',
        hiddenCarouselModules: ['home', 'camera'],
      })
    );
    const side = loadInitialSideNotch();
    expect(side.enabled).toBe(false);
    expect(side.edge).toBe('left');
    expect(side.mode).toBe('focus');
    expect(side.focusMode).toBe('sleep');
    expect(side.settingsGlowLevel).toBe(1);
    expect(side.musicBeatSync).toBe(false);
    expect(side.highFrequencyMode).toBe(true);
    expect(side.shellStyle).toBe('island');
    expect(side.floatingDockVisibility).toBe('always');
    expect(side.miniNotchIdleMode).toBe('ambient_eyes');
    expect(side.hiddenCarouselModules).not.toContain('home');
    expect(side.hiddenCarouselModules).toContain('camera');

    // Legacy payloads without dockHoverDefaultV2 fall back to hover visibility
    localStorage.setItem(
      STORAGE_SIDE_NOTCH_KEY,
      JSON.stringify({ floatingDockVisibility: 'always' })
    );
    expect(loadInitialSideNotch().floatingDockVisibility).toBe('hover');
  });

  it('loads custom wallpaper studio prefs and clamps dimming and notch opacity', () => {
    localStorage.setItem(
      STORAGE_CUSTOM_WALLPAPER_KEY,
      JSON.stringify({
        url: 'data:image/png;base64,AAAA',
        name: 'custom.png',
        width: 1920,
        height: 1080,
        sizeBytes: 2048,
      })
    );
    localStorage.setItem(
      STORAGE_WALLPAPER_PREFS_KEY,
      JSON.stringify({
        presetId: 'custom',
        dimmingPct: 999,
        notchOpacityPct: -10,
        harmonyMode: 'manual',
        auroraPreset: 'custom',
        customAuroraHex: '#38bdf8',
      })
    );

    const studio = loadInitialWallpaperStudio();
    expect(studio.presetId).toBe('custom');
    expect(studio.source).toBe('custom_file');
    expect(studio.customWallpaper?.name).toBe('custom.png');
    expect(studio.customWallpaper?.isObjectUrl).toBe(false);
    expect(studio.harmonyMode).toBe('manual');
    expect(studio.dimmingPct).toBeLessThanOrEqual(70);
    expect(studio.notchOpacityPct).toBeGreaterThanOrEqual(45);
    expect(studio.customAuroraHex.toUpperCase()).toBe('#38BDF8');

    // Without custom wallpaper, presetId 'custom' falls back to 'crimson'
    localStorage.removeItem(STORAGE_CUSTOM_WALLPAPER_KEY);
    const fallback = loadInitialWallpaperStudio();
    expect(fallback.presetId).toBe('crimson');
    expect(fallback.customWallpaper).toBeNull();
  });
});
