export interface PerimeterGeometry {
  dLeft: string;
  dRight: string;
  approxHalfLength: number;
}

export interface PerimeterOptions {
  isIsland?: boolean;
  topRadius?: number;
  bottomCornersOnly?: boolean;
}

/**
 * Generates exact symmetric left & right outer-edge SVG paths inset by 0.75px
 * so a 1.5px stroke hugs the notch or floating island perimeter cleanly with zero corner artifacts.
 */
export function buildPerimeterPaths(
  w: number,
  h: number,
  r: number,
  options?: PerimeterOptions
): PerimeterGeometry {
  const inset = 0.75;
  const safeW = Math.max(4, w);
  const safeH = Math.max(4, h);

  if (options?.isIsland) {
    const safeTopR = Math.max(1, Math.min(options.topRadius ?? r, safeH / 2, safeW / 2));
    const safeBotR = Math.max(1, Math.min(r, safeH - safeTopR, safeW / 2));
    const arcTopR = Math.max(0.5, safeTopR - inset);
    const arcBotR = Math.max(0.5, safeBotR - inset);
    const halfW = safeW / 2;

    const dLeft = [
      `M ${halfW},${inset}`,
      `L ${safeTopR},${inset}`,
      `A ${arcTopR},${arcTopR} 0 0 0 ${inset},${safeTopR}`,
      `L ${inset},${safeH - safeBotR}`,
      `A ${arcBotR},${arcBotR} 0 0 0 ${safeBotR},${safeH - inset}`,
      `L ${halfW},${safeH - inset}`,
    ].join(' ');

    const dRight = [
      `M ${halfW},${inset}`,
      `L ${safeW - safeTopR},${inset}`,
      `A ${arcTopR},${arcTopR} 0 0 1 ${safeW - inset},${safeTopR}`,
      `L ${safeW - inset},${safeH - safeBotR}`,
      `A ${arcBotR},${arcBotR} 0 0 1 ${safeW - safeBotR},${safeH - inset}`,
      `L ${halfW},${safeH - inset}`,
    ].join(' ');

    const topHalf = Math.max(0, halfW - safeTopR);
    const topArc = (Math.PI * arcTopR) / 2;
    const vertical = Math.max(0, safeH - safeTopR - safeBotR);
    const botArc = (Math.PI * arcBotR) / 2;
    const bottomHalf = Math.max(0, halfW - safeBotR);
    const approxHalfLength = topHalf + topArc + vertical + botArc + bottomHalf;

    return { dLeft, dRight, approxHalfLength };
  }

  const safeR = Math.max(1, Math.min(r, safeH, safeW / 2));
  const arcR = Math.max(0.5, safeR - inset);
  const arc = (Math.PI * arcR) / 2;
  const bottomHalf = Math.max(0, safeW / 2 - safeR);

  if (options?.bottomCornersOnly) {
    const startY = safeH - safeR;
    const dLeft = `M ${inset},${startY} A ${arcR},${arcR} 0 0 0 ${safeR},${safeH - inset} L ${safeW / 2},${safeH - inset}`;
    const dRight = `M ${safeW - inset},${startY} A ${arcR},${arcR} 0 0 1 ${safeW - safeR},${safeH - inset} L ${safeW / 2},${safeH - inset}`;
    const approxHalfLength = arc + bottomHalf;
    return { dLeft, dRight, approxHalfLength };
  }

  const dLeft = `M ${inset},0 L ${inset},${safeH - safeR} A ${arcR},${arcR} 0 0 0 ${safeR},${safeH - inset} L ${safeW / 2},${safeH - inset}`;
  const dRight = `M ${safeW - inset},0 L ${safeW - inset},${safeH - safeR} A ${arcR},${arcR} 0 0 1 ${safeW - safeR},${safeH - inset} L ${safeW / 2},${safeH - inset}`;

  // Analytical path length for one symmetric half (vertical + quarter arc + bottom half)
  const vertical = Math.max(0, safeH - safeR);
  const approxHalfLength = vertical + arc + bottomHalf;

  return { dLeft, dRight, approxHalfLength };
}

/**
 * Computes negative dashoffset that retracts symmetrically from both top corners
 * down toward the bottom center as remainingMs goes from totalMs -> 0.
 */
export function computeRetractOffset(
  pathLength: number,
  remainingMs: number,
  totalMs: number
): number {
  if (totalMs <= 0 || pathLength <= 0) return 0;
  const pct = Math.max(0, Math.min(1, remainingMs / totalMs));
  const offset = -(pathLength * (1 - pct));
  return offset === 0 ? 0 : offset;
}

export interface NotchConcaveEarGeometry {
  viewBox: string;
  baseSize: number;
  leftPath: string;
  rightPath: string;
  leftTransformOrigin: 'top right';
  rightTransformOrigin: 'top left';
  scaleValue: number;
  transform: string;
}

/**
 * Computes exact symmetric concave top-ear geometry for the anchored top notch.
 * Uses native mirrored left/right SVG paths with positive uniform scaling so the
 * right ear always extends outward from the right shell edge instead of flipping inward.
 */
export function buildNotchConcaveEarGeometry(earSize: number): NotchConcaveEarGeometry {
  const baseSize = 20;
  const safeEarSize = Number.isFinite(earSize) ? Math.max(0, earSize) : baseSize;
  const scaleValue = safeEarSize / baseSize;
  return {
    viewBox: '0 0 22 22',
    baseSize,
    leftPath: 'M0 0H22V22C22 9.84974 12.1503 0 0 0Z',
    rightPath: 'M22 0H0V22C0 9.84974 9.84974 0 22 0Z',
    leftTransformOrigin: 'top right',
    rightTransformOrigin: 'top left',
    scaleValue,
    transform: `scale(${scaleValue.toFixed(3)})`,
  };
}

export interface TimerStrokeStops {
  edgeHex: string;
  midHex: string;
  centerHex: string;
}

const HEX_COLOR_RE = /^#[0-9a-fA-F]{6}$/;

function normalizeHexOrNull(value?: string): string | null {
  if (!value) return null;
  const trimmed = value.trim();
  return HEX_COLOR_RE.test(trimmed) ? trimmed.toUpperCase() : null;
}

/**
 * Resolves a subtle, wallpaper-harmonized 3-stop hairline palette for the perimeter timer
 * so timed alerts blend naturally with the desktop backdrop instead of using hardcoded neon hues.
 */
export function resolveTimerStrokeStops(params: {
  accentHex?: string;
  paletteHex?: string[];
}): TimerStrokeStops {
  const validPalette = (params.paletteHex ?? [])
    .map((c) => normalizeHexOrNull(c))
    .filter((c): c is string => c !== null);

  const centerHex =
    normalizeHexOrNull(params.accentHex) ??
    validPalette[2] ??
    validPalette[0] ??
    '#E5E7EB';

  const midHex = validPalette[1] ?? validPalette[3] ?? centerHex;
  const edgeHex = validPalette[0] ?? validPalette[4] ?? midHex;

  return { edgeHex, midHex, centerHex };
}

