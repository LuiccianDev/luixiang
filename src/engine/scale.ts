import type {
  MonitorProfile,
  NotchScaleFactor,
  ShellStyle,
  SideDictationScale,
} from '../config/types';

export const NOTCH_SCALE_PRESETS: ReadonlyArray<{
  factor: NotchScaleFactor;
  label: string;
}> = [
  { factor: 1, label: '100%' },
  { factor: 1.05, label: '105%' },
  { factor: 1.1, label: '110%' },
  { factor: 1.15, label: '115%' },
  { factor: 1.2, label: '120%' },
];

export function normalizeNotchScale(value: unknown): NotchScaleFactor {
  if (
    value === 1 ||
    value === 1.05 ||
    value === 1.1 ||
    value === 1.15 ||
    value === 1.2
  ) {
    return value;
  }
  if (value === 1.25 || value === 1.5) {
    return 1.2;
  }
  return 1;
}

export function formatNotchScalePercent(scale: NotchScaleFactor): string {
  return `${Math.round(scale * 100)}%`;
}

export function computeEffectiveNotchScale(
  requestedScale: NotchScaleFactor,
  baseWidth: number,
  viewportWidth: number,
  horizontalMargin = 36
): number {
  const safeBaseW = Math.max(1, baseWidth);
  const availableW = Math.max(264, viewportWidth - horizontalMargin);
  const maxFittingScale = availableW / safeBaseW;
  return Math.max(0.5, Math.min(requestedScale, maxFittingScale));
}

export interface ScaledNotchMetricsInput {
  baseWidth: number;
  baseHeight: number;
  baseRadius: number;
  baseEarSize: number;
  scale: NotchScaleFactor;
  viewportWidth: number;
  isIsland: boolean;
  isCollapsedMini: boolean;
}

export interface ScaledNotchMetrics {
  effectiveScale: number;
  width: number;
  height: number;
  radius: number;
  topCornerRadius: number;
  innerRadius: number;
  innerTopCornerRadius: number;
  earSize: number;
}

export function resolveScaledNotchMetrics({
  baseWidth,
  baseHeight,
  baseRadius,
  baseEarSize,
  scale,
  viewportWidth,
  isIsland,
  isCollapsedMini,
}: ScaledNotchMetricsInput): ScaledNotchMetrics {
  const effectiveScale = computeEffectiveNotchScale(scale, baseWidth, viewportWidth);
  const width = Math.round(baseWidth * effectiveScale);
  const height = Math.round(baseHeight * effectiveScale);
  const rawRadius =
    isCollapsedMini && isIsland
      ? Math.round(height / 2)
      : Math.round(baseRadius * effectiveScale);
  const radius = Math.min(rawRadius, Math.floor(Math.min(width, height) / 2));
  const topCornerRadius = isIsland ? radius : 0;
  const innerRadius = isIsland ? Math.max(0, radius - 1) : radius;
  const innerTopCornerRadius = isIsland ? innerRadius : 0;
  const earSize = Math.round(baseEarSize * effectiveScale);

  return {
    effectiveScale,
    width,
    height,
    radius,
    topCornerRadius,
    innerRadius,
    innerTopCornerRadius,
    earSize,
  };
}

export function buildDefaultMonitorProfiles(
  primaryWidth?: number,
  primaryHeight?: number,
  primaryShellStyle: ShellStyle = 'notch'
): MonitorProfile[] {
  const w =
    typeof primaryWidth === 'number' && Number.isFinite(primaryWidth) && primaryWidth >= 640
      ? Math.round(primaryWidth)
      : 2560;
  const h =
    typeof primaryHeight === 'number' && Number.isFinite(primaryHeight) && primaryHeight >= 480
      ? Math.round(primaryHeight)
      : 1440;

  return [
    {
      id: 'display-1',
      name: 'Pantalla 1',
      roleLabel: 'Principal',
      resolutionLabel: `${w} × ${h}`,
      isPrimary: true,
      scale: 1,
      shellStyle: primaryShellStyle,
    },
    {
      id: 'display-2',
      name: 'Pantalla 2',
      roleLabel: 'Secundaria',
      resolutionLabel: '1920 × 1080',
      isPrimary: false,
      scale: 1.1,
      shellStyle: primaryShellStyle,
    },
  ];
}

export function buildThirdMonitorProfile(shellStyle: ShellStyle = 'notch'): MonitorProfile {
  return {
    id: 'display-3',
    name: 'Pantalla 3',
    roleLabel: 'Externa',
    resolutionLabel: '3840 × 2160',
    isPrimary: false,
    scale: 1.2,
    shellStyle,
  };
}

export const SIDE_DICTATION_SCALE_PRESETS: ReadonlyArray<{
  factor: SideDictationScale;
  shortLabel: string;
  label: string;
}> = [
  { factor: 0.8, shortLabel: '80%', label: 'Compacto 80%' },
  { factor: 0.9, shortLabel: '90%', label: 'Equilibrado 90%' },
  { factor: 1, shortLabel: '100%', label: 'Normal 100%' },
];

export function normalizeSideDictationScale(value: unknown): SideDictationScale {
  if (value === 0.8 || value === 0.9 || value === 1) {
    return value;
  }
  return 1;
}

export function formatSideDictationScalePercent(scale: SideDictationScale): string {
  return `${Math.round(scale * 100)}%`;
}

export interface SideDictationMetrics {
  scale: SideDictationScale;
  width: number;
  minHeight: number;
  cornerR: number;
  earW: number;
  earH: number;
  paddingY: number;
  actionBtnSize: number;
  cancelIconSize: number;
  confirmIconSize: number;
  spinnerSize: number;
  pastedBadgeSize: number;
  pastedIconSize: number;
  waveformWidths: number[];
  waveformBarHeight: number;
  waveformGap: number;
  waveformPaddingY: number;
  standbyMicW: number;
  standbyMicH: number;
  standbyMicIconSize: number;
  standbyRecordSize: number;
  standbyRecordSvgSize: number;
  standbyGap: number;
  standbyEdgeMargin: number;
  calloutOffset: number;
  calloutFontSize: number;
}

const BASE_WAVEFORM_MAX_WIDTHS = [6, 9, 12, 15, 18, 18, 15, 12, 9, 6];

export function resolveSideDictationMetrics(scale: SideDictationScale): SideDictationMetrics {
  const s = normalizeSideDictationScale(scale);
  const width = Math.round(34 * s);
  const minHeight = Math.round(120 * s);
  const cornerR = Math.round(16 * s);
  const earW = Math.max(8, width - cornerR);
  const earH = Math.round(15 * s);
  const actionBtnSize = Math.round(24 * s);

  return {
    scale: s,
    width,
    minHeight,
    cornerR,
    earW,
    earH,
    paddingY: s === 0.8 ? 4 : 5,
    actionBtnSize,
    cancelIconSize: Number((11 * s).toFixed(1)),
    confirmIconSize: Number((12 * s).toFixed(1)),
    spinnerSize: Math.round(15 * s),
    pastedBadgeSize: Math.round(26 * s),
    pastedIconSize: Number((12.5 * s).toFixed(1)),
    waveformWidths: BASE_WAVEFORM_MAX_WIDTHS.map((w) => Math.max(4, Math.round(w * s))),
    waveformBarHeight: s === 0.8 ? 1.75 : 2,
    waveformGap: Number((2.8 * s).toFixed(2)),
    waveformPaddingY: s === 0.8 ? 4 : s === 0.9 ? 5 : 6,
    standbyMicW: Math.round(30 * s),
    standbyMicH: Math.round(44 * s),
    standbyMicIconSize: Number((14 * s).toFixed(1)),
    standbyRecordSize: Math.round(30 * s),
    standbyRecordSvgSize: Math.round(15 * s),
    standbyGap: s === 0.8 ? 3 : 4,
    standbyEdgeMargin: s === 0.8 ? 4 : 5,
    calloutOffset: width + (s === 0.8 ? 9 : 10),
    calloutFontSize: s === 0.8 ? 9.5 : s === 0.9 ? 10 : 10.5,
  };
}

export interface NativeMonitorDescriptor {
  index: number;
  id: string;
  name: string;
  width: number;
  height: number;
  isPrimary: boolean;
}

export function mergeNativeMonitorsWithProfiles(
  nativeMonitors: readonly NativeMonitorDescriptor[],
  existingProfiles: readonly MonitorProfile[],
  fallbackShellStyle: ShellStyle = 'notch'
): MonitorProfile[] {
  if (nativeMonitors.length === 0) {
    return existingProfiles.length > 0 ? [...existingProfiles] : buildDefaultMonitorProfiles(undefined, undefined, fallbackShellStyle);
  }
  return nativeMonitors.map((mon) => {
    const existing = existingProfiles.find((p) => p.id === mon.id);
    return {
      id: mon.id,
      name: mon.name,
      roleLabel: mon.isPrimary ? 'Principal' : 'Externa',
      resolutionLabel: `${mon.width} × ${mon.height}`,
      isPrimary: mon.isPrimary,
      scale: existing ? normalizeNotchScale(existing.scale) : 1,
      shellStyle: existing?.shellStyle ?? fallbackShellStyle,
    };
  });
}

export function resolveActiveMonitorIdFromIndex(
  monitors: readonly MonitorProfile[],
  displayIndex: number | undefined
): string {
  if (monitors.length === 0) return 'display-1';
  if (typeof displayIndex === 'number' && displayIndex >= 0 && displayIndex < monitors.length) {
    return monitors[displayIndex].id;
  }
  return (monitors.find((m) => m.isPrimary) ?? monitors[0]).id;
}

