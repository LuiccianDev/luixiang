import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Eye, RotateCcw, Sparkles } from 'lucide-react';
import type {
  BackdropMode,
  NotchEyeConfig,
  NotchEyeGestureId,
  NotchEyeMoodState,
  NotchEyePersonality,
  NotchEyePreviewRequest,
  NotchEyeStyleMode,
  RgbTuple,
  ShellStyle,
} from '../../config/types';
import { resolveNotchEyeColor, NOTCH_EYE_GESTURE_DEFINITIONS } from '../../engine/eyes';
import { buildNotchConcaveEarGeometry } from '../../engine/perimeter';
import {
  resolveWallpaperStageBackground,
  type CustomWallpaperData,
  type WallpaperPresetId,
} from '../../engine/wallpaper';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { ExpressiveNotchEyes, type ExpressivePointerState } from '../ExpressiveEyes';
import { EyesPreviewWebGLAura } from './EyesPreviewWebGLAura';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, SliderRow, ToggleSwitch } from './ui';

interface EyesTabProps {
  backdrop: BackdropMode;
  wallpaperPresetId: WallpaperPresetId;
  customWallpaper: CustomWallpaperData | null;
  wallpaperDimming: number;
  targetPalette: RgbTuple[];
  eyeConfig: NotchEyeConfig;
  eyePreviewRequest: NotchEyePreviewRequest | null;
  silentFocusActive: boolean;
  shellStyle: ShellStyle;
  onChangeEyeConfig: (patch: Partial<NotchEyeConfig>) => void;
  onToggleEyeGesture: (gesture: NotchEyeGestureId) => void;
  onPreviewEyeGesture: (gesture: NotchEyeGestureId | 'auto') => void;
  onResetEyeConfig: () => void;
}

const MOOD_LABELS: Record<NotchEyeMoodState, string> = {
  idle: 'Reposo atento',
  blink: 'Parpadeo natural',
  double_blink: 'Parpadeo doble',
  wink: 'Guiño cómplice',
  happy: 'Feliz (^ ^)',
  curious: 'Mirada curiosa',
  sleepy: 'Somnoliento',
  starry: 'Brillo estelar',
};

export function EyesTab({
  backdrop,
  wallpaperPresetId,
  customWallpaper,
  wallpaperDimming,
  targetPalette,
  eyeConfig,
  eyePreviewRequest,
  silentFocusActive,
  shellStyle,
  onChangeEyeConfig,
  onToggleEyeGesture,
  onPreviewEyeGesture,
  onResetEyeConfig,
}: EyesTabProps) {
  const { t } = useI18n();
  const stagePointerRef = useRef<ExpressivePointerState>({ x: 0, y: 0, active: false });
  const stageIdleRef = useRef<number>(Date.now());
  const [stageMood, setStageMood] = useState<NotchEyeMoodState>('idle');
  const [localPreview, setLocalPreview] = useState<NotchEyePreviewRequest | null>(
    eyePreviewRequest
  );
  const previewSeqRef = useRef(100);

  useEffect(() => {
    if (eyePreviewRequest) {
      setLocalPreview(eyePreviewRequest);
    }
  }, [eyePreviewRequest]);

  const handleStagePreview = useCallback(
    (gesture: NotchEyeGestureId | 'auto') => {
      previewSeqRef.current += 1;
      setLocalPreview({ id: previewSeqRef.current, gesture });
      onPreviewEyeGesture(gesture);
    },
    [onPreviewEyeGesture]
  );

  const eyeColor = resolveNotchEyeColor(eyeConfig.styleMode, targetPalette);

  const previewStageStyle = useMemo(() => {
    if (backdrop === 'wallpaper') {
      const resolved = resolveWallpaperStageBackground({
        presetId: wallpaperPresetId,
        customWallpaper,
        dimmingPct: wallpaperDimming,
      });
      return {
        backgroundColor: '#121621',
        backgroundImage: resolved.backgroundImage,
        backgroundSize: 'cover',
        backgroundPosition: 'top center',
        backgroundRepeat: 'no-repeat',
      } as const;
    }

    if (backdrop === 'light') {
      return {
        backgroundColor: '#E5E7EB',
        backgroundImage:
          'linear-gradient(180deg, rgba(245, 247, 250, 0.92) 0%, rgba(226, 232, 240, 0.96) 100%)',
      } as const;
    }

    return {
      backgroundColor: '#121621',
      backgroundImage:
        'radial-gradient(110% 95% at 50% 0%, rgba(56, 68, 92, 0.42) 0%, rgba(18, 22, 33, 0.96) 78%)',
    } as const;
  }, [backdrop, wallpaperPresetId, customWallpaper, wallpaperDimming]);

  const earGeometry = useMemo(() => buildNotchConcaveEarGeometry(16), []);
  const isIslandShell = shellStyle === 'island';
  const moodLabel =
    t(`settings.eyes.mood.${stageMood}` as TranslationKey) || MOOD_LABELS[stageMood] || stageMood;

  return (
    <SectionGroup
      title={t('settings.eyes.title')}
      subtitle={t('settings.eyes.subtitle')}
      action={
        <button
          type="button"
          onClick={onResetEyeConfig}
          className="inline-flex h-[28px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white"
        >
          <RotateCcw className="h-3 w-3" />
          <span>{t('settings.eyes.resetBtn')}</span>
        </button>
      }
    >
      <div className="flex flex-col gap-4 py-5">
        <div
          onPointerMove={(e) => {
            stagePointerRef.current.x = e.clientX;
            stagePointerRef.current.y = e.clientY;
            stagePointerRef.current.active = true;
            stageIdleRef.current = Date.now();
          }}
          onPointerLeave={() => {
            stagePointerRef.current.active = false;
          }}
          style={previewStageStyle}
          data-testid="eyes-preview-stage"
          className="relative flex h-[124px] w-full flex-col items-center justify-between overflow-hidden rounded-[14px] border border-white/[0.10] px-4 pb-3 pt-0"
        >
          <div
            aria-hidden="true"
            className="pointer-events-none absolute inset-x-0 bottom-0 h-[76px] bg-gradient-to-t from-black/90 via-black/58 to-transparent"
          />

          <div
            className={
              isIslandShell
                ? 'relative z-10 mt-2.5 flex h-[52px] w-[276px] items-center justify-center rounded-full border border-white/[0.12] bg-[#000000] shadow-[0_10px_28px_rgba(0,0,0,0.45)]'
                : 'relative z-10 flex h-[56px] w-[280px] items-center justify-center rounded-b-[20px] bg-[#000000]'
            }
          >
            {!isIslandShell && (
              <>
                <svg
                  className="pointer-events-none absolute top-0"
                  style={{
                    left: -earGeometry.baseSize,
                    width: earGeometry.baseSize,
                    height: earGeometry.baseSize,
                    transformOrigin: earGeometry.leftTransformOrigin,
                    transform: earGeometry.transform,
                  }}
                  viewBox={earGeometry.viewBox}
                  shapeRendering="geometricPrecision"
                  fill="none"
                  aria-hidden="true"
                >
                  <path d={earGeometry.leftPath} fill="#000000" />
                </svg>
                <svg
                  className="pointer-events-none absolute top-0"
                  style={{
                    right: -earGeometry.baseSize,
                    width: earGeometry.baseSize,
                    height: earGeometry.baseSize,
                    transformOrigin: earGeometry.rightTransformOrigin,
                    transform: earGeometry.transform,
                  }}
                  viewBox={earGeometry.viewBox}
                  shapeRendering="geometricPrecision"
                  fill="none"
                  aria-hidden="true"
                >
                  <path d={earGeometry.rightPath} fill="#000000" />
                </svg>
              </>
            )}

            <EyesPreviewWebGLAura
              targetPalette={targetPalette}
              pointerPosRef={stagePointerRef}
              mood={stageMood}
              pulseId={localPreview?.id ?? 0}
              silentFocusActive={silentFocusActive}
              shellStyle={shellStyle}
            />

            <div className="relative z-10 flex items-center justify-center">
              <ExpressiveNotchEyes
                eyeConfig={eyeConfig}
                eyeColor={eyeColor}
                pointerPosRef={stagePointerRef}
                lastActivityMsRef={stageIdleRef}
                silentFocusActive={silentFocusActive}
                previewRequest={localPreview}
                scale={2.0}
                testId="eyes-preview-stage-eyes"
                onMoodChange={setStageMood}
              />
            </div>
          </div>

          <div className="relative z-10 flex w-full flex-wrap items-center justify-between gap-2 text-[11.5px] text-zinc-200">
            <span
              data-testid="eyes-live-mood"
              className="flex items-center gap-2 drop-shadow-[0_1px_2px_rgba(0,0,0,0.75)]"
            >
              <Eye className="h-3.5 w-3.5 text-zinc-300" />
              <span>
                {t('settings.eyes.activeMood')}{' '}
                <strong className="font-medium text-white">{moodLabel}</strong>
              </span>
            </span>

            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={() => handleStagePreview('auto')}
                className="inline-flex h-[24px] shrink-0 items-center rounded-[7px] border border-white/[0.14] bg-black/45 px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-100 backdrop-blur-sm transition-colors hover:bg-black/65 hover:text-white"
              >
                {t('settings.eyes.auto')}
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="flex flex-col gap-5 border-t-0">
        <SettingsCard>
          <SettingRow
            compact
            title={t('settings.eyes.enabled.title')}
            description={
              eyeConfig.enabled
                ? t('settings.eyes.enabled.descOn')
                : t('settings.eyes.enabled.descOff')
            }
          >
            <ToggleSwitch
              checked={eyeConfig.enabled}
              label={t('settings.eyes.enabled.title')}
              onToggle={() => onChangeEyeConfig({ enabled: !eyeConfig.enabled })}
            />
          </SettingRow>

          <SettingRow
            compact
            title={t('settings.eyes.personality.title')}
            description={t('settings.eyes.personality.desc')}
          >
            <SegmentedControl<NotchEyePersonality>
              ariaLabel={t('settings.eyes.personality.aria')}
              value={eyeConfig.personality}
              options={[
                { id: 'calm', label: t('settings.eyes.personality.calm') },
                { id: 'balanced', label: t('settings.eyes.personality.balanced') },
                { id: 'playful', label: t('settings.eyes.personality.playful') },
              ]}
              onChange={(personality) => onChangeEyeConfig({ personality })}
            />
          </SettingRow>

          <SettingRow
            compact
            title={t('settings.eyes.gaze.title')}
            description={t('settings.eyes.gaze.desc')}
          >
            <ToggleSwitch
              checked={eyeConfig.gazeTracking}
              label={t('settings.eyes.gaze.title')}
              onToggle={() => onChangeEyeConfig({ gazeTracking: !eyeConfig.gazeTracking })}
            />
          </SettingRow>

          <SettingRow
            compact
            title={t('settings.eyes.doubleBlink.title')}
            description={t('settings.eyes.doubleBlink.desc')}
          >
            <ToggleSwitch
              checked={eyeConfig.doubleBlinkEnabled}
              label={t('settings.eyes.doubleBlink.title')}
              onToggle={() =>
                onChangeEyeConfig({ doubleBlinkEnabled: !eyeConfig.doubleBlinkEnabled })
              }
            />
          </SettingRow>

          <SettingRow
            compact
            title={t('settings.eyes.style.title')}
            description={t('settings.eyes.style.desc')}
          >
            <SegmentedControl<NotchEyeStyleMode>
              ariaLabel={t('settings.eyes.style.aria')}
              value={eyeConfig.styleMode}
              options={[
                { id: 'oled_white', label: t('settings.eyes.style.oled') },
                { id: 'wallpaper_tint', label: t('settings.eyes.style.tint') },
              ]}
              onChange={(styleMode) => onChangeEyeConfig({ styleMode })}
            />
          </SettingRow>
        </SettingsCard>

        <div className="flex flex-col gap-2.5">
          <div className="flex flex-col gap-0.5">
            <h5 className="text-[13px] font-semibold text-white">
              {t('settings.eyes.gesturesGroupTitle')}
            </h5>
            <p className="text-[11.5px] text-zinc-400">
              {t('settings.eyes.gesturesGroupSubtitle')}
            </p>
          </div>
          <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
            {NOTCH_EYE_GESTURE_DEFINITIONS.map((def) => {
              const enabled = eyeConfig.gestures[def.id];
              const title = t(`settings.eyes.gesture.${def.id}.title` as TranslationKey);
              const desc = t(`settings.eyes.gesture.${def.id}.desc` as TranslationKey);
              const trigger = t(`settings.eyes.gesture.${def.id}.trigger` as TranslationKey);
              return (
                <div
                  key={def.id}
                  className={`flex flex-col justify-between gap-3 rounded-xl border p-3.5 transition-colors ${
                    enabled
                      ? 'border-white/[0.11] bg-white/[0.03]'
                      : 'border-white/[0.06] bg-white/[0.01]'
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex min-w-0 flex-col gap-0.5">
                      <span className="text-[13px] font-medium text-white">{title}</span>
                      <span className="text-[11.5px] leading-snug text-zinc-400">
                        {t('settings.eyes.gestureDesc', { desc, trigger })}
                      </span>
                    </div>
                    <ToggleSwitch
                      checked={enabled}
                      label={title}
                      onToggle={() => onToggleEyeGesture(def.id)}
                    />
                  </div>
                  <div className="flex justify-end">
                    <button
                      type="button"
                      disabled={!eyeConfig.enabled || !enabled}
                      onClick={() => handleStagePreview(def.id)}
                      data-testid={`eyes-preview-btn-${def.id}`}
                      className="inline-flex h-[28px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.11] bg-white/[0.04] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white disabled:pointer-events-none disabled:opacity-40"
                    >
                      <Sparkles className="h-3 w-3" />
                      <span>{t('settings.eyes.testBtn')}</span>
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        <SettingsCard>
          <SettingRow
            compact
            title={t('settings.eyes.autoReactions.title')}
            description={t('settings.eyes.autoReactions.desc')}
          >
            <ToggleSwitch
              checked={eyeConfig.autoContextReactions}
              label={t('settings.eyes.autoReactions.title')}
              onToggle={() =>
                onChangeEyeConfig({
                  autoContextReactions: !eyeConfig.autoContextReactions,
                })
              }
            />
          </SettingRow>

          <SliderRow
            compact
            label={t('settings.eyes.idleSleep.title')}
            description={t('settings.eyes.idleSleep.desc')}
            valueText={`${eyeConfig.idleSleepSec} s`}
            min={10}
            max={120}
            value={eyeConfig.idleSleepSec}
            onChange={(idleSleepSec) => onChangeEyeConfig({ idleSleepSec })}
          />
        </SettingsCard>
      </div>
    </SectionGroup>
  );
}
