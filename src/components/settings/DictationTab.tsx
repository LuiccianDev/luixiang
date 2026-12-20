import { useMemo, useRef, useState } from 'react';
import { AlertCircle, Check, Copy, Mic, RotateCcw, Upload } from 'lucide-react';
import type {
  BackdropMode,
  DictAgentMode,
  DictationPlacement,
  DictationSessionResult,
  ShellStyle,
  SideDictationScale,
  SideNotchEdge,
} from '../../config/types';
import { buildNotchConcaveEarGeometry } from '../../engine/perimeter';
import { resolveSideDictationMetrics, SIDE_DICTATION_SCALE_PRESETS } from '../../engine/scale';
import {
  resolveWallpaperStageBackground,
  type CustomWallpaperData,
  type WallpaperPresetId,
} from '../../engine/wallpaper';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, ToggleSwitch } from './ui';

interface DictationTabProps {
  dictationPlacement: DictationPlacement;
  sideEdge: SideNotchEdge;
  sideDictationScale: SideDictationScale;
  dictAgentMode: DictAgentMode;
  dictationAutoInject: boolean;
  dictationKeepClipboardBackup: boolean;
  dictationShortcutLabel: string;
  dictationBusy: boolean;
  dictationResult: DictationSessionResult | null;
  dictationError: string | null;
  backdrop: BackdropMode;
  wallpaperPresetId: WallpaperPresetId;
  customWallpaper: CustomWallpaperData | null;
  wallpaperDimming: number;
  shellStyle: ShellStyle;
  onSelectDictationPlacement: (placement: DictationPlacement) => void;
  onSelectSideDictationScale: (scale: SideDictationScale) => void;
  onSelectDictAgentMode: (m: DictAgentMode) => void;
  onToggleDictationAutoInject: (enabled: boolean) => void;
  onToggleDictationKeepClipboardBackup: (enabled: boolean) => void;
  onTestDictation: () => void;
  onUploadDictationAudio: (file: File) => void;
  onCopyDictationText: (text: string) => void;
  onUndoDictationPaste: () => void;
}

export function DictationTab({
  dictationPlacement,
  sideEdge,
  sideDictationScale,
  dictAgentMode,
  dictationAutoInject,
  dictationKeepClipboardBackup,
  dictationShortcutLabel,
  dictationBusy,
  dictationResult,
  dictationError,
  backdrop,
  wallpaperPresetId,
  customWallpaper,
  wallpaperDimming,
  shellStyle,
  onSelectDictationPlacement,
  onSelectSideDictationScale,
  onSelectDictAgentMode,
  onToggleDictationAutoInject,
  onToggleDictationKeepClipboardBackup,
  onTestDictation,
  onUploadDictationAudio,
  onCopyDictationText,
  onUndoDictationPaste,
}: DictationTabProps) {
  const { t } = useI18n();
  const sideDictMetrics = resolveSideDictationMetrics(sideDictationScale);
  const audioInputRef = useRef<HTMLInputElement | null>(null);
  const [scratchValue, setScratchValue] = useState('');

  const { topPreviewBackdropStyle, sidePreviewBackdropStyle } = useMemo(() => {
    if (backdrop === 'wallpaper') {
      const resolved = resolveWallpaperStageBackground({
        presetId: wallpaperPresetId,
        customWallpaper,
        dimmingPct: wallpaperDimming,
      });
      return {
        topPreviewBackdropStyle: {
          backgroundColor: '#121621',
          backgroundImage: resolved.backgroundImage,
          backgroundSize: 'cover',
          backgroundPosition: 'top center',
          backgroundRepeat: 'no-repeat',
        } as const,
        sidePreviewBackdropStyle: {
          backgroundColor: '#121621',
          backgroundImage: resolved.backgroundImage,
          backgroundSize: 'cover',
          backgroundPosition: 'center',
          backgroundRepeat: 'no-repeat',
        } as const,
      };
    }

    if (backdrop === 'light') {
      const lightStyle = {
        backgroundColor: '#E5E7EB',
        backgroundImage:
          'linear-gradient(180deg, rgba(245, 247, 250, 0.92) 0%, rgba(226, 232, 240, 0.96) 100%)',
      } as const;
      return {
        topPreviewBackdropStyle: lightStyle,
        sidePreviewBackdropStyle: lightStyle,
      };
    }

    const darkStyle = {
      backgroundColor: '#121621',
      backgroundImage:
        'radial-gradient(110% 95% at 50% 0%, rgba(56, 68, 92, 0.42) 0%, rgba(18, 22, 33, 0.96) 78%)',
    } as const;
    return {
      topPreviewBackdropStyle: darkStyle,
      sidePreviewBackdropStyle: darkStyle,
    };
  }, [backdrop, wallpaperPresetId, customWallpaper, wallpaperDimming]);

  const miniEarGeometry = useMemo(() => buildNotchConcaveEarGeometry(6), []);
  const isIslandShell = shellStyle === 'island';

  return (
    <>
      {/* 1. Limpieza SMART */}
      <SectionGroup
        title={t('settings.dictation.cleanup.title')}
        subtitle={t('settings.dictation.cleanup.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.dictation.cleanup.modeTitle')}
              description={t('settings.dictation.cleanup.modeDesc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.dictation.cleanup.modeAria')}
                value={dictAgentMode}
                onChange={onSelectDictAgentMode}
                options={[
                  { id: 'Agent (auto)', label: t('settings.dictation.cleanup.auto') },
                  { id: 'Clean Notes', label: t('settings.dictation.cleanup.notes') },
                  { id: 'Parakeet ASR', label: t('settings.dictation.cleanup.literal') },
                ]}
              />
            </SettingRow>
            <SettingRow
              compact
              title={t('settings.dictation.autoInject.title')}
              description={t('settings.dictation.autoInject.desc')}
            >
              <ToggleSwitch
                checked={dictationAutoInject}
                onToggle={() => onToggleDictationAutoInject(!dictationAutoInject)}
                label={t('settings.dictation.autoInject.aria')}
              />
            </SettingRow>
            <div className={!dictationAutoInject ? 'opacity-50 transition-opacity' : 'transition-opacity'}>
              <SettingRow
                compact
                title={t('settings.dictation.keepClipboard.title')}
                description={t('settings.dictation.keepClipboard.desc')}
              >
                <ToggleSwitch
                  checked={dictationKeepClipboardBackup}
                  disabled={!dictationAutoInject}
                  onToggle={() => onToggleDictationKeepClipboardBackup(!dictationKeepClipboardBackup)}
                  label={t('settings.dictation.keepClipboard.aria')}
                />
              </SettingRow>
            </div>
          </SettingsCard>
        </div>
      </SectionGroup>

      {/* 2. Estilo visual y ubicación */}
      <SectionGroup
        title={t('settings.dictation.visual.title')}
        subtitle={t('settings.dictation.visual.subtitle')}
      >
        <div
          role="radiogroup"
          aria-label={t('settings.dictation.visual.aria')}
          className="grid grid-cols-1 gap-3 py-3.5 sm:grid-cols-3"
        >
          <button
            type="button"
            role="radio"
            data-testid="dictation-placement-top_pill"
            aria-checked={dictationPlacement === 'top_pill'}
            onClick={() => onSelectDictationPlacement('top_pill')}
            className={`flex flex-col gap-3 rounded-xl border p-3.5 text-left transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              dictationPlacement === 'top_pill'
                ? 'border-white/30 bg-white/[0.07]'
                : 'border-white/[0.07] bg-transparent hover:border-white/[0.15] hover:bg-white/[0.03]'
            }`}
          >
            <div
              style={topPreviewBackdropStyle}
              className={`relative flex h-[56px] w-full items-start justify-center overflow-hidden rounded-lg border border-white/[0.08] transition-[filter] duration-200 ${
                dictationPlacement === 'top_pill' ? 'brightness-100' : 'brightness-[0.82]'
              }`}
            >
              <div
                className={
                  isIslandShell
                    ? 'relative mt-1.5 flex h-[17px] w-[76px] items-center justify-between rounded-full border border-white/[0.14] bg-[#000000] px-2 shadow-[0_4px_12px_rgba(0,0,0,0.45)]'
                    : 'relative flex h-[17px] w-[76px] items-center justify-between rounded-b-[8px] bg-[#000000] px-2'
                }
              >
                {!isIslandShell && (
                  <>
                    <svg
                      className="pointer-events-none absolute top-0"
                      style={{
                        left: -miniEarGeometry.baseSize,
                        width: miniEarGeometry.baseSize,
                        height: miniEarGeometry.baseSize,
                        transformOrigin: miniEarGeometry.leftTransformOrigin,
                        transform: miniEarGeometry.transform,
                      }}
                      viewBox={miniEarGeometry.viewBox}
                      shapeRendering="geometricPrecision"
                      fill="none"
                      aria-hidden="true"
                    >
                      <path d={miniEarGeometry.leftPath} fill="#000000" />
                    </svg>
                    <svg
                      className="pointer-events-none absolute top-0"
                      style={{
                        right: -miniEarGeometry.baseSize,
                        width: miniEarGeometry.baseSize,
                        height: miniEarGeometry.baseSize,
                        transformOrigin: miniEarGeometry.rightTransformOrigin,
                        transform: miniEarGeometry.transform,
                      }}
                      viewBox={miniEarGeometry.viewBox}
                      shapeRendering="geometricPrecision"
                      fill="none"
                      aria-hidden="true"
                    >
                      <path d={miniEarGeometry.rightPath} fill="#000000" />
                    </svg>
                  </>
                )}
                <span className="h-[4.5px] w-[4.5px] rounded-full bg-white/85" />
                <span className="font-mono-tech text-[7px] text-white/85">00:08</span>
                <span className="h-[4.5px] w-[4.5px] rounded-[1.5px] bg-white" />
              </div>
            </div>
            <div className="flex items-start justify-between gap-2">
              <div className="flex flex-col gap-0.5">
                <span className="text-[12.5px] font-semibold text-white">
                  {t('settings.dictation.visual.pillTitle')}
                </span>
                <span className="text-[11px] leading-snug text-zinc-400">
                  {t('settings.dictation.visual.pillDesc')}
                </span>
              </div>
              <span
                className={`mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full border transition-colors ${
                  dictationPlacement === 'top_pill'
                    ? 'border-white bg-white text-black'
                    : 'border-white/25 bg-transparent'
                }`}
              >
                {dictationPlacement === 'top_pill' && (
                  <Check className="h-2.5 w-2.5" strokeWidth={3} />
                )}
              </span>
            </div>
          </button>

          <button
            type="button"
            role="radio"
            data-testid="dictation-placement-top_card"
            aria-checked={dictationPlacement === 'top_card'}
            onClick={() => onSelectDictationPlacement('top_card')}
            className={`flex flex-col gap-3 rounded-xl border p-3.5 text-left transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              dictationPlacement === 'top_card'
                ? 'border-white/30 bg-white/[0.07]'
                : 'border-white/[0.07] bg-transparent hover:border-white/[0.15] hover:bg-white/[0.03]'
            }`}
          >
            <div
              style={topPreviewBackdropStyle}
              className={`relative flex h-[56px] w-full items-start justify-center overflow-hidden rounded-lg border border-white/[0.08] transition-[filter] duration-200 ${
                dictationPlacement === 'top_card' ? 'brightness-100' : 'brightness-[0.82]'
              }`}
            >
              <div
                className={
                  isIslandShell
                    ? 'relative mt-1.5 flex h-[36px] w-[94px] flex-col justify-between rounded-[10px] border border-white/[0.14] bg-[#000000] px-2.5 py-1.5 shadow-[0_6px_16px_rgba(0,0,0,0.45)]'
                    : 'relative flex h-[38px] w-[94px] flex-col justify-between rounded-b-[10px] bg-[#000000] px-2.5 py-1.5'
                }
              >
                {!isIslandShell && (
                  <>
                    <svg
                      className="pointer-events-none absolute top-0"
                      style={{
                        left: -miniEarGeometry.baseSize,
                        width: miniEarGeometry.baseSize,
                        height: miniEarGeometry.baseSize,
                        transformOrigin: miniEarGeometry.leftTransformOrigin,
                        transform: miniEarGeometry.transform,
                      }}
                      viewBox={miniEarGeometry.viewBox}
                      shapeRendering="geometricPrecision"
                      fill="none"
                      aria-hidden="true"
                    >
                      <path d={miniEarGeometry.leftPath} fill="#000000" />
                    </svg>
                    <svg
                      className="pointer-events-none absolute top-0"
                      style={{
                        right: -miniEarGeometry.baseSize,
                        width: miniEarGeometry.baseSize,
                        height: miniEarGeometry.baseSize,
                        transformOrigin: miniEarGeometry.rightTransformOrigin,
                        transform: miniEarGeometry.transform,
                      }}
                      viewBox={miniEarGeometry.viewBox}
                      shapeRendering="geometricPrecision"
                      fill="none"
                      aria-hidden="true"
                    >
                      <path d={miniEarGeometry.rightPath} fill="#000000" />
                    </svg>
                  </>
                )}
                <div className="flex w-full items-center justify-between">
                  <span className="h-[4px] w-[4px] rounded-full bg-white/85" />
                  <span className="font-mono-tech text-[6.5px] text-white/75">00:08</span>
                  <span className="h-[4px] w-[4px] rounded-[1px] bg-white" />
                </div>
                <div className="flex w-full flex-col gap-[3px]">
                  <span className="h-[2.2px] w-[62px] rounded-full bg-white/60" />
                  <span className="h-[2.2px] w-[40px] rounded-full bg-white/30" />
                </div>
              </div>
            </div>
            <div className="flex items-start justify-between gap-2">
              <div className="flex flex-col gap-0.5">
                <span className="text-[12.5px] font-semibold text-white">
                  {t('settings.dictation.visual.cardTitle')}
                </span>
                <span className="text-[11px] leading-snug text-zinc-400">
                  {t('settings.dictation.visual.cardDesc')}
                </span>
              </div>
              <span
                className={`mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full border transition-colors ${
                  dictationPlacement === 'top_card'
                    ? 'border-white bg-white text-black'
                    : 'border-white/25 bg-transparent'
                }`}
              >
                {dictationPlacement === 'top_card' && (
                  <Check className="h-2.5 w-2.5" strokeWidth={3} />
                )}
              </span>
            </div>
          </button>

          <button
            type="button"
            role="radio"
            data-testid="dictation-placement-side"
            aria-checked={dictationPlacement === 'side'}
            onClick={() => onSelectDictationPlacement('side')}
            className={`flex flex-col gap-3 rounded-xl border p-3.5 text-left transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
              dictationPlacement === 'side'
                ? 'border-white/30 bg-white/[0.07]'
                : 'border-white/[0.07] bg-transparent hover:border-white/[0.15] hover:bg-white/[0.03]'
            }`}
          >
            <div
              style={sidePreviewBackdropStyle}
              className={`relative flex h-[56px] w-full items-center overflow-hidden rounded-lg border border-white/[0.08] transition-[filter] duration-200 ${
                dictationPlacement === 'side' ? 'brightness-100' : 'brightness-[0.82]'
              }`}
            >
              <div
                className={
                  isIslandShell
                    ? 'absolute top-1 left-1/2 h-[6px] w-[36px] -translate-x-1/2 rounded-full bg-black/75'
                    : 'absolute top-0 left-1/2 h-[7px] w-[38px] -translate-x-1/2 rounded-b-[4px] bg-black/80'
                }
              />
              <div
                className={`absolute flex h-[38px] w-[14px] flex-col items-center justify-between bg-[#000000] py-1 shadow-[0_2px_10px_rgba(0,0,0,0.45)] transition-transform ${
                  sideEdge === 'right'
                    ? 'right-0 origin-right rounded-l-[6px]'
                    : 'left-0 origin-left rounded-r-[6px]'
                }`}
                style={{
                  transform: `scale(${sideDictationScale})`,
                }}
              >
                <span className="h-[4px] w-[4px] rounded-full bg-zinc-400" />
                <span className="flex flex-col items-center gap-[1.5px]">
                  <span className="h-[1.2px] w-[4px] rounded-full bg-white/75" />
                  <span className="h-[1.2px] w-[7px] rounded-full bg-white" />
                  <span className="h-[1.2px] w-[5px] rounded-full bg-white/85" />
                </span>
                <span className="h-[4px] w-[4px] rounded-full bg-white" />
              </div>
            </div>
            <div className="flex items-start justify-between gap-2">
              <div className="flex flex-col gap-0.5">
                <span className="text-[12.5px] font-semibold text-white">
                  {t('settings.dictation.visual.sideTitle')}
                </span>
                <span className="text-[11px] leading-snug text-zinc-400">
                  {t('settings.dictation.visual.sideDesc')}
                </span>
              </div>
              <span
                className={`mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full border transition-colors ${
                  dictationPlacement === 'side'
                    ? 'border-white bg-white text-black'
                    : 'border-white/25 bg-transparent'
                }`}
              >
                {dictationPlacement === 'side' && <Check className="h-2.5 w-2.5" strokeWidth={3} />}
              </span>
            </div>
          </button>
        </div>

        <SettingRow
          title={t('settings.dictation.scale.title')}
          description={t('settings.dictation.scale.desc', {
            w: sideDictMetrics.width,
            h: sideDictMetrics.minHeight,
          })}
        >
          <div
            role="radiogroup"
            aria-label={t('settings.dictation.scale.aria')}
            className="inline-flex h-[30px] items-center gap-0.5 rounded-[9px] bg-white/[0.06] p-0.5"
          >
            {SIDE_DICTATION_SCALE_PRESETS.map((preset) => {
              const active = preset.factor === sideDictationScale;
              return (
                <button
                  key={preset.shortLabel}
                  type="button"
                  role="radio"
                  aria-checked={active}
                  data-testid={`side-dictation-scale-${Math.round(preset.factor * 100)}`}
                  onClick={() => onSelectSideDictationScale(preset.factor)}
                  className={`inline-flex h-full items-center rounded-[7px] px-2.5 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                    active
                      ? 'bg-white font-semibold text-black'
                      : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                  }`}
                >
                  {t(`settings.dictation.scalePreset.${preset.shortLabel}` as TranslationKey)}
                </button>
              );
            })}
          </div>
        </SettingRow>
      </SectionGroup>

      {/* 3. Prueba de archivo y pegado inteligente */}
      <SectionGroup title={t('settings.dictation.testSection.title')}>
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.dictation.upload.title')}
              description={t('settings.dictation.upload.desc')}
            >
              <div>
                <input
                  ref={audioInputRef}
                  type="file"
                  accept=".mp3,.wav,.webm,.m4a,.mp4,.ogg,.opus,.aac,.flac,audio/*"
                  data-testid="dictation-audio-upload-input"
                  aria-label={t('settings.dictation.upload.inputAria')}
                  className="sr-only"
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    if (file) {
                      onUploadDictationAudio(file);
                    }
                    e.target.value = '';
                  }}
                />
                <button
                  type="button"
                  data-testid="dictation-audio-upload-btn"
                  disabled={dictationBusy}
                  onClick={() => audioInputRef.current?.click()}
                  className="inline-flex h-[30px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.06] px-3 text-[11.5px] font-medium whitespace-nowrap text-white transition-colors hover:bg-white/[0.12] disabled:opacity-45"
                >
                  <Upload className="h-3.5 w-3.5" />
                  <span>
                    {dictationBusy
                      ? t('settings.dictation.upload.busy')
                      : t('settings.dictation.upload.btn')}
                  </span>
                </button>
              </div>
            </SettingRow>

            <div className="flex flex-col gap-2 px-4 py-3.5">
          <div className="flex items-center justify-between gap-2">
            <label
              htmlFor="dictation-smart-paste-scratchpad"
              className="text-[12.5px] font-medium text-white"
            >
              {t('settings.dictation.scratch.label')}
            </label>
            {scratchValue && (
              <button
                type="button"
                onClick={() => setScratchValue('')}
                className="text-[11px] text-zinc-400 transition-colors hover:text-white"
              >
                {t('settings.dictation.scratch.clear')}
              </button>
            )}
          </div>
          <textarea
            id="dictation-smart-paste-scratchpad"
            data-testid="dictation-scratchpad"
            rows={2}
            value={scratchValue}
            onChange={(e) => setScratchValue(e.target.value)}
            placeholder={t('settings.dictation.scratch.placeholder', {
              shortcut: dictationShortcutLabel,
            })}
            aria-label={t('settings.dictation.scratch.aria')}
            className="w-full resize-none rounded-[10px] border border-white/[0.10] bg-[#0B0D13] px-3 py-2 text-[12px] leading-relaxed text-white outline-none transition-colors placeholder:text-zinc-500 focus:border-white/35"
          />

          {dictationError && (
            <div
              data-testid="dictation-tab-error"
              className="flex items-center gap-2 rounded-[9px] border border-rose-500/25 bg-rose-500/10 px-3 py-2 text-[11.5px] text-rose-200"
            >
              <AlertCircle className="h-3.5 w-3.5 shrink-0 text-rose-400" />
              <span className="flex-1">{dictationError}</span>
            </div>
          )}

          {dictationResult && !dictationError && (
            <div
              data-testid="dictation-tab-result"
              className="flex flex-col gap-2 rounded-[10px] border border-white/[0.09] bg-white/[0.03] px-3.5 py-2.5"
            >
              <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-zinc-400">
                <span>
                  {t('settings.dictation.result.meta', {
                    model: dictationResult.model,
                    mode: dictationResult.agentMode,
                    words: dictationResult.wordCount,
                    sec: dictationResult.durationSec,
                  })}
                </span>
                <div className="flex items-center gap-2">
                  {dictationResult.canUndoPaste && (
                    <button
                      type="button"
                      onClick={onUndoDictationPaste}
                      className="inline-flex items-center gap-1 text-zinc-300 transition-colors hover:text-white"
                    >
                      <RotateCcw className="h-3 w-3" />
                      <span>{t('common.undo')}</span>
                    </button>
                  )}
                  <button
                    type="button"
                    onClick={() => onCopyDictationText(dictationResult.text)}
                    className="inline-flex items-center gap-1 font-medium text-white transition-colors hover:text-zinc-200"
                  >
                    <Copy className="h-3 w-3" />
                    <span>{t('common.copy')}</span>
                  </button>
                </div>
              </div>
              <p className="text-[12px] leading-relaxed text-zinc-100">{dictationResult.text}</p>
            </div>
          )}
            </div>
          </SettingsCard>
        </div>
      </SectionGroup>

      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-white/[0.06] pt-4">
        <span className="text-[11.5px] text-zinc-400">
          Push-to-Talk:{' '}
          <kbd className="font-mono-tech rounded bg-white/[0.08] px-1.5 py-0.5 text-[10.5px] text-zinc-200">
            {dictationShortcutLabel}
          </kbd>{' '}
          {t('settings.dictation.footer.or')}{' '}
          <kbd className="font-mono-tech rounded bg-white/[0.08] px-1.5 py-0.5 text-[10.5px] text-zinc-200">
            D
          </kbd>
        </span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            data-testid="dictation-start-btn"
            onClick={onTestDictation}
            disabled={dictationBusy}
            className="inline-flex h-[32px] items-center gap-1.5 rounded-[9px] bg-white px-4 text-[12px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 disabled:opacity-45 focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <Mic className="h-3.5 w-3.5" strokeWidth={2.2} />
            {t('settings.dictation.footer.startBtn')}
          </button>
        </div>
      </div>
    </>
  );
}
