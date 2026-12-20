import { useState } from 'react';
import { PanelLeft, PanelRight, RefreshCw, Sun, Volume2 } from 'lucide-react';
import type { SideNotchEdge, SideNotchFocusId, SideNotchMode } from '../../config/types';
import { isNativeDesktop, type BrightnessMonitorDto } from '../../engine/nativeIpc';
import { useI18n } from '../../i18n/I18nContext';
import {
  SectionGroup,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  SliderRow,
  ToggleSwitch,
} from './ui';

interface SideTabProps {
  isNativeDesktopHost?: boolean;
  sideEnabled: boolean;
  sideEdge: SideNotchEdge;
  sideMode: SideNotchMode;
  sideHudChannel: 'volume' | 'brightness';
  sideVolume: number;
  sideBrightness: number;
  sideFocusMode: SideNotchFocusId;
  brightnessMonitors: BrightnessMonitorDto[];
  brightnessTargetIds: string[] | null;
  refreshingBrightnessMonitors: boolean;
  onToggleSideEnabled: () => void;
  onSelectSideEdge: (edge: SideNotchEdge) => void;
  onSelectSideMode: (mode: SideNotchMode) => void;
  onSwitchSideHudChannel: (ch: 'volume' | 'brightness') => void;
  onChangeSideVolume: (val: number) => void;
  onChangeSideBrightness: (val: number) => void;
  onSelectSideFocusMode: (focus: SideNotchFocusId) => void;
  onRefreshBrightnessMonitors: () => void;
  onSelectBrightnessTargetMode: (mode: 'all' | 'primary') => void;
  onToggleBrightnessMonitor: (monitorId: string) => void;
}

export function SideTab({
  isNativeDesktopHost,
  sideEnabled,
  sideEdge,
  sideMode,
  sideHudChannel,
  sideVolume,
  sideBrightness,
  sideFocusMode,
  brightnessMonitors,
  brightnessTargetIds,
  refreshingBrightnessMonitors,
  onToggleSideEnabled,
  onSelectSideEdge,
  onSelectSideMode,
  onSwitchSideHudChannel,
  onChangeSideVolume,
  onChangeSideBrightness,
  onSelectSideFocusMode,
  onRefreshBrightnessMonitors,
  onSelectBrightnessTargetMode,
  onToggleBrightnessMonitor,
}: SideTabProps) {
  const { t } = useI18n();
  const [activeSubTab, setActiveSubTab] = useState<'anchor' | 'brightness'>('anchor');
  const formatBackendStatus = (backend: BrightnessMonitorDto['backend']): string => {
    if (backend === 'wmi') return t('settings.side.backend.wmi');
    if (backend === 'ddc_ci') return t('settings.side.backend.ddcci');
    return t('settings.side.backend.unsupported');
  };
  const activeHudValue = sideHudChannel === 'volume' ? sideVolume : sideBrightness;
  const nativeDesktop = isNativeDesktopHost ?? isNativeDesktop();
  const isNotchSilenced = sideFocusMode === 'silent' || sideFocusMode === 'sleep';
  const supportedMonitors = brightnessMonitors.filter((m) => m.supported);
  const primarySupportedId =
    (supportedMonitors.find((m) => m.isPrimary) ?? supportedMonitors[0])?.id ?? null;
  const derivedTargetMode: 'all' | 'primary' | 'custom' =
    brightnessTargetIds === null
      ? 'all'
      : primarySupportedId &&
          brightnessTargetIds.length === 1 &&
          brightnessTargetIds[0] === primarySupportedId
        ? 'primary'
        : 'custom';

  return (
    <>
      <div
        data-testid="side-subtabs"
        className="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] pb-3.5"
      >
        <SegmentedControl<'anchor' | 'brightness'>
          value={activeSubTab}
          ariaLabel={t('settings.side.subtabsAria')}
          options={[
            { id: 'anchor', label: t('settings.side.subtab.anchor') },
            { id: 'brightness', label: t('settings.side.subtab.brightness') },
          ]}
          onChange={setActiveSubTab}
        />
      </div>

      {activeSubTab === 'anchor' && (
        <>
      <SectionGroup
        title={t('settings.side.anchor.title')}
        subtitle={t('settings.side.anchor.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.side.resting.title')}
              description={t('settings.side.resting.desc')}
            >
              <ToggleSwitch
                checked={sideEnabled}
                label={t('settings.side.resting.title')}
                onToggle={onToggleSideEnabled}
              />
            </SettingRow>

            <div className="flex flex-col gap-2.5 px-4 py-3.5">
              <div className="flex flex-col gap-0.5">
                <span className="text-[13px] font-medium text-white">
                  {t('settings.side.edge.title')}
                </span>
                <span className="text-[11.5px] text-zinc-400">
                  {t('settings.side.edge.desc')}
                </span>
              </div>
              <div
                role="group"
                aria-label={t('settings.side.edge.aria')}
                className="grid grid-cols-2 gap-2.5"
              >
                {(
                  [
                    {
                      id: 'left' as const,
                      label: t('settings.side.edge.left'),
                      icon: <PanelLeft className="h-4 w-4" />,
                    },
                    {
                      id: 'right' as const,
                      label: t('settings.side.edge.right'),
                      icon: <PanelRight className="h-4 w-4" />,
                    },
                  ] as const
                ).map((opt) => {
                  const active = sideEdge === opt.id;
                  return (
                    <button
                      key={opt.id}
                      type="button"
                      onClick={() => onSelectSideEdge(opt.id)}
                      className={`flex items-center justify-center gap-2 rounded-xl border px-3.5 py-2.5 text-[12.5px] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                        active
                          ? 'border-white/35 bg-white/[0.1] text-white'
                          : 'border-white/[0.08] bg-white/[0.02] text-zinc-400 hover:border-white/[0.16] hover:bg-white/[0.05] hover:text-zinc-200'
                      }`}
                    >
                      {opt.icon}
                      <span>{opt.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            <SettingRow
              compact
              title={t('settings.side.module.title')}
              description={t('settings.side.module.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.side.module.aria')}
                value={sideMode}
                onChange={onSelectSideMode}
                options={[
                  { id: 'hud', label: 'HUD' },
                  {
                    id: 'focus',
                    label: nativeDesktop
                      ? t('settings.side.module.dnd')
                      : t('settings.side.module.focus'),
                  },
                ]}
              />
            </SettingRow>
          </SettingsCard>
        </div>
      </SectionGroup>

      <SectionGroup
        title={
          nativeDesktop ? t('settings.side.hudSectionNative') : t('settings.side.hudSectionWeb')
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.side.hudChannel.title')}
              description={t('settings.side.hudChannel.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.side.hudChannel.aria')}
                value={sideHudChannel}
                onChange={onSwitchSideHudChannel}
                options={[
                  {
                    id: 'volume',
                    label: t('settings.side.hudChannel.volume'),
                    icon: <Volume2 className="h-3.5 w-3.5" />,
                  },
                  {
                    id: 'brightness',
                    label: t('settings.side.hudChannel.brightness'),
                    icon: <Sun className="h-3.5 w-3.5" />,
                  },
                ]}
              />
            </SettingRow>

            <SliderRow
              compact
              label={
                sideHudChannel === 'volume'
                  ? t('settings.side.slider.volume')
                  : t('settings.side.slider.brightness')
              }
              description={t('settings.side.slider.desc')}
              valueText={`${activeHudValue}%`}
              min={0}
              max={100}
              value={activeHudValue}
              onChange={(val) => {
                if (sideHudChannel === 'volume') onChangeSideVolume(val);
                else onChangeSideBrightness(val);
              }}
            />

            {nativeDesktop ? (
              <SettingRow
                compact
                title={t('settings.side.dnd.title')}
                description={t('settings.side.dnd.desc')}
              >
                <ToggleSwitch
                  checked={isNotchSilenced}
                  label={t('settings.side.dnd.aria')}
                  onToggle={() => onSelectSideFocusMode(isNotchSilenced ? 'work' : 'silent')}
                />
              </SettingRow>
            ) : (
              <SettingRow
                compact
                title={t('settings.side.focusMode.title')}
                description={t('settings.side.focusMode.desc')}
              >
                <SegmentedControl
                  ariaLabel={t('settings.side.focusMode.title')}
                  value={sideFocusMode}
                  onChange={onSelectSideFocusMode}
                  options={[
                    { id: 'silent', label: 'Silent' },
                    { id: 'sleep', label: 'Sleep' },
                    { id: 'work', label: 'Work' },
                    { id: 'personal', label: 'Personal' },
                  ]}
                />
              </SettingRow>
            )}
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}

      {activeSubTab === 'brightness' && (
      <SectionGroup
        title={t('settings.side.monitors.title')}
        subtitle={t('settings.side.monitors.subtitle')}
        action={
          <button
            type="button"
            disabled={refreshingBrightnessMonitors}
            onClick={onRefreshBrightnessMonitors}
            data-testid="settings-refresh-brightness-monitors"
            className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white disabled:opacity-50"
          >
            <RefreshCw
              className={`h-3 w-3 ${refreshingBrightnessMonitors ? 'animate-spin' : ''}`}
            />
            <span>
              {refreshingBrightnessMonitors
                ? t('settings.side.monitors.detecting')
                : t('settings.side.monitors.detectBtn')}
            </span>
          </button>
        }
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.side.monitors.targetMode')}
              description={t('settings.side.monitors.targetModeDesc')}
            >
              <SegmentedControl<'all' | 'primary' | 'custom'>
                ariaLabel={t('settings.side.monitors.targetModeAria')}
                value={derivedTargetMode}
                onChange={(next) => {
                  if (next === 'all' || next === 'primary') {
                    onSelectBrightnessTargetMode(next);
                  }
                }}
                options={[
                  { id: 'all', label: t('settings.side.monitors.allSupported') },
                  { id: 'primary', label: t('settings.side.monitors.primaryOnly') },
                ]}
              />
            </SettingRow>

            {!nativeDesktop || brightnessMonitors.length === 0 ? (
              <div className="px-4 py-3.5">
                <p className="text-[12px] leading-relaxed text-zinc-400">
                  {t('settings.side.monitors.nativeOnlyNote')}
                </p>
              </div>
            ) : (
              brightnessMonitors.map((m) => {
                const checked =
                  m.supported &&
                  (brightnessTargetIds === null || brightnessTargetIds.includes(m.id));
                return (
                  <div
                    key={m.id}
                    className="flex min-h-[56px] flex-wrap items-center justify-between gap-x-8 gap-y-3 px-4 py-3.5"
                  >
                    <div className="flex min-w-[220px] flex-1 flex-col gap-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-[13px] font-medium tracking-[-0.008em] text-white">
                          {m.name}
                        </span>
                        <span className="rounded-md border border-white/[0.08] bg-white/[0.04] px-1.5 py-0.5 text-[10.5px] font-medium text-zinc-300">
                          {m.isPrimary
                            ? t('settings.side.monitors.primaryBadge')
                            : t('settings.side.monitors.secondaryBadge')}
                        </span>
                      </div>
                      <span className="text-[11.5px] text-zinc-400">
                        {formatBackendStatus(m.backend)}
                        {m.supported && m.percent !== null ? ` · ${m.percent}%` : ''}
                      </span>
                    </div>
                    <div className="shrink-0">
                      {m.supported ? (
                        <ToggleSwitch
                          checked={checked}
                          label={t('settings.side.monitors.controlAria', { name: m.name })}
                          onToggle={() => onToggleBrightnessMonitor(m.id)}
                        />
                      ) : (
                        <button
                          type="button"
                          role="switch"
                          aria-checked={false}
                          aria-label={t('settings.side.monitors.controlAria', { name: m.name })}
                          disabled
                          className="relative inline-flex h-[20px] w-[36px] shrink-0 cursor-not-allowed items-center rounded-full bg-white/[0.08] opacity-40"
                        >
                          <span className="h-[14px] w-[14px] translate-x-[3px] rounded-full bg-zinc-500" />
                        </button>
                      )}
                    </div>
                  </div>
                );
              })
            )}
          </SettingsCard>
        </div>
      </SectionGroup>
      )}
    </>
  );
}
