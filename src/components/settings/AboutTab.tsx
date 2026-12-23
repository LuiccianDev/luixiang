import type {
  MonitorProfile,
  NotchScaleFactor,
  ShellStyle,
  SideNotchEdge,
} from '../../config/types';
import { formatNotchScalePercent } from '../../engine/scale';
import { useI18n } from '../../i18n/I18nContext';
import { PrismaticFoxLogo } from './BrandLogo';
import { APP_VERSION, PRODUCT_INFO_ROWS, RELEASE_HIGHLIGHTS } from './types';
import { SectionGroup, SettingsCard } from './ui';

interface AboutTabProps {
  activeMonitor?: MonitorProfile;
  notchScale: NotchScaleFactor;
  shellStyle: ShellStyle;
  sideEnabled: boolean;
  sideEdge: SideNotchEdge;
}

export function AboutTab({
  activeMonitor,
  notchScale,
  shellStyle,
  sideEnabled,
  sideEdge,
}: AboutTabProps) {
  const { t } = useI18n();
  const sideEdgeLabel =
    sideEdge === 'right' ? t('settings.side.edge.right') : t('settings.side.edge.left');

  return (
    <div className="flex flex-col gap-6">
      {/* Brand Hero Card */}
      <div
        data-testid="about-core-card"
        className="flex flex-col gap-3 rounded-xl border border-white/[0.09] bg-white/[0.025] p-5"
      >
        <div className="flex items-center gap-4">
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl border border-white/[0.1] bg-black/60">
            <PrismaticFoxLogo size={34} />
          </div>
          <div className="flex min-w-0 flex-col gap-1">
            <div className="flex flex-wrap items-center gap-2">
              <h4 className="text-[16px] font-semibold tracking-tight text-white">
                Luixiang Desktop Notch
              </h4>
              <span
                data-testid="about-app-version"
                className="font-mono-tech tabular-nums rounded-full border border-white/[0.12] bg-white/[0.05] px-2.5 py-0.5 text-[11px] font-medium text-zinc-200"
              >
                v{APP_VERSION}
              </span>
            </div>
            <p className="max-w-[540px] text-[12px] leading-relaxed text-zinc-400">
              {t('settings.about.tagline')}
            </p>
          </div>
        </div>
      </div>

      {/* App Info Card */}
      <SectionGroup
        title={t('settings.about.appInfo.title')}
        subtitle={t('settings.about.appInfo.subtitle')}
      >
        <SettingsCard>
          {PRODUCT_INFO_ROWS.map((row) => (
            <div
              key={row.label}
              className="flex items-center justify-between gap-6 px-4 py-3 text-[12.5px]"
            >
              <span className="text-zinc-400">{t(row.labelKey)}</span>
              <span className="text-right font-medium text-white">
                {row.valueKey ? t(row.valueKey) : row.value}
              </span>
            </div>
          ))}
        </SettingsCard>
      </SectionGroup>

      {/* Active Configuration Card */}
      <SectionGroup
        title={t('settings.about.config.title')}
        subtitle={t('settings.about.config.subtitle')}
      >
        <SettingsCard>
          <div className="flex items-center justify-between gap-6 px-4 py-3 text-[12.5px]">
            <span className="text-zinc-400">{t('settings.about.config.displayScale')}</span>
            <span className="font-mono-tech tabular-nums whitespace-nowrap font-medium text-white">
              {activeMonitor?.name ?? t('settings.about.config.defaultDisplay')} ·{' '}
              {formatNotchScalePercent(notchScale)}
            </span>
          </div>
          <div className="flex items-center justify-between gap-6 px-4 py-3 text-[12.5px]">
            <span className="text-zinc-400">{t('settings.about.config.topShell')}</span>
            <span className="whitespace-nowrap font-medium text-white">
              {shellStyle === 'island'
                ? t('settings.top.shell.island')
                : t('settings.top.shell.notch')}
            </span>
          </div>
          <div className="flex items-center justify-between gap-6 px-4 py-3 text-[12.5px]">
            <span className="text-zinc-400">{t('settings.about.config.sideNotch')}</span>
            <span className="whitespace-nowrap font-medium text-white">
              {sideEnabled
                ? t('settings.about.config.sideActive', { edge: sideEdgeLabel })
                : t('settings.about.config.sideHidden')}
            </span>
          </div>
        </SettingsCard>
      </SectionGroup>

      {/* Release Highlights */}
      <SectionGroup
        title={t('settings.about.highlights.title')}
        subtitle={t('settings.about.highlights.subtitle')}
      >
        <SettingsCard>
          {RELEASE_HIGHLIGHTS.map((item) => (
            <div
              key={item.title}
              className="flex flex-col gap-1.5 px-4 py-3.5 sm:flex-row sm:items-center sm:justify-between sm:gap-6"
            >
              <div className="flex min-w-0 flex-col gap-0.5">
                <span className="text-[13px] font-medium text-white">{t(item.titleKey)}</span>
                <span className="max-w-[56ch] text-[11.5px] leading-relaxed text-zinc-400">
                  {t(item.detailKey)}
                </span>
              </div>
              <span className="shrink-0 self-start rounded-md border border-white/[0.08] bg-white/[0.04] px-2 py-0.5 text-[10.5px] font-medium text-zinc-300 sm:self-center">
                {t(item.tagKey)}
              </span>
            </div>
          ))}
        </SettingsCard>
      </SectionGroup>
    </div>
  );
}
