import { useRef, useState, type DragEvent } from 'react';
import {
  Check,
  ImagePlus,
  Monitor,
  Music,
  Pause,
  Play,
  RefreshCw,
  RotateCcw,
  Trash2,
  Upload,
  Zap,
} from 'lucide-react';
import type {
  AuroraPresetId,
  BackdropMode,
  GlowEngineMode,
  SpringParams,
} from '../../config/types';
import {
  formatResolutionLabel,
  NEUTRAL_PEARL_PALETTE,
  WALLPAPER_PRESETS,
  type CustomWallpaperData,
  type WallpaperAdaptiveProfile,
  type WallpaperHarmonyMode,
  type WallpaperPresetId,
} from '../../engine/wallpaper';
import { PALETTE_SWATCHES, type SettingsTrackSummary } from './types';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, SliderRow, ToggleSwitch } from './ui';

interface AppearanceTabProps {
  isNativeDesktopHost?: boolean;
  backdrop: BackdropMode;
  wallpaperPresetId: WallpaperPresetId;
  customWallpaper: CustomWallpaperData | null;
  notchSurfaceOpacity: number;
  effectiveNotchOpacity: number;
  contrastCompensationApplied: boolean;
  wallpaperHarmonyMode: WallpaperHarmonyMode;
  wallpaperAdaptiveProfile: WallpaperAdaptiveProfile;
  activeHarmonyHex?: [string, string, string, string, string];
  wallpaperUploadError: string | null;
  windowsWallpaperPath: string | null;
  syncingWindowsWallpaper: boolean;
  applyingWindowsWallpaper: boolean;
  engineMode: GlowEngineMode;
  auroraPreset: AuroraPresetId;
  customAuroraHex: string;
  spring: SpringParams;
  settingsGlowLevel: number;
  currentTrack: SettingsTrackSummary;
  isPlaying: boolean;
  musicEmpty: boolean;
  musicBeatSync: boolean;
  highFrequencyMode: boolean;
  onSelectWallpaperPreset: (presetId: WallpaperPresetId) => void;
  onSelectWallpaperHarmonyMode: (mode: WallpaperHarmonyMode) => void;
  onUploadWallpaperFile: (file: File) => void;
  onClearCustomWallpaper: () => void;
  onChangeNotchSurfaceOpacity: (val: number) => void;
  onSyncFromWindowsWallpaper: () => void;
  onApplyWallpaperToWindows: () => void;
  onSelectEngine: (m: GlowEngineMode) => void;
  onSelectAuroraPreset: (p: AuroraPresetId) => void;
  onCustomHexChange: (hex: string) => void;
  onSpringChange: (patch: Partial<SpringParams>) => void;
  onResetSpring: () => void;
  onChangeSettingsGlowLevel: (val: number) => void;
  onToggleMusicBeatSync: () => void;
  onToggleHighFrequencyMode: () => void;
  onTogglePlay: () => void;
  onTriggerPulse: () => void;
}

export function AppearanceTab({
  isNativeDesktopHost = false,
  backdrop,
  wallpaperPresetId,
  customWallpaper,
  notchSurfaceOpacity,
  effectiveNotchOpacity,
  contrastCompensationApplied,
  wallpaperHarmonyMode,
  wallpaperAdaptiveProfile,
  activeHarmonyHex,
  wallpaperUploadError,
  windowsWallpaperPath,
  syncingWindowsWallpaper,
  applyingWindowsWallpaper,
  engineMode,
  auroraPreset,
  customAuroraHex,
  spring,
  settingsGlowLevel,
  currentTrack,
  isPlaying,
  musicEmpty,
  musicBeatSync,
  highFrequencyMode,
  onSelectWallpaperPreset,
  onSelectWallpaperHarmonyMode,
  onUploadWallpaperFile,
  onClearCustomWallpaper,
  onChangeNotchSurfaceOpacity,
  onSyncFromWindowsWallpaper,
  onApplyWallpaperToWindows,
  onSelectEngine,
  onSelectAuroraPreset,
  onCustomHexChange,
  onSpringChange,
  onResetSpring,
  onChangeSettingsGlowLevel,
  onToggleMusicBeatSync,
  onToggleHighFrequencyMode,
  onTogglePlay,
  onTriggerPulse,
}: AppearanceTabProps) {
  const { t } = useI18n();
  const [activeSubTab, setActiveSubTab] = useState<'wallpaper' | 'effects'>('wallpaper');
  const [wallpaperDragOver, setWallpaperDragOver] = useState(false);
  const wallpaperFileInputRef = useRef<HTMLInputElement | null>(null);
  const localizedContrastLabel = t(
    `settings.appearance.contrast.${wallpaperAdaptiveProfile.contrastTier}` as TranslationKey
  );

  return (
    <>
      <div
        data-testid="appearance-subtabs"
        className="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] pb-3.5"
      >
        <SegmentedControl<'wallpaper' | 'effects'>
          value={activeSubTab}
          ariaLabel={t('settings.appearance.subtabsAria')}
          options={[
            { id: 'wallpaper', label: t('settings.appearance.subtab.wallpaper') },
            { id: 'effects', label: t('settings.appearance.subtab.effects') },
          ]}
          onChange={setActiveSubTab}
        />
      </div>

      {activeSubTab === 'wallpaper' && (
        <>
      {/* 1. Fondo y contraste */}
      {isNativeDesktopHost && (
        <SectionGroup
          title={t('settings.appearance.windows.title')}
          subtitle={t('settings.appearance.windows.subtitle')}
        >
          <div className="pt-1">
            <SettingsCard>
              <SettingRow
                compact
                title={t('settings.appearance.windows.activeTitle')}
                description={windowsWallpaperPath || t('settings.appearance.windows.noRecentRead')}
              >
                <button
                  type="button"
                  disabled={syncingWindowsWallpaper}
                  onClick={onSyncFromWindowsWallpaper}
                  data-testid="windows-wallpaper-sync-btn"
                  className="inline-flex h-[32px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.06] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.14] hover:text-white disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-white/60"
                >
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${syncingWindowsWallpaper ? 'animate-spin' : ''}`}
                  />
                  <span>
                    {syncingWindowsWallpaper
                      ? t('settings.appearance.windows.syncing')
                      : t('settings.appearance.windows.syncBtn')}
                  </span>
                </button>
              </SettingRow>

              <SettingRow
                compact
                title={t('settings.appearance.windows.applyTitle')}
                description={t('settings.appearance.windows.applyDesc')}
              >
                <button
                  type="button"
                  disabled={applyingWindowsWallpaper}
                  onClick={onApplyWallpaperToWindows}
                  data-testid="windows-wallpaper-apply-btn"
                  className="inline-flex h-[32px] items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-white/60"
                >
                  <Monitor className="h-3.5 w-3.5" />
                  <span>
                    {applyingWindowsWallpaper
                      ? t('settings.appearance.windows.applying')
                      : t('settings.appearance.windows.applyBtn')}
                  </span>
                </button>
              </SettingRow>
            </SettingsCard>
          </div>
        </SectionGroup>
      )}

      <SectionGroup
        title={t('settings.appearance.scenes.title')}
        subtitle={t('settings.appearance.scenes.subtitle')}
        action={
          <button
            type="button"
            onClick={() => wallpaperFileInputRef.current?.click()}
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.06] px-2.5 text-[11px] font-medium whitespace-nowrap text-white transition-colors hover:bg-white/[0.14] focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <ImagePlus className="h-3 w-3" />
            <span>{t('settings.appearance.scenes.loadBtn')}</span>
          </button>
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <div className="flex flex-col gap-4 p-4">
          <input
            ref={wallpaperFileInputRef}
            type="file"
            accept="image/png,image/jpeg,image/webp,image/avif,image/gif"
            aria-label={t('settings.appearance.scenes.inputAria')}
            data-testid="settings-wallpaper-input"
            className="sr-only"
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (file) onUploadWallpaperFile(file);
              e.target.value = '';
            }}
          />

          <div
            role="radiogroup"
            aria-label={t('settings.appearance.scenes.groupAria')}
            className="grid grid-cols-2 gap-3.5 sm:grid-cols-4"
          >
            {WALLPAPER_PRESETS.map((preset) => {
              const isSelected = backdrop === 'wallpaper' && wallpaperPresetId === preset.id;
              return (
                <button
                  key={preset.id}
                  type="button"
                  role="radio"
                  aria-checked={isSelected}
                  data-testid={`wallpaper-preset-${preset.id}`}
                  onClick={() => onSelectWallpaperPreset(preset.id)}
                  className={`group flex flex-col overflow-hidden rounded-[11px] border text-left transition-all focus-visible:outline-2 focus-visible:outline-white/60 ${
                    isSelected
                      ? 'border-white/75 bg-white/[0.08]'
                      : 'border-white/[0.08] bg-white/[0.025] hover:border-white/[0.22] hover:bg-white/[0.05]'
                  }`}
                >
                  <div
                    className="relative aspect-[16/10] w-full overflow-hidden bg-zinc-900 bg-cover bg-center"
                    style={{ backgroundImage: preset.previewCss }}
                  >
                    {isSelected && (
                      <span className="absolute top-1.5 right-1.5 flex h-4 w-4 items-center justify-center rounded-full bg-white text-black shadow-xs">
                        <Check className="h-2.5 w-2.5 stroke-[3]" />
                      </span>
                    )}
                    <span className="absolute bottom-1 left-1.5 rounded bg-black/70 px-1.5 py-0.5 text-[9px] font-medium text-white/90">
                      {preset.resolutionHint}
                    </span>
                  </div>
                  <div className="flex flex-col px-2.5 py-2">
                    <span className="truncate text-[11.5px] font-semibold text-white">
                      {t(`settings.appearance.preset.${preset.id}.name` as TranslationKey)}
                    </span>
                    <span className="truncate text-[10px] text-zinc-400">
                      {t(`settings.appearance.preset.${preset.id}.label` as TranslationKey)}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>

          <div
            onDragOver={(e: DragEvent<HTMLDivElement>) => {
              e.preventDefault();
              setWallpaperDragOver(true);
            }}
            onDragLeave={() => setWallpaperDragOver(false)}
            onDrop={(e: DragEvent<HTMLDivElement>) => {
              e.preventDefault();
              setWallpaperDragOver(false);
              const file = e.dataTransfer.files?.[0];
              if (file) onUploadWallpaperFile(file);
            }}
            className={`flex flex-wrap items-center justify-between gap-3 rounded-[11px] border border-dashed px-4 py-4 transition-colors ${
              wallpaperDragOver
                ? 'border-white/60 bg-white/[0.09]'
                : customWallpaper && backdrop === 'wallpaper' && wallpaperPresetId === 'custom'
                  ? 'border-white/35 bg-white/[0.05]'
                  : 'border-white/[0.12] bg-white/[0.02]'
            }`}
          >
            {customWallpaper ? (
              <>
                <div className="flex min-w-0 flex-1 items-center gap-3">
                  <button
                    type="button"
                    onClick={() => onSelectWallpaperPreset('custom')}
                    className="relative h-[38px] w-[62px] shrink-0 overflow-hidden rounded-[7px] border border-white/[0.14] bg-zinc-900 bg-cover bg-center"
                    style={{ backgroundImage: `url("${customWallpaper.url}")` }}
                    aria-label={t('settings.appearance.custom.enableAria', {
                      name: customWallpaper.name,
                    })}
                  >
                    {backdrop === 'wallpaper' && wallpaperPresetId === 'custom' && (
                      <span className="absolute top-1 right-1 flex h-3.5 w-3.5 items-center justify-center rounded-full bg-white text-black">
                        <Check className="h-2.5 w-2.5 stroke-[3]" />
                      </span>
                    )}
                  </button>
                  <div className="min-w-0">
                    <div className="truncate text-[12px] font-semibold text-white">
                      {customWallpaper.name}
                    </div>
                    <div className="tabular-nums mt-0.5 text-[10.5px] text-zinc-400">
                      {customWallpaper.width > 0 && customWallpaper.height > 0
                        ? formatResolutionLabel(customWallpaper.width, customWallpaper.height)
                        : t('wallpaper.res.high')}
                      {' · '}
                      {wallpaperPresetId === 'custom' && backdrop === 'wallpaper'
                        ? t('settings.appearance.custom.activeOnCanvas')
                        : t('settings.appearance.custom.readyToUse')}
                    </div>
                  </div>
                </div>

                <div className="flex shrink-0 items-center gap-1.5">
                  {!(wallpaperPresetId === 'custom' && backdrop === 'wallpaper') && (
                    <button
                      type="button"
                      onClick={() => onSelectWallpaperPreset('custom')}
                      className="h-[26px] rounded-[7px] bg-white px-2.5 text-[11px] font-semibold text-black transition-colors hover:bg-zinc-200"
                    >
                      {t('settings.appearance.custom.useBtn')}
                    </button>
                  )}
                  <button
                    type="button"
                    onClick={() => wallpaperFileInputRef.current?.click()}
                    className="h-[26px] rounded-[7px] border border-white/[0.12] bg-white/[0.04] px-2.5 text-[11px] font-medium text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white"
                  >
                    {t('settings.appearance.custom.changeBtn')}
                  </button>
                  <button
                    type="button"
                    onClick={onClearCustomWallpaper}
                    aria-label={t('settings.appearance.custom.removeAria')}
                    title={t('settings.appearance.custom.removeAria')}
                    className="flex h-[26px] w-[26px] items-center justify-center rounded-[7px] text-zinc-400 transition-colors hover:bg-rose-500/15 hover:text-rose-300"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </>
            ) : (
              <>
                <div className="flex min-w-0 flex-1 items-center gap-3">
                  <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-white/[0.06] text-zinc-300">
                    <Upload className="h-3.5 w-3.5" />
                  </div>
                  <div className="min-w-0">
                    <div className="text-[12px] font-medium text-zinc-100">
                      {t('settings.appearance.custom.dropTitle')}
                    </div>
                    <div className="text-[10.5px] text-zinc-400">
                      {t('settings.appearance.custom.dropHint')}
                    </div>
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => wallpaperFileInputRef.current?.click()}
                  className="h-[28px] shrink-0 rounded-[8px] bg-white/[0.09] px-3 text-[11px] font-medium text-white transition-colors hover:bg-white/[0.16]"
                >
                  {t('settings.appearance.custom.chooseFile')}
                </button>
              </>
            )}
          </div>

          {wallpaperUploadError && (
            <p role="alert" className="text-[11px] font-medium text-rose-400">
              {wallpaperUploadError}
            </p>
          )}
            </div>

            <SliderRow
              compact
              label={t('settings.appearance.opacity.label')}
              description={
                contrastCompensationApplied
                  ? t('settings.appearance.opacity.descCompensated', { pct: effectiveNotchOpacity })
                  : t('settings.appearance.opacity.descNormal')
              }
              min={60}
              max={100}
              value={notchSurfaceOpacity}
              valueText={`${notchSurfaceOpacity}%`}
              onChange={onChangeNotchSurfaceOpacity}
            />
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}

      {activeSubTab === 'effects' && (
        <>
      {/* 2. Paleta, Armonía e Iluminación */}
      <SectionGroup
        title={t('settings.appearance.glow.title')}
        subtitle={t('settings.appearance.glow.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.appearance.engine.title')}
              description={t('settings.appearance.engine.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.appearance.engine.title')}
                value={engineMode}
                onChange={onSelectEngine}
                options={[
                  { id: 'webgl', label: t('settings.appearance.engine.high') },
                  { id: 'canvas', label: t('settings.appearance.engine.balanced') },
                  { id: 'css', label: t('settings.appearance.engine.smooth') },
                ]}
              />
            </SettingRow>

            <div className="flex flex-col gap-3 px-4 py-3.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-col gap-0.5">
              <span className="text-[13px] font-medium text-white/95">
                {t('settings.appearance.palette.title')}
              </span>
              <span className="text-[11.5px] text-zinc-400">
                {t('settings.appearance.palette.desc')}
              </span>
            </div>
            <div
              data-testid="wallpaper-sampled-readout"
              className="flex items-center gap-2 text-[11px] text-zinc-400"
            >
              <div
                className="flex items-center gap-1"
                aria-label={t('settings.appearance.palette.samplesAria')}
              >
                {(
                  activeHarmonyHex ??
                  (wallpaperHarmonyMode === 'neutral'
                    ? NEUTRAL_PEARL_PALETTE
                    : wallpaperAdaptiveProfile.paletteHex)
                ).map((hex, i) => (
                  <span
                    key={`${hex}-${i}`}
                    title={hex}
                    className="h-3.5 w-3.5 rounded-[4px] border border-white/15"
                    style={{ backgroundColor: hex }}
                  />
                ))}
              </div>
              <span className="tabular-nums">
                {localizedContrastLabel} ·{' '}
                {t('settings.appearance.contrast.lum', {
                  pct: Math.round(wallpaperAdaptiveProfile.topLuminance * 100),
                })}
              </span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              data-testid="palette-swatch-adaptive"
              onClick={() => onSelectWallpaperHarmonyMode('adaptive')}
              className={`inline-flex h-[30px] items-center gap-2 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                wallpaperHarmonyMode === 'adaptive'
                  ? 'bg-white/[0.14] text-white'
                  : 'bg-white/[0.04] text-zinc-400 hover:bg-white/[0.09] hover:text-zinc-100'
              }`}
            >
              <span className="inline-flex items-center -space-x-1">
                {wallpaperAdaptiveProfile.paletteHex.slice(0, 3).map((hex, i) => (
                  <span
                    key={`${hex}-${i}`}
                    className="h-2.5 w-2.5 rounded-full border border-black/60"
                    style={{ backgroundColor: hex }}
                  />
                ))}
              </span>
              <span>{t('settings.appearance.palette.adaptive')}</span>
            </button>

            <button
              type="button"
              data-testid="palette-swatch-neutral"
              onClick={() => onSelectWallpaperHarmonyMode('neutral')}
              className={`inline-flex h-[30px] items-center gap-2 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                wallpaperHarmonyMode === 'neutral'
                  ? 'bg-white/[0.14] text-white'
                  : 'bg-white/[0.04] text-zinc-400 hover:bg-white/[0.09] hover:text-zinc-100'
              }`}
            >
              <span className="inline-flex items-center -space-x-1">
                {NEUTRAL_PEARL_PALETTE.slice(0, 3).map((hex, i) => (
                  <span
                    key={`${hex}-${i}`}
                    className="h-2.5 w-2.5 rounded-full border border-black/60"
                    style={{ backgroundColor: hex }}
                  />
                ))}
              </span>
              <span>{t('settings.appearance.palette.neutral')}</span>
            </button>

            {PALETTE_SWATCHES.map((p) => {
              const active = wallpaperHarmonyMode === 'manual' && auroraPreset === p.id;
              return (
                <button
                  key={p.id}
                  type="button"
                  onClick={() => onSelectAuroraPreset(p.id)}
                  className={`inline-flex h-[30px] items-center gap-2 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                    active
                      ? 'bg-white/[0.14] text-white'
                      : 'bg-white/[0.04] text-zinc-400 hover:bg-white/[0.09] hover:text-zinc-100'
                  }`}
                >
                  <span className="inline-flex items-center -space-x-1">
                    {p.dots.map((hex) => (
                      <span
                        key={hex}
                        className="h-2.5 w-2.5 rounded-full border border-black/60"
                        style={{ backgroundColor: hex }}
                      />
                    ))}
                  </span>
                  <span>{t(p.labelKey)}</span>
                </button>
              );
            })}

            <label
              className={`inline-flex h-[30px] cursor-pointer items-center gap-2 rounded-[8px] px-3 text-[11.5px] font-medium whitespace-nowrap transition-colors ${
                wallpaperHarmonyMode === 'manual' && auroraPreset === 'custom'
                  ? 'bg-white/[0.14] text-white'
                  : 'bg-white/[0.04] text-zinc-400 hover:bg-white/[0.09] hover:text-zinc-100'
              }`}
            >
              <input
                type="color"
                aria-label={t('settings.appearance.palette.customColorAria')}
                value={customAuroraHex}
                onChange={(e) => onCustomHexChange(e.target.value)}
                className="h-3.5 w-3.5 cursor-pointer rounded border-0 bg-transparent p-0"
              />
              <span>{t('settings.appearance.palette.custom')}</span>
            </label>
          </div>
        </div>

            <SettingRow
              compact
              title={t('settings.appearance.beatSync.title')}
              description={t('settings.appearance.beatSync.desc')}
            >
              <ToggleSwitch
                checked={musicBeatSync}
                label={t('settings.appearance.beatSync.aria')}
                onToggle={onToggleMusicBeatSync}
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.appearance.highFreq.title')}
              description={t('settings.appearance.highFreq.desc')}
            >
              <ToggleSwitch
                checked={highFrequencyMode}
                label={t('settings.appearance.highFreq.aria')}
                onToggle={onToggleHighFrequencyMode}
              />
            </SettingRow>

            <div
              data-testid="music-beat-sync-status"
              className="flex flex-wrap items-center justify-between gap-3 bg-white/[0.015] px-4 py-3"
            >
              <div className="flex min-w-0 items-center gap-2.5">
                <span
                  aria-hidden="true"
                  className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[7px] ring-1 ring-white/15"
                  style={{
                    background: `linear-gradient(135deg, ${currentTrack.art[0]} 0%, ${currentTrack.art[1]} 55%, ${currentTrack.art[2]} 100%)`,
                  }}
                >
                  <Music className="h-3.5 w-3.5 text-white/90" />
                </span>
                <div className="flex min-w-0 flex-col">
                  <span className="truncate text-[12.5px] font-medium text-white/95">
                    {currentTrack.title} · {currentTrack.artist}
                  </span>
                  <span className="font-mono-tech tabular-nums text-[11px] text-zinc-400">
                    {currentTrack.bpm} BPM ·{' '}
                    {isPlaying && !musicEmpty
                      ? musicBeatSync
                        ? t('settings.appearance.track.liveSynced')
                        : t('settings.appearance.track.playingUnsynced')
                      : t('settings.appearance.track.paused')}
                  </span>
                </div>
              </div>
              <button
                type="button"
                onClick={onTogglePlay}
                data-testid="settings-music-play-toggle"
                className="inline-flex h-[28px] shrink-0 items-center gap-1.5 rounded-[7px] bg-white/[0.08] px-2.5 text-[11.5px] font-medium text-white transition-colors hover:bg-white/[0.15] focus-visible:outline-2 focus-visible:outline-white/60"
              >
                {isPlaying && !musicEmpty ? (
                  <>
                    <Pause className="h-3 w-3" />
                    <span>{t('pomodoro.pause')}</span>
                  </>
                ) : (
                  <>
                    <Play className="h-3 w-3" />
                    <span>{t('media.playSongAria')}</span>
                  </>
                )}
              </button>
            </div>

            <SliderRow
              compact
              label={t('settings.appearance.settingsLight.title')}
              description={t('settings.appearance.settingsLight.desc')}
              valueText={`${Math.round(settingsGlowLevel * 100)}%`}
              min={0}
              max={100}
              value={Math.round(settingsGlowLevel * 100)}
              onChange={(v) => onChangeSettingsGlowLevel(v / 100)}
            />
          </SettingsCard>
        </div>
      </SectionGroup>

      {/* 3. Calibración óptica y física spring */}
      <SectionGroup
        title={t('settings.appearance.spring.title')}
        subtitle={t('settings.appearance.spring.subtitle')}
        action={
          <div className="flex items-center gap-2">
            <button
              type="button"
              data-testid="spring-reset-btn"
              onClick={onResetSpring}
              className="inline-flex h-[28px] items-center gap-1 rounded-[8px] border border-white/[0.11] bg-white/[0.04] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <RotateCcw className="h-3 w-3" />
              {t('settings.appearance.spring.reset')}
            </button>
            <button
              type="button"
              onClick={onTriggerPulse}
              className="inline-flex h-[28px] items-center gap-1 rounded-[8px] bg-white/[0.08] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.14] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <Zap className="h-3 w-3" />
              {t('settings.appearance.spring.pulse')}
            </button>
          </div>
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <SliderRow
              compact
              label={t('settings.appearance.spring.intensity')}
              description={t('settings.appearance.spring.intensityDesc')}
              valueText={`${Math.round(spring.intensity * 100)}%`}
              min={40}
              max={150}
              value={Math.round(spring.intensity * 100)}
              onChange={(v) => onSpringChange({ intensity: v / 100 })}
            />
            <SliderRow
              compact
              label={t('settings.appearance.spring.refraction')}
              description={t('settings.appearance.spring.refractionDesc')}
              valueText={`${Math.round(spring.refraction * 100)}%`}
              min={0}
              max={100}
              value={Math.round(spring.refraction * 100)}
              onChange={(v) => onSpringChange({ refraction: v / 100 })}
            />
            <SliderRow
              compact
              label={t('settings.appearance.spring.chromatic')}
              description={t('settings.appearance.spring.chromaticDesc')}
              valueText={`${Math.round(spring.chromaticIntensity * 100)}%`}
              min={0}
              max={100}
              value={Math.round(spring.chromaticIntensity * 100)}
              onChange={(v) => onSpringChange({ chromaticIntensity: v / 100 })}
            />
            <SliderRow
              compact
              label={t('settings.appearance.spring.stiffness')}
              description={t('settings.appearance.spring.stiffnessDesc')}
              valueText={`${spring.stiffness}`}
              min={40}
              max={420}
              value={spring.stiffness}
              onChange={(v) => onSpringChange({ stiffness: v })}
            />
            <SliderRow
              compact
              label={t('settings.appearance.spring.damping')}
              description={t('settings.appearance.spring.dampingDesc')}
              valueText={`${spring.damping}`}
              min={4}
              max={36}
              value={spring.damping}
              onChange={(v) => onSpringChange({ damping: v })}
            />
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}
    </>
  );
}
