import { useMemo, useState } from 'react';
import { Ban, CheckCircle2, Clock, Trash2, XCircle } from 'lucide-react';
import {
  countAuditOutcomes,
  filterConnectionAuditEntries,
  type AuditChannelFilter,
  type AuditOutcomeFilter,
  type ConnectionAuditEntry,
} from '../../../engine/connections';
import { useI18n } from '../../../i18n/I18nContext';
import { SectionGroup, SegmentedControl, SettingsCard } from '../ui';

interface AuditSubTabProps {
  auditEntries: ConnectionAuditEntry[];
  onClearAudit: () => void;
}

export function AuditSubTab({ auditEntries, onClearAudit }: AuditSubTabProps) {
  const { t } = useI18n();
  const [auditChannelFilter, setAuditChannelFilter] = useState<AuditChannelFilter>('all');
  const [auditOutcomeFilter, setAuditOutcomeFilter] = useState<AuditOutcomeFilter>('all');

  const channelScopedAudit = useMemo(
    () => filterConnectionAuditEntries(auditEntries, auditChannelFilter, 'all'),
    [auditEntries, auditChannelFilter]
  );

  const outcomeCounts = useMemo(
    () => countAuditOutcomes(channelScopedAudit),
    [channelScopedAudit]
  );

  const filteredAudit = useMemo(
    () => filterConnectionAuditEntries(auditEntries, auditChannelFilter, auditOutcomeFilter),
    [auditEntries, auditChannelFilter, auditOutcomeFilter]
  );

  return (
    <SectionGroup
      title={t('settings.connections.audit.title')}
      subtitle={t('settings.connections.audit.subtitle')}
      action={
        auditEntries.length > 0 ? (
          <button
            type="button"
            onClick={onClearAudit}
            className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.1] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-400 transition-colors hover:text-white"
          >
            <Trash2 className="h-3.5 w-3.5" />
            {t('settings.connections.audit.clear')}
          </button>
        ) : undefined
      }
    >
      <div className="flex flex-col gap-3 pt-1">
        <SettingsCard className="gap-3 divide-y-0 p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <SegmentedControl<AuditChannelFilter>
              value={auditChannelFilter}
              ariaLabel={t('settings.connections.audit.channelAria')}
              options={[
                {
                  id: 'all',
                  label: t('settings.connections.audit.channelAll', {
                    count: auditEntries.length,
                  }),
                },
                { id: 'mcp', label: 'MCP' },
                { id: 'android', label: 'Android' },
              ]}
              onChange={setAuditChannelFilter}
            />
            <span className="font-mono-tech text-[11px] text-zinc-500">
              {t('settings.connections.audit.retentionZero')}
            </span>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2">
            <SegmentedControl<AuditOutcomeFilter>
              value={auditOutcomeFilter}
              ariaLabel={t('settings.connections.audit.outcomeAria')}
              options={[
                {
                  id: 'all',
                  label: t('settings.connections.audit.outcomeAll', { count: outcomeCounts.all }),
                },
                {
                  id: 'ok',
                  label: t('settings.connections.audit.outcomeOk', { count: outcomeCounts.ok }),
                },
                {
                  id: 'denied',
                  label: t('settings.connections.audit.outcomeDenied', {
                    count: outcomeCounts.denied,
                  }),
                },
                {
                  id: 'expired',
                  label: t('settings.connections.audit.outcomeExpired', {
                    count: outcomeCounts.expired,
                  }),
                },
                {
                  id: 'blocked',
                  label: t('settings.connections.audit.outcomeBlocked', {
                    count: outcomeCounts.blocked,
                  }),
                },
              ]}
              onChange={setAuditOutcomeFilter}
            />
          </div>

          {auditEntries.length === 0 ? (
            <div
              data-testid="connections-audit-empty"
              className="rounded-xl border border-white/[0.08] bg-white/[0.02] px-4 py-5 text-center text-[12px] text-zinc-400"
            >
              {t('settings.connections.audit.empty')}
            </div>
          ) : filteredAudit.length === 0 ? (
            <div
              data-testid="connections-audit-filtered-empty"
              className="flex flex-col items-center gap-2.5 rounded-xl border border-white/[0.08] bg-white/[0.02] px-4 py-5 text-center text-[12px] text-zinc-400"
            >
              <span>{t('settings.connections.audit.filteredEmpty')}</span>
              <button
                type="button"
                data-testid="connections-audit-reset-filters-btn"
                onClick={() => {
                  setAuditChannelFilter('all');
                  setAuditOutcomeFilter('all');
                }}
                className="inline-flex h-[28px] items-center rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-3 text-[11.5px] font-medium text-zinc-200 transition-colors hover:bg-white/[0.1]"
              >
                {t('settings.connections.audit.resetFilters')}
              </button>
            </div>
          ) : (
            <div className="overflow-x-auto rounded-xl border border-white/[0.08]">
              <table
                data-testid="connections-audit-table"
                className="w-full table-fixed border-collapse text-left"
              >
                <thead>
                  <tr className="border-b border-white/[0.08] bg-white/[0.025] text-[11px] font-medium text-zinc-400">
                    <th className="w-[74px] py-2.5 pr-2 pl-3.5 whitespace-nowrap">
                      {t('settings.connections.audit.colTime')}
                    </th>
                    <th className="w-[64px] px-2 py-2.5 whitespace-nowrap">
                      {t('settings.connections.audit.colChannel')}
                    </th>
                    <th className="w-[126px] px-2 py-2.5 whitespace-nowrap">
                      {t('settings.connections.audit.colClient')}
                    </th>
                    <th className="px-2 py-2.5">{t('settings.connections.audit.colAction')}</th>
                    <th className="w-[104px] py-2.5 pr-3.5 pl-2 text-right whitespace-nowrap">
                      {t('settings.connections.audit.colResult')}
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-white/[0.06] text-[12px]">
                  {filteredAudit.map((entry) => (
                    <tr key={entry.id} className="h-[40px] transition-colors hover:bg-white/[0.025]">
                      <td className="font-mono-tech tabular-nums py-2 pr-2 pl-3.5 text-[11px] whitespace-nowrap text-zinc-400">
                        {entry.timestamp}
                      </td>
                      <td className="px-2 py-2 text-[11.5px] whitespace-nowrap text-zinc-300">
                        {entry.channel === 'mcp' ? 'MCP' : 'Android'}
                      </td>
                      <td className="truncate px-2 py-2 font-medium text-white" title={entry.client}>
                        {entry.client}
                      </td>
                      <td
                        className="font-mono-tech truncate px-2 py-2 text-[11.5px] text-zinc-300"
                        title={entry.action}
                      >
                        {entry.action}
                      </td>
                      <td className="py-2 pr-3.5 pl-2 text-right text-[11.5px] font-medium whitespace-nowrap">
                        <span
                          className={`inline-flex items-center justify-end gap-1.5 ${
                            entry.outcome === 'ok'
                              ? 'text-emerald-400'
                              : entry.outcome === 'expired'
                                ? 'text-amber-400'
                                : 'text-red-400'
                          }`}
                        >
                          {entry.outcome === 'ok' ? (
                            <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
                          ) : entry.outcome === 'expired' ? (
                            <Clock className="h-3.5 w-3.5 shrink-0" />
                          ) : entry.outcome === 'blocked' ? (
                            <Ban className="h-3.5 w-3.5 shrink-0" />
                          ) : (
                            <XCircle className="h-3.5 w-3.5 shrink-0" />
                          )}
                          {entry.outcome === 'ok'
                            ? t('settings.connections.audit.statusOk')
                            : entry.outcome === 'expired'
                              ? t('settings.connections.audit.statusExpired')
                              : entry.outcome === 'blocked'
                                ? t('settings.connections.audit.statusBlocked')
                                : t('settings.connections.audit.statusDenied')}
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </SettingsCard>
      </div>
    </SectionGroup>
  );
}
