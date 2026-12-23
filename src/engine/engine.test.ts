import { test } from 'vitest';
import assert from 'node:assert/strict';
import {
  deriveHarmonicPalette,
  hexToRgb,
  lerpColor,
  rgbToHex,
} from './color';
import {
  buildGlowUniforms,
  computeEyeGazeOffset,
  computeGlassDepthProfile,
  getVisibleDictationWords,
  hasActiveSyncedLyrics,
  normalizePointerToRect,
  resolveMiniNotchMode,
  resolveMiniNotchSpec,
  resolveNotchShadowSpec,
  sampleAiActivityAmplitude,
  splitDictationWords,
} from './glow';
import { sampleSyntheticAudio, stepSpring } from './spring';
import {
  buildNotchConcaveEarGeometry,
  buildPerimeterPaths,
  computeRetractOffset,
  resolveTimerStrokeStops,
} from './perimeter';
import { AMBIENT_SAPPHIRE_HORIZON, DICTATION_PHRASE, VIEW_CONFIG } from '../config/data';

test('colorMath converts hex <-> rgb accurately and derives 5 harmonic tones', () => {
  assert.deepEqual(hexToRgb('#E879F9'), [232, 121, 249]);
  assert.deepEqual(hexToRgb('#fff'), [255, 255, 255]);
  assert.equal(rgbToHex([56, 189, 248]), '#38BDF8');

  const palette = deriveHarmonicPalette('#E879F9');
  assert.equal(palette.length, 5);
  for (const rgb of palette) {
    assert.equal(rgb.length, 3);
    for (const ch of rgb) {
      assert.ok(ch >= 0 && ch <= 255, `Channel out of bounds: ${ch}`);
    }
  }

  const mid = lerpColor([0, 0, 0], [100, 200, 50], 0.5);
  assert.deepEqual(mid, [50, 100, 25]);
  assert.equal(AMBIENT_SAPPHIRE_HORIZON.length, 5);
  for (const hex of AMBIENT_SAPPHIRE_HORIZON) {
    assert.match(hex, /^#[0-9A-Fa-f]{6}$/);
  }
});

test('stepSpring converges toward target and synthetic audio covers dictation, music, and Ask AI', () => {
  let s = { value: 0, velocity: 0 };
  for (let i = 0; i < 180; i++) {
    s = stepSpring(s, 0.8, 180, 14, 1 / 60);
  }
  assert.ok(Math.abs(s.value - 0.8) < 0.01, `Expected convergence near 0.8, got ${s.value}`);
  assert.ok(Math.abs(s.velocity) < 0.05, `Expected velocity settled near 0, got ${s.velocity}`);

  // Impulse bounce stays non-negative when clamped
  const negativePush = stepSpring({ value: 0.02, velocity: -10 }, 0, 180, 14, 0.05, true);
  assert.equal(negativePush.value, 0);
  assert.ok(negativePush.velocity >= 0);

  // Synthetic audio envelope stays in [0, 1] across dict_listening, dict_compact, and ai
  for (const view of ['dict_listening', 'dict_compact', 'music', 'ai'] as const) {
    for (const mode of ['auto', 'loud', 'silent'] as const) {
      const amp = sampleSyntheticAudio(1.23, view, mode, true, false, 'streaming', 0.4);
      assert.ok(amp >= 0 && amp <= 1, `Amplitude out of range for ${view}/${mode}: ${amp}`);
    }
  }

  // Paused music recedes to a whisper-low bottom rim while staying clearly calmer than active playback peaks
  const pausedMusicAmp = sampleSyntheticAudio(1.23, 'music', 'auto', false, false);
  const playingMusicPeak = sampleSyntheticAudio(0.3, 'music', 'auto', true, false);
  assert.ok(pausedMusicAmp >= 0.025 && pausedMusicAmp <= 0.09, `Unexpected paused music amp: ${pausedMusicAmp}`);
  assert.ok(playingMusicPeak > pausedMusicAmp * 3, 'Active playback peak should clearly exceed quiet paused rim');
});

test('livingGlowMath slices dictation words cleanly and packs normalized shader uniforms', () => {
  const words = splitDictationWords(DICTATION_PHRASE);
  assert.equal(words.length, 13);
  assert.equal(words[0], 'Set');
  assert.equal(words[words.length - 1], 'plants');

  const partial = getVisibleDictationWords(DICTATION_PHRASE, 4);
  assert.deepEqual(partial.words, ['Set', 'a', 'timer', 'for']);
  assert.equal(partial.total, 13);
  assert.equal(partial.isComplete, false);

  const complete = getVisibleDictationWords(DICTATION_PHRASE, 99);
  assert.equal(complete.words.length, 13);
  assert.equal(complete.isComplete, true);

  // Ask AI amplitude maintains luminous wallpaper-matched idle presence and elevates during composing/writing & streaming
  const idleAmp = sampleAiActivityAmplitude(0.5, 'idle', 0, false);
  const composingAmp = sampleAiActivityAmplitude(0.5, 'idle', 0, true);
  const typingAmp = sampleAiActivityAmplitude(0.5, 'idle', 0.7, true);
  const streamAmp = sampleAiActivityAmplitude(0.5, 'streaming', 0, false);
  assert.ok(idleAmp >= 0.25 && idleAmp <= 0.45, `Ask AI idle glow should have velvety presence, got ${idleAmp}`);
  assert.ok(composingAmp > idleAmp, 'Writing/composing mode should enrich Ask AI glow amplitude');
  assert.ok(typingAmp > composingAmp, 'Typing boost should elevate Ask AI glow above steady composing');
  assert.ok(streamAmp > composingAmp, 'Streaming should elevate Ask AI glow above composing');

  // Contextual collapsed Mini-Notch mode & geometry selection
  assert.equal(resolveMiniNotchMode(false, false), 'ambient_eyes');
  assert.equal(resolveMiniNotchMode(true, true), 'ambient_eyes');
  assert.equal(resolveMiniNotchMode(true, false), 'media_clock');

  const eyesSpec = resolveMiniNotchSpec('ambient_eyes');
  const mediaSpec = resolveMiniNotchSpec('media_clock');
  assert.equal(eyesSpec.w, 144);
  assert.equal(eyesSpec.h, 30);
  assert.equal(eyesSpec.maxLift, 0.56);
  assert.equal(eyesSpec.baseAmp, 0.38);
  assert.equal(mediaSpec.w, 200);
  assert.equal(mediaSpec.h, 36);
  assert.ok(eyesSpec.coreGlowScale < 0.25 && mediaSpec.coreGlowScale < 0.25);

  // Subtle eye gaze cursor tracking is centered at anchor, symmetric, and bounded
  const gazeCenter = computeEyeGazeOffset(720, 20, 720, 20);
  assert.equal(gazeCenter.x, 0);
  assert.equal(gazeCenter.y, 0);

  const gazeRight = computeEyeGazeOffset(1400, 420, 720, 20);
  const gazeLeft = computeEyeGazeOffset(40, 420, 720, 20);
  assert.ok(gazeRight.x > 3 && gazeRight.x <= 5.5);
  assert.ok(Math.abs(gazeRight.x + gazeLeft.x) < 1e-6);
  assert.ok(gazeRight.y > 1 && gazeRight.y <= 2.5);

  // Notch shadow spec scales smoothly between collapsed/expanded and respects desktop backdrop
  const darkOledShadow = resolveNotchShadowSpec('oled', 'dark');
  const lightOledShadow = resolveNotchShadowSpec('oled', 'light');
  assert.ok(darkOledShadow.expandedOpacity > darkOledShadow.collapsedOpacity);
  assert.ok(lightOledShadow.expandedOpacity < darkOledShadow.expandedOpacity);

  // Optical pointer normalization & proximity falloff
  const rect = { left: 400, top: 0, width: 492, height: 186 };
  const insidePtr = normalizePointerToRect(646, 93, rect, 220);
  const farPtr = normalizePointerToRect(20, 600, rect, 220);
  const nearOutsidePtr = normalizePointerToRect(646, 232, rect, 220);
  assert.ok(Math.abs(insidePtr.u - 0.5) < 1e-6);
  assert.ok(Math.abs(insidePtr.v - 0.5) < 1e-6);
  assert.equal(insidePtr.proximity, 1);
  assert.equal(farPtr.proximity, 0);
  assert.ok(nearOutsidePtr.proximity > 0.5 && nearOutsidePtr.proximity < 1);

  // Physical glass depth profile deepens smoothly as notch expands
  const collapsedDepth = computeGlassDepthProfile(0, 0.55);
  const expandedDepth = computeGlassDepthProfile(1, 0.55);
  assert.ok(expandedDepth.cavityDepth > collapsedDepth.cavityDepth * 3);
  assert.ok(expandedDepth.parallaxStrength > collapsedDepth.parallaxStrength * 2);
  assert.ok(expandedDepth.bevelThickness > collapsedDepth.bevelThickness * 2);

  const uniforms = buildGlowUniforms({
    width: 432,
    height: 224,
    cornerRadius: 21,
    time: 2.5,
    amp: 0.62,
    maxLift: 0.8,
    intensity: 1.0,
    refraction: 0.65,
    chromaticIntensity: 0.75,
    pointerX: 0.72,
    pointerY: 0.3,
    pointerInfluence: 0.85,
    expandAmount: 0.85,
    lobeLifts: [0.4, 0.5, 0.65, 0.55, 0.45],
    colors: [
      [52, 211, 153],
      [56, 189, 248],
      [232, 121, 249],
      [251, 146, 60],
      [129, 140, 248],
    ],
  });
  assert.equal(uniforms.width, 432);
  assert.equal(uniforms.height, 224);
  assert.equal(uniforms.cornerRadius, 21);
  assert.equal(uniforms.colorsNorm.length, 15);
  assert.equal(uniforms.refraction, 0.65);
  assert.equal(uniforms.chromaticIntensity, 0.75);
  assert.equal(uniforms.pointerX, 0.72);
  assert.equal(uniforms.pointerInfluence, 0.85);
  assert.equal(uniforms.expandAmount, 0.85);
  assert.ok(uniforms.coreGlow > 0.5 && uniforms.coreGlow <= 1.0);
  assert.ok(uniforms.colorsNorm[0] >= 0 && uniforms.colorsNorm[0] <= 1);

  const miniUniforms = buildGlowUniforms({
    width: eyesSpec.w,
    height: eyesSpec.h,
    time: 1.0,
    amp: eyesSpec.baseAmp,
    maxLift: eyesSpec.maxLift,
    intensity: 1.0,
    coreGlowScale: eyesSpec.coreGlowScale,
    lobeLifts: [0.45, 0.48, 0.5, 0.46, 0.44],
    colors: [
      [139, 114, 255],
      [224, 86, 184],
      [255, 155, 106],
      [200, 100, 245],
      [255, 179, 123],
    ],
  });
  assert.ok(miniUniforms.coreGlow < 0.2, 'Collapsed Mini-Notch should keep coreGlow subtle so theme colors dominate');

  const silentUniforms = buildGlowUniforms({
    width: 432,
    height: 224,
    time: 1.5,
    amp: 0.04,
    maxLift: 0.8,
    intensity: 1.0,
    lobeLifts: [0.04, 0.04, 0.04, 0.04, 0.04],
    colors: [
      [52, 211, 153],
      [56, 189, 248],
      [232, 121, 249],
      [251, 146, 60],
      [129, 140, 248],
    ],
  });
  assert.ok(silentUniforms.coreGlow < 0.1, `Silent coreGlow should stay whisper-subtle, got ${silentUniforms.coreGlow}`);
});

test('perimeterMath generates exact symmetric left/right SVG paths and retraction offsets', () => {
  const geom = buildPerimeterPaths(400, 72, 22);
  assert.ok(geom.dLeft.startsWith('M 0.75,0 L 0.75,50'));
  assert.ok(geom.dLeft.endsWith('L 200,71.25'));
  assert.ok(geom.dRight.startsWith('M 399.25,0 L 399.25,50'));
  assert.ok(geom.dRight.endsWith('L 200,71.25'));
  assert.ok(geom.approxHalfLength > 250 && geom.approxHalfLength < 270);

  assert.equal(computeRetractOffset(260, 4500, 4500), 0);
  assert.equal(computeRetractOffset(260, 2250, 4500), -130);
  assert.equal(computeRetractOffset(260, 0, 4500), -260);

  const islandGeom = buildPerimeterPaths(296, 52, 24, { isIsland: true, topRadius: 24 });
  assert.ok(islandGeom.dLeft.startsWith('M 148,0.75 L 24,0.75'));
  assert.ok(islandGeom.dRight.startsWith('M 148,0.75 L 272,0.75'));
  assert.ok(islandGeom.dLeft.endsWith('L 148,51.25'));
  assert.ok(islandGeom.dRight.endsWith('L 148,51.25'));
  assert.ok(islandGeom.approxHalfLength > 300);

  // Symmetric outward top concave ears (collapsed 14px and expanded 20px) never use negative horizontal scaling
  const miniEar = buildNotchConcaveEarGeometry(14);
  assert.equal(miniEar.viewBox, '0 0 22 22');
  assert.equal(miniEar.leftTransformOrigin, 'top right');
  assert.equal(miniEar.rightTransformOrigin, 'top left');
  assert.equal(miniEar.scaleValue, 0.7);
  assert.equal(miniEar.transform, 'scale(0.700)');
  assert.ok(!miniEar.transform.includes('-'), 'Ear transform must stay positive so right ear projects outward');
  assert.equal(miniEar.leftPath, 'M0 0H22V22C22 9.84974 12.1503 0 0 0Z');
  assert.equal(miniEar.rightPath, 'M22 0H0V22C0 9.84974 9.84974 0 22 0Z');

  const fullEar = buildNotchConcaveEarGeometry(20);
  assert.equal(fullEar.transform, 'scale(1.000)');

  // Bottom-corners-only anchored notch timer starts strictly below concave top ears (y = h - r)
  const bottomOnly = buildPerimeterPaths(316, 60, 25, { bottomCornersOnly: true });
  assert.ok(bottomOnly.dLeft.startsWith('M 0.75,35 A '));
  assert.ok(bottomOnly.dRight.startsWith('M 315.25,35 A '));
  assert.ok(!bottomOnly.dLeft.includes('M 0.75,0'));
  assert.ok(!bottomOnly.dRight.includes('M 315.25,0'));
  const fullAnchored = buildPerimeterPaths(316, 60, 25);
  assert.ok(Math.abs(fullAnchored.approxHalfLength - bottomOnly.approxHalfLength - 35) < 0.01);

  // Wallpaper-harmonized hairline stops avoid hardcoded neon colors and handle fallbacks cleanly
  const warmStops = resolveTimerStrokeStops({
    accentHex: '#f59e0b',
    paletteHex: ['#ea580c', '#fb923c', '#f59e0b', '#fcd34d', '#b45309'],
  });
  assert.equal(warmStops.centerHex, '#F59E0B');
  assert.equal(warmStops.midHex, '#FB923C');
  assert.equal(warmStops.edgeHex, '#EA580C');

  const fallbackStops = resolveTimerStrokeStops({});
  assert.equal(fallbackStops.centerHex, '#E5E7EB');
  assert.equal(fallbackStops.midHex, '#E5E7EB');
});

test('pluginEngine formats byte sizes and evaluates Face Out of View ring framing', async () => {
  const { evaluateFaceFrameAlignment, formatByteSize } = await import('./plugins');

  assert.equal(formatByteSize(0), '0 B');
  assert.equal(formatByteSize(512), '512 B');
  assert.equal(formatByteSize(2048), '2.0 KB');
  assert.equal(formatByteSize(2 * 1024 * 1024), '2.00 MB');

  // Circular face framing alignment ("Face Out of View" vs "Face Centered")
  const outOfView = evaluateFaceFrameAlignment(0.84, 0.75, 0.12);
  assert.equal(outOfView.status, 'out_of_view');
  assert.equal(outOfView.headline, 'Face Out of View');
  assert.equal(outOfView.subtitle, 'Reposition your face within the frame.');

  const centered = evaluateFaceFrameAlignment(0.51, 0.49, 0.22);
  assert.equal(centered.status, 'centered');
  assert.equal(centered.headline, 'Face Centered');
});

test('displayScaleMath computes proportional 5-tier notch scales (100%-120%) and monitor profiles cleanly', async () => {
  const {
    NOTCH_SCALE_PRESETS,
    buildDefaultMonitorProfiles,
    buildThirdMonitorProfile,
    computeEffectiveNotchScale,
    formatNotchScalePercent,
    normalizeNotchScale,
    resolveScaledNotchMetrics,
  } = await import('./scale');

  assert.deepEqual(
    NOTCH_SCALE_PRESETS.map((p) => p.label),
    ['100%', '105%', '110%', '115%', '120%']
  );
  assert.equal(normalizeNotchScale(1.05), 1.05);
  assert.equal(normalizeNotchScale(1.1), 1.1);
  assert.equal(normalizeNotchScale(1.2), 1.2);
  // Legacy 125% / 150% preferences migrate gracefully to the 120% cap
  assert.equal(normalizeNotchScale(1.25), 1.2);
  assert.equal(normalizeNotchScale(1.5), 1.2);
  assert.equal(normalizeNotchScale(2.0), 1);
  assert.equal(formatNotchScalePercent(1.05), '105%');
  assert.equal(formatNotchScalePercent(1.1), '110%');
  assert.equal(formatNotchScalePercent(1.15), '115%');
  assert.equal(formatNotchScalePercent(1.2), '120%');

  const scaled110 = resolveScaledNotchMetrics({
    baseWidth: 330,
    baseHeight: 60,
    baseRadius: 25,
    baseEarSize: 16,
    scale: 1.1,
    viewportWidth: 1440,
    isIsland: false,
    isCollapsedMini: false,
  });
  assert.equal(scaled110.effectiveScale, 1.1);
  assert.equal(scaled110.width, 363);
  assert.equal(scaled110.height, 66);
  assert.equal(scaled110.radius, 28);
  assert.equal(scaled110.topCornerRadius, 0);
  assert.equal(scaled110.earSize, 18);

  const island120 = resolveScaledNotchMetrics({
    baseWidth: 145,
    baseHeight: 30,
    baseRadius: 15,
    baseEarSize: 14,
    scale: 1.2,
    viewportWidth: 1440,
    isIsland: true,
    isCollapsedMini: true,
  });
  assert.equal(island120.width, 174);
  assert.equal(island120.height, 36);
  assert.equal(island120.radius, 18);
  assert.equal(island120.topCornerRadius, 18);

  // Narrow viewport clamps gracefully while preserving proportion
  const clampedScale = computeEffectiveNotchScale(1.2, 608, 700);
  assert.ok(clampedScale < 1.2 && Math.abs(clampedScale * 608 - 664) < 0.01);

  const defaults = buildDefaultMonitorProfiles(2560, 1440, 'notch');
  assert.equal(defaults.length, 2);
  assert.equal(defaults[0].scale, 1);
  assert.equal(defaults[1].scale, 1.1);

  const third = buildThirdMonitorProfile('notch');
  assert.equal(third.scale, 1.2);
});

test('notchStageMath maintains widened safe-zone margins and non-clipping content budgets across all carousel modules', async () => {
  const { NOTCH_STAGE_SAFE_ZONE, resolveNotchStageMetrics } = await import('./stage');

  assert.equal(NOTCH_STAGE_SAFE_ZONE.topBarHeight, 34);
  assert.equal(NOTCH_STAGE_SAFE_ZONE.horizontalSafeInset, 30);
  assert.equal(NOTCH_STAGE_SAFE_ZONE.bottomSafeClearance, 14);
  assert.equal(NOTCH_STAGE_SAFE_ZONE.stageVerticalPadding, 6);

  const moduleSpecs = Object.values(VIEW_CONFIG).filter(
    (spec) => spec.isModule && spec.id !== 'camera'
  );
  assert.ok(moduleSpecs.length >= 8);

  for (const spec of moduleSpecs) {
    const m = resolveNotchStageMetrics(spec.w, spec.h);
    assert.equal(m.topBarHeight, 34);
    assert.equal(m.horizontalSafeInset, 30);
    assert.equal(m.bottomSafeClearance, 14);
    assert.equal(m.usableContentWidth, spec.w - 60);
    assert.ok(m.usableContentWidth >= 444, `Unexpected narrow stage for ${spec.id}: ${m.usableContentWidth}`);
    assert.ok(m.usableContentHeight >= 132, `Unexpected tight stage height for ${spec.id}: ${m.usableContentHeight}`);
  }

  // 200px tall modules (Audio WASAPI, Telemetry) reserve at least 140px usable inner height
  const audioStage = resolveNotchStageMetrics(VIEW_CONFIG.audio.w, VIEW_CONFIG.audio.h);
  assert.equal(audioStage.lockedStageHeight, 152);
  assert.equal(audioStage.usableContentHeight, 140);

  const homeStage = resolveNotchStageMetrics(VIEW_CONFIG.home.w, VIEW_CONFIG.home.h);
  assert.equal(homeStage.lockedStageHeight, 144);
  assert.equal(homeStage.usableContentHeight, 132);
  assert.equal(homeStage.usableContentWidth, 516);
});

test('wallpaperStudio validates high-res uploads, formats resolutions, and computes dynamic notch surface translucency', async () => {
  const {
    MAX_WALLPAPER_BYTES,
    WALLPAPER_PRESETS,
    formatResolutionLabel,
    resolveNotchSurfaceStyle,
    resolveWallpaperStageBackground,
    validateWallpaperFile,
  } = await import('./wallpaper');

  assert.equal(WALLPAPER_PRESETS.length, 4);
  assert.equal(validateWallpaperFile({ name: '4k_scene.webp', type: 'image/webp', size: 8_400_000 }).valid, true);
  assert.equal(validateWallpaperFile({ name: 'doc.pdf', type: 'application/pdf', size: 1024 }).valid, false);
  assert.equal(
    validateWallpaperFile({ name: 'huge.png', type: 'image/png', size: MAX_WALLPAPER_BYTES + 1 }).valid,
    false
  );

  assert.equal(formatResolutionLabel(3840, 2160), '3840 × 2160 · 4K');
  assert.equal(formatResolutionLabel(2560, 1440), '2560 × 1440 · QHD');
  assert.equal(formatResolutionLabel(1920, 1080), '1920 × 1080 · FHD');

  const customBg = resolveWallpaperStageBackground({
    presetId: 'custom',
    customWallpaper: {
      url: 'blob:http://localhost:3000/custom-4k',
      name: 'alpine_4k.jpg',
      width: 3840,
      height: 2160,
      sizeBytes: 4_500_000,
    },
    dimmingPct: 20,
  });
  assert.equal(customBg.isImageLayer, true);
  assert.equal(customBg.activeLabel, 'alpine_4k.jpg');
  assert.ok(customBg.backgroundImage.includes('blob:http://localhost:3000/custom-4k'));

  const oledSurface = resolveNotchSurfaceStyle(100);
  assert.equal(oledSurface.backgroundColor, '#000000');
  assert.equal(oledSurface.blurPx, 0);

  const glassSurface = resolveNotchSurfaceStyle(74);
  assert.equal(glassSurface.opacityPct, 74);
  assert.equal(glassSurface.backgroundColor, 'rgba(4, 5, 9, 0.74)');
  assert.ok(glassSurface.blurPx >= 16 && glassSurface.saturatePct >= 140);
});

test('wallpaperStudio samples top-zone colors accurately, calibrates 5-lobe palettes, and enforces bright-scene contrast floor', async () => {
  const {
    NEUTRAL_PEARL_PALETTE,
    buildWallpaperAdaptiveProfile,
    extractTopZoneSampleFromPixels,
    getPresetFallbackSample,
    resolveNotchSurfaceStyle,
  } = await import('./wallpaper');

  // Build synthetic 20x10 RGBA frame: top 3 rows are crimson (220, 42, 98), bottom 7 rows are bright blue (30, 144, 255)
  const w = 20;
  const h = 10;
  const pixels = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const idx = (y * w + x) * 4;
      if (y < 3) {
        pixels[idx] = 220;
        pixels[idx + 1] = 42;
        pixels[idx + 2] = 98;
      } else {
        pixels[idx] = 30;
        pixels[idx + 1] = 144;
        pixels[idx + 2] = 255;
      }
      pixels[idx + 3] = 255;
    }
  }

  const crimsonSample = extractTopZoneSampleFromPixels(pixels, w, h);
  assert.equal(crimsonSample.source, 'sampled');
  assert.ok(
    crimsonSample.dominantRgb[0] > 180 && crimsonSample.dominantRgb[0] > crimsonSample.dominantRgb[2],
    `Expected crimson red dominance in top zone, got ${crimsonSample.dominantRgb.join(',')}`
  );

  const crimsonProfile = buildWallpaperAdaptiveProfile(crimsonSample, 14);
  assert.equal(crimsonProfile.paletteHex.length, 5);
  assert.equal(crimsonProfile.paletteRgb.length, 5);
  assert.equal(crimsonProfile.contrastTier, 'balanced');
  assert.match(crimsonProfile.accentHex, /^#[0-9A-F]{6}$/);

  const adaptiveGlass = resolveNotchSurfaceStyle(74, {
    harmonyMode: 'adaptive',
    profile: crimsonProfile,
    isWallpaperBackdrop: true,
  });
  assert.equal(adaptiveGlass.effectiveOpacityPct, 74);
  assert.equal(adaptiveGlass.contrastCompensationApplied, false);
  assert.equal(adaptiveGlass.accentTintActive, true);
  assert.ok(adaptiveGlass.borderColor.startsWith('rgba('));

  // Bright High-Key scene enforces intelligent minimum opacity floor (88% in adaptive mode)
  const daylightProfile = buildWallpaperAdaptiveProfile(getPresetFallbackSample('daylight'), 10);
  assert.equal(daylightProfile.contrastTier, 'bright');
  assert.ok(daylightProfile.topLuminance >= 0.56);

  const brightAdaptive = resolveNotchSurfaceStyle(68, {
    harmonyMode: 'adaptive',
    profile: daylightProfile,
    isWallpaperBackdrop: true,
  });
  assert.equal(brightAdaptive.opacityPct, 68);
  assert.equal(brightAdaptive.effectiveOpacityPct, 88);
  assert.equal(brightAdaptive.contrastCompensationApplied, true);
  assert.ok(brightAdaptive.borderColor.includes('15, 23, 42'));

  // Neutral mode keeps pearl palette available and avoids chromatic tinting
  assert.equal(NEUTRAL_PEARL_PALETTE.length, 5);
  const neutralGlass = resolveNotchSurfaceStyle(74, {
    harmonyMode: 'neutral',
    profile: crimsonProfile,
    isWallpaperBackdrop: true,
  });
  assert.equal(neutralGlass.accentTintActive, false);

  // Unified harmonic palette resolution keeps ALL resting views (including paused music, home, dictation, and SettingsModal)
  // in strict harmony with the wallpaper instead of falling back to default rainbow colors
  const { resolveHarmonicNotchPalette } = await import('./wallpaper');
  const { AURORA_PRESETS, THEME_AURORA, TRACKS } = await import('../config/data');

  for (const viewId of ['music', 'home', 'ai', 'dict_listening', 'dict_compact'] as const) {
    const adaptiveResting = resolveHarmonicNotchPalette({
      collapsedMiniMode: null,
      view: viewId,
      backdrop: 'wallpaper',
      wallpaperHarmonyMode: 'adaptive',
      wallpaperAdaptiveProfile: crimsonProfile,
      isPlaying: false,
      musicEmpty: false,
      musicBeatSync: true,
      trackPaletteHex: TRACKS[0].palette,
      auroraPreset: 'iridescent',
      customAuroraHex: '#E879F9',
      themePaletteHex: THEME_AURORA.oled,
      auroraPresetsHex: AURORA_PRESETS,
    });
    assert.equal(
      adaptiveResting.paletteSource,
      'wallpaper',
      `Expected wallpaper harmony on paused/resting view ${viewId}`
    );
    assert.deepEqual(adaptiveResting.targetPalette, crimsonProfile.paletteRgb);
    assert.deepEqual(adaptiveResting.settingsPalette, crimsonProfile.paletteRgb);
    assert.deepEqual(adaptiveResting.activeHarmonyHex, crimsonProfile.paletteHex);
  }

  // Neutral harmony mode applies pearl palette to both targetPalette and settingsPalette at rest
  const neutralResting = resolveHarmonicNotchPalette({
    collapsedMiniMode: 'ambient_eyes',
    view: 'music',
    backdrop: 'wallpaper',
    wallpaperHarmonyMode: 'neutral',
    wallpaperAdaptiveProfile: crimsonProfile,
    isPlaying: false,
    musicEmpty: false,
    musicBeatSync: true,
    trackPaletteHex: TRACKS[0].palette,
    auroraPreset: 'iridescent',
    customAuroraHex: '#E879F9',
    themePaletteHex: THEME_AURORA.oled,
    auroraPresetsHex: AURORA_PRESETS,
  });
  assert.equal(neutralResting.paletteSource, 'neutral');
  assert.deepEqual(neutralResting.activeHarmonyHex, NEUTRAL_PEARL_PALETTE);

  // Active music playback takes priority on music view and beat-synced settingsPalette
  const activeMusic = resolveHarmonicNotchPalette({
    collapsedMiniMode: null,
    view: 'music',
    backdrop: 'wallpaper',
    wallpaperHarmonyMode: 'adaptive',
    wallpaperAdaptiveProfile: crimsonProfile,
    isPlaying: true,
    musicEmpty: false,
    musicBeatSync: true,
    trackPaletteHex: TRACKS[0].palette,
    auroraPreset: 'iridescent',
    customAuroraHex: '#E879F9',
    themePaletteHex: THEME_AURORA.oled,
    auroraPresetsHex: AURORA_PRESETS,
  });
  assert.equal(activeMusic.paletteSource, 'music');
  assert.deepEqual(
    activeMusic.targetPalette,
    TRACKS[0].palette.map((h) => hexToRgb(h))
  );
  assert.deepEqual(
    activeMusic.settingsPalette,
    TRACKS[0].palette.map((h) => hexToRgb(h))
  );
});

test('displayScaleMath resolves 3-tier proportional metrics (80%, 90%, 100%) for lateral dictation cleanly', async () => {
  const {
    SIDE_DICTATION_SCALE_PRESETS,
    formatSideDictationScalePercent,
    normalizeSideDictationScale,
    resolveSideDictationMetrics,
  } = await import('./scale');

  assert.deepEqual(
    SIDE_DICTATION_SCALE_PRESETS.map((p) => p.label),
    ['Compacto 80%', 'Equilibrado 90%', 'Normal 100%']
  );
  assert.equal(normalizeSideDictationScale(0.8), 0.8);
  assert.equal(normalizeSideDictationScale(0.9), 0.9);
  assert.equal(normalizeSideDictationScale(1), 1);
  assert.equal(normalizeSideDictationScale(1.5), 1);
  assert.equal(formatSideDictationScalePercent(0.8), '80%');

  const compact = resolveSideDictationMetrics(0.8);
  const balanced = resolveSideDictationMetrics(0.9);
  const normal = resolveSideDictationMetrics(1);

  assert.equal(normal.width, 34);
  assert.equal(normal.minHeight, 120);
  assert.equal(normal.actionBtnSize, 24);
  assert.equal(normal.calloutOffset, 44);

  assert.equal(balanced.width, 31);
  assert.equal(balanced.minHeight, 108);
  assert.equal(balanced.actionBtnSize, 22);

  assert.equal(compact.width, 27);
  assert.equal(compact.minHeight, 96);
  assert.equal(compact.actionBtnSize, 19);
  assert.equal(compact.standbyMicW, 24);
  assert.equal(compact.standbyMicH, 35);
  assert.equal(compact.waveformWidths.length, 10);
  assert.ok(compact.width < balanced.width && balanced.width < normal.width);
  assert.ok(compact.minHeight < balanced.minHeight && balanced.minHeight < normal.minHeight);
  assert.ok(compact.calloutOffset < balanced.calloutOffset && balanced.calloutOffset < normal.calloutOffset);
});

test('anchored Notch shellStyle stays borderless across opaque, translucent, and bright scenes while floating Island preserves perimeter border', async () => {
  const { resolveScaledNotchMetrics } = await import('./scale');
  const {
    buildWallpaperAdaptiveProfile,
    getPresetFallbackSample,
    resolveNotchSurfaceStyle,
  } = await import('./wallpaper');

  const crimsonProfile = buildWallpaperAdaptiveProfile(getPresetFallbackSample('crimson'), 14);
  const daylightProfile = buildWallpaperAdaptiveProfile(getPresetFallbackSample('daylight'), 10);

  const notchOpaque = resolveNotchSurfaceStyle(100, {
    harmonyMode: 'adaptive',
    profile: crimsonProfile,
    isWallpaperBackdrop: true,
    shellStyle: 'notch',
  });
  assert.equal(notchOpaque.borderColor, 'transparent');
  assert.equal(notchOpaque.backgroundColor, '#000000');

  const notchGlass = resolveNotchSurfaceStyle(74, {
    harmonyMode: 'adaptive',
    profile: crimsonProfile,
    isWallpaperBackdrop: true,
    shellStyle: 'notch',
  });
  assert.equal(notchGlass.borderColor, 'transparent');
  assert.equal(notchGlass.accentTintActive, true);

  const notchBright = resolveNotchSurfaceStyle(68, {
    harmonyMode: 'adaptive',
    profile: daylightProfile,
    isWallpaperBackdrop: true,
    shellStyle: 'notch',
  });
  assert.equal(notchBright.borderColor, 'transparent');
  assert.equal(notchBright.effectiveOpacityPct, 88);

  const islandAdaptive = resolveNotchSurfaceStyle(100, {
    harmonyMode: 'adaptive',
    profile: crimsonProfile,
    isWallpaperBackdrop: true,
    shellStyle: 'island',
  });
  assert.ok(islandAdaptive.borderColor.startsWith('rgba('));

  const notchMetrics = resolveScaledNotchMetrics({
    baseWidth: 144,
    baseHeight: 30,
    baseRadius: 15,
    baseEarSize: 14,
    scale: 1,
    viewportWidth: 1440,
    isIsland: false,
    isCollapsedMini: true,
  });
  assert.equal(notchMetrics.innerRadius, notchMetrics.radius);

  const islandMetrics = resolveScaledNotchMetrics({
    baseWidth: 144,
    baseHeight: 30,
    baseRadius: 15,
    baseEarSize: 14,
    scale: 1,
    viewportWidth: 1440,
    isIsland: true,
    isCollapsedMini: true,
  });
  assert.equal(islandMetrics.innerRadius, islandMetrics.radius - 1);
});

test('hardwareAndHello normalizes laptop/external mics & cameras, builds constraints, and enforces opt-in experimental Windows Hello guards', async () => {
  const {
    DEFAULT_DEVICE_ID,
    buildAudioConstraints,
    buildVideoConstraints,
    filterAudioInputDevices,
    normalizeMediaDevices,
    resolveSelectedDeviceId,
    shouldConfirmCriticalWithHello,
    shouldGuardClipboardWithHello,
    summarizeAudioInputCounts,
  } = await import('./devices');

  const rawDevices = [
    { deviceId: 'default', kind: 'audioinput', label: 'Default' },
    { deviceId: 'mic-int', kind: 'audioinput', label: 'Realtek Internal Microphone Array (0bda:0129)' },
    { deviceId: 'mic-usb', kind: 'audioinput', label: 'HyperX SoloCast USB (0951:170f)' },
    { deviceId: 'mic-unnamed', kind: 'audioinput', label: '' },
    { deviceId: 'cam-int', kind: 'videoinput', label: 'Integrated HD Webcam (04f2:b6d9)' },
    { deviceId: 'cam-ext', kind: 'videoinput', label: 'Logitech C920 Pro HD Webcam (046d:082d)' },
    { deviceId: 'spk-1', kind: 'audiooutput', label: 'Speakers' },
  ];

  const mics = normalizeMediaDevices(rawDevices, 'audioinput');
  assert.equal(mics.length, 4);
  assert.equal(mics[0].deviceId, DEFAULT_DEVICE_ID);
  assert.equal(mics[1].label, 'Realtek Internal Microphone Array');
  assert.equal(mics[1].formFactor, 'integrated');
  assert.equal(mics[2].label, 'HyperX SoloCast USB');
  assert.equal(mics[2].formFactor, 'external');
  assert.equal(mics[3].label, 'Micrófono 1');

  // Integrated vs External category filter & summary counts
  assert.deepEqual(summarizeAudioInputCounts(mics), {
    total: 3,
    integrated: 2,
    external: 1,
  });
  assert.equal(filterAudioInputDevices(mics, 'all').length, 4);
  assert.deepEqual(
    filterAudioInputDevices(mics, 'integrated').map((d) => d.deviceId),
    ['mic-int', 'mic-unnamed']
  );
  assert.deepEqual(
    filterAudioInputDevices(mics, 'external').map((d) => d.deviceId),
    ['mic-usb']
  );

  const cams = normalizeMediaDevices(rawDevices, 'videoinput');
  assert.equal(cams.length, 3);
  assert.equal(cams[1].formFactor, 'integrated');
  assert.equal(cams[2].formFactor, 'external');

  // Unplugged device falls back cleanly to system default
  assert.equal(resolveSelectedDeviceId('mic-usb', mics), 'mic-usb');
  assert.equal(resolveSelectedDeviceId('unplugged-mic', mics), DEFAULT_DEVICE_ID);

  // Audio & video WebRTC constraints including DSP controls
  assert.equal(buildAudioConstraints(DEFAULT_DEVICE_ID), true);
  assert.deepEqual(
    buildAudioConstraints(DEFAULT_DEVICE_ID, {
      echoCancellation: false,
      noiseSuppression: true,
      autoGainControl: false,
    }),
    {
      echoCancellation: false,
      noiseSuppression: true,
      autoGainControl: false,
    }
  );
  assert.deepEqual(buildAudioConstraints('mic-usb'), {
    deviceId: { ideal: 'mic-usb' },
    echoCancellation: true,
    noiseSuppression: true,
    autoGainControl: true,
  });
  assert.deepEqual(buildVideoConstraints(DEFAULT_DEVICE_ID), {
    facingMode: { ideal: 'user' },
    width: { ideal: 1280 },
    height: { ideal: 720 },
  });
  assert.deepEqual(buildVideoConstraints('cam-ext'), {
    deviceId: { exact: 'cam-ext' },
    width: { ideal: 1280 },
    height: { ideal: 720 },
  });

  // Experimental Windows Hello Face ID guard logic
  assert.equal(
    shouldGuardClipboardWithHello({
      pluginInstalled: true,
      pluginEnabled: false,
      protectClipboard: true,
      isUnlocked: false,
    }),
    false
  );
  assert.equal(
    shouldGuardClipboardWithHello({
      pluginInstalled: true,
      pluginEnabled: true,
      protectClipboard: true,
      isUnlocked: false,
    }),
    true
  );
  assert.equal(
    shouldGuardClipboardWithHello({
      pluginInstalled: true,
      pluginEnabled: true,
      protectClipboard: true,
      isUnlocked: true,
    }),
    false
  );
  assert.equal(
    shouldConfirmCriticalWithHello({
      pluginInstalled: true,
      pluginEnabled: true,
      confirmCriticalActions: true,
    }),
    true
  );
});

test('verifyWithWindowsHello is strictly fail-closed on missing authenticator, NotAllowedError, and native Tauri cancellation', async () => {
  const { verifyWithWindowsHello } = await import('./devices');

  // 1. No window / no platform authenticator -> must deny (never fallback to verified: true)
  const noWinRes = await verifyWithWindowsHello('Desbloquear portapapeles');
  assert.equal(noWinRes.verified, false);

  const g = globalThis as Record<string, unknown>;
  const origWindow = g.window;
  const origNavigator = g.navigator;

  try {
    // 2. WebAuthn throws NotAllowedError -> must deny (verified: false)
    g.window = {
      PublicKeyCredential: {
        isUserVerifyingPlatformAuthenticatorAvailable: async () => true,
      },
    };
    Object.defineProperty(g, 'navigator', {
      configurable: true,
      value: {
        credentials: {
          create: async () => {
            throw new DOMException('User cancelled', 'NotAllowedError');
          },
        },
      },
    });
    const webAuthnDenied = await verifyWithWindowsHello('Confirmar acción');
    assert.equal(webAuthnDenied.verified, false);

    // 3. Native Tauri desktop delegates to vault_hello_verify and denies on error/cancel
    let invokedCmd = '';
    g.window = {
      __TAURI_INTERNALS__: {
        invoke: async (cmd: string) => {
          invokedCmd = cmd;
          return {
            ok: false,
            error: {
              code: 'VAULT_HELLO_CANCELLED',
              message: 'Cancelado por el usuario',
              recoverable: true,
            },
          };
        },
      },
    };
    const nativeDenied = await verifyWithWindowsHello('Confirmar acción');
    assert.equal(invokedCmd, 'vault_hello_verify');
    assert.equal(nativeDenied.verified, false);

    // 4. Native Tauri desktop grants only when UserConsentVerifier returns verified: true
    g.window = {
      __TAURI_INTERNALS__: {
        invoke: async () => ({
          ok: true,
          data: { verified: true, message: 'Verificado con Windows Hello' },
        }),
      },
    };
    const nativeVerified = await verifyWithWindowsHello('Confirmar acción');
    assert.equal(nativeVerified.verified, true);
    assert.equal(nativeVerified.via, 'native_hello');
  } finally {
    if (origWindow === undefined) {
      delete g.window;
    } else {
      g.window = origWindow;
    }
    if (origNavigator === undefined) {
      delete g.navigator;
    } else {
      Object.defineProperty(g, 'navigator', {
        configurable: true,
        value: origNavigator,
      });
    }
  }
});

test('musicRhythmEngine synchronizes beat phase, 5-lobe spectrum, and backdrop visuals to track BPM and playback state', async () => {
  const {
    clampTrackBpm,
    computeBackdropBeatVisuals,
    sampleMusicRhythmFrame,
  } = await import('./rhythm');
  const { TRACKS } = await import('../config/data');

  // Every bundled track carries valid BPM & groove metadata
  assert.ok(TRACKS.length >= 4);
  for (const track of TRACKS) {
    assert.ok(track.bpm >= 60 && track.bpm <= 180, `Track ${track.id} BPM out of range: ${track.bpm}`);
    assert.ok(
      ['synthwave', 'chill', 'driving', 'ambient'].includes(track.groove),
      `Track ${track.id} unexpected groove: ${track.groove}`
    );
  }

  assert.equal(clampTrackBpm(40), 60);
  assert.equal(clampTrackBpm(240), 180);
  assert.equal(clampTrackBpm(Number.NaN), 108);

  // Paused or empty queue yields serene zeroed rhythm & invisible backdrop visuals
  const pausedFrame = sampleMusicRhythmFrame(1.2, 120, 'driving', false, false);
  const emptyFrame = sampleMusicRhythmFrame(1.2, 120, 'driving', true, true);
  assert.equal(pausedFrame.active, false);
  assert.equal(pausedFrame.energy, 0);
  assert.deepEqual(pausedFrame.lobeTargets, [0, 0, 0, 0, 0]);
  assert.equal(emptyFrame.active, false);

  const pausedBackdrop = computeBackdropBeatVisuals(pausedFrame, 1.0, 'wallpaper');
  assert.equal(pausedBackdrop.active, false);
  assert.equal(pausedBackdrop.canopyOpacity, 0);
  assert.equal(pausedBackdrop.settingsIntensityBoost, 0);
  assert.equal(pausedBackdrop.settingsTimeScale, 1);

  // At 120 BPM (0.5s beat period): downbeat attack (~0.025s) peaks cleanly above mid-beat trough (0.36s)
  // and repeats periodically on beat 2 (0.525s)
  const beat1Peak = sampleMusicRhythmFrame(0.025, 120, 'driving', true, false);
  const beat1Trough = sampleMusicRhythmFrame(0.36, 120, 'driving', true, false);
  const beat2Peak = sampleMusicRhythmFrame(0.525, 120, 'driving', true, false);
  assert.equal(beat1Peak.active, true);
  assert.ok(beat1Peak.kick > 0.85, `Expected strong downbeat kick peak, got ${beat1Peak.kick}`);
  assert.ok(beat1Trough.kick < 0.25, `Expected decayed trough kick, got ${beat1Trough.kick}`);
  assert.ok(beat1Peak.energy > beat1Trough.energy + 0.15);
  assert.ok(beat2Peak.snare > beat1Peak.snare, 'Beat 2 backbeat should elevate snare energy');

  // 5-lobe spectrum stays bounded in [0, 1] with bass-focused center lobe on downbeat
  assert.equal(beat1Peak.lobeTargets.length, 5);
  for (const val of beat1Peak.lobeTargets) {
    assert.ok(val >= 0 && val <= 1, `Lobe target out of [0,1]: ${val}`);
  }
  assert.ok(
    beat1Peak.lobeTargets[2] > beat1Peak.lobeTargets[0],
    'Center lobe should punch harder than outer shimmer lobe on downbeat kick'
  );

  // Faster BPM driving track drives higher flowBoost than slow ambient track
  const fastDriving = sampleMusicRhythmFrame(0.025, 124, 'driving', true, false);
  const slowAmbient = sampleMusicRhythmFrame(0.025, 86, 'ambient', true, false);
  assert.ok(
    fastDriving.flowBoost > slowAmbient.flowBoost,
    `Expected 124 BPM driving flowBoost (${fastDriving.flowBoost}) > 86 BPM ambient (${slowAmbient.flowBoost})`
  );

  // Backdrop visuals stay velvety & bounded (never neon strobe blowout) and soften on light desktop
  const darkVis = computeBackdropBeatVisuals(beat1Peak, 1.0, 'dark');
  const lightVis = computeBackdropBeatVisuals(beat1Peak, 1.0, 'light');
  assert.equal(darkVis.active, true);
  assert.ok(darkVis.canopyOpacity > 0.1 && darkVis.canopyOpacity <= 0.34);
  assert.ok(lightVis.canopyOpacity < darkVis.canopyOpacity);
  assert.ok(darkVis.settingsIntensityBoost > 0 && darkVis.settingsIntensityBoost <= 0.28);
  assert.ok(darkVis.settingsTimeScale > 1 && darkVis.settingsTimeScale < 2.2);
});

test('innerRimGlowMath activates subtle dynamic inner-border glow on high-frequency mode or music playback and respects reduced motion', async () => {
  const {
    computeInnerRimFrame,
    formatGlassRimColor,
    resolveInnerRimTriggerState,
  } = await import('./rim');

  // 1. Resting idle state stays completely off
  const idleTrigger = resolveInnerRimTriggerState({
    isPlaying: false,
    musicEmpty: false,
    highFrequencyMode: false,
    audioMode: 'auto',
    micActive: false,
  });
  assert.equal(idleTrigger.active, false);
  assert.equal(idleTrigger.mode, 'idle');

  const idleFrame = computeInnerRimFrame({
    timeSec: 1.5,
    trigger: idleTrigger,
    bpm: 112,
    groove: 'synthwave',
    isPlaying: false,
    musicEmpty: false,
    micRms: 0,
    intensity: 1,
    reducedMotion: false,
  });
  assert.equal(idleFrame.active, false);
  assert.equal(idleFrame.rimOpacity, 0);
  assert.equal(idleFrame.veilOpacity, 0);

  // 2. Music playback activates restrained, non-neon inner rim shimmer
  const musicTrigger = resolveInnerRimTriggerState({
    isPlaying: true,
    musicEmpty: false,
    highFrequencyMode: false,
    audioMode: 'auto',
    micActive: false,
  });
  assert.equal(musicTrigger.active, true);
  assert.equal(musicTrigger.mode, 'music');

  const musicFrameA = computeInnerRimFrame({
    timeSec: 0.4,
    trigger: musicTrigger,
    bpm: 120,
    groove: 'driving',
    isPlaying: true,
    musicEmpty: false,
    micRms: 0,
    intensity: 1,
    reducedMotion: false,
  });
  const musicFrameB = computeInnerRimFrame({
    timeSec: 1.6,
    trigger: musicTrigger,
    bpm: 120,
    groove: 'driving',
    isPlaying: true,
    musicEmpty: false,
    micRms: 0,
    intensity: 1,
    reducedMotion: false,
  });
  assert.equal(musicFrameA.active, true);
  assert.ok(musicFrameA.rimOpacity >= 0.08 && musicFrameA.rimOpacity <= 0.42);
  assert.ok(musicFrameA.veilOpacity >= 0.02 && musicFrameA.veilOpacity <= 0.16);
  assert.notEqual(musicFrameA.sweepA, musicFrameB.sweepA);

  // 3. High-frequency mode activates with higher cadence and dual mode combines both triggers
  const hfTrigger = resolveInnerRimTriggerState({
    isPlaying: false,
    musicEmpty: false,
    highFrequencyMode: true,
    audioMode: 'auto',
    micActive: false,
  });
  assert.equal(hfTrigger.active, true);
  assert.equal(hfTrigger.mode, 'high_freq');

  const hfFrame = computeInnerRimFrame({
    timeSec: 0.8,
    trigger: hfTrigger,
    bpm: 108,
    groove: 'synthwave',
    isPlaying: false,
    musicEmpty: false,
    micRms: 0.4,
    intensity: 1,
    reducedMotion: false,
  });
  assert.ok(hfFrame.phaseRate > musicFrameA.phaseRate);
  assert.ok(hfFrame.rimOpacity <= 0.42);

  const dualTrigger = resolveInnerRimTriggerState({
    isPlaying: true,
    musicEmpty: false,
    highFrequencyMode: true,
    audioMode: 'loud',
    micActive: true,
  });
  assert.equal(dualTrigger.mode, 'dual');

  // 4. prefers-reduced-motion freezes motion cadence while keeping a calm static hairline
  const reducedFrame = computeInnerRimFrame({
    timeSec: 2.0,
    trigger: dualTrigger,
    bpm: 120,
    groove: 'driving',
    isPlaying: true,
    musicEmpty: false,
    micRms: 0.5,
    intensity: 1,
    reducedMotion: true,
  });
  assert.equal(reducedFrame.phaseRate, 0);
  assert.ok(reducedFrame.rimOpacity >= 0.12 && reducedFrame.rimOpacity <= 0.28);

  // 5. Glass color helper blends cleanly toward cool-pearl white
  const tinted = formatGlassRimColor([56, 189, 248], 0.5, 0.8);
  assert.equal(tinted, 'rgba(149, 218, 252, 0.800)');
});

test('cameraVoiceCommand records and matches Ctrl/Alt/Ctrl+Shift + letter or number shortcuts, custom quick-action maps, and camera voice commands', async () => {
  const {
    assignQuickActionShortcut,
    captureCameraVoiceShortcutFromEvent,
    DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
    DEFAULT_QUICK_ACTION_SHORTCUTS,
    doesKeyEventMatchCameraShortcut,
    findMatchingQuickActionShortcut,
    formatCameraVoiceShortcutLabel,
    formatLiveModifierPreview,
    matchCameraVoiceCommand,
    normalizeCameraVoiceShortcutKey,
    normalizeQuickActionShortcuts,
    splitCameraVoiceShortcutKeys,
  } = await import('./shortcuts');

  assert.equal(DEFAULT_CAMERA_VOICE_SHORTCUT_KEY, 'Ctrl+K');
  assert.equal(normalizeCameraVoiceShortcutKey('m'), 'Ctrl+M');
  assert.equal(normalizeCameraVoiceShortcutKey('9'), 'Ctrl+9');
  assert.equal(normalizeCameraVoiceShortcutKey('alt+1'), 'Alt+1');
  assert.equal(normalizeCameraVoiceShortcutKey('ctrl + shift + c'), 'Ctrl+Shift+C');
  assert.equal(normalizeCameraVoiceShortcutKey('alt+shift+q'), 'Alt+Shift+Q');
  assert.equal(normalizeCameraVoiceShortcutKey(''), 'Ctrl+K');
  assert.equal(formatCameraVoiceShortcutLabel('alt+3'), 'Alt+3');
  assert.deepEqual(splitCameraVoiceShortcutKeys('Ctrl+Shift+M'), ['Ctrl', 'Shift', 'M']);

  assert.equal(
    captureCameraVoiceShortcutFromEvent({
      ctrlKey: true,
      metaKey: false,
      altKey: false,
      shiftKey: false,
      key: 'k',
      code: 'KeyK',
    }),
    'Ctrl+K'
  );
  assert.equal(
    captureCameraVoiceShortcutFromEvent({
      ctrlKey: false,
      metaKey: false,
      altKey: true,
      shiftKey: false,
      key: '1',
      code: 'Digit1',
    }),
    'Alt+1'
  );
  assert.equal(
    captureCameraVoiceShortcutFromEvent({
      ctrlKey: true,
      metaKey: false,
      altKey: false,
      shiftKey: true,
      key: 'M',
      code: 'KeyM',
    }),
    'Ctrl+Shift+M'
  );
  assert.equal(
    captureCameraVoiceShortcutFromEvent({
      ctrlKey: true,
      metaKey: false,
      altKey: false,
      shiftKey: false,
      key: 'Control',
      code: 'ControlLeft',
    }),
    null
  );

  assert.equal(
    formatLiveModifierPreview({
      ctrlKey: true,
      metaKey: false,
      altKey: false,
      shiftKey: true,
    }),
    'Ctrl + Shift + …'
  );
  assert.equal(
    doesKeyEventMatchCameraShortcut(
      {
        ctrlKey: false,
        metaKey: false,
        altKey: true,
        shiftKey: false,
        key: '2',
        code: 'Digit2',
      },
      'Alt+2'
    ),
    true
  );

  // Custom quick-action shortcut map normalization, collision-free swap, and matching
  const normalizedMap = normalizeQuickActionShortcuts(
    { play_pause: 'alt+7', open_camera: 'ctrl+shift+f' },
    'Alt+9'
  );
  assert.equal(normalizedMap.camera_voice, 'Alt+9');
  assert.equal(normalizedMap.play_pause, 'Alt+7');
  assert.equal(normalizedMap.open_camera, 'Ctrl+Shift+F');
  assert.equal(normalizedMap.toggle_expand, DEFAULT_QUICK_ACTION_SHORTCUTS.toggle_expand);

  const swapResult = assignQuickActionShortcut(normalizedMap, 'toggle_expand', 'Alt+7');
  assert.equal(swapResult.swappedWith, 'play_pause');
  assert.equal(swapResult.updated.toggle_expand, 'Alt+7');
  assert.equal(swapResult.updated.play_pause, DEFAULT_QUICK_ACTION_SHORTCUTS.toggle_expand);

  assert.equal(
    findMatchingQuickActionShortcut(
      {
        ctrlKey: false,
        metaKey: false,
        altKey: true,
        shiftKey: false,
        key: '7',
        code: 'Digit7',
      },
      swapResult.updated
    ),
    'toggle_expand'
  );

  assert.equal(matchCameraVoiceCommand('Abrir cámara').matched, true);
  assert.equal(matchCameraVoiceCommand('abre la camara por favor').matched, true);
  assert.equal(matchCameraVoiceCommand('encender cámara').matched, true);
  assert.equal(matchCameraVoiceCommand('open camera').matched, true);
  assert.equal(matchCameraVoiceCommand('reproducir música').matched, false);
  assert.equal(matchCameraVoiceCommand('').matched, false);
});

test('sfx engine normalizes config, builds Glass Marimba harmonics, and enforces cooldown/mute/silent-focus gates', async () => {
  const {
    buildGlassMarimbaNotes,
    DEFAULT_NOTCH_SFX_CONFIG,
    normalizeNotchSfxConfig,
    resolveSfxTriggerPlan,
    SFX_CATEGORY_DEFINITIONS,
  } = await import('./sfx');

  assert.equal(DEFAULT_NOTCH_SFX_CONFIG.enabled, true);
  assert.equal(DEFAULT_NOTCH_SFX_CONFIG.volume, 45);
  assert.equal(SFX_CATEGORY_DEFINITIONS.length, 6);

  const clamped = normalizeNotchSfxConfig({
    enabled: true,
    volume: 140,
    categories: { notifications: false },
  });
  assert.equal(clamped.volume, 100);
  assert.equal(clamped.categories.notifications, false);
  assert.equal(clamped.categories.moduleOpen, true);

  // Muted or 0 volume yields null
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'module_open',
      config: { ...DEFAULT_NOTCH_SFX_CONFIG, enabled: false },
      nowMs: 1000,
      lastPlayedByEvent: {},
    }),
    null
  );
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'module_open',
      config: { ...DEFAULT_NOTCH_SFX_CONFIG, volume: 0 },
      nowMs: 1000,
      lastPlayedByEvent: {},
    }),
    null
  );

  // Disabled category suppresses event while keeping other categories active
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'notification',
      config: clamped,
      nowMs: 1000,
      lastPlayedByEvent: {},
    }),
    null
  );

  // Silent focus suppresses automatic SFX unless bypassed for live preview
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'action_ring',
      config: DEFAULT_NOTCH_SFX_CONFIG,
      nowMs: 1000,
      lastPlayedByEvent: {},
      silentFocusActive: true,
    }),
    null
  );
  const previewPlan = resolveSfxTriggerPlan({
    eventId: 'action_ring',
    config: DEFAULT_NOTCH_SFX_CONFIG,
    nowMs: 1000,
    lastPlayedByEvent: {},
    silentFocusActive: true,
    bypassSilentFocus: true,
  });
  assert.ok(previewPlan !== null && previewPlan.notes.length >= 2);

  // Anti-fatigue cooldown blocks rapid repeated bursts inside cooldown window
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'module_open',
      config: DEFAULT_NOTCH_SFX_CONFIG,
      nowMs: 1050,
      lastPlayedByEvent: { module_open: 1000 },
    }),
    null
  );
  const afterCooldown = resolveSfxTriggerPlan({
    eventId: 'module_open',
    config: DEFAULT_NOTCH_SFX_CONFIG,
    nowMs: 1200,
    lastPlayedByEvent: { module_open: 1000 },
  });
  assert.ok(afterCooldown !== null);
  assert.ok(afterCooldown.masterGain > 0 && afterCooldown.masterGain <= 0.26);
  assert.equal(afterCooldown.lowpassHz, 4200);

  // All event notes have valid positive frequencies and harmonic partials
  for (const ev of [
    'module_open',
    'notification',
    'action_ring',
    'dictation_start',
    'dictation_done',
    'clipboard_open',
    'battery_charge',
    'battery_low',
    'pomodoro_done',
    'download_done',
    'hello_verified',
    'music_track',
  ] as const) {
    const notes = buildGlassMarimbaNotes(ev);
    assert.ok(notes.length >= 1, `Expected notes for ${ev}`);
    for (const n of notes) {
      assert.ok(n.freqHz > 200 && n.freqHz < 4000);
      assert.ok(n.harmonicRatio >= 2);
      assert.ok(n.attackSec > 0 && n.decaySec > 0.05);
    }
  }
});

test('fixed 1/4-res WebGL FBO sizing, decoupled telemetry store, and SFX prewarm behave deterministically', async () => {
  const { resolveFixedQuarterFboSize } = await import('./glow');
  const { prewarmNotchSfxAudioContext, DEFAULT_NOTCH_SFX_CONFIG } = await import('./sfx');
  const {
    DEFAULT_GLOW_READOUT,
    getGlowReadoutSnapshot,
    getTimerStatusSnapshot,
    publishGlowReadout,
    publishTimerStatus,
    subscribeTimerStatus,
    summarizeTransitionSample,
  } = await import('./telemetry');

  // Expanded vs slightly scaled envelope maps to stable 1/4-res FBO dimensions
  const fboSw = resolveFixedQuarterFboSize(620, 192, true);
  assert.equal(fboSw.canvasW, 160);
  assert.equal(fboSw.canvasH, 48);
  assert.equal(fboSw.depthW, 80);
  assert.equal(fboSw.depthH, 24);

  const fboCollapsedEnvelope = resolveFixedQuarterFboSize(144, 30, true);
  assert.ok(fboCollapsedEnvelope.canvasW >= 128 && fboCollapsedEnvelope.canvasH >= 40);
  assert.ok(fboCollapsedEnvelope.depthW >= 64 && fboCollapsedEnvelope.depthH >= 24);

  // Hardware path clamps within 1/4-res envelope limits
  const fboHw = resolveFixedQuarterFboSize(920, 320, false);
  assert.ok(fboHw.canvasW <= 240 && fboHw.canvasH <= 80);
  assert.ok(fboHw.depthW <= 128 && fboHw.depthH <= 48);

  // Telemetry store deduplicates identical timer status updates to avoid redundant renders
  let timerNotifications = 0;
  const unsub = subscribeTimerStatus(() => {
    timerNotifications++;
  });
  publishTimerStatus({ text: 'Timer: 4.0s', closed: false });
  publishTimerStatus({ text: 'Timer: 4.0s', closed: false });
  publishTimerStatus({ text: 'Timer: 3.9s', closed: false });
  unsub();
  assert.equal(timerNotifications, 2);
  assert.equal(getTimerStatusSnapshot().text, 'Timer: 3.9s');

  // Transition sample summary computes 60 FPS stability metrics accurately
  const steady60 = summarizeTransitionSample([16.6, 16.7, 16.5, 16.8, 16.6, 16.7], 6);
  assert.equal(steady60.avgFps, 60);
  assert.equal(steady60.minFps, 60);
  assert.equal(steady60.webglFps, 60);
  assert.equal(steady60.stableAt60, true);

  const droppedSample = summarizeTransitionSample([16.6, 48.0, 22.0], 2);
  assert.ok(droppedSample.avgFps < 55);
  assert.equal(droppedSample.stableAt60, false);

  publishGlowReadout({
    ...DEFAULT_GLOW_READOUT,
    fps: 60,
    webglFps: 60,
    frameMs: 16.7,
    maxFrameMs: 18.2,
    amp: 0.42,
    vel: 0.1,
    offscreenRes: 'WebGL FBO 1/4 (160×48)',
    lastTransitionDirection: 'open',
    lastTransitionScenario: 'Notch · Música',
    lastTransitionAvgFps: 60,
    lastTransitionMinFps: 58,
    lastTransitionWorstMs: 17.2,
    lastTransitionWebglFrames: 10,
  });
  assert.equal(getGlowReadoutSnapshot().offscreenRes, 'WebGL FBO 1/4 (160×48)');
  assert.equal(getGlowReadoutSnapshot().lastTransitionAvgFps, 60);

  // Prewarm safely returns false when muted or in headless node without window
  assert.equal(prewarmNotchSfxAudioContext({ ...DEFAULT_NOTCH_SFX_CONFIG, enabled: false }), false);
  assert.equal(prewarmNotchSfxAudioContext(DEFAULT_NOTCH_SFX_CONFIG), false);
});

test('in-engine WebGL 1/4 FPS tracker certifies 60 FPS expansion and preserves it across close cycles', async () => {
  const { createWebglFpsTracker, evaluateWebglExpansionCertification } = await import(
    './telemetry'
  );

  // Direct evaluator passes steady 60 FPS zero-realloc expansion and rejects drops/reallocs
  const steadyCert = evaluateWebglExpansionCertification({
    direction: 'open',
    scenario: 'Notch · Reposo',
    drawDtsMs: [16.6, 16.7, 16.6, 16.7, 16.6, 16.7],
    texReallocs: 0,
  });
  assert.equal(steadyCert.certified60Fps, true);
  assert.equal(steadyCert.avgFps, 60);
  assert.equal(steadyCert.texReallocs, 0);

  const reallocFail = evaluateWebglExpansionCertification({
    direction: 'open',
    scenario: 'Notch · Reposo',
    drawDtsMs: [16.6, 16.7, 16.6, 16.7],
    texReallocs: 1,
  });
  assert.equal(reallocFail.certified60Fps, false);

  const slowDropFail = evaluateWebglExpansionCertification({
    direction: 'open',
    scenario: 'Notch · Música',
    drawDtsMs: [16.7, 42.0, 38.0, 22.0],
    texReallocs: 0,
  });
  assert.equal(slowDropFail.certified60Fps, false);

  // Stateful tracker inside WebGL engine tracks draws, 1/4 FBO lock, and keeps lastExpand after close
  const tracker = createWebglFpsTracker();
  let t = 1000;
  for (let i = 0; i < 18; i++) {
    t += 16.67;
    tracker.recordDraw({
      nowMs: t,
      fboWidth: 160,
      fboHeight: 48,
      depthWidth: 80,
      depthHeight: 24,
      isTransitioning: false,
    });
  }
  for (let i = 0; i < 16; i++) {
    t += 16.67;
    tracker.recordDraw({
      nowMs: t,
      fboWidth: 160,
      fboHeight: 48,
      depthWidth: 80,
      depthHeight: 24,
      isTransitioning: true,
      direction: 'open',
      scenario: 'Isla · Música',
    });
  }
  // Settle expansion
  t += 16.67;
  let metrics = tracker.recordDraw({
    nowMs: t,
    fboWidth: 160,
    fboHeight: 48,
    depthWidth: 80,
    depthHeight: 24,
    isTransitioning: false,
  });
  assert.equal(metrics.fps, 60);
  assert.equal(metrics.isQuarterResLocked, true);
  assert.equal(metrics.texReallocs, 0);
  assert.ok(metrics.lastExpand !== null);
  assert.equal(metrics.lastExpand.certified60Fps, true);
  assert.equal(metrics.lastExpand.scenario, 'Isla · Música');

  // Subsequent close cycle settles lastClose without overwriting lastExpand
  for (let i = 0; i < 14; i++) {
    t += 16.67;
    tracker.recordDraw({
      nowMs: t,
      fboWidth: 160,
      fboHeight: 48,
      depthWidth: 80,
      depthHeight: 24,
      isTransitioning: true,
      direction: 'close',
      scenario: 'Isla · Música',
    });
  }
  t += 16.67;
  metrics = tracker.recordDraw({
    nowMs: t,
    fboWidth: 160,
    fboHeight: 48,
    depthWidth: 80,
    depthHeight: 24,
    isTransitioning: false,
  });
  assert.ok(metrics.lastClose !== null);
  assert.equal(metrics.lastClose.direction, 'close');
  assert.ok(metrics.lastExpand !== null);
  assert.equal(metrics.lastExpand.direction, 'open');
  assert.equal(metrics.lastExpand.certified60Fps, true);
});

test('expressive eye companion engine normalizes config, triggers idle sleep, resolves tint, and evaluates all 5 gestures cleanly', async () => {
  const {
    DEFAULT_NOTCH_EYE_CONFIG,
    NOTCH_EYE_GESTURE_DEFINITIONS,
    evaluateNotchEyePose,
    normalizeNotchEyeConfig,
    pickNextSpontaneousEyeMood,
    resolveCursorTargetForEyes,
    resolveNotchEyeColor,
    resolveNotchEyePersonalityProfile,
    shouldEnterSleepyIdle,
  } = await import('./eyes');

  assert.equal(NOTCH_EYE_GESTURE_DEFINITIONS.length, 5);
  assert.equal(DEFAULT_NOTCH_EYE_CONFIG.enabled, true);
  assert.equal(DEFAULT_NOTCH_EYE_CONFIG.personality, 'balanced');
  assert.equal(DEFAULT_NOTCH_EYE_CONFIG.idleSleepSec, 25);

  // Config normalization & clamping
  const normalized = normalizeNotchEyeConfig({
    enabled: false,
    personality: 'playful',
    idleSleepSec: 4,
    styleMode: 'wallpaper_tint',
    gestures: { wink: false, starry: true },
  });
  assert.equal(normalized.enabled, false);
  assert.equal(normalized.personality, 'playful');
  assert.equal(normalized.idleSleepSec, 10);
  assert.equal(normalized.styleMode, 'wallpaper_tint');
  assert.equal(normalized.gestures.wink, false);
  assert.equal(normalized.gestures.happy, true);
  assert.equal(normalized.gestures.starry, true);

  // Personality profiles scale frequency & tilt cleanly
  const calmProf = resolveNotchEyePersonalityProfile('calm');
  const playfulProf = resolveNotchEyePersonalityProfile('playful');
  assert.ok(playfulProf.spontaneousMinSec < calmProf.spontaneousMinSec);
  assert.ok(playfulProf.doubleBlinkRatio > calmProf.doubleBlinkRatio);
  assert.ok(playfulProf.maxTiltDeg > calmProf.maxTiltDeg);

  // Spontaneous pool respects disabled toggle and enabled gesture switches
  assert.equal(pickNextSpontaneousEyeMood(normalized, 0.5), 'blink');
  const enabledAllDisabled = normalizeNotchEyeConfig({
    enabled: true,
    doubleBlinkEnabled: true,
    gestures: { wink: false, happy: false, curious: false, sleepy: false, starry: false },
  });
  assert.equal(pickNextSpontaneousEyeMood(enabledAllDisabled, 0.5), 'double_blink');

  const playfulOnlyStarry = normalizeNotchEyeConfig({
    enabled: true,
    personality: 'playful',
    gestures: { wink: false, happy: false, curious: false, sleepy: true, starry: true },
  });
  assert.equal(pickNextSpontaneousEyeMood(playfulOnlyStarry, 0.5), 'starry');

  // Idle / Silent Focus sleep gating
  assert.equal(
    shouldEnterSleepyIdle({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      idleMs: 12_000,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    false
  );
  assert.equal(
    shouldEnterSleepyIdle({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      idleMs: 26_000,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    true
  );
  assert.equal(
    shouldEnterSleepyIdle({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      idleMs: 200,
      silentFocusActive: true,
      hasActiveManualPreview: false,
    }),
    true
  );
  assert.equal(
    shouldEnterSleepyIdle({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      idleMs: 30_000,
      silentFocusActive: true,
      hasActiveManualPreview: true,
    }),
    false
  );

  // High-contrast OLED color & wallpaper tint blend
  assert.equal(resolveNotchEyeColor('oled_white', [[255, 0, 128]]), '#FFFFFF');
  assert.equal(resolveNotchEyeColor('wallpaper_tint', [[10, 20, 30], [55, 155, 255]]), 'rgb(215, 235, 255)');

  // Pose evaluator covers all 5 expressive moods cleanly
  const winkPose = evaluateNotchEyePose({
    mood: 'wink',
    moodProgress: 0.5,
    blinkFactor: 0,
    curX: 1,
    curY: 0,
    timeSec: 2,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  assert.ok(winkPose.winkArcOpacity > 0.9 && winkPose.rightPillOpacity < 0.1 && winkPose.leftPillOpacity === 1);
  assert.ok(winkPose.clusterRotateDeg < 0);

  const happyPose = evaluateNotchEyePose({
    mood: 'happy',
    moodProgress: 0.5,
    blinkFactor: 0,
    curX: 0,
    curY: 0,
    timeSec: 2,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  assert.ok(happyPose.happyOpacity > 0.9 && happyPose.leftPillOpacity < 0.1 && happyPose.rightPillOpacity < 0.1);

  const curiousPose = evaluateNotchEyePose({
    mood: 'curious',
    moodProgress: 0.5,
    blinkFactor: 0,
    curX: 0,
    curY: 0,
    timeSec: 2,
    maxTiltDeg: 5,
    pointerBiasX: 0.8,
    reducedMotion: false,
  });
  assert.ok(curiousPose.leftScaleY < 0.7 && curiousPose.rightScaleY > 1.05 && curiousPose.clusterRotateDeg > 0);

  const sleepyPose = evaluateNotchEyePose({
    mood: 'sleepy',
    moodProgress: 0.5,
    blinkFactor: 0,
    curX: 0,
    curY: 0,
    timeSec: 2,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  assert.ok(sleepyPose.sleepyOpacity > 0.9 && sleepyPose.leftPillOpacity < 0.1);

  const starryPose = evaluateNotchEyePose({
    mood: 'starry',
    moodProgress: 0.5,
    blinkFactor: 0,
    curX: 0,
    curY: 0,
    timeSec: 2,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  assert.ok(starryPose.starryOpacity > 0.9 && starryPose.starryScale > 0.9);

  // Reduced motion zeroes gaze offset
  const reducedGaze = resolveCursorTargetForEyes({
    config: DEFAULT_NOTCH_EYE_CONFIG,
    pointerX: 900,
    pointerY: 200,
    pointerActive: true,
    anchorX: 720,
    anchorY: 18,
    reducedMotion: true,
  });
  assert.equal(reducedGaze.x, 0);
  assert.equal(reducedGaze.y, 0);
  assert.equal(reducedGaze.proximity, 0);
});

test('smartDictationEngine normalizes audio MIME types, builds bilingual SMART prompts, sanitizes output, and formats Smart Paste boundaries', async () => {
  const {
    DEFAULT_DICTATION_PLACEMENT,
    GEMINI_TRANSCRIBE_MODEL,
    MAX_DICTATION_AUDIO_BYTES,
    buildSmartDictationPrompt,
    buildSmartPastePreview,
    countTranscriptWords,
    normalizeAudioMimeType,
    normalizeDictationPlacement,
    resolveTopDictationView,
    sanitizeTranscribedText,
    validateAudioUploadCandidate,
  } = await import('./dictation');

  assert.equal(GEMINI_TRANSCRIBE_MODEL, 'gemini-transcribe-1');
  assert.equal(DEFAULT_DICTATION_PLACEMENT, 'top_pill');

  // 3-mode dictation placement normalization & legacy 'top' migration
  assert.equal(normalizeDictationPlacement('top'), 'top_pill');
  assert.equal(normalizeDictationPlacement('top_pill'), 'top_pill');
  assert.equal(normalizeDictationPlacement('top_card'), 'top_card');
  assert.equal(normalizeDictationPlacement('side'), 'side');
  assert.equal(normalizeDictationPlacement('unknown_mode'), 'top_pill');
  assert.equal(normalizeDictationPlacement(undefined), 'top_pill');
  assert.equal(resolveTopDictationView('top_pill'), 'dict_compact');
  assert.equal(resolveTopDictationView('top_card'), 'dict_listening');
  assert.equal(resolveTopDictationView('side'), 'dict_compact');

  // Codec suffix stripping & extension fallback
  assert.equal(normalizeAudioMimeType('audio/webm;codecs=opus'), 'audio/webm');
  assert.equal(normalizeAudioMimeType('audio/mpeg', 'voice.mp3'), 'audio/mp3');
  assert.equal(normalizeAudioMimeType('audio/x-m4a', 'nota.m4a'), 'audio/mp4');
  assert.equal(normalizeAudioMimeType('', 'grabacion.ogg'), 'audio/ogg');
  assert.equal(normalizeAudioMimeType('application/pdf', 'doc.pdf'), null);

  // Upload validation
  assert.equal(validateAudioUploadCandidate({ name: 'empty.webm', type: 'audio/webm', size: 0 }).valid, false);
  assert.equal(
    validateAudioUploadCandidate({ name: 'big.wav', type: 'audio/wav', size: MAX_DICTATION_AUDIO_BYTES + 10 }).valid,
    false
  );
  assert.equal(
    validateAudioUploadCandidate({ name: 'test.m4a', type: '', size: 42_000 }).mimeType,
    'audio/mp4'
  );

  // Bilingual SMART prompts across all 3 cleanup profiles
  const autoPrompt = buildSmartDictationPrompt('Agent (auto)');
  const notesPrompt = buildSmartDictationPrompt('Clean Notes');
  const asrPrompt = buildSmartDictationPrompt('Parakeet ASR');
  assert.ok(autoPrompt.includes('Spanish') && autoPrompt.includes('English') && autoPrompt.includes('SMART'));
  assert.ok(notesPrompt.includes('bullet lines'));
  assert.ok(asrPrompt.includes('near-literal'));

  // Output sanitization strips accidental fences & wrapping quotes without altering inner punctuation
  assert.equal(sanitizeTranscribedText('```text\n"Reunión confirmada a las 10:00."\n```'), 'Reunión confirmada a las 10:00.');
  assert.equal(countTranscriptWords('Hola team, deploy listo.'), 4);

  // Smart Paste boundary spacing
  const midInsert = buildSmartPastePreview('Hola mundo', 4, 4, 'nuevo');
  assert.equal(midInsert.nextValue, 'Hola nuevo mundo');
  const endInsert = buildSmartPastePreview('Resumen:', 8, 8, 'todo listo.');
  assert.equal(endInsert.nextValue, 'Resumen: todo listo.');

  // Silence thresholds, dBFS / linear gain math, 0-token silent clip guard, and optional auto-stop
  const {
    DEFAULT_DICTATION_AUDIO_TUNING,
    DICTATION_SILENCE_PRESET_DB,
    createSilenceGateState,
    dbToLinearGain,
    normalizeDictationAudioTuning,
    resolveSilencePresetForDb,
    rmsToDbfs,
    shouldSkipSilentRecording,
    stepSilenceGateState,
  } = await import('./dictation');

  assert.equal(DEFAULT_DICTATION_AUDIO_TUNING.silencePreset, 'balanced');
  assert.equal(DEFAULT_DICTATION_AUDIO_TUNING.silenceThresholdDb, DICTATION_SILENCE_PRESET_DB.balanced);
  assert.equal(resolveSilencePresetForDb(-50), 'soft');
  assert.equal(resolveSilencePresetForDb(-42), 'balanced');
  assert.equal(resolveSilencePresetForDb(-32), 'strict');
  assert.equal(resolveSilencePresetForDb(-38), 'custom');

  const clampedTuning = normalizeDictationAudioTuning({
    silenceThresholdDb: -99,
    manualGainDb: 24,
    autoStopSilenceMs: 9999,
    blockSilentClips: true,
    autoStopOnSilence: true,
  });
  assert.equal(clampedTuning.silenceThresholdDb, -60);
  assert.equal(clampedTuning.manualGainDb, 12);
  assert.equal(clampedTuning.autoStopSilenceMs, 2500);

  assert.equal(rmsToDbfs(0), -96);
  assert.ok(Math.abs(rmsToDbfs(0.1) - -20) < 0.05);
  assert.ok(Math.abs(dbToLinearGain(0) - 1) < 1e-6);
  assert.ok(Math.abs(dbToLinearGain(6) - 1.99526) < 0.01);
  assert.ok(Math.abs(dbToLinearGain(12) - 3.98107) < 0.01);

  // Silent recording below -42 dB is skipped locally (0 Gemini tokens)
  const autoStopTuning = normalizeDictationAudioTuning({
    silenceThresholdDb: -42,
    blockSilentClips: true,
    autoStopOnSilence: true,
    autoStopSilenceMs: 1500,
  });
  let vadState = createSilenceGateState();
  for (let i = 0; i < 10; i++) {
    const step = stepSilenceGateState(vadState, { rms: 0.001, dtMs: 100, tuning: autoStopTuning });
    vadState = step.nextState;
    assert.equal(step.shouldAutoStop, false, 'Auto-stop must never fire before speech is detected');
  }
  assert.equal(shouldSkipSilentRecording(vadState, autoStopTuning), true);

  // Speaking above threshold marks clip valid and triggers auto-stop only after 1.5s sustained pause
  let spokenState = createSilenceGateState();
  for (let i = 0; i < 4; i++) {
    const step = stepSilenceGateState(spokenState, { rms: 0.08, dtMs: 100, tuning: autoStopTuning });
    spokenState = step.nextState;
    assert.equal(step.shouldAutoStop, false);
  }
  assert.equal(shouldSkipSilentRecording(spokenState, autoStopTuning), false);
  assert.equal(spokenState.hasSpoken, true);

  let triggeredAutoStop = false;
  for (let i = 0; i < 15; i++) {
    const step = stepSilenceGateState(spokenState, { rms: 0.001, dtMs: 100, tuning: autoStopTuning });
    spokenState = step.nextState;
    if (step.shouldAutoStop) triggeredAutoStop = true;
  }
  assert.equal(triggeredAutoStop, true);
});

test('transcribeAudioViaApi fails cleanly outside the native Tauri desktop host', async () => {
  const { transcribeAudioViaApi } = await import('./dictationClient');

  await assert.rejects(
    () =>
      transcribeAudioViaApi({
        base64Audio: Buffer.from('fake-webm-bytes').toString('base64'),
        mimeType: 'audio/webm',
        agentMode: 'Agent (auto)',
        durationSec: 2,
        language: 'es',
      }),
    /bóveda DPAPI/
  );

  await assert.rejects(
    () =>
      transcribeAudioViaApi({
        base64Audio: Buffer.from('fake-webm-bytes').toString('base64'),
        mimeType: 'audio/webm',
        agentMode: 'Agent (auto)',
        durationSec: 2,
        language: 'en',
      }),
    /DPAPI vault/
  );
});

test('computeCalibratedSilenceThreshold derives p85 ambient noise floor, acoustic profile, and optimal AEC/NS/auto-stop settings', async () => {
  const { computeCalibratedSilenceThreshold } = await import('./dictation');

  // Empty or non-finite samples return null
  assert.equal(computeCalibratedSilenceThreshold([]), null);
  assert.equal(computeCalibratedSilenceThreshold([Number.NaN, Number.POSITIVE_INFINITY]), null);

  // Studio quiet room (-56..-54 dB, low spread, no speakers) disables AEC & NS to preserve natural voice
  const studio = [-57, -56, -56, -55, -55, -55, -54, -54, -54, -53];
  const studioRes = computeCalibratedSilenceThreshold(studio, { isPlaybackActive: false });
  assert.ok(studioRes);
  assert.equal(studioRes.environmentProfile, 'studio_quiet');
  assert.equal(studioRes.recommendedEchoCancellation, false);
  assert.equal(studioRes.recommendedNoiseSuppression, false);
  assert.equal(studioRes.recommendedAutoStopMs, 2500);

  // Everyday room around -50 dB with a single transient spike (-18 dB) resolves to balanced (-42 dB) with AEC + NS
  const everyday = [-53, -52, -51, -50, -50, -50, -50, -50, -50, -18];
  const everydayRes = computeCalibratedSilenceThreshold(everyday);
  assert.ok(everydayRes);
  assert.equal(everydayRes.noiseFloorDb, -50);
  assert.equal(everydayRes.environmentProfile, 'everyday_room');
  assert.equal(everydayRes.recommendedThresholdDb, -42);
  assert.equal(everydayRes.recommendedPreset, 'balanced');
  assert.equal(everydayRes.recommendedEchoCancellation, true);
  assert.equal(everydayRes.recommendedNoiseSuppression, true);

  // Noisy office around -40 dB resolves to strict (-32 dB), AEC + NS on, brisk 1500 ms auto-stop
  const office = [-43, -42, -41, -40, -40, -40, -40, -39];
  const officeRes = computeCalibratedSilenceThreshold(office);
  assert.ok(officeRes);
  assert.equal(officeRes.environmentProfile, 'noisy_ambient');
  assert.equal(officeRes.recommendedThresholdDb, -32);
  assert.equal(officeRes.recommendedPreset, 'strict');
  assert.equal(officeRes.recommendedEchoCancellation, true);
  assert.equal(officeRes.recommendedAutoStopMs, 1500);

  // Echo / speaker bleed (active playback or high dynamic spread) enables AEC + extra headroom + 1500 ms auto-stop
  const echoRoom = [-54, -53, -52, -52, -51, -50, -48, -42, -39, -37];
  const echoRes = computeCalibratedSilenceThreshold(echoRoom);
  assert.ok(echoRes);
  assert.equal(echoRes.environmentProfile, 'echo_bleed');
  assert.equal(echoRes.recommendedEchoCancellation, true);
  assert.equal(echoRes.recommendedNoiseSuppression, true);
  assert.equal(echoRes.recommendedAutoStopMs, 1500);

  const playbackStudioRes = computeCalibratedSilenceThreshold(studio, { isPlaybackActive: true });
  assert.ok(playbackStudioRes);
  assert.equal(playbackStudioRes.environmentProfile, 'echo_bleed');
  assert.equal(playbackStudioRes.recommendedEchoCancellation, true);

  // Very loud ambient floor clamps cleanly to MAX_SILENCE_THRESHOLD_DB (-20 dB)
  const loud = [-24, -22, -21, -20, -19, -18];
  const loudRes = computeCalibratedSilenceThreshold(loud);
  assert.ok(loudRes);
  assert.equal(loudRes.recommendedThresholdDb, -20);
  assert.equal(loudRes.recommendedPreset, 'custom');

  // Digital silence dropouts (-96 dB) resolve cleanly to soft (-50 dB)
  const digitalSilence = [-96, -96, -96, -96];
  const silentRes = computeCalibratedSilenceThreshold(digitalSilence);
  assert.ok(silentRes);
  assert.equal(silentRes.recommendedThresholdDb, -50);
  assert.equal(silentRes.recommendedPreset, 'soft');
});

test('carousel visibility hides camera by default, preserves home, and normalizes persisted lists', async () => {
  const { MODULE_ORDER } = await import('../config/data');
  const {
    DEFAULT_HIDDEN_CAROUSEL_MODULES,
    normalizeHiddenCarouselModules,
    resolveVisibleCarouselModules,
  } = await import('./stage');

  assert.deepEqual(DEFAULT_HIDDEN_CAROUSEL_MODULES, ['camera']);
  const defaultVisible = resolveVisibleCarouselModules(MODULE_ORDER, DEFAULT_HIDDEN_CAROUSEL_MODULES);
  assert.equal(defaultVisible.includes('camera'), false);
  assert.equal(defaultVisible[0], 'home');

  // Even if someone passes 'home' or unknown IDs, 'home' is never hidden and invalid IDs are dropped
  const normalized = normalizeHiddenCarouselModules(['home', 'camera', 'camera', 'unknown_id'], MODULE_ORDER);
  assert.deepEqual(normalized, ['camera']);
  const alwaysHasHome = resolveVisibleCarouselModules(MODULE_ORDER, MODULE_ORDER);
  assert.deepEqual(alwaysHasHome, ['home']);
});

test('floating settings window centers cleanly and clamps inside viewport bounds', async () => {
  const { clampFloatingWindowPosition, computeCenteredWindowPosition } = await import('./stage');

  const centered = computeCenteredWindowPosition(
    { width: 1280, height: 720 },
    { width: 940, height: 648 }
  );
  assert.deepEqual(centered, { x: 170, y: 36 });

  // Dragging past top-left keeps safe 12px margin
  assert.deepEqual(
    clampFloatingWindowPosition({ x: -240, y: -90 }, { width: 1280, height: 720 }, { width: 940, height: 648 }),
    { x: 12, y: 12 }
  );

  // Dragging past bottom-right stops inside viewport bounds
  assert.deepEqual(
    clampFloatingWindowPosition({ x: 999, y: 999 }, { width: 1280, height: 720 }, { width: 940, height: 648 }),
    { x: 328, y: 60 }
  );

  // Narrow viewport keeps top title bar reachable without pushing top off-screen
  const narrow = clampFloatingWindowPosition(
    { x: 10, y: 900 },
    { width: 800, height: 500 },
    { width: 776, height: 450 }
  );
  assert.equal(narrow.x, 12);
  assert.equal(narrow.y, 38);
});

test('native monitor merging preserves per-monitor scale/shellStyle and resolves displayIndex', async () => {
  const { mergeNativeMonitorsWithProfiles, resolveActiveMonitorIdFromIndex } = await import('./scale');
  const existing = [
    {
      id: 'display-1',
      name: 'Old 1',
      roleLabel: 'Principal',
      resolutionLabel: '1920 × 1080',
      isPrimary: true,
      scale: 1.05 as const,
      shellStyle: 'island' as const,
    },
    {
      id: 'display-2',
      name: 'Old 2',
      roleLabel: 'Secundaria',
      resolutionLabel: '1920 × 1080',
      isPrimary: false,
      scale: 1.15 as const,
      shellStyle: 'notch' as const,
    },
  ];
  const merged = mergeNativeMonitorsWithProfiles(
    [
      { index: 0, id: 'display-1', name: 'Pantalla 1', width: 2560, height: 1440, isPrimary: true },
      { index: 1, id: 'display-2', name: 'Pantalla 2', width: 1920, height: 1080, isPrimary: false },
    ],
    existing,
    'notch'
  );

  assert.equal(merged.length, 2);
  assert.equal(merged[0].resolutionLabel, '2560 × 1440');
  assert.equal(merged[0].scale, 1.05);
  assert.equal(merged[0].shellStyle, 'island');
  assert.equal(merged[1].roleLabel, 'Externa');
  assert.equal(merged[1].scale, 1.15);

  assert.equal(resolveActiveMonitorIdFromIndex(merged, -1), 'display-1');
  assert.equal(resolveActiveMonitorIdFromIndex(merged, 1), 'display-2');
  assert.equal(resolveActiveMonitorIdFromIndex(merged, 99), 'display-1');
});

test('parseSettingsWindowParams resolves standalone mode, tab sanitization, calibration, and hidden flags', async () => {
  const { applyOptimisticSettingsAction, normalizeSettingsTabId, parseSettingsWindowParams } =
    await import('./settingsBridge');

  assert.deepEqual(parseSettingsWindowParams(''), {
    isStandalone: false,
    initialTab: 'general',
    triggerCalibration: false,
    startHidden: false,
  });

  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=dictation&calibrate=1'), {
    isStandalone: true,
    initialTab: 'dictation',
    triggerCalibration: true,
    startHidden: false,
  });

  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=audio&calibrate=1'), {
    isStandalone: true,
    initialTab: 'audio',
    triggerCalibration: true,
    startHidden: false,
  });

  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=security'), {
    isStandalone: true,
    initialTab: 'security',
    triggerCalibration: false,
    startHidden: false,
  });

  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=eyes'), {
    isStandalone: true,
    initialTab: 'eyes',
    triggerCalibration: false,
    startHidden: false,
  });

  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=appearance'), {
    isStandalone: true,
    initialTab: 'appearance',
    triggerCalibration: false,
    startHidden: false,
  });

  assert.equal(normalizeSettingsTabId('wallpaper'), 'appearance');
  assert.equal(normalizeSettingsTabId('sfx'), 'audio');
  assert.equal(normalizeSettingsTabId('ring'), 'shortcuts');
  assert.equal(normalizeSettingsTabId('plugins'), 'general');
  assert.equal(normalizeSettingsTabId('__invalid__'), 'general');

  assert.deepEqual(parseSettingsWindowParams('?window=settings&hidden=1'), {
    isStandalone: true,
    initialTab: 'general',
    triggerCalibration: false,
    startHidden: true,
  });

  // Invalid tab falls back safely to 'general'
  assert.deepEqual(parseSettingsWindowParams('?window=settings&tab=__invalid__'), {
    isStandalone: true,
    initialTab: 'general',
    triggerCalibration: false,
    startHidden: false,
  });

  // Optimistic updates for continuous sliders and toggles converge without mutating source
  const baseSnapshot = {
    settingsGlowLevel: 0.4,
    notchSurfaceOpacity: 82,
    effectiveNotchOpacity: 82,
    sideVolume: 50,
    sideBrightness: 70,
    musicBeatSync: false,
    hiddenCarouselModules: ['camera'],
    spring: {
      stiffness: 280,
      damping: 26,
      intensity: 0.85,
      refraction: 0.5,
      chromaticIntensity: 0.45,
    },
  } as unknown as import('./settingsBridge').SettingsSnapshotPayload;

  const afterGlow = applyOptimisticSettingsAction(baseSnapshot, {
    type: 'changeSettingsGlowLevel',
    value: 0.85,
  });
  assert.equal(afterGlow.settingsGlowLevel, 0.85);
  assert.equal(baseSnapshot.settingsGlowLevel, 0.4);

  const afterSpring = applyOptimisticSettingsAction(afterGlow, {
    type: 'springChange',
    patch: { refraction: 0.9 },
  });
  assert.equal(afterSpring.spring.refraction, 0.9);
  assert.equal(afterSpring.spring.stiffness, 280);

  const afterHomeToggle = applyOptimisticSettingsAction(afterSpring, {
    type: 'toggleCarouselModule',
    id: 'home',
  });
  assert.deepEqual(afterHomeToggle.hiddenCarouselModules, ['camera']);

  const afterProfile = applyOptimisticSettingsAction(afterHomeToggle, {
    type: 'selectAskAiProfile',
    profile: 'balanced',
  });
  assert.equal(afterProfile.askAiProfile, 'balanced');
});

test('Phase 3 defaults omit demo Shelf/Todos and dictationClient routes via native ai_transcribe_audio on desktop', async () => {
  const { INITIAL_SHELF_FILES, INITIAL_TODOS } = await import('../config/data');
  assert.deepEqual(INITIAL_SHELF_FILES, []);
  assert.deepEqual(INITIAL_TODOS, []);

  const { transcribeAudioViaApi } = await import('./dictationClient');
  const { loadLocaleMessages } = await import('../i18n');
  await loadLocaleMessages('es');
  const prevWin = (globalThis as { window?: unknown }).window;
  let invokedCmd = '';
  let invokedArgs: Record<string, unknown> | undefined;

  (globalThis as { window: unknown }).window = {
    __TAURI_INTERNALS__: {
      invoke: async (cmd: string, args?: Record<string, unknown>) => {
        invokedCmd = cmd;
        invokedArgs = args;
        return {
          ok: true,
          data: {
            text: 'Texto dictado vía DPAPI Rust.',
            agentMode: 'Agent (auto)',
            durationSec: 4,
            model: 'gemini-2.5-flash',
          },
        };
      },
    },
  };

  try {
    const res = await transcribeAudioViaApi({
      base64Audio: Buffer.from('audio-bytes').toString('base64'),
      mimeType: 'audio/webm;codecs=opus',
      agentMode: 'Agent (auto)',
      durationSec: 4,
    });
    assert.equal(invokedCmd, 'ai_transcribe_audio');
    assert.equal(invokedArgs?.mimeType, 'audio/webm;codecs=opus');
    assert.equal(res.text, 'Texto dictado vía DPAPI Rust.');
    assert.equal(res.model, 'gemini-2.5-flash');

    (globalThis as { window: unknown }).window = {
      __TAURI_INTERNALS__: {
        invoke: async () => ({
          ok: false,
          error: {
            code: 'VAULT_NOT_FOUND',
            message: 'Missing key',
            recoverable: true,
          },
        }),
      },
    };
    await assert.rejects(
      () =>
        transcribeAudioViaApi({
          base64Audio: Buffer.from('audio-bytes').toString('base64'),
          mimeType: 'audio/webm',
          agentMode: 'Clean Notes',
          durationSec: 2,
        }),
      /bóveda DPAPI/i
    );
  } finally {
    if (prevWin === undefined) {
      delete (globalThis as { window?: unknown }).window;
    } else {
      (globalThis as { window: unknown }).window = prevWin;
    }
  }
});

test('Phase N1 notification helpers respect auto-open, silent focus, dictation, and agent gates', async () => {
  const { notificationDotForLevel, shouldAutoOpenNotchOnAlert } = await import('./nativeIpc');

  assert.equal(notificationDotForLevel('success'), '#34D399');
  assert.equal(notificationDotForLevel('warning'), '#F59E0B');
  assert.equal(notificationDotForLevel('error'), '#F43F5E');
  assert.equal(notificationDotForLevel('info'), '#818CF8');

  assert.equal(
    shouldAutoOpenNotchOnAlert({
      autoOpenOnAlert: true,
      isSilentFocusActive: false,
      currentView: 'home',
    }),
    true
  );
  assert.equal(
    shouldAutoOpenNotchOnAlert({
      autoOpenOnAlert: false,
      isSilentFocusActive: false,
      currentView: 'home',
    }),
    false
  );
  assert.equal(
    shouldAutoOpenNotchOnAlert({
      autoOpenOnAlert: true,
      isSilentFocusActive: true,
      currentView: 'home',
    }),
    false
  );
  assert.equal(
    shouldAutoOpenNotchOnAlert({
      autoOpenOnAlert: true,
      isSilentFocusActive: false,
      currentView: 'dict_listening',
    }),
    false
  );
  assert.equal(
    shouldAutoOpenNotchOnAlert({
      autoOpenOnAlert: true,
      isSilentFocusActive: false,
      currentView: 'agents',
    }),
    false
  );
});

test('Auto-collapse atomic hover helpers prevent Dock/Popover deadlocks and clear peek on native leave', async () => {
  const {
    NATIVE_HOVER_COLLAPSE_DELAY_MS,
    resolveAtomicLeaveCleanup,
    shouldIgnoreStaleDomEnter,
  } = await import('../hooks/useWindowOverlay');
  const { extractTopNotchHitRects } = await import('./nativeIpc');

  assert.equal(NATIVE_HOVER_COLLAPSE_DELAY_MS, 160);

  // Stale DOM mouseenter must be ignored on native desktop once Rust reports nativeTopHovered=false
  assert.equal(
    shouldIgnoreStaleDomEnter({
      nativeDesktop: true,
      fullCapture: false,
      nativeTopHovered: false,
    }),
    true
  );
  // Allowed when nativeTopHovered is true, during fullCapture, or outside native desktop
  assert.equal(
    shouldIgnoreStaleDomEnter({
      nativeDesktop: true,
      fullCapture: false,
      nativeTopHovered: true,
    }),
    false
  );
  assert.equal(
    shouldIgnoreStaleDomEnter({
      nativeDesktop: true,
      fullCapture: true,
      nativeTopHovered: false,
    }),
    false
  );
  assert.equal(
    shouldIgnoreStaleDomEnter({
      nativeDesktop: false,
      fullCapture: false,
      nativeTopHovered: false,
    }),
    false
  );

  // Native leave atomically clears hover, Dock hover, Dock popover, and active alert/Pomodoro peek
  assert.deepEqual(resolveAtomicLeaveCleanup('native', true), {
    isHovering: false,
    isDockZoneHovered: false,
    isDockDirectHovered: false,
    isDockPopoverOpen: false,
    alertPeekActive: false,
  });

  // DOM leave clears hover/Dock/popover while preserving alertPeekActive if native never entered
  assert.deepEqual(resolveAtomicLeaveCleanup('dom', true), {
    isHovering: false,
    isDockZoneHovered: false,
    isDockDirectHovered: false,
    isDockPopoverOpen: false,
    alertPeekActive: true,
  });

  // Dock bridge and "More" popover (y > 140) remain included in topRects via role='dock'
  const topRects = extractTopNotchHitRects([
    { x: 700, y: 0, width: 520, height: 156, role: 'top' },
    { x: 790, y: 156, width: 340, height: 12, role: 'dock' },
    { x: 834, y: 212, width: 252, height: 180, role: 'dock' },
    { x: 1880, y: 400, width: 32, height: 120, role: 'side' },
  ]);
  assert.equal(topRects.length, 3);
  assert.deepEqual(topRects[2], { x: 834, y: 212, width: 252, height: 180 });
});

test('hasActiveSyncedLyrics and Block A view sizing match resting Pill and dict_compact rules', () => {
  // Native desktop requires active playback, non-empty music, lyrics present, and synced status
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: true,
      musicEmpty: false,
      lyricsCount: 4,
      lyricsStatus: 'synced',
      nativeDesktop: true,
    }),
    true
  );
  for (const status of ['idle', 'loading', 'plain', 'unavailable'] as const) {
    assert.equal(
      hasActiveSyncedLyrics({
        isPlaying: true,
        musicEmpty: false,
        lyricsCount: 4,
        lyricsStatus: status,
        nativeDesktop: true,
      }),
      false
    );
  }
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: false,
      musicEmpty: false,
      lyricsCount: 4,
      lyricsStatus: 'synced',
      nativeDesktop: true,
    }),
    false
  );
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: true,
      musicEmpty: true,
      lyricsCount: 4,
      lyricsStatus: 'synced',
      nativeDesktop: true,
    }),
    false
  );
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: true,
      musicEmpty: false,
      lyricsCount: 0,
      lyricsStatus: 'synced',
      nativeDesktop: true,
    }),
    false
  );

  // Web studio preset tracks have undefined lyricsStatus and remain eligible while playing
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: true,
      musicEmpty: false,
      lyricsCount: 4,
      lyricsStatus: undefined,
      nativeDesktop: false,
    }),
    true
  );
  assert.equal(
    hasActiveSyncedLyrics({
      isPlaying: true,
      musicEmpty: false,
      lyricsCount: 4,
      lyricsStatus: 'plain',
      nativeDesktop: false,
    }),
    false
  );

  // Compact dictation pill width accommodates Mic, timer, Expand, Cancel, and Stop
  assert.equal(VIEW_CONFIG.dict_compact.w, 236);
  assert.equal(VIEW_CONFIG.dict_compact.h, 40);
  assert.equal(VIEW_CONFIG.pill.w, 388);
  assert.equal(VIEW_CONFIG.pill.h, 48);
});

test('Block B settings consistency: miniNotchIdleMode, spring clamping, battery SFX mapping, and TopTab module alignment', async () => {
  const {
    DEFAULT_SPRING_PARAMS,
    normalizeAuroraPresetId,
    normalizeHexColor,
    normalizeSpringParams,
  } = await import('./glow');
  const { DEFAULT_NOTCH_SFX_CONFIG, getCategoryForSfxEvent, resolveSfxTriggerPlan } = await import(
    './sfx'
  );
  const { applyOptimisticSettingsAction } = await import('./settingsBridge');
  const { TOP_MODULES } = await import('../components/settings/types');

  assert.equal(resolveMiniNotchMode(true, false, 'auto'), 'media_clock');
  assert.equal(resolveMiniNotchMode(true, false, 'ambient_eyes'), 'ambient_eyes');
  assert.equal(resolveMiniNotchMode(false, false, 'auto'), 'ambient_eyes');

  assert.deepEqual(normalizeSpringParams(null), DEFAULT_SPRING_PARAMS);
  assert.deepEqual(
    normalizeSpringParams({
      stiffness: 999,
      damping: 1,
      intensity: 2.5,
      refraction: -0.2,
      chromaticIntensity: 0.75,
    }),
    {
      stiffness: 420,
      damping: 4,
      intensity: 1.5,
      refraction: 0,
      chromaticIntensity: 0.75,
    }
  );

  assert.equal(normalizeAuroraPresetId('ice'), 'ice');
  assert.equal(normalizeAuroraPresetId('invalid_preset'), 'iridescent');
  assert.equal(normalizeHexColor('#38bdf8'), '#38BDF8');
  assert.equal(normalizeHexColor('not-hex', '#E879F9'), '#E879F9');

  assert.equal(getCategoryForSfxEvent('pomodoro_done'), 'battery');
  assert.equal(getCategoryForSfxEvent('hello_verified'), 'battery');
  assert.equal(
    resolveSfxTriggerPlan({
      eventId: 'pomodoro_done',
      config: {
        ...DEFAULT_NOTCH_SFX_CONFIG,
        categories: { ...DEFAULT_NOTCH_SFX_CONFIG.categories, battery: false },
      },
      nowMs: 5000,
      lastPlayedByEvent: {},
    }),
    null
  );

  assert.equal(
    TOP_MODULES.some((m) => m.id === 'lyrics'),
    false
  );
  assert.equal(
    TOP_MODULES.some((m) => m.id === 'music') && TOP_MODULES.some((m) => m.id === 'ai'),
    true
  );

  const snap = {
    miniNotchIdleMode: 'auto',
    spring: {
      stiffness: 300,
      damping: 20,
      intensity: 1.2,
      refraction: 0.8,
      chromaticIntensity: 0.9,
    },
  } as unknown as import('./settingsBridge').SettingsSnapshotPayload;
  const withEyes = applyOptimisticSettingsAction(snap, {
    type: 'selectMiniNotchIdleMode',
    mode: 'ambient_eyes',
  });
  assert.equal(withEyes.miniNotchIdleMode, 'ambient_eyes');
  const resetSpringSnap = applyOptimisticSettingsAction(withEyes, { type: 'resetSpring' });
  assert.deepEqual(resetSpringSnap.spring, DEFAULT_SPRING_PARAMS);
});

test('Camera mode stays expanded automatically, exits to prior module, and requests focusability in native desktop', async () => {
  const {
    resolveCameraExitTarget,
    shouldAutoStayExpandedForView,
    shouldOverlayBeFocusable,
  } = await import('../hooks/useWindowOverlay');

  assert.equal(shouldAutoStayExpandedForView('camera'), true);
  assert.equal(shouldAutoStayExpandedForView('agents'), true);
  assert.equal(shouldAutoStayExpandedForView('dict_listening'), true);
  assert.equal(shouldAutoStayExpandedForView('home'), false);
  assert.equal(shouldAutoStayExpandedForView('music'), false);
  assert.equal(shouldAutoStayExpandedForView('todo'), false);

  assert.equal(resolveCameraExitTarget('music'), 'music');
  assert.equal(resolveCameraExitTarget('todo'), 'todo');
  assert.equal(resolveCameraExitTarget('camera'), 'home');

  assert.equal(
    shouldOverlayBeFocusable({
      nativeDesktop: true,
      settingsModalOpen: false,
      clipboardOpen: false,
      isFocusLocked: false,
      isExpanded: true,
      view: 'camera',
    }),
    true
  );
  assert.equal(
    shouldOverlayBeFocusable({
      nativeDesktop: true,
      settingsModalOpen: false,
      clipboardOpen: false,
      isFocusLocked: false,
      isExpanded: true,
      view: 'music',
    }),
    false
  );
  assert.equal(
    shouldOverlayBeFocusable({
      nativeDesktop: true,
      settingsModalOpen: false,
      clipboardOpen: false,
      isFocusLocked: false,
      isExpanded: false,
      view: 'camera',
    }),
    false
  );
});

test('Bloque C restores Water with native IPC degradation, formats camera errors, and omits open_ring shortcut', async () => {
  const { resolveAvailableModulesForHost, resolveVisibleCarouselModules } = await import('./stage');
  const { formatCameraStreamError } = await import('./devices');
  const { loadLocaleMessages } = await import('../i18n');
  const { nativeWaterGetToday, nativeWaterAdd, nativeWaterReset } = await import('./nativeIpc');
  const { QUICK_ACTION_SHORTCUT_DEFINITIONS } = await import('./shortcuts');
  const { MODULE_ORDER } = await import('../config/data');
  await loadLocaleMessages('en');

  // 1. Water is visible again in both native desktop and web studio
  assert.equal(resolveAvailableModulesForHost(MODULE_ORDER, true).includes('water'), true);
  assert.equal(resolveAvailableModulesForHost(MODULE_ORDER, false).includes('water'), true);
  assert.equal(resolveVisibleCarouselModules(MODULE_ORDER, [], true).includes('water'), true);

  // 2. Native hydration IPC helpers degrade cleanly outside Tauri
  const todayRes = await nativeWaterGetToday();
  assert.equal(todayRes.ok, false);
  if (!todayRes.ok) assert.equal(todayRes.error.code, 'NATIVE_HOST_UNAVAILABLE');

  const addRes = await nativeWaterAdd({ amountMl: 250 });
  assert.equal(addRes.ok, false);
  if (!addRes.ok) assert.equal(addRes.error.code, 'NATIVE_HOST_UNAVAILABLE');

  const resetRes = await nativeWaterReset();
  assert.equal(resetRes.ok, false);
  if (!resetRes.ok) assert.equal(resetRes.error.code, 'NATIVE_HOST_UNAVAILABLE');

  // 3. Camera error formatter preserves err.name / err.message for user diagnostics
  const deniedMsg = formatCameraStreamError({
    name: 'NotAllowedError',
    message: 'Permission denied',
  });
  assert.ok(deniedMsg.includes('NotAllowedError'));
  assert.ok(deniedMsg.includes('Permission denied'));

  const busyMsg = formatCameraStreamError({
    name: 'NotReadableError',
    message: 'Device in use',
  });
  assert.ok(busyMsg.includes('NotReadableError'));
  assert.ok(busyMsg.includes('Device in use'));

  // 4. Action Ring shortcut (`open_ring`) is cleanly removed from quick action definitions
  assert.equal(
    QUICK_ACTION_SHORTCUT_DEFINITIONS.some((def) => (def.id as string) === 'open_ring'),
    false
  );
  assert.equal(QUICK_ACTION_SHORTCUT_DEFINITIONS.length, 6);
});

test('cameraFrame computes exact centered cover crops and removes symmetric driver black bars', async () => {
  const {
    CAMERA_ASPECT_RATIOS,
    computeCoverCropRect,
    computePreviewVideoLayout,
    detectSymmetricBlackBars,
    haveActiveBoundsChangedSignificantly,
    nextCameraAspectPreset,
    normalizeCameraAspectPreset,
  } = await import('./cameraFrame');

  const approxEqual = (actual: number, expected: number, eps = 0.01) => {
    assert.ok(
      Math.abs(actual - expected) <= eps,
      `expected ${actual} ≈ ${expected} (±${eps})`
    );
  };

  assert.equal(normalizeCameraAspectPreset('unexpected'), '1:1');
  assert.equal(nextCameraAspectPreset('1:1'), '4:3');
  assert.equal(nextCameraAspectPreset('4:3'), '16:9');
  assert.equal(nextCameraAspectPreset('16:9'), '1:1');

  // 1. Vertical 9:16 (720x1280) into 1:1, 4:3, and 16:9
  const vTo1_1 = computeCoverCropRect(720, 1280, CAMERA_ASPECT_RATIOS['1:1']);
  approxEqual(vTo1_1.sx, 0);
  approxEqual(vTo1_1.sy, 280);
  approxEqual(vTo1_1.sw, 720);
  approxEqual(vTo1_1.sh, 720);

  const vTo4_3 = computeCoverCropRect(720, 1280, CAMERA_ASPECT_RATIOS['4:3']);
  approxEqual(vTo4_3.sx, 0);
  approxEqual(vTo4_3.sw, 720);
  approxEqual(vTo4_3.sh, 540);
  approxEqual(vTo4_3.sy, 370);

  const vTo16_9 = computeCoverCropRect(720, 1280, CAMERA_ASPECT_RATIOS['16:9']);
  approxEqual(vTo16_9.sx, 0);
  approxEqual(vTo16_9.sw, 720);
  approxEqual(vTo16_9.sh, 405);
  approxEqual(vTo16_9.sy, 437.5);

  // 2. Horizontal 16:9 (1280x720) into 1:1, 4:3, and 16:9
  const hTo1_1 = computeCoverCropRect(1280, 720, CAMERA_ASPECT_RATIOS['1:1']);
  approxEqual(hTo1_1.sx, 280);
  approxEqual(hTo1_1.sy, 0);
  approxEqual(hTo1_1.sw, 720);
  approxEqual(hTo1_1.sh, 720);

  const hTo4_3 = computeCoverCropRect(1280, 720, CAMERA_ASPECT_RATIOS['4:3']);
  approxEqual(hTo4_3.sx, 160);
  approxEqual(hTo4_3.sy, 0);
  approxEqual(hTo4_3.sw, 960);
  approxEqual(hTo4_3.sh, 720);

  const hTo16_9 = computeCoverCropRect(1280, 720, CAMERA_ASPECT_RATIOS['16:9']);
  approxEqual(hTo16_9.sx, 0);
  approxEqual(hTo16_9.sy, 0);
  approxEqual(hTo16_9.sw, 1280);
  approxEqual(hTo16_9.sh, 720);

  // 3. 4:3 frame (640x480) containing centered pillarboxed vertical active region (270x480) -> 1:1 / 4:3 / 16:9
  const pillarboxBounds = { x: 185, y: 0, width: 270, height: 480 };
  const pTo1_1 = computeCoverCropRect(640, 480, CAMERA_ASPECT_RATIOS['1:1'], pillarboxBounds);
  approxEqual(pTo1_1.sx, 185);
  approxEqual(pTo1_1.sw, 270);
  approxEqual(pTo1_1.sh, 270);
  approxEqual(pTo1_1.sy, 105);

  const pTo4_3 = computeCoverCropRect(640, 480, CAMERA_ASPECT_RATIOS['4:3'], pillarboxBounds);
  approxEqual(pTo4_3.sx, 185);
  approxEqual(pTo4_3.sw, 270);
  approxEqual(pTo4_3.sh, 202.5);
  approxEqual(pTo4_3.sy, 138.75);

  const pTo16_9 = computeCoverCropRect(640, 480, CAMERA_ASPECT_RATIOS['16:9'], pillarboxBounds);
  approxEqual(pTo16_9.sx, 185);
  approxEqual(pTo16_9.sw, 270);
  approxEqual(pTo16_9.sh, 151.875);
  approxEqual(pTo16_9.sy, 164.0625);

  // Preview CSS layout preserves exact source aspect ratio and maps crop.sx to 0% left
  const previewLayout = computePreviewVideoLayout(640, 480, pTo1_1);
  approxEqual(previewLayout.widthPct / previewLayout.heightPct, 640 / 480, 0.001);
  approxEqual(previewLayout.leftPct, -(185 / 270) * 100);
  approxEqual(previewLayout.topPct, -(105 / 270) * 100);

  // 4. Symmetric pure-black pillarbox detection vs real dark room / asymmetric shadows / all-black frame
  const sw = 120;
  const sh = 68;
  const makeBuffer = (fn: (x: number, y: number) => [number, number, number]) => {
    const buf = new Uint8ClampedArray(sw * sh * 4);
    for (let y = 0; y < sh; y += 1) {
      for (let x = 0; x < sw; x += 1) {
        const [r, g, b] = fn(x, y);
        const idx = (y * sw + x) * 4;
        buf[idx] = r;
        buf[idx + 1] = g;
        buf[idx + 2] = b;
        buf[idx + 3] = 255;
      }
    }
    return buf;
  };

  // Symmetric pillarbox: 30 pure-black columns left & right
  const pillarBuf = makeBuffer((x) => (x < 30 || x >= 90 ? [2, 2, 2] : [180, 140, 120]));
  assert.deepEqual(detectSymmetricBlackBars(pillarBuf, sw, sh, 640, 480), {
    x: 160,
    y: 0,
    width: 320,
    height: 480,
  });

  // Real dark room (RGB ~12) must never be cropped
  const darkRoomBuf = makeBuffer(() => [12, 10, 14]);
  assert.equal(detectSymmetricBlackBars(darkRoomBuf, sw, sh, 640, 480), null);

  // Asymmetric dark curtain on left side only must never be cropped
  const asymBuf = makeBuffer((x) => (x < 30 ? [0, 0, 0] : [90, 90, 90]));
  assert.equal(detectSymmetricBlackBars(asymBuf, sw, sh, 640, 480), null);

  // All-black camera warmup frame must safely return null
  const allBlackBuf = makeBuffer(() => [0, 0, 0]);
  assert.equal(detectSymmetricBlackBars(allBlackBuf, sw, sh, 640, 480), null);

  // Anti-flicker 2% delta threshold guard
  assert.equal(
    haveActiveBoundsChangedSignificantly(
      { x: 160, y: 0, width: 320, height: 480 },
      { x: 164, y: 0, width: 312, height: 480 },
      640,
      480,
      0.02
    ),
    false
  );
  assert.equal(
    haveActiveBoundsChangedSignificantly(
      { x: 160, y: 0, width: 320, height: 480 },
      { x: 200, y: 0, width: 240, height: 480 },
      640,
      480,
      0.02
    ),
    true
  );
});

test('i18n dictionaries enforce 1:1 key & placeholder parity, locale detection, and settingsBridge language sync', async () => {
  const {
    detectSystemLanguage,
    getIntlLocale,
    isLocaleLoaded,
    loadLocaleMessages,
    normalizeAppLanguage,
    resolveInitialLanguage,
    translate,
  } = await import('../i18n');
  const { applyOptimisticSettingsAction } = await import('./settingsBridge');
  const { formatCameraStreamError } = await import('./devices');

  // 0. Dynamic locale loader populates and reuses the in-memory cache
  const [EN_MESSAGES, ES_MESSAGES] = await Promise.all([
    loadLocaleMessages('en'),
    loadLocaleMessages('es'),
  ]);
  assert.equal(isLocaleLoaded('en'), true);
  assert.equal(isLocaleLoaded('es'), true);
  assert.strictEqual(await loadLocaleMessages('en'), EN_MESSAGES);
  assert.strictEqual(await loadLocaleMessages('es'), ES_MESSAGES);

  // 1. Exact 1:1 key parity and non-empty values between EN and ES
  const enKeys = Object.keys(EN_MESSAGES).sort();
  const esKeys = Object.keys(ES_MESSAGES).sort();
  assert.deepEqual(enKeys, esKeys);

  const extractPlaceholders = (template: string): string[] => {
    const matches = template.match(/\{([a-zA-Z0-9_]+)\}/g) ?? [];
    return [...new Set(matches)].sort();
  };

  for (const key of enKeys as Array<keyof typeof EN_MESSAGES>) {
    const enVal = EN_MESSAGES[key];
    const esVal = ES_MESSAGES[key];
    assert.ok(enVal.trim().length > 0, `Empty EN translation for ${key}`);
    assert.ok(esVal.trim().length > 0, `Empty ES translation for ${key}`);
    assert.deepEqual(
      extractPlaceholders(enVal),
      extractPlaceholders(esVal),
      `Placeholder mismatch on key ${key}`
    );
  }

  // 2. Interpolation and Intl locale mapping
  assert.equal(
    translate('en', 'water.remainingToday', { ml: 750 }),
    '750 ml left today'
  );
  assert.equal(
    translate('es', 'water.remainingToday', { ml: 750 }),
    'Faltan 750 ml hoy'
  );
  assert.equal(getIntlLocale('en'), 'en-US');
  assert.equal(getIntlLocale('es'), 'es-ES');

  // 3. Option A language normalization & system autodetection
  assert.equal(normalizeAppLanguage('es-MX'), 'es');
  assert.equal(normalizeAppLanguage('en-GB'), 'en');
  assert.equal(normalizeAppLanguage('fr-FR'), null);
  assert.equal(detectSystemLanguage({ languages: ['es-ES', 'en-US'] }), 'es');
  assert.equal(detectSystemLanguage({ languages: ['en-US', 'es-ES'] }), 'en');
  assert.equal(detectSystemLanguage({ languages: ['fr-FR', 'es-ES'] }), 'en');
  assert.equal(detectSystemLanguage({ language: 'es-419' }), 'es');
  assert.equal(resolveInitialLanguage('en', { languages: ['es-ES'] }), 'en');
  assert.equal(resolveInitialLanguage(null, { languages: ['es-PE'] }), 'es');
  assert.equal(resolveInitialLanguage(undefined, { languages: ['de-DE'] }), 'en');

  // 4. Optimistic bridge action switches language immediately
  const baseSnapshot = { language: 'es' } as unknown as import('./settingsBridge').SettingsSnapshotPayload;
  const switched = applyOptimisticSettingsAction(baseSnapshot, {
    type: 'selectLanguage',
    language: 'en',
  });
  assert.equal(switched.language, 'en');

  // 5. Camera error helper localizes cleanly in both EN and ES
  const camErr = { name: 'NotAllowedError', message: 'Permission denied' };
  const enCamErr = formatCameraStreamError(camErr, 'en');
  const esCamErr = formatCameraStreamError(camErr, 'es');
  assert.ok(enCamErr.includes('Camera permission denied'));
  assert.ok(esCamErr.includes('Permiso de cámara denegado'));
});

test('i18n E2 coverage: sidebar lengths, localized IPC errors, validators, and audit locale', async () => {
  const { formatLocalizedNativeError, loadLocaleMessages } = await import('../i18n');
  const [EN_MESSAGES, ES_MESSAGES] = await Promise.all([
    loadLocaleMessages('en'),
    loadLocaleMessages('es'),
  ]);
  const { formatFormFactorLabel } = await import('./devices');
  const { validateWallpaperFile } = await import('./wallpaper');
  const { validateAudioUploadCandidate } = await import('./dictation');
  const { mapNativeAuditEntry } = await import('./nativeIpc');

  // 1. Settings sidebar group titles and 11 tab labels fit comfortably without truncation at 960x680
  const tabLabelKeys = [
    'settingsSidebar.tab.general.label',
    'settingsSidebar.tab.security.label',
    'settingsSidebar.tab.top.label',
    'settingsSidebar.tab.side.label',
    'settingsSidebar.tab.appearance.label',
    'settingsSidebar.tab.eyes.label',
    'settingsSidebar.tab.audio.label',
    'settingsSidebar.tab.dictation.label',
    'settingsSidebar.tab.shortcuts.label',
    'settingsSidebar.tab.connections.label',
    'settingsSidebar.tab.about.label',
  ] as const;

  for (const key of tabLabelKeys) {
    assert.ok(EN_MESSAGES[key].length <= 20, `EN label too long for ${key}: ${EN_MESSAGES[key]}`);
    assert.ok(ES_MESSAGES[key].length <= 20, `ES label too long for ${key}: ${ES_MESSAGES[key]}`);
  }

  // 2. All known IPC error codes localize cleanly in EN and ES without leaking raw English/Spanish mismatch
  const ipcCodes = [
    'VAULT_NOT_FOUND',
    'VAULT_CREDENTIAL_REVOKED',
    'VAULT_HELLO_CANCELLED',
    'VAULT_DPAPI_ERROR',
    'INVALID_REQUEST_OR_KEY',
    'PERMISSION_DENIED',
    'MODEL_NOT_FOUND',
    'RESOURCE_EXHAUSTED',
    'AI_NETWORK_ERROR',
    'GEMINI_API_ERROR',
    'EMPTY_AUDIO',
    'AUDIO_TOO_LARGE',
    'UNSUPPORTED_FORMAT',
    'INTERNAL_TASK_ERROR',
    'STORAGE_IO_ERROR',
    'INVALID_PAYLOAD',
  ];

  for (const code of ipcCodes) {
    const enMsg = formatLocalizedNativeError('en', code, 'raw fallback');
    const esMsg = formatLocalizedNativeError('es', code, 'raw fallback');
    assert.notEqual(enMsg, 'raw fallback', `Missing EN IPC translation for ${code}`);
    assert.notEqual(esMsg, 'raw fallback', `Missing ES IPC translation for ${code}`);
    assert.notEqual(enMsg, esMsg, `Identical EN/ES IPC translation for ${code}`);
  }
  assert.equal(formatLocalizedNativeError('en', 'UNKNOWN_CODE', 'Custom reason'), 'Custom reason');
  assert.equal(formatLocalizedNativeError('es', undefined, ''), ES_MESSAGES['ai.genericError']);

  // 3. Validators and hardware form-factor labels respect language
  assert.equal(formatFormFactorLabel('integrated', 'en'), 'Built-in');
  assert.equal(formatFormFactorLabel('integrated', 'es'), 'Integrado');

  const badWallpaper = validateWallpaperFile(
    { name: 'doc.txt', type: 'text/plain', size: 1024 },
    'en'
  );
  const badWallpaperEs = validateWallpaperFile(
    { name: 'doc.txt', type: 'text/plain', size: 1024 },
    'es'
  );
  assert.equal(badWallpaper.valid, false);
  assert.equal(badWallpaperEs.valid, false);
  assert.ok(badWallpaper.error?.includes('Unsupported format'));
  assert.ok(badWallpaperEs.error?.includes('Formato no compatible'));

  const badAudio = validateAudioUploadCandidate(
    { name: 'notes.pdf', type: 'application/pdf', size: 1024 },
    'en'
  );
  const badAudioEs = validateAudioUploadCandidate(
    { name: 'notes.pdf', type: 'application/pdf', size: 1024 },
    'es'
  );
  assert.equal(badAudio.valid, false);
  assert.equal(badAudioEs.valid, false);
  assert.equal(badAudio.error, EN_MESSAGES['err.dictation.uploadFormat']);
  assert.equal(badAudioEs.error, ES_MESSAGES['err.dictation.uploadFormat']);
  assert.notEqual(badAudio.error, badAudioEs.error);

  // 4. Audit timestamp formatting respects EN vs ES locale
  const rawAudit = {
    id: 'a1',
    timestampUtcMs: 1_700_000_000_000,
    channel: 'mcp' as const,
    client: 'Claude Desktop',
    action: 'read_status',
    outcome: 'ok' as const,
    payloadStored: false,
  };
  const enAudit = mapNativeAuditEntry(rawAudit, 'en-US');
  const esAudit = mapNativeAuditEntry(rawAudit, 'es-ES');
  assert.equal(typeof enAudit.timestamp, 'string');
  assert.equal(typeof esAudit.timestamp, 'string');
  assert.ok(enAudit.timestamp.length > 0 && esAudit.timestamp.length > 0);
});

test('Frente 2 extracted helpers: audioMappers and keyboard focus guards', async () => {
  const { clampPercent, mapWasapiSessionDto } = await import('../app/utils/audioMappers');
  const { NON_TEXT_FOCUS_INPUT_TYPES, isTextEntryFocusTarget } = await import(
    '../app/hooks/useKeyboardGuards'
  );

  assert.equal(clampPercent(-12), 0);
  assert.equal(clampPercent(49.6), 50);
  assert.equal(clampPercent(140), 100);

  const mapped = mapWasapiSessionDto({
    id: 'spotify',
    name: 'Spotify',
    channel: 'output',
    volume: 72,
    muted: false,
    accent: '#22c55e',
    glyph: 'music',
    pid: 4242,
  });
  assert.deepEqual(mapped, {
    id: 'spotify',
    name: 'Spotify',
    channel: 'output',
    volume: 72,
    muted: false,
    accent: '#22c55e',
    glyph: 'music',
  });

  assert.equal(NON_TEXT_FOCUS_INPUT_TYPES.has('range'), true);
  assert.equal(NON_TEXT_FOCUS_INPUT_TYPES.has('text'), false);
  assert.equal(isTextEntryFocusTarget(null), false);
});

test('Frente 4 unified entity ID generator produces unique prefixed string IDs', async () => {
  const { generateEntityId } = await import('../app/utils/idGenerator');
  const todoA = generateEntityId('todo');
  const todoB = generateEntityId('todo');
  const shelfA = generateEntityId('sh');

  assert.equal(typeof todoA, 'string');
  assert.equal(todoA.startsWith('todo-'), true);
  assert.notEqual(todoA, todoB);
  assert.equal(shelfA.startsWith('sh-'), true);
});

test('ambient.ts dispose() invokes WEBGL_lose_context.loseContext() and resets canvas dimensions to 0', async () => {
  const { createWebGLAmbientBackdrop } = await import('./ambient');

  const createMockCanvasAndGl = (supportLoseExt: boolean) => {
    let loseContextCalls = 0;
    let deletedBuffers = 0;
    let deletedPrograms = 0;
    let deletedShaders = 0;
    const listeners = new Map<string, Set<EventListenerOrEventListenerObject>>();

    const gl = {
      VERTEX_SHADER: 0x8b31,
      FRAGMENT_SHADER: 0x8b30,
      COMPILE_STATUS: 0x8b81,
      LINK_STATUS: 0x8b82,
      ARRAY_BUFFER: 0x8892,
      STATIC_DRAW: 0x88e4,
      COLOR_BUFFER_BIT: 0x4000,
      FLOAT: 0x1406,
      TRIANGLES: 0x0004,
      RENDERER: 0x1f01,
      getParameter: () => 'Mock GPU',
      createShader: () => ({}),
      shaderSource: () => {},
      compileShader: () => {},
      getShaderParameter: () => true,
      deleteShader: () => {
        deletedShaders += 1;
      },
      createProgram: () => ({}),
      attachShader: () => {},
      linkProgram: () => {},
      getProgramParameter: () => true,
      deleteProgram: () => {
        deletedPrograms += 1;
      },
      createBuffer: () => ({}),
      bindBuffer: () => {},
      bufferData: () => {},
      deleteBuffer: () => {
        deletedBuffers += 1;
      },
      getAttribLocation: () => 0,
      getUniformLocation: () => ({}),
      viewport: () => {},
      clearColor: () => {},
      clear: () => {},
      useProgram: () => {},
      enableVertexAttribArray: () => {},
      vertexAttribPointer: () => {},
      uniform2f: () => {},
      uniform1f: () => {},
      uniform3fv: () => {},
      drawArrays: () => {},
      getExtension: (name: string) =>
        supportLoseExt && name === 'WEBGL_lose_context'
          ? {
              loseContext: () => {
                loseContextCalls += 1;
              },
            }
          : null,
    };

    const canvas = {
      width: 320,
      height: 180,
      getContext: (kind: string) => (kind === 'webgl' ? gl : null),
      addEventListener: (type: string, fn: EventListenerOrEventListenerObject) => {
        const set = listeners.get(type) ?? new Set();
        set.add(fn);
        listeners.set(type, set);
      },
      removeEventListener: (type: string, fn: EventListenerOrEventListenerObject) => {
        listeners.get(type)?.delete(fn);
      },
    } as unknown as HTMLCanvasElement;

    return {
      canvas,
      getStats: () => ({
        loseContextCalls,
        deletedBuffers,
        deletedPrograms,
        deletedShaders,
        remainingListeners: Array.from(listeners.values()).reduce((sum, s) => sum + s.size, 0),
      }),
    };
  };

  // With WEBGL_lose_context supported
  const supported = createMockCanvasAndGl(true);
  const ctrl1 = createWebGLAmbientBackdrop(supported.canvas);
  assert.ok(ctrl1);
  ctrl1.dispose();
  assert.equal(supported.canvas.width, 0);
  assert.equal(supported.canvas.height, 0);
  assert.deepEqual(supported.getStats(), {
    loseContextCalls: 1,
    deletedBuffers: 1,
    deletedPrograms: 1,
    deletedShaders: 2,
    remainingListeners: 0,
  });

  // Without WEBGL_lose_context extension (failsafe)
  const unsupported = createMockCanvasAndGl(false);
  const ctrl2 = createWebGLAmbientBackdrop(unsupported.canvas);
  assert.ok(ctrl2);
  ctrl2.dispose();
  assert.equal(unsupported.canvas.width, 0);
  assert.equal(unsupported.canvas.height, 0);
  assert.equal(unsupported.getStats().loseContextCalls, 0);
  assert.equal(unsupported.getStats().remainingListeners, 0);
});

test('GlowLayer hibernation helpers hibernate under reducedMotion or !visible and wake cleanly on changes', async () => {
  const { shouldHibernateGlowFrame, shouldWakeHibernatedGlow } = await import('./glow');

  // Reduced motion hibernates immediately after rendering one static frame
  assert.equal(
    shouldHibernateGlowFrame({
      reducedMotion: true,
      silentIdleNow: false,
      silentIdleStartTs: null,
      now: 1000,
      hibernateDelayMs: 12_000,
    }),
    true
  );

  // Normal mode waits for the 12s silent collapsed idle threshold
  assert.equal(
    shouldHibernateGlowFrame({
      reducedMotion: false,
      silentIdleNow: true,
      silentIdleStartTs: 1000,
      now: 12_500,
      hibernateDelayMs: 12_000,
    }),
    false
  );
  assert.equal(
    shouldHibernateGlowFrame({
      reducedMotion: false,
      silentIdleNow: true,
      silentIdleStartTs: 1000,
      now: 13_000,
      hibernateDelayMs: 12_000,
    }),
    true
  );

  // Never wakes while aurora is hidden (!visible), even if visual props or reducedMotion change
  assert.equal(
    shouldWakeHibernatedGlow({
      visible: false,
      wasVisible: false,
      engineMode: 'webgl',
      reducedMotion: false,
      isSilentIdleCollapsed: false,
      visualPropsChanged: true,
    }),
    false
  );

  // Wakes when visible transitions false -> true (even under reducedMotion to snapshot the new view)
  assert.equal(
    shouldWakeHibernatedGlow({
      visible: true,
      wasVisible: false,
      engineMode: 'webgl',
      reducedMotion: true,
      isSilentIdleCollapsed: true,
      visualPropsChanged: false,
    }),
    true
  );

  // Stays hibernated under reducedMotion when visible and visual props are unchanged
  assert.equal(
    shouldWakeHibernatedGlow({
      visible: true,
      wasVisible: true,
      engineMode: 'webgl',
      reducedMotion: true,
      isSilentIdleCollapsed: false,
      visualPropsChanged: false,
    }),
    false
  );

  // Wakes under reducedMotion when visual props (palette, size, view) change
  assert.equal(
    shouldWakeHibernatedGlow({
      visible: true,
      wasVisible: true,
      engineMode: 'webgl',
      reducedMotion: true,
      isSilentIdleCollapsed: false,
      visualPropsChanged: true,
    }),
    true
  );

  // Wakes when reducedMotion turns off and notch is active (not silent idle collapsed)
  assert.equal(
    shouldWakeHibernatedGlow({
      visible: true,
      wasVisible: true,
      engineMode: 'webgl',
      reducedMotion: false,
      isSilentIdleCollapsed: false,
      visualPropsChanged: false,
    }),
    true
  );
});

test('ExpressiveEyes event-driven idle computes single next-event delay and avoids idle breathing drift', async () => {
  const {
    DEFAULT_NOTCH_EYE_CONFIG,
    computeNextIdleEyeEventDelayMs,
    evaluateNotchEyePose,
  } = await import('./eyes');

  // Resting idle pose has zero continuous breathing drift over time
  const idleT1 = evaluateNotchEyePose({
    mood: 'idle',
    moodProgress: 0,
    blinkFactor: 0,
    curX: 1.25,
    curY: 0.5,
    timeSec: 0.5,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  const idleT2 = evaluateNotchEyePose({
    mood: 'idle',
    moodProgress: 0,
    blinkFactor: 0,
    curX: 1.25,
    curY: 0.5,
    timeSec: 1.7,
    maxTiltDeg: 5,
    reducedMotion: false,
  });
  assert.equal(idleT1.clusterY, 0.5);
  assert.equal(idleT2.clusterY, 0.5);

  // Picks the soonest of blink, spontaneous gesture, and sleepy idle threshold
  assert.equal(
    computeNextIdleEyeEventDelayMs({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      prefersReducedMotion: false,
      blinkCountdownSec: 2.8,
      spontaneousCountdownSec: 6.4,
      idleMs: 1_000,
      hasActivityTracker: true,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    2800
  );

  // Picks spontaneous gesture when sooner than blink
  assert.equal(
    computeNextIdleEyeEventDelayMs({
      config: DEFAULT_NOTCH_EYE_CONFIG,
      prefersReducedMotion: false,
      blinkCountdownSec: 3.5,
      spontaneousCountdownSec: 1.25,
      idleMs: 1_000,
      hasActivityTracker: true,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    1250
  );

  // Picks remaining time to sleepy idle threshold when soonest
  assert.equal(
    computeNextIdleEyeEventDelayMs({
      config: { ...DEFAULT_NOTCH_EYE_CONFIG, idleSleepSec: 25 },
      prefersReducedMotion: false,
      blinkCountdownSec: 3.5,
      spontaneousCountdownSec: 6.0,
      idleMs: 24_200,
      hasActivityTracker: true,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    800
  );

  // Reduced motion skips blink/spontaneous timers, keeping only sleepy threshold if enabled
  assert.equal(
    computeNextIdleEyeEventDelayMs({
      config: { ...DEFAULT_NOTCH_EYE_CONFIG, idleSleepSec: 25 },
      prefersReducedMotion: true,
      blinkCountdownSec: 1.0,
      spontaneousCountdownSec: 1.0,
      idleMs: 5_000,
      hasActivityTracker: true,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    20_000
  );

  // Reduced motion with sleepy disabled returns null (no timer needed)
  assert.equal(
    computeNextIdleEyeEventDelayMs({
      config: {
        ...DEFAULT_NOTCH_EYE_CONFIG,
        gestures: { ...DEFAULT_NOTCH_EYE_CONFIG.gestures, sleepy: false },
      },
      prefersReducedMotion: true,
      blinkCountdownSec: 1.0,
      spontaneousCountdownSec: 1.0,
      idleMs: 5_000,
      hasActivityTracker: true,
      silentFocusActive: false,
      hasActiveManualPreview: false,
    }),
    null
  );
});

test('all six animation loops pause on document.hidden and clean up visibilitychange listeners', async () => {
  const { readFileSync } = await import('node:fs');
  const { resolve } = await import('node:path');

  const componentFiles = [
    'src/components/GlowLayer.tsx',
    'src/components/ExpressiveEyes.tsx',
    'src/components/RimGlow.tsx',
    'src/components/Backdrop.tsx',
    'src/components/SideNotch.tsx',
    'src/components/settings/EyesPreviewWebGLAura.tsx',
  ];

  for (const relPath of componentFiles) {
    const src = readFileSync(resolve(process.cwd(), relPath), 'utf8');
    assert.ok(
      src.includes("addEventListener('visibilitychange'"),
      `${relPath} must register a visibilitychange listener`
    );
    assert.ok(
      src.includes("removeEventListener('visibilitychange'"),
      `${relPath} must remove its visibilitychange listener on cleanup`
    );
    assert.ok(
      src.includes('document.hidden'),
      `${relPath} must check document.hidden`
    );
  }

  // ExpressiveEyes must no longer poll every 250ms while hidden or every 80ms in idle
  const eyesSrc = readFileSync(resolve(process.cwd(), 'src/components/ExpressiveEyes.tsx'), 'utf8');
  assert.ok(!eyesSrc.includes(', 250);'), 'ExpressiveEyes must not poll every 250ms while hidden');
  assert.ok(!eyesSrc.includes(', 80);'), 'ExpressiveEyes must not poll every 80ms in resting idle');
});



