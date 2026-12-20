import { Camera, RefreshCw, RotateCcw } from 'lucide-react';
import type { BackdropMode, MediaInputDeviceOption } from '../../config/types';
import { DEFAULT_DEVICE_ID, formatFormFactorLabel } from '../../engine/devices';
import { useI18n, type AppLanguage } from '../../i18n/I18nContext';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, ToggleSwitch } from './ui';

interface GeneralTabProps {
  isNativeDesktopHost?: boolean;
  language: AppLanguage;
  backdrop: BackdropMode;
  showGrid: boolean;
  autostartEnabled: boolean;
  autostartBusy: boolean;
  cameraDevices: MediaInputDeviceOption[];
  selectedCameraDeviceId: string;
  refreshingDevices: boolean;
  onSelectLanguage: (lang: AppLanguage) => void;
  onSelectBackdrop: (b: BackdropMode) => void;
  onToggleGrid: () => void;
  onToggleAutostart: () => void;
  onResetPreferences: () => void;
  onRefreshMediaDevices: () => void;
  onSelectCameraDevice: (deviceId: string) => void;
  onTestCameraPreview: () => void;
}

export function GeneralTab({
  isNativeDesktopHost = false,
  language,
  backdrop,
  showGrid,
  autostartEnabled,
  autostartBusy,
  cameraDevices,
  selectedCameraDeviceId,
  refreshingDevices,
  onSelectLanguage,
  onSelectBackdrop,
  onToggleGrid,
  onToggleAutostart,
  onResetPreferences,
  onRefreshMediaDevices,
  onSelectCameraDevice,
  onTestCameraPreview,
}: GeneralTabProps) {
  const { language: activeLanguage, t } = useI18n();
  const selectedCameraObj =
    cameraDevices.find((d) => d.deviceId === selectedCameraDeviceId) ?? cameraDevices[0];

  return (
    <div className="flex flex-col gap-6">
      <SectionGroup
        title={t('settings.general.section.title')}
        subtitle={
          isNativeDesktopHost
            ? t('settings.general.section.subtitleNative')
            : t('settings.general.section.subtitleWeb')
        }
      >
        <SettingsCard>
          <SettingRow
            compact
            title={t('settings.general.language.title')}
            description={t('settings.general.language.description')}
          >
            <SegmentedControl
              ariaLabel={t('settings.general.language.ariaLabel')}
              value={language}
              onChange={onSelectLanguage}
              options={[
                { id: 'en', label: t('settings.general.language.optionEn') },
                { id: 'es', label: t('settings.general.language.optionEs') },
              ]}
            />
          </SettingRow>

          {!isNativeDesktopHost && (
            <>
              <SettingRow
                compact
                title={t('settings.general.backdrop.title')}
                description={t('settings.general.backdrop.description')}
              >
                <SegmentedControl
                  ariaLabel={t('settings.general.backdrop.aria')}
                  value={backdrop}
                  onChange={onSelectBackdrop}
                  options={[
                    { id: 'dark', label: t('settings.general.backdrop.dark') },
                    { id: 'light', label: t('settings.general.backdrop.light') },
                    { id: 'wallpaper', label: t('settings.general.backdrop.wallpaper') },
                  ]}
                />
              </SettingRow>

              <SettingRow
                compact
                title={t('settings.general.grid.title')}
                description={t('settings.general.grid.description')}
              >
                <ToggleSwitch
                  checked={showGrid}
                  label={t('settings.general.grid.title')}
                  onToggle={onToggleGrid}
                />
              </SettingRow>
            </>
          )}

          {isNativeDesktopHost && (
            <SettingRow
              compact
              title={t('settings.general.autostart.title')}
              description={t('settings.general.autostart.description')}
            >
              <div
                aria-busy={autostartBusy}
                className={
                  autostartBusy ? 'pointer-events-none opacity-55 transition-opacity' : ''
                }
              >
                <ToggleSwitch
                  checked={autostartEnabled}
                  label={t('settings.general.autostart.title')}
                  onToggle={() => {
                    if (!autostartBusy) onToggleAutostart();
                  }}
                />
              </div>
            </SettingRow>
          )}

          <SettingRow
            compact
            title={t('settings.general.reset.title')}
            description={t('settings.general.reset.description')}
          >
            <button
              type="button"
              data-testid="general-reset-preferences-btn"
              onClick={onResetPreferences}
              className="inline-flex h-[32px] items-center gap-1.5 rounded-[8px] border border-white/[0.11] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:border-red-400/30 hover:bg-red-500/10 hover:text-red-200 focus-visible:outline-2 focus-visible:outline-white/60"
            >
              <RotateCcw className="h-3.5 w-3.5" />
              {t('settings.general.reset.btn')}
            </button>
          </SettingRow>
        </SettingsCard>
      </SectionGroup>

      <SectionGroup
        title={t('settings.general.camera.title')}
        subtitle={t('settings.general.camera.subtitle')}
        action={
          <button
            type="button"
            disabled={refreshingDevices}
            onClick={onRefreshMediaDevices}
            data-testid="settings-refresh-devices"
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white disabled:opacity-50"
          >
            <RefreshCw className={`h-3 w-3 ${refreshingDevices ? 'animate-spin' : ''}`} />
            <span>
              {refreshingDevices
                ? t('settings.general.camera.detecting')
                : t('settings.general.camera.detectBtn')}
            </span>
          </button>
        }
      >
        <SettingsCard>
          <SettingRow
            compact
            title={t('settings.general.camera.activeTitle')}
            description={
              selectedCameraObj
                ? t('settings.general.camera.activeDescDetected', {
                    formFactor: formatFormFactorLabel(selectedCameraObj.formFactor, activeLanguage),
                    count: Math.max(0, cameraDevices.length - 1),
                  })
                : t('settings.general.camera.activeDescDefault')
            }
          >
            <div className="flex flex-wrap items-center gap-2">
              <select
                aria-label={t('settings.general.camera.selectAria')}
                data-testid="settings-camera-select"
                value={selectedCameraDeviceId}
                onChange={(e) => onSelectCameraDevice(e.target.value)}
                className="h-[32px] max-w-[220px] min-w-[170px] truncate rounded-[8px] border border-white/[0.12] bg-[#141720] px-3 text-[12px] font-medium text-white outline-none transition-colors hover:border-white/[0.24] focus-visible:border-white/50"
              >
                {cameraDevices.map((dev) => (
                  <option
                    key={dev.deviceId}
                    value={dev.deviceId}
                    className="bg-[#11131A] text-white"
                  >
                    {dev.deviceId === DEFAULT_DEVICE_ID
                      ? dev.label
                      : `${dev.label} (${formatFormFactorLabel(dev.formFactor, activeLanguage)})`}
                  </option>
                ))}
              </select>
              <button
                type="button"
                data-testid="settings-camera-test-btn"
                onClick={onTestCameraPreview}
                className="inline-flex h-[32px] items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-opacity hover:opacity-90"
              >
                <Camera className="h-3.5 w-3.5" />
                <span>{t('settings.general.camera.testBtn')}</span>
              </button>
            </div>
          </SettingRow>
        </SettingsCard>
      </SectionGroup>
    </div>
  );
}
