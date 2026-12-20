import type { AuroraPresetId, BackdropMode, RgbTuple, ViewId } from '../config/types';
import { translate, type AppLanguage } from '../i18n';
import { deriveHarmonicPalette, hexToRgb, hslToRgb, rgbToHex, rgbToHsl } from './color';

export type WallpaperPresetId = 'crimson' | 'vice' | 'daylight' | 'graphite' | 'custom';
export type WallpaperHarmonyMode = 'adaptive' | 'neutral' | 'manual';
export type WallpaperContrastTier = 'dark' | 'balanced' | 'bright';
export type HarmonicPaletteSource = 'music' | 'wallpaper' | 'neutral' | 'aurora';

export interface HarmonicPaletteResolutionInput {
  collapsedMiniMode: 'ambient_eyes' | 'media_clock' | null;
  view: ViewId;
  backdrop: BackdropMode;
  wallpaperHarmonyMode: WallpaperHarmonyMode;
  wallpaperAdaptiveProfile: WallpaperAdaptiveProfile;
  isPlaying: boolean;
  musicEmpty: boolean;
  musicBeatSync: boolean;
  trackPaletteHex: string[];
  auroraPreset: AuroraPresetId;
  customAuroraHex: string;
  themePaletteHex: [string, string, string, string, string];
  auroraPresetsHex: Record<
    Exclude<AuroraPresetId, 'theme' | 'custom'>,
    [string, string, string, string, string]
  >;
}

export interface HarmonicPaletteResolutionResult {
  targetPalette: [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple];
  settingsPalette: [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple];
  activeHarmonyHex: [string, string, string, string, string];
  paletteSource: HarmonicPaletteSource;
}

export interface WallpaperPreset {
  id: Exclude<WallpaperPresetId, 'custom'>;
  name: string;
  scenarioLabel: string;
  resolutionHint: string;
  kind: 'image' | 'gradient';
  imageUrl?: string;
  gradientCss?: string;
  previewCss: string;
}

export interface CustomWallpaperData {
  url: string;
  name: string;
  width: number;
  height: number;
  sizeBytes: number;
  isObjectUrl?: boolean;
}

export interface WallpaperValidationResult {
  valid: boolean;
  error?: string;
}

export interface WallpaperColorSample {
  dominantRgb: RgbTuple;
  secondaryRgb: RgbTuple;
  rawTopLuminance: number;
  source: 'sampled' | 'preset';
}

export interface WallpaperAdaptiveProfile {
  paletteHex: [string, string, string, string, string];
  paletteRgb: [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple];
  accentHex: string;
  accentRgb: RgbTuple;
  topLuminance: number;
  contrastTier: WallpaperContrastTier;
  contrastLabel: string;
  source: 'sampled' | 'preset';
}

export interface NotchSurfaceStyleSpec {
  opacityPct: number;
  effectiveOpacityPct: number;
  backgroundColor: string;
  earFill: string;
  blurPx: number;
  saturatePct: number;
  borderColor: string;
  contrastCompensationApplied: boolean;
  accentTintActive: boolean;
}

export const MAX_WALLPAPER_BYTES = 25 * 1024 * 1024; // 25 MB for true 4K/8K images

export const NEUTRAL_PEARL_PALETTE: [string, string, string, string, string] = [
  '#CBD5E1',
  '#E2E8F0',
  '#F8FAFC',
  '#E2E8F0',
  '#CBD5E1',
];

const ALLOWED_IMAGE_MIME = new Set([
  'image/png',
  'image/jpeg',
  'image/jpg',
  'image/webp',
  'image/avif',
  'image/gif',
]);

const ALLOWED_IMAGE_EXT = /\.(png|jpe?g|webp|avif|gif)$/i;

export const WALLPAPER_PRESETS: ReadonlyArray<WallpaperPreset> = [
  {
    id: 'crimson',
    name: 'Crimson Studio',
    scenarioLabel: 'Alto contraste',
    resolutionHint: '4K HD',
    kind: 'gradient',
    gradientCss:
      'radial-gradient(ellipse 85% 65% at 22% 14%, #d43e76 0%, #6d1c3d 48%, #160912 100%), linear-gradient(135deg, #2a0d1d 0%, #0f070c 58%, #07050a 100%)',
    previewCss:
      'linear-gradient(135deg, #d43e76 0%, #6d1c3d 52%, #160912 100%)',
  },
  {
    id: 'vice',
    name: 'Sunset Coast',
    scenarioLabel: 'Vibrante',
    resolutionHint: '4K HD',
    kind: 'gradient',
    gradientCss:
      'radial-gradient(ellipse 90% 68% at 78% 16%, #f6987c 0%, #ea6c9c 44%, #3c1f4f 84%, #140b24 100%), linear-gradient(160deg, #ea6c9c 0%, #5b2a66 56%, #140b24 100%)',
    previewCss:
      'linear-gradient(135deg, #f6987c 0%, #ea6c9c 50%, #3c1f4f 100%)',
  },
  {
    id: 'daylight',
    name: 'Día Luminoso',
    scenarioLabel: 'Fondo claro',
    resolutionHint: 'High-Key',
    kind: 'gradient',
    gradientCss:
      'radial-gradient(ellipse 90% 70% at 18% 12%, #ffffff 0%, #e4edf8 46%, #c6d7ee 100%), linear-gradient(135deg, #f8fafc 0%, #dbeafe 55%, #e2e8f0 100%)',
    previewCss:
      'linear-gradient(135deg, #ffffff 0%, #dbeafe 52%, #bfdbfe 100%)',
  },
  {
    id: 'graphite',
    name: 'Grafito Nocturno',
    scenarioLabel: 'Bajo contraste',
    resolutionHint: 'Low-Key',
    kind: 'gradient',
    gradientCss:
      'radial-gradient(ellipse 80% 60% at 50% 0%, #232838 0%, #11141c 56%, #07080c 100%)',
    previewCss:
      'linear-gradient(135deg, #272d3d 0%, #11141c 55%, #07080c 100%)',
  },
];

export function validateWallpaperFile(
  file: {
    name: string;
    type: string;
    size: number;
  },
  language: AppLanguage = 'es'
): WallpaperValidationResult {
  const mime = (file.type || '').toLowerCase();
  const hasValidMime = mime !== '' && ALLOWED_IMAGE_MIME.has(mime);
  const hasValidExt = ALLOWED_IMAGE_EXT.test(file.name || '');

  if (!hasValidMime && !hasValidExt) {
    return {
      valid: false,
      error: translate(language, 'wallpaper.err.format'),
    };
  }

  if (!Number.isFinite(file.size) || file.size <= 0) {
    return {
      valid: false,
      error: translate(language, 'wallpaper.err.empty'),
    };
  }

  if (file.size > MAX_WALLPAPER_BYTES) {
    return {
      valid: false,
      error: translate(language, 'wallpaper.err.sizeLimit'),
    };
  }

  return { valid: true };
}

export function clampWallpaperDimming(dimmingPct: number): number {
  if (!Number.isFinite(dimmingPct)) return 14;
  return Math.max(0, Math.min(65, Math.round(dimmingPct)));
}

export function clampNotchOpacity(opacityPct: number): number {
  if (!Number.isFinite(opacityPct)) return 100;
  return Math.max(60, Math.min(100, Math.round(opacityPct)));
}

export function formatResolutionLabel(width?: number, height?: number): string {
  if (
    typeof width !== 'number' ||
    typeof height !== 'number' ||
    !Number.isFinite(width) ||
    !Number.isFinite(height) ||
    width <= 0 ||
    height <= 0
  ) {
    return 'Alta resolución';
  }
  const w = Math.round(width);
  const h = Math.round(height);
  const tier =
    w >= 3800 || h >= 2100
      ? ' · 4K'
      : w >= 2500 || h >= 1400
        ? ' · QHD'
        : w >= 1900 || h >= 1050
          ? ' · FHD'
          : '';
  return `${w} × ${h}${tier}`;
}

export function computeRelativeLuminance([r, g, b]: RgbTuple): number {
  const rn = Math.max(0, Math.min(1, r / 255));
  const gn = Math.max(0, Math.min(1, g / 255));
  const bn = Math.max(0, Math.min(1, b / 255));
  return Number((0.2126 * rn + 0.7152 * gn + 0.0722 * bn).toFixed(4));
}

export function applyDimmingToLuminance(rawLuminance: number, dimmingPct: number): number {
  const safeRaw = Number.isFinite(rawLuminance) ? Math.max(0, Math.min(1, rawLuminance)) : 0.2;
  const dim = clampWallpaperDimming(dimmingPct) / 100;
  const topScrim = Math.min(0.75, dim + 0.04);
  return Number(Math.max(0, Math.min(1, safeRaw * (1 - topScrim))).toFixed(4));
}

export function classifyContrastTier(effectiveLuminance: number): WallpaperContrastTier {
  if (effectiveLuminance >= 0.56) return 'bright';
  if (effectiveLuminance >= 0.24) return 'balanced';
  return 'dark';
}

export function getPresetFallbackSample(presetId: WallpaperPresetId): WallpaperColorSample {
  switch (presetId) {
    case 'crimson':
      return {
        dominantRgb: [212, 62, 118],
        secondaryRgb: [236, 118, 162],
        rawTopLuminance: 0.16,
        source: 'preset',
      };
    case 'vice':
      return {
        dominantRgb: [234, 108, 156],
        secondaryRgb: [246, 152, 124],
        rawTopLuminance: 0.34,
        source: 'preset',
      };
    case 'daylight':
      return {
        dominantRgb: [148, 184, 232],
        secondaryRgb: [212, 226, 244],
        rawTopLuminance: 0.86,
        source: 'preset',
      };
    case 'graphite':
      return {
        dominantRgb: [132, 148, 180],
        secondaryRgb: [176, 188, 212],
        rawTopLuminance: 0.11,
        source: 'preset',
      };
    default:
      return {
        dominantRgb: [186, 198, 220],
        secondaryRgb: [148, 163, 184],
        rawTopLuminance: 0.26,
        source: 'preset',
      };
  }
}

/**
 * Pure top-zone pixel analyzer: samples the center-top band behind the anchored notch
 * (center 60% horizontally, top 30% vertically) to extract real dominant + secondary colors
 * and relative luminance in < 2ms without external dependencies.
 */
export function extractTopZoneSampleFromPixels(
  rgba: Uint8ClampedArray | number[],
  width: number,
  height: number
): WallpaperColorSample {
  const safeW = Math.max(1, Math.floor(width));
  const safeH = Math.max(1, Math.floor(height));

  const xStart = Math.floor(safeW * 0.2);
  const xEnd = Math.max(xStart + 1, Math.ceil(safeW * 0.8));
  const yStart = 0;
  const yEnd = Math.max(1, Math.ceil(safeH * 0.3));

  const buckets = Array.from({ length: 12 }, () => ({
    weight: 0,
    rSum: 0,
    gSum: 0,
    bSum: 0,
  }));

  let totalWeight = 0;
  let lumSum = 0;
  let avgR = 0;
  let avgG = 0;
  let avgB = 0;

  const centerX = (xStart + xEnd - 1) * 0.5;
  const halfSpanX = Math.max(1, (xEnd - xStart) * 0.5);

  for (let y = yStart; y < yEnd; y++) {
    const topBias = 1.15 - (y / Math.max(1, yEnd)) * 0.3;
    for (let x = xStart; x < xEnd; x++) {
      const idx = (y * safeW + x) * 4;
      if (idx + 2 >= rgba.length) continue;

      const alpha = idx + 3 < rgba.length ? rgba[idx + 3] / 255 : 1;
      if (alpha < 0.08) continue;

      const r = rgba[idx];
      const g = rgba[idx + 1];
      const b = rgba[idx + 2];

      const centerBias = 1.0 - (Math.abs(x - centerX) / halfSpanX) * 0.32;
      const spatialW = topBias * centerBias * alpha;

      const lum = computeRelativeLuminance([r, g, b]);
      lumSum += lum * spatialW;
      avgR += r * spatialW;
      avgG += g * spatialW;
      avgB += b * spatialW;
      totalWeight += spatialW;

      const [h, s, l] = rgbToHsl(r, g, b);
      // Ignore near-black shadows (l < 0.14) and blown-out highlights (l > 0.90) so compression noise never invents false hues
      if (s >= 0.16 && l >= 0.14 && l <= 0.9) {
        const lightnessBell = 1 - Math.abs(l - 0.52) * 0.85;
        const chromaWeight =
          spatialW * (0.2 + Math.pow(s, 1.4) * 1.75) * Math.max(0.2, lightnessBell);
        const bin = Math.floor((((h % 360) + 360) % 360) / 30) % 12;
        buckets[bin].weight += chromaWeight;
        buckets[bin].rSum += r * chromaWeight;
        buckets[bin].gSum += g * chromaWeight;
        buckets[bin].bSum += b * chromaWeight;
      }
    }
  }

  if (totalWeight <= 0) {
    return getPresetFallbackSample('custom');
  }

  const rawTopLuminance = Number((lumSum / totalWeight).toFixed(4));
  const meanRgb: RgbTuple = [
    Math.round(avgR / totalWeight),
    Math.round(avgG / totalWeight),
    Math.round(avgB / totalWeight),
  ];

  // Rank hue buckets by weighted chromatic presence
  const ranked = buckets
    .map((b, idx) => ({ ...b, idx }))
    .filter((b) => b.weight > 0)
    .sort((a, b) => b.weight - a.weight);

  if (ranked.length === 0 || ranked[0].weight < totalWeight * 0.06) {
    // Low-chroma / monochrome / graphite / bright-white wallpaper
    const [mh, ms, ml] = rgbToHsl(meanRgb[0], meanRgb[1], meanRgb[2]);
    const secondary = hslToRgb(
      mh + 10,
      Math.min(0.22, ms + 0.04),
      Math.min(0.82, Math.max(0.45, ml + 0.1))
    );
    return {
      dominantRgb: meanRgb,
      secondaryRgb: secondary,
      rawTopLuminance,
      source: 'sampled',
    };
  }

  const primaryBin = ranked[0];
  const dominantRgb: RgbTuple = [
    Math.round(primaryBin.rSum / primaryBin.weight),
    Math.round(primaryBin.gSum / primaryBin.weight),
    Math.round(primaryBin.bSum / primaryBin.weight),
  ];

  // Only accept an analogous secondary hue bin (within 1-2 sectors / 30°-60°) when strongly present;
  // never pick distant opposite hues from minor background artifacts.
  const analogousBin = ranked.find((candidate) => {
    const dist = Math.min(
      Math.abs(candidate.idx - primaryBin.idx),
      12 - Math.abs(candidate.idx - primaryBin.idx)
    );
    return dist >= 1 && dist <= 2 && candidate.weight >= primaryBin.weight * 0.28;
  });

  let secondaryRgb: RgbTuple;
  if (analogousBin) {
    secondaryRgb = [
      Math.round(analogousBin.rSum / analogousBin.weight),
      Math.round(analogousBin.gSum / analogousBin.weight),
      Math.round(analogousBin.bSum / analogousBin.weight),
    ];
  } else {
    const [dh, ds, dl] = rgbToHsl(dominantRgb[0], dominantRgb[1], dominantRgb[2]);
    secondaryRgb = hslToRgb(
      dh + 12,
      Math.max(0.26, ds * 0.9),
      Math.min(0.7, Math.max(0.46, dl + 0.07))
    );
  }

  return {
    dominantRgb,
    secondaryRgb,
    rawTopLuminance,
    source: 'sampled',
  };
}

/**
 * Calibrates a raw wallpaper color sample into a velvety, anti-neon 5-lobe RGB palette
 * and contrast tier suitable for the WebGL Living Glow & notch rim surfaces.
 */
export function buildWallpaperAdaptiveProfile(
  sample: WallpaperColorSample,
  dimmingPct: number
): WallpaperAdaptiveProfile {
  const topLuminance = applyDimmingToLuminance(sample.rawTopLuminance, dimmingPct);
  const contrastTier = classifyContrastTier(topLuminance);
  const contrastLabel =
    contrastTier === 'bright'
      ? 'Fondo luminoso'
      : contrastTier === 'balanced'
        ? 'Contraste medio'
        : 'Escena oscura';

  const [dh, ds, dl] = rgbToHsl(
    sample.dominantRgb[0],
    sample.dominantRgb[1],
    sample.dominantRgb[2]
  );
  const [sh, ss] = rgbToHsl(
    sample.secondaryRgb[0],
    sample.secondaryRgb[1],
    sample.secondaryRgb[2]
  );

  const isNearNeutral = ds < 0.15;
  let paletteRgb: [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple];
  let accentRgb: RgbTuple;

  if (isNearNeutral) {
    // Refined achromatic pearl/slate harmony matching warm or cool neutral wallpapers
    const baseSat = Math.min(0.15, ds * 0.85);
    const baseLig = contrastTier === 'bright' ? 0.72 : 0.62;
    paletteRgb = [
      hslToRgb(dh - 8, baseSat, baseLig - 0.06),
      hslToRgb(dh, baseSat, baseLig + 0.04),
      hslToRgb(dh + 4, baseSat * 0.7, baseLig + 0.1),
      hslToRgb(dh + 8, baseSat, baseLig + 0.02),
      hslToRgb(dh - 4, baseSat, baseLig - 0.04),
    ];
    accentRgb = hslToRgb(dh, Math.min(0.16, ds), 0.7);
  } else {
    // Faithful analogous chroma: proportional to the wallpaper's real saturation without artificial neon boost
    const satMain = Math.max(0.26, Math.min(0.76, ds * 1.04));
    const satSec = Math.max(0.24, Math.min(0.72, ss > 0.15 ? ss * 0.98 : satMain * 0.92));
    const ligMain =
      contrastTier === 'bright'
        ? Math.max(0.54, Math.min(0.68, dl))
        : Math.max(0.46, Math.min(0.62, dl < 0.34 ? 0.5 : dl));
    const ligHighlight = Math.min(0.7, ligMain + 0.08);

    // Clamp secondary hue spread to a cohesive ±24° analogous window around the dominant hue
    const rawDeltaHue = ((sh - dh + 540) % 360) - 180;
    const clampedDeltaHue = Math.max(-24, Math.min(24, rawDeltaHue));
    const secHue = dh + clampedDeltaHue;
    const midHue = dh + clampedDeltaHue * 0.5;

    paletteRgb = [
      hslToRgb(dh - 10, satMain * 0.92, Math.max(0.4, ligMain - 0.05)),
      hslToRgb(dh, satMain, ligMain),
      hslToRgb(midHue, Math.min(0.74, (satMain + satSec) * 0.5), ligHighlight),
      hslToRgb(secHue, satSec, Math.min(0.68, ligMain + 0.02)),
      hslToRgb(dh + 10, satMain * 0.9, Math.max(0.42, ligMain - 0.02)),
    ];
    accentRgb = hslToRgb(
      dh,
      Math.min(0.72, satMain),
      Math.max(0.52, Math.min(0.66, ligMain + 0.04))
    );
  }

  const paletteHex: [string, string, string, string, string] = [
    rgbToHex(paletteRgb[0]),
    rgbToHex(paletteRgb[1]),
    rgbToHex(paletteRgb[2]),
    rgbToHex(paletteRgb[3]),
    rgbToHex(paletteRgb[4]),
  ];

  return {
    paletteHex,
    paletteRgb,
    accentHex: rgbToHex(accentRgb),
    accentRgb,
    topLuminance,
    contrastTier,
    contrastLabel,
    source: sample.source,
  };
}

function normalizeFiveTupleRgb(
  list: RgbTuple[]
): [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple] {
  const fallback: RgbTuple = list[0] ?? [148, 163, 184];
  return [
    list[0] ?? fallback,
    list[1] ?? fallback,
    list[2] ?? fallback,
    list[3] ?? fallback,
    list[4] ?? fallback,
  ];
}

/**
 * Unified harmonic palette resolver for both the Top/Mini Notch and Settings ambient canvas.
 * Ensures that when Wallpaper Harmony is active ('adaptive' or 'neutral') and music is at rest,
 * ALL notch views and the Settings window stay in true chromatic harmony with the background
 * instead of falling back to unharmonious default presets.
 */
export function resolveHarmonicNotchPalette(
  input: HarmonicPaletteResolutionInput
): HarmonicPaletteResolutionResult {
  let restingPalette: [RgbTuple, RgbTuple, RgbTuple, RgbTuple, RgbTuple];
  let restingSource: HarmonicPaletteSource;
  let activeHarmonyHex: [string, string, string, string, string];

  if (input.wallpaperHarmonyMode === 'neutral') {
    restingPalette = normalizeFiveTupleRgb(NEUTRAL_PEARL_PALETTE.map(hexToRgb));
    restingSource = 'neutral';
    activeHarmonyHex = [...NEUTRAL_PEARL_PALETTE];
  } else if (input.wallpaperHarmonyMode === 'adaptive') {
    restingPalette = input.wallpaperAdaptiveProfile.paletteRgb;
    restingSource = 'wallpaper';
    activeHarmonyHex = [...input.wallpaperAdaptiveProfile.paletteHex];
  } else {
    // Manual Aurora preset mode
    let manualRgb: RgbTuple[];
    if (input.auroraPreset === 'custom') {
      manualRgb = deriveHarmonicPalette(input.customAuroraHex);
    } else if (input.auroraPreset === 'theme') {
      manualRgb = input.themePaletteHex.map(hexToRgb);
    } else {
      manualRgb = input.auroraPresetsHex[input.auroraPreset].map(hexToRgb);
    }
    restingPalette = normalizeFiveTupleRgb(manualRgb);
    restingSource = 'aurora';
    activeHarmonyHex = [
      rgbToHex(restingPalette[0]),
      rgbToHex(restingPalette[1]),
      rgbToHex(restingPalette[2]),
      rgbToHex(restingPalette[3]),
      rgbToHex(restingPalette[4]),
    ];
  }

  const activePlayback = input.isPlaying && !input.musicEmpty;
  const trackPaletteRgb = normalizeFiveTupleRgb(input.trackPaletteHex.map(hexToRgb));

  const isActiveMusicView =
    activePlayback &&
    (input.collapsedMiniMode === 'media_clock' ||
      input.view === 'music' ||
      input.view === 'lyrics' ||
      input.view === 'pill' ||
      (input.view === 'home' && input.musicBeatSync));

  const targetPalette = isActiveMusicView ? trackPaletteRgb : restingPalette;
  const paletteSource: HarmonicPaletteSource = isActiveMusicView ? 'music' : restingSource;
  const settingsPalette =
    activePlayback && input.musicBeatSync ? trackPaletteRgb : restingPalette;

  return {
    targetPalette,
    settingsPalette,
    activeHarmonyHex,
    paletteSource,
  };
}

const wallpaperSampleCache = new Map<string, WallpaperColorSample>();

/**
 * Client-side Canvas 2D top-zone sampler with in-memory URL caching (< 5ms after decode).
 */
export async function sampleWallpaperImageUrl(
  imageUrl: string
): Promise<WallpaperColorSample | null> {
  if (!imageUrl || typeof document === 'undefined' || typeof Image === 'undefined') {
    return null;
  }

  const cached = wallpaperSampleCache.get(imageUrl);
  if (cached) return cached;

  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';

    img.onload = () => {
      try {
        const sampleW = 64;
        const sampleH = 36;
        const canvas = document.createElement('canvas');
        canvas.width = sampleW;
        canvas.height = sampleH;
        const ctx = canvas.getContext('2d', { willReadFrequently: true });
        if (!ctx) {
          resolve(null);
          return;
        }
        ctx.drawImage(img, 0, 0, sampleW, sampleH);
        const data = ctx.getImageData(0, 0, sampleW, sampleH).data;
        const sample = extractTopZoneSampleFromPixels(data, sampleW, sampleH);
        wallpaperSampleCache.set(imageUrl, sample);
        resolve(sample);
      } catch {
        resolve(null);
      }
    };

    img.onerror = () => resolve(null);
    img.src = imageUrl;
  });
}

export function resolveWallpaperStageBackground(params: {
  presetId: WallpaperPresetId;
  customWallpaper: CustomWallpaperData | null;
  dimmingPct: number;
}): {
  backgroundImage: string;
  isImageLayer: boolean;
  activeLabel: string;
  activeImageUrl: string | null;
} {
  const dim = clampWallpaperDimming(params.dimmingPct) / 100;
  const topScrim = Math.min(0.75, dim + 0.04).toFixed(2);
  const midScrim = Math.max(0, dim * 0.55).toFixed(2);
  const botScrim = Math.min(0.82, dim + 0.1).toFixed(2);
  const scrimLayer = `linear-gradient(to bottom, rgba(0, 0, 0, ${topScrim}) 0%, rgba(0, 0, 0, ${midScrim}) 45%, rgba(0, 0, 0, ${botScrim}) 100%)`;

  if (params.presetId === 'custom' && params.customWallpaper?.url) {
    const safeUrl = params.customWallpaper.url.replace(/"/g, '%22');
    return {
      backgroundImage: `${scrimLayer}, url("${safeUrl}")`,
      isImageLayer: true,
      activeLabel: params.customWallpaper.name,
      activeImageUrl: params.customWallpaper.url,
    };
  }

  const preset =
    WALLPAPER_PRESETS.find((p) => p.id === params.presetId) ?? WALLPAPER_PRESETS[0];

  if (preset.kind === 'image' && preset.imageUrl) {
    return {
      backgroundImage: `${scrimLayer}, url("${preset.imageUrl}")`,
      isImageLayer: true,
      activeLabel: preset.name,
      activeImageUrl: preset.imageUrl,
    };
  }

  return {
    backgroundImage: `${scrimLayer}, ${preset.gradientCss ?? ''}`,
    isImageLayer: false,
    activeLabel: preset.name,
    activeImageUrl: null,
  };
}

export function resolveNotchSurfaceStyle(
  opacityPct: number,
  adaptiveOptions?: {
    harmonyMode: WallpaperHarmonyMode;
    profile: WallpaperAdaptiveProfile | null;
    isWallpaperBackdrop: boolean;
    shellStyle?: 'notch' | 'island';
  }
): NotchSurfaceStyleSpec {
  const clamped = clampNotchOpacity(opacityPct);
  const isBorderlessNotch = adaptiveOptions?.shellStyle === 'notch';
  const useWallpaperAdaptation =
    Boolean(adaptiveOptions?.isWallpaperBackdrop) && adaptiveOptions?.harmonyMode !== 'manual';
  const profile = useWallpaperAdaptation ? adaptiveOptions?.profile ?? null : null;
  const isAdaptiveMode = useWallpaperAdaptation && adaptiveOptions?.harmonyMode === 'adaptive';

  // Intelligent contrast floor on high-key bright wallpapers so foreground text stays WCAG AA crisp
  const brightFloor =
    profile?.contrastTier === 'bright'
      ? isAdaptiveMode
        ? 88
        : 84
      : 60;
  const effectiveOpacityPct = Math.max(clamped, brightFloor);
  const contrastCompensationApplied = effectiveOpacityPct > clamped;

  const [ar, ag, ab] = profile?.accentRgb ?? [255, 255, 255];

  if (effectiveOpacityPct >= 100) {
    let borderColor = 'rgba(255, 255, 255, 0.11)';
    let accentTintActive = false;

    if (isAdaptiveMode && profile) {
      if (profile.contrastTier === 'bright') {
        borderColor = 'rgba(15, 23, 42, 0.24)';
      } else {
        borderColor = `rgba(${ar}, ${ag}, ${ab}, 0.24)`;
        accentTintActive = true;
      }
    } else if (useWallpaperAdaptation && profile?.contrastTier === 'bright') {
      borderColor = 'rgba(15, 23, 42, 0.20)';
    }

    return {
      opacityPct: clamped,
      effectiveOpacityPct: 100,
      backgroundColor: '#000000',
      earFill: '#000000',
      blurPx: 0,
      saturatePct: 100,
      borderColor: isBorderlessNotch ? 'transparent' : borderColor,
      contrastCompensationApplied,
      accentTintActive,
    };
  }

  const alpha = Number((effectiveOpacityPct / 100).toFixed(2));
  const glassFactor = (100 - effectiveOpacityPct) / 40; // 0 -> 1 across 100%..60%
  const blurPx = Math.round(8 + glassFactor * 18); // 8px..26px
  const saturatePct = Math.round(118 + glassFactor * 52); // 118%..170%

  let baseR = 4;
  let baseG = 5;
  let baseB = 9;
  let borderColor = `rgba(255, 255, 255, ${Number((0.12 + glassFactor * 0.12).toFixed(2))})`;
  let accentTintActive = false;

  if (isAdaptiveMode && profile) {
    if (profile.contrastTier === 'bright') {
      baseR = 7;
      baseG = 9;
      baseB = 14;
      borderColor = `rgba(15, 23, 42, ${Number((0.24 + glassFactor * 0.08).toFixed(2))})`;
    } else {
      // Whisper-subtle (< 7%) chromatic glass tint blending the shell into the wallpaper atmosphere
      const tintMix = 0.045 + glassFactor * 0.03;
      baseR = Math.round(4 + ar * tintMix);
      baseG = Math.round(5 + ag * tintMix);
      baseB = Math.round(9 + ab * tintMix);
      borderColor = `rgba(${ar}, ${ag}, ${ab}, ${Number((0.22 + glassFactor * 0.12).toFixed(2))})`;
      accentTintActive = true;
    }
  } else if (useWallpaperAdaptation && profile?.contrastTier === 'bright') {
    borderColor = `rgba(15, 23, 42, ${Number((0.2 + glassFactor * 0.06).toFixed(2))})`;
  }

  const rgbaBg = `rgba(${baseR}, ${baseG}, ${baseB}, ${alpha})`;

  return {
    opacityPct: clamped,
    effectiveOpacityPct,
    backgroundColor: rgbaBg,
    earFill: rgbaBg,
    blurPx,
    saturatePct,
    borderColor: isBorderlessNotch ? 'transparent' : borderColor,
    contrastCompensationApplied,
    accentTintActive,
  };
}
