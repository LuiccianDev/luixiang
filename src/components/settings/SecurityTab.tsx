import { Lock, ScanFace, ShieldCheck, ShieldOff } from 'lucide-react';
import type { FaceIdHelloConfig, HelloCapabilityInfo } from '../../config/types';
import { useI18n } from '../../i18n/I18nContext';
import {
  CompactSwitchRow,
  SectionGroup,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  ToggleSwitch,
} from './ui';

interface SecurityTabProps {
  faceIdHelloEnabled: boolean;
  faceIdHelloConfig: FaceIdHelloConfig;
  vaultRequireWindowsHello: boolean;
  helloCapability: HelloCapabilityInfo;
  helloUnlocked: boolean;
  helloVerifying: boolean;
  onToggleFaceIdHelloEnabled: () => void;
  onChangeFaceIdHelloConfig: (patch: Partial<FaceIdHelloConfig>) => void;
  onToggleVaultRequireWindowsHello: () => void;
  onTestWindowsHello: () => void;
  onLockWindowsHello: () => void;
}

export function SecurityTab({
  faceIdHelloEnabled,
  faceIdHelloConfig,
  vaultRequireWindowsHello,
  helloCapability,
  helloUnlocked,
  helloVerifying,
  onToggleFaceIdHelloEnabled,
  onChangeFaceIdHelloConfig,
  onToggleVaultRequireWindowsHello,
  onTestWindowsHello,
  onLockWindowsHello,
}: SecurityTabProps) {
  const { t } = useI18n();
  return (
    <div className="flex flex-col gap-6">
      {/* Hero Status & Master Toggle Card */}
      <SectionGroup
        title={t('settings.security.title')}
        subtitle={t('settings.security.subtitle')}
      >
        <SettingsCard>
          <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
            <div className="flex min-w-0 flex-col gap-1">
              <div className="flex flex-wrap items-center gap-2">
                <span className="text-[13.5px] font-semibold text-white">
                  {helloCapability.providerLabel}
                </span>
                <span
                  className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10.5px] font-medium ${
                    helloUnlocked
                      ? 'border-emerald-400/25 bg-emerald-400/10 text-emerald-300'
                      : 'border-white/[0.1] bg-white/[0.04] text-zinc-400'
                  }`}
                >
                  {helloUnlocked ? (
                    <ShieldCheck className="h-3 w-3 text-emerald-400" />
                  ) : (
                    <ShieldOff className="h-3 w-3 text-zinc-400" />
                  )}
                  {helloUnlocked
                    ? t('settings.security.sessionVerified')
                    : t('settings.security.sessionLocked')}
                </span>
              </div>
              <span className="text-[11.5px] text-zinc-400">{helloCapability.detail}</span>
            </div>

            <div className="flex items-center gap-2">
              {helloUnlocked && (
                <button
                  type="button"
                  onClick={onLockWindowsHello}
                  className="inline-flex h-[30px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-3 text-[11.5px] font-medium text-zinc-200 transition-colors hover:bg-white/[0.10] hover:text-white"
                >
                  <Lock className="h-3.5 w-3.5" />
                  <span>{t('settings.security.lockNow')}</span>
                </button>
              )}
              <button
                type="button"
                disabled={!helloCapability.available || helloVerifying}
                onClick={onTestWindowsHello}
                data-testid="face-id-hello-test-btn"
                className="inline-flex h-[30px] items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-opacity hover:opacity-90 disabled:opacity-45"
              >
                <ScanFace className="h-3.5 w-3.5" strokeWidth={2.2} />
                <span>
                  {helloVerifying ? t('settings.security.verifying') : t('settings.security.testHello')}
                </span>
              </button>
            </div>
          </div>

          <SettingRow
            compact
            title={t('settings.security.guardTitle')}
            description={t('settings.security.guardDesc')}
          >
            <ToggleSwitch
              checked={faceIdHelloEnabled}
              label={t('settings.security.guardTitle')}
              onToggle={onToggleFaceIdHelloEnabled}
            />
          </SettingRow>
        </SettingsCard>
      </SectionGroup>

      {/* Protection Rules Card */}
      <SectionGroup
        title={t('settings.security.rulesTitle')}
        subtitle={t('settings.security.rulesSubtitle')}
      >
        <SettingsCard>
          <CompactSwitchRow
            padded
            disabled={!faceIdHelloEnabled}
            title={t('settings.security.clipboardTitle')}
            description={t('settings.security.clipboardDesc')}
            hint={!faceIdHelloEnabled ? t('settings.security.guardOffHint') : undefined}
            checked={faceIdHelloConfig.protectClipboard}
            label={t('settings.security.clipboardTitle')}
            onToggle={() =>
              onChangeFaceIdHelloConfig({
                protectClipboard: !faceIdHelloConfig.protectClipboard,
              })
            }
          />

          <CompactSwitchRow
            padded
            title={t('settings.security.vaultTitle')}
            description={t('settings.security.vaultDesc')}
            checked={vaultRequireWindowsHello}
            label={t('settings.security.vaultAria')}
            onToggle={onToggleVaultRequireWindowsHello}
          />

          <SettingRow
            compact
            title={t('settings.security.autoLockTitle')}
            description={t('settings.security.autoLockDesc')}
          >
            <SegmentedControl<`${0 | 2 | 5 | 15}`>
              ariaLabel={t('settings.security.autoLockAria')}
              value={`${faceIdHelloConfig.autoLockMinutes}`}
              onChange={(val) =>
                onChangeFaceIdHelloConfig({
                  autoLockMinutes: Number(val) as FaceIdHelloConfig['autoLockMinutes'],
                })
              }
              options={[
                { id: '0', label: t('settings.security.autoLock.always') },
                { id: '2', label: t('settings.security.autoLock.2m') },
                { id: '5', label: t('settings.security.autoLock.5m') },
                { id: '15', label: t('settings.security.autoLock.15m') },
              ]}
            />
          </SettingRow>
        </SettingsCard>
      </SectionGroup>
    </div>
  );
}
