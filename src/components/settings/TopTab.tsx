import { useState } from 'react';
import { Monitor, RefreshCw } from 'lucide-react';
import type {
  FloatingDockVisibility,
  MiniNotchIdleMode,
  ModuleId,
  MonitorProfile,
  NotchScaleFactor,
  ShellStyle,
  ViewId,
} from '../../config/types';
import { MODULE_ORDER, VIEW_CONFIG } from '../../config/data';
import { NOTCH_SCALE_PRESETS } from '../../engine/scale';
import { useI18n } from '../../i18n/I18nContext';
import type { TranslationKey } from '../../i18n/en';
import { TOP_MODULES } from './types';
import { SectionGroup, SegmentedControl, SettingRow, SettingsCard, ToggleSwitch } from './ui';

interface TopTabProps {
  isNativeDesktopHost?: boolean;
  monitors: MonitorProfile[];
  activeMonitorId: string;
  hasExtendedScreen: boolean;
  collapsedBaseSize: { w: number; h: number };
  expandedBaseSize: { w: number; h: number; label: string };
  view: ViewId;
  hiddenCarouselModules: ModuleId[];
  shellStyle: ShellStyle;
  notchScale: NotchScaleFactor;
  floatingDockVisibility: FloatingDockVisibility;
  miniNotchIdleMode: MiniNotchIdleMode;
  stayAwake: boolean;
  autoOpenOnAlert: boolean;
  forceHover: boolean;
  onSelectMonitor: (id: string) => void;
  onRefreshMonitors?: () => void;
  onSelectNotchScale: (scale: NotchScaleFactor) => void;
  onChangeMonitorCount: (count: 1 | 2 | 3) => void;
  onSelectShellStyle: (s: ShellStyle) => void;
  onSelectFloatingDockVisibility: (v: FloatingDockVisibility) => void;
  onSelectMiniNotchIdleMode: (mode: MiniNotchIdleMode) => void;
  onToggleStayAwake: () => void;
  onToggleAutoOpenOnAlert: () => void;
  onToggleHover: () => void;
  onSelectView: (v: ViewId) => void;
  onToggleCarouselModule: (id: ModuleId) => void;
}

export function TopTab({
  isNativeDesktopHost = false,
  monitors,
  activeMonitorId,
  hasExtendedScreen,
  collapsedBaseSize,
  expandedBaseSize,
  view,
  hiddenCarouselModules,
  shellStyle,
  notchScale,
  floatingDockVisibility,
  miniNotchIdleMode,
  stayAwake,
  autoOpenOnAlert,
  forceHover,
  onSelectMonitor,
  onRefreshMonitors,
  onSelectNotchScale,
  onChangeMonitorCount,
  onSelectShellStyle,
  onSelectFloatingDockVisibility,
  onSelectMiniNotchIdleMode,
  onToggleStayAwake,
  onToggleAutoOpenOnAlert,
  onToggleHover,
  onSelectView,
  onToggleCarouselModule,
}: TopTabProps) {
  const { t } = useI18n();
  const [activeSubTab, setActiveSubTab] = useState<'layout' | 'modules'>('layout');
  const activeMonitor = monitors.find((m) => m.id === activeMonitorId) ?? monitors[0];
  const monitorCount = Math.min(3, Math.max(1, monitors.length)) as 1 | 2 | 3;

  const localizedRoleLabel = (mon: MonitorProfile): string =>
    mon.isPrimary
      ? t('settings.top.displays.rolePrimary')
      : mon.roleLabel.toLowerCase().includes('ext')
        ? t('settings.top.displays.roleExternal')
        : t('settings.top.displays.roleSecondary');

  return (
    <>
      <div
        data-testid="top-subtabs"
        className="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] pb-3.5"
      >
        <SegmentedControl<'layout' | 'modules'>
          value={activeSubTab}
          ariaLabel={t('settings.top.subtabsAria')}
          options={[
            { id: 'layout', label: t('settings.top.subtab.layout') },
            { id: 'modules', label: t('settings.top.subtab.modules') },
          ]}
          onChange={setActiveSubTab}
        />
      </div>

      {activeSubTab === 'layout' && (
        <>
          <SectionGroup
        title={t('settings.top.displays.title')}
        subtitle={t('settings.top.displays.subtitle')}
        action={
          isNativeDesktopHost ? (
            <div className="flex items-center gap-2.5">
              {monitors.length > 1 && (
                <span className="text-[11px] text-zinc-400">
                  {t('settings.top.displays.multiDetected')}
                </span>
              )}
              {onRefreshMonitors && (
                <button
                  type="button"
                  data-testid="refresh-monitors-btn"
                  onClick={onRefreshMonitors}
                  className="inline-flex h-[28px] items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-2.5 text-[11px] font-medium text-zinc-200 transition-colors hover:bg-white/[0.12] hover:text-white focus-visible:outline-2 focus-visible:outline-white/60"
                >
                  <RefreshCw className="h-3 w-3" />
                  <span>{t('settings.top.displays.detectBtn')}</span>
                </button>
              )}
            </div>
          ) : (
            <div className="flex items-center gap-2.5">
              {hasExtendedScreen && (
                <span className="text-[11px] text-zinc-400">
                  {t('settings.top.displays.multiDetected')}
                </span>
              )}
              <div
                role="group"
                aria-label={t('settings.top.displays.countAria')}
                className="inline-flex h-[26px] items-center gap-0.5 rounded-[8px] bg-white/[0.06] p-0.5"
              >
                {([1, 2, 3] as const).map((cnt) => {
                  const active = monitorCount === cnt;
                  return (
                    <button
                      key={cnt}
                      type="button"
                      data-testid={`monitor-count-${cnt}`}
                      onClick={() => onChangeMonitorCount(cnt)}
                      className={`h-full rounded-[6px] px-2 text-[10.5px] font-medium whitespace-nowrap transition-colors ${
                        active
                          ? 'bg-white font-semibold text-black'
                          : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                      }`}
                    >
                      {cnt === 1
                        ? t('settings.top.displays.countOne', { count: cnt })
                        : t('settings.top.displays.countMany', { count: cnt })}
                    </button>
                  );
                })}
              </div>
            </div>
          )
        }
      >
        <div className="pt-1">
          <SettingsCard>
            {(monitors.length > 1 || isNativeDesktopHost) && (
              <div className="flex flex-col gap-2.5 px-4 py-3.5">
                <div className="flex items-baseline justify-between gap-2">
                  <span className="text-[13px] font-medium text-white/95">
                    {t('settings.top.displays.targetTitle')}
                  </span>
                  <span className="text-[11px] text-zinc-400">
                    {t('settings.top.displays.targetGlobalNote')}
                  </span>
                </div>
                <div
                  role="radiogroup"
                  aria-label={t('settings.top.displays.targetAria')}
                  className={`grid grid-cols-1 gap-2 ${
                    monitors.length === 2 ? 'sm:grid-cols-2' : 'sm:grid-cols-3'
                  }`}
                >
                  {monitors.map((mon) => {
                    const selected = mon.id === activeMonitor?.id;
                    return (
                      <button
                        key={mon.id}
                        type="button"
                        role="radio"
                        aria-checked={selected}
                        data-testid={`monitor-card-${mon.id}`}
                        onClick={() => onSelectMonitor(mon.id)}
                        className={`flex min-w-0 flex-col gap-2 rounded-[10px] border p-3 text-left transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                          selected
                            ? 'border-white/35 bg-white/[0.09]'
                            : 'border-white/[0.07] bg-white/[0.02] hover:border-white/[0.16] hover:bg-white/[0.05]'
                        }`}
                      >
                        <div className="flex items-center justify-between gap-2">
                          <span className="flex min-w-0 items-center gap-1.5 text-[12px] font-semibold text-white">
                            <Monitor
                              className={`h-3.5 w-3.5 shrink-0 ${
                                selected ? 'text-white' : 'text-zinc-400'
                              }`}
                            />
                            <span className="truncate">{mon.name}</span>
                          </span>
                          <span className="shrink-0 text-[10.5px] font-medium text-zinc-300">
                            {selected
                              ? t('settings.top.displays.badgeActive')
                              : mon.isPrimary
                                ? t('settings.top.displays.badgePrimary')
                                : t('settings.top.displays.badgeAvailable')}
                          </span>
                        </div>
                        <div className="font-mono-tech tabular-nums flex items-center gap-1.5 truncate text-[10.5px] text-zinc-400">
                          <span className="shrink-0">{localizedRoleLabel(mon)}</span>
                          <span aria-hidden="true">·</span>
                          <span className="truncate">{mon.resolutionLabel}</span>
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            <SettingRow
              compact
              title={t('settings.top.scale.title')}
              description={t('settings.top.scale.desc', {
                idleW: Math.round(collapsedBaseSize.w * notchScale),
                idleH: Math.round(collapsedBaseSize.h * notchScale),
                label: expandedBaseSize.label,
                expW: Math.round(expandedBaseSize.w * notchScale),
                expH: Math.round(expandedBaseSize.h * notchScale),
              })}
            >
              <div
                role="group"
                aria-label={t('settings.top.scale.aria')}
                className="inline-flex h-[30px] items-center gap-0.5 rounded-[9px] bg-white/[0.06] p-0.5"
              >
                {NOTCH_SCALE_PRESETS.map((preset) => {
                  const active = notchScale === preset.factor;
                  return (
                    <button
                      key={preset.label}
                      type="button"
                      data-testid={`notch-scale-${preset.label.replace('%', '')}`}
                      onClick={() => onSelectNotchScale(preset.factor)}
                      className={`font-mono-tech tabular-nums inline-flex h-full items-center rounded-[7px] px-2.5 text-[11.5px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                        active
                          ? 'bg-white font-semibold text-black'
                          : 'text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100'
                      }`}
                    >
                      {preset.label}
                    </button>
                  );
                })}
              </div>
            </SettingRow>
          </SettingsCard>
        </div>
      </SectionGroup>

      <SectionGroup
        title={t('settings.top.behavior.title')}
        subtitle={t('settings.top.behavior.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.top.shell.title')}
              description={t('settings.top.shell.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.top.shell.aria')}
                value={shellStyle}
                onChange={onSelectShellStyle}
                options={[
                  { id: 'notch', label: t('settings.top.shell.notch') },
                  { id: 'island', label: t('settings.top.shell.island') },
                ]}
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.top.dock.title')}
              description={t('settings.top.dock.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.top.dock.aria')}
                value={floatingDockVisibility}
                onChange={onSelectFloatingDockVisibility}
                options={[
                  { id: 'hover', label: t('settings.top.dock.hover') },
                  { id: 'always', label: t('settings.top.dock.always') },
                ]}
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.top.keepExpanded.title')}
              description={t('settings.top.keepExpanded.desc')}
            >
              <ToggleSwitch
                checked={forceHover}
                label={t('settings.top.keepExpanded.title')}
                onToggle={onToggleHover}
              />
            </SettingRow>
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}

      {activeSubTab === 'modules' && (
        <>
      <SectionGroup
        title={t('settings.top.idle.title')}
        subtitle={t('settings.top.idle.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard>
            <SettingRow
              compact
              title={t('settings.top.miniIdle.title')}
              description={t('settings.top.miniIdle.desc')}
            >
              <SegmentedControl
                ariaLabel={t('settings.top.miniIdle.aria')}
                value={miniNotchIdleMode}
                onChange={onSelectMiniNotchIdleMode}
                options={[
                  { id: 'auto', label: t('settings.top.miniIdle.auto') },
                  { id: 'ambient_eyes', label: t('settings.top.miniIdle.eyesOnly') },
                ]}
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.top.stayAwake.title')}
              description={t('settings.top.stayAwake.desc')}
            >
              <ToggleSwitch
                checked={stayAwake}
                label={t('settings.top.stayAwake.title')}
                onToggle={onToggleStayAwake}
              />
            </SettingRow>

            <SettingRow
              compact
              title={t('settings.top.autoAlert.title')}
              description={t('settings.top.autoAlert.desc')}
            >
              <ToggleSwitch
                checked={autoOpenOnAlert}
                label={t('settings.top.autoAlert.title')}
                onToggle={onToggleAutoOpenOnAlert}
              />
            </SettingRow>
          </SettingsCard>
        </div>
      </SectionGroup>

      <SectionGroup
        title={t('settings.top.carousel.title')}
        subtitle={t('settings.top.carousel.subtitle')}
      >
        <div className="grid grid-cols-1 gap-2.5 pt-1 sm:grid-cols-2">
          {MODULE_ORDER.map((moduleId) => {
            const isHome = moduleId === 'home';
            const visible = isHome || !hiddenCarouselModules.includes(moduleId);
            const moduleKey = `settings.module.${moduleId}` as TranslationKey;
            const label = t(moduleKey) || VIEW_CONFIG[moduleId].label;
            const desc = isHome
              ? t('settings.top.carousel.homeDesc')
              : moduleId === 'camera'
                ? t('settings.top.carousel.cameraDesc')
                : visible
                  ? t('settings.top.carousel.visibleDesc')
                  : t('settings.top.carousel.hiddenDesc');
            return (
              <div
                key={moduleId}
                className={`flex items-center justify-between gap-3 rounded-xl border px-3.5 py-3 transition-colors ${
                  visible
                    ? 'border-white/[0.11] bg-white/[0.03]'
                    : 'border-white/[0.06] bg-white/[0.01]'
                }`}
              >
                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                  <span className="text-[13px] font-medium text-white">{label}</span>
                  <span className="text-[11px] leading-snug text-zinc-400">{desc}</span>
                </div>
                {isHome ? (
                  <span className="shrink-0 rounded-md border border-white/[0.08] bg-white/[0.04] px-2 py-0.5 text-[10.5px] font-medium text-zinc-400">
                    {t('settings.top.carousel.fixed')}
                  </span>
                ) : (
                  <ToggleSwitch
                    checked={visible}
                    label={t('settings.top.carousel.toggleAria', { label })}
                    onToggle={() => onToggleCarouselModule(moduleId)}
                  />
                )}
              </div>
            );
          })}
        </div>
      </SectionGroup>

      <SectionGroup
        title={t('settings.top.activeModule.title')}
        subtitle={t('settings.top.activeModule.subtitle')}
      >
        <div className="pt-1">
          <SettingsCard className="divide-y-0 p-4">
            <div className="flex flex-wrap gap-2">
              {TOP_MODULES.map((m) => {
                const active =
                  view === m.id || (m.id === 'music' && (view === 'lyrics' || view === 'pill'));
                return (
                  <button
                    key={m.id}
                    type="button"
                    onClick={() => onSelectView(m.id)}
                    className={`h-[32px] rounded-[8px] px-3.5 text-[12px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                      active
                        ? 'bg-white font-semibold text-black'
                        : 'border border-white/[0.08] bg-white/[0.04] text-zinc-300 hover:bg-white/[0.10] hover:text-white'
                    }`}
                  >
                    {t(m.labelKey)}
                  </button>
                );
              })}
            </div>
          </SettingsCard>
        </div>
      </SectionGroup>
        </>
      )}
    </>
  );
}
