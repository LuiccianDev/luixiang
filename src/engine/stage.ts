import type { ModuleId } from '../config/types';

export const DEFAULT_HIDDEN_CAROUSEL_MODULES: readonly ModuleId[] = ['camera'];

export function normalizeHiddenCarouselModules(
  raw: unknown,
  validOrder: readonly ModuleId[]
): ModuleId[] {
  if (!Array.isArray(raw)) {
    return [...DEFAULT_HIDDEN_CAROUSEL_MODULES];
  }
  const seen = new Set<ModuleId>();
  const out: ModuleId[] = [];
  for (const item of raw) {
    if (
      typeof item === 'string' &&
      item !== 'home' &&
      validOrder.includes(item as ModuleId) &&
      !seen.has(item as ModuleId)
    ) {
      seen.add(item as ModuleId);
      out.push(item as ModuleId);
    }
  }
  return out;
}

export function resolveAvailableModulesForHost(
  moduleOrder: readonly ModuleId[],
  _isNativeDesktopHost: boolean
): ModuleId[] {
  return [...moduleOrder];
}

export function resolveVisibleCarouselModules(
  moduleOrder: readonly ModuleId[],
  hiddenModules: readonly string[],
  isNativeDesktopHost = false
): ModuleId[] {
  const hidden = new Set(hiddenModules);
  const available = resolveAvailableModulesForHost(moduleOrder, isNativeDesktopHost);
  const filtered = available.filter((id) => id === 'home' || !hidden.has(id));
  return filtered.length > 0 ? filtered : (['home'] as ModuleId[]);
}

export interface NotchStageSafeZone {
  topBarHeight: number;
  horizontalSafeInset: number;
  bottomSafeClearance: number;
  stageVerticalPadding: number;
  minStageHeight: number;
}

/**
 * Single source of truth for inner containment margins inside `.notch-inner-clip`.
 * All values live in logical base coordinates so they scale proportionally across
 * 100%, 115%, 125%, and 150% display tiers and stay synchronized with the Grid Inspector.
 */
export const NOTCH_STAGE_SAFE_ZONE: Readonly<NotchStageSafeZone> = {
  topBarHeight: 34,
  horizontalSafeInset: 30,
  bottomSafeClearance: 14,
  stageVerticalPadding: 6,
  minStageHeight: 118,
};

export interface NotchStageMetrics {
  topBarHeight: number;
  horizontalSafeInset: number;
  bottomSafeClearance: number;
  stageVerticalPadding: number;
  lockedStageHeight: number;
  usableContentHeight: number;
  usableContentWidth: number;
}

export function resolveNotchStageMetrics(
  baseWidth: number,
  baseHeight: number,
  safeZone: NotchStageSafeZone = NOTCH_STAGE_SAFE_ZONE
): NotchStageMetrics {
  const lockedStageHeight = Math.max(
    safeZone.minStageHeight,
    baseHeight - safeZone.topBarHeight - safeZone.bottomSafeClearance
  );
  const usableContentHeight = Math.max(
    0,
    lockedStageHeight - safeZone.stageVerticalPadding * 2
  );
  const usableContentWidth = Math.max(
    0,
    baseWidth - safeZone.horizontalSafeInset * 2
  );

  return {
    topBarHeight: safeZone.topBarHeight,
    horizontalSafeInset: safeZone.horizontalSafeInset,
    bottomSafeClearance: safeZone.bottomSafeClearance,
    stageVerticalPadding: safeZone.stageVerticalPadding,
    lockedStageHeight,
    usableContentHeight,
    usableContentWidth,
  };
}

export interface FloatingWindowSize {
  width: number;
  height: number;
}

export interface FloatingWindowPoint {
  x: number;
  y: number;
}

export function clampFloatingWindowPosition(
  pos: FloatingWindowPoint,
  viewport: FloatingWindowSize,
  windowSize: FloatingWindowSize,
  margin = 12
): FloatingWindowPoint {
  const safeW = Math.max(1, windowSize.width);
  const safeH = Math.max(1, windowSize.height);
  const minX =
    safeW + margin * 2 <= viewport.width
      ? margin
      : Math.min(margin, viewport.width - 160);
  const maxX =
    safeW + margin * 2 <= viewport.width
      ? viewport.width - safeW - margin
      : Math.max(margin, viewport.width - safeW);
  const minY = margin;
  const maxY =
    safeH + margin * 2 <= viewport.height
      ? viewport.height - safeH - margin
      : Math.max(margin, viewport.height - 56);

  return {
    x: Math.round(Math.min(maxX, Math.max(minX, pos.x))),
    y: Math.round(Math.min(maxY, Math.max(minY, pos.y))),
  };
}

export function computeCenteredWindowPosition(
  viewport: FloatingWindowSize,
  windowSize: FloatingWindowSize,
  margin = 12
): FloatingWindowPoint {
  return clampFloatingWindowPosition(
    {
      x: (viewport.width - windowSize.width) / 2,
      y: (viewport.height - windowSize.height) / 2,
    },
    viewport,
    windowSize,
    margin
  );
}
