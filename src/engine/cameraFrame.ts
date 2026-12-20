export type CameraAspectPreset = '1:1' | '4:3' | '16:9';

export const CAMERA_ASPECT_ORDER: ReadonlyArray<CameraAspectPreset> = ['1:1', '4:3', '16:9'];

export const CAMERA_ASPECT_RATIOS: Readonly<Record<CameraAspectPreset, number>> = {
  '1:1': 1,
  '4:3': 4 / 3,
  '16:9': 16 / 9,
};

export const CAMERA_ASPECT_STORAGE_KEY = 'luixiang:camera:aspect';

export interface ActiveFrameBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface CoverCropRect {
  sx: number;
  sy: number;
  sw: number;
  sh: number;
}

export interface PreviewVideoLayout {
  widthPct: number;
  heightPct: number;
  leftPct: number;
  topPct: number;
}

export function normalizeCameraAspectPreset(value: unknown): CameraAspectPreset {
  if (value === '4:3' || value === '16:9' || value === '1:1') {
    return value;
  }
  return '1:1';
}

export function nextCameraAspectPreset(current: CameraAspectPreset): CameraAspectPreset {
  const idx = CAMERA_ASPECT_ORDER.indexOf(current);
  if (idx === -1) return '1:1';
  return CAMERA_ASPECT_ORDER[(idx + 1) % CAMERA_ASPECT_ORDER.length];
}

function clampActiveBounds(
  sourceWidth: number,
  sourceHeight: number,
  activeBounds?: ActiveFrameBounds | null
): ActiveFrameBounds {
  if (!activeBounds) {
    return { x: 0, y: 0, width: sourceWidth, height: sourceHeight };
  }

  const x = Math.max(0, Math.min(sourceWidth - 1, activeBounds.x));
  const y = Math.max(0, Math.min(sourceHeight - 1, activeBounds.y));
  const maxWidth = Math.max(1, sourceWidth - x);
  const maxHeight = Math.max(1, sourceHeight - y);
  const width = Math.max(1, Math.min(maxWidth, activeBounds.width));
  const height = Math.max(1, Math.min(maxHeight, activeBounds.height));

  return { x, y, width, height };
}

/**
 * Computes an exact centered cover crop rectangle inside `sourceWidth x sourceHeight`
 * (or within `activeBounds` when driver pillarbox/letterbox bars are excluded) so the
 * resulting slice matches `targetAspect` with zero stretching or black bars.
 */
export function computeCoverCropRect(
  sourceWidth: number,
  sourceHeight: number,
  targetAspect: number,
  activeBounds?: ActiveFrameBounds | null
): CoverCropRect {
  const safeW = Number.isFinite(sourceWidth) && sourceWidth > 0 ? sourceWidth : 1;
  const safeH = Number.isFinite(sourceHeight) && sourceHeight > 0 ? sourceHeight : 1;
  const safeTargetAspect = Number.isFinite(targetAspect) && targetAspect > 0 ? targetAspect : 1;

  const bounds = clampActiveBounds(safeW, safeH, activeBounds);
  const activeAspect = bounds.width / bounds.height;

  let sw: number;
  let sh: number;
  if (activeAspect > safeTargetAspect) {
    sh = bounds.height;
    sw = bounds.height * safeTargetAspect;
  } else {
    sw = bounds.width;
    sh = bounds.width / safeTargetAspect;
  }

  const sx = bounds.x + (bounds.width - sw) / 2;
  const sy = bounds.y + (bounds.height - sh) / 2;

  return { sx, sy, sw, sh };
}

/**
 * Translates a `CoverCropRect` in source video coordinates into percentage CSS offsets
 * relative to a clipped `overflow-hidden` viewport, preserving WYSIWYG framing even when
 * driver pillarbox/letterbox margins exist.
 */
export function computePreviewVideoLayout(
  sourceWidth: number,
  sourceHeight: number,
  crop: CoverCropRect
): PreviewVideoLayout {
  const safeW = Number.isFinite(sourceWidth) && sourceWidth > 0 ? sourceWidth : 1;
  const safeH = Number.isFinite(sourceHeight) && sourceHeight > 0 ? sourceHeight : 1;
  const safeCropW = Number.isFinite(crop.sw) && crop.sw > 0 ? crop.sw : safeW;
  const safeCropH = Number.isFinite(crop.sh) && crop.sh > 0 ? crop.sh : safeH;

  return {
    widthPct: (safeW / safeCropW) * 100,
    heightPct: (safeH / safeCropH) * 100,
    leftPct: -(crop.sx / safeCropW) * 100,
    topPct: -(crop.sy / safeCropH) * 100,
  };
}

/**
 * Scans outer columns and rows of a downsampled RGBA buffer for symmetric pure-black
 * digital bars (`max(R, G, B) <= 4` across the entire column/row). Returns `null` when
 * no symmetric bars exist or if the frame is predominantly black (e.g. sensor warmup),
 * preventing false cropping in genuine dark rooms.
 */
export function detectSymmetricBlackBars(
  rgba: Uint8ClampedArray,
  sampleWidth: number,
  sampleHeight: number,
  sourceWidth: number,
  sourceHeight: number
): ActiveFrameBounds | null {
  if (
    sampleWidth < 8 ||
    sampleHeight < 8 ||
    sourceWidth <= 0 ||
    sourceHeight <= 0 ||
    rgba.length < sampleWidth * sampleHeight * 4
  ) {
    return null;
  }

  const MAX_BLACK_CHANNEL = 4;

  const isColumnPureBlack = (x: number): boolean => {
    for (let y = 0; y < sampleHeight; y += 1) {
      const idx = (y * sampleWidth + x) * 4;
      if (
        rgba[idx] > MAX_BLACK_CHANNEL ||
        rgba[idx + 1] > MAX_BLACK_CHANNEL ||
        rgba[idx + 2] > MAX_BLACK_CHANNEL
      ) {
        return false;
      }
    }
    return true;
  };

  const isRowPureBlack = (y: number): boolean => {
    const rowOffset = y * sampleWidth * 4;
    for (let x = 0; x < sampleWidth; x += 1) {
      const idx = rowOffset + x * 4;
      if (
        rgba[idx] > MAX_BLACK_CHANNEL ||
        rgba[idx + 1] > MAX_BLACK_CHANNEL ||
        rgba[idx + 2] > MAX_BLACK_CHANNEL
      ) {
        return false;
      }
    }
    return true;
  };

  let leftCols = 0;
  while (leftCols < sampleWidth && isColumnPureBlack(leftCols)) {
    leftCols += 1;
  }

  // Whole frame is black (auto-exposure startup / covered lens) — do not crop
  if (leftCols >= sampleWidth) {
    return null;
  }

  let rightCols = 0;
  while (rightCols < sampleWidth - leftCols && isColumnPureBlack(sampleWidth - 1 - rightCols)) {
    rightCols += 1;
  }

  let topRows = 0;
  while (topRows < sampleHeight && isRowPureBlack(topRows)) {
    topRows += 1;
  }
  if (topRows >= sampleHeight) {
    return null;
  }

  let bottomRows = 0;
  while (bottomRows < sampleHeight - topRows && isRowPureBlack(sampleHeight - 1 - bottomRows)) {
    bottomRows += 1;
  }

  const minBarCols = Math.max(2, Math.floor(sampleWidth * 0.03));
  const maxAsymCols = Math.max(2, Math.ceil(sampleWidth * 0.03));
  const hasSymmetricPillarbox =
    leftCols >= minBarCols &&
    rightCols >= minBarCols &&
    Math.abs(leftCols - rightCols) <= maxAsymCols;

  const minBarRows = Math.max(2, Math.floor(sampleHeight * 0.03));
  const maxAsymRows = Math.max(2, Math.ceil(sampleHeight * 0.03));
  const hasSymmetricLetterbox =
    topRows >= minBarRows &&
    bottomRows >= minBarRows &&
    Math.abs(topRows - bottomRows) <= maxAsymRows;

  if (!hasSymmetricPillarbox && !hasSymmetricLetterbox) {
    return null;
  }

  const activeSampleX = hasSymmetricPillarbox ? leftCols : 0;
  const activeSampleW = hasSymmetricPillarbox ? sampleWidth - leftCols - rightCols : sampleWidth;
  const activeSampleY = hasSymmetricLetterbox ? topRows : 0;
  const activeSampleH = hasSymmetricLetterbox ? sampleHeight - topRows - bottomRows : sampleHeight;

  if (activeSampleW < sampleWidth * 0.2 || activeSampleH < sampleHeight * 0.2) {
    return null;
  }

  const x = Math.round((activeSampleX / sampleWidth) * sourceWidth);
  const y = Math.round((activeSampleY / sampleHeight) * sourceHeight);
  const width = Math.max(1, Math.round((activeSampleW / sampleWidth) * sourceWidth));
  const height = Math.max(1, Math.round((activeSampleH / sampleHeight) * sourceHeight));

  return {
    x,
    y,
    width: Math.min(sourceWidth - x, width),
    height: Math.min(sourceHeight - y, height),
  };
}

export function haveActiveBoundsChangedSignificantly(
  prev: ActiveFrameBounds | null,
  next: ActiveFrameBounds | null,
  sourceWidth: number,
  sourceHeight: number,
  thresholdRatio = 0.02
): boolean {
  if (prev === null && next === null) return false;
  if (prev === null || next === null) return true;
  const safeW = Math.max(1, sourceWidth);
  const safeH = Math.max(1, sourceHeight);
  return (
    Math.abs(prev.x - next.x) / safeW > thresholdRatio ||
    Math.abs(prev.y - next.y) / safeH > thresholdRatio ||
    Math.abs(prev.width - next.width) / safeW > thresholdRatio ||
    Math.abs(prev.height - next.height) / safeH > thresholdRatio
  );
}
