import { useEffect, useMemo, useRef, useState } from 'react';
import {
  AlertTriangle,
  Check,
  CheckCircle2,
  ChevronDown,
  Copy,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
} from 'lucide-react';
import {
  MCP_CLIENTS,
  MCP_NAMED_PIPE_PATTERN,
  MCP_PERMISSIONS,
  MCP_PERMISSION_CATEGORIES,
  canEnableMcpPermission,
  classifyMcpClientExecutable,
  countActiveMcpPermissions,
  generateMcpClientSnippet,
  getVisibleMcpTools,
  type ConnectionAuditEntry,
  type McpClientId,
  type McpPermissionCategoryId,
  type McpPermissionId,
  type McpPermissionPresetId,
  type McpServerConfig,
} from '../../../engine/connections';
import { isNativeDesktop, nativeMcpGetState } from '../../../engine/nativeIpc';
import { useI18n } from '../../../i18n/I18nContext';
import type { TranslationKey } from '../../../i18n/en';
import { CompactSwitchRow, SectionGroup, SegmentedControl, SettingsCard, ToggleSwitch } from '../ui';

interface McpAgentsSubTabProps {
  config: McpServerConfig;
  androidBridgeEnabled: boolean;
  auditEntries: ConnectionAuditEntry[];
  onChangeConfig: (patch: Partial<McpServerConfig>) => void;
  onTogglePermission: (id: McpPermissionId) => {
    blockedReason: string | null;
    autoDisabled: McpPermissionId[];
  };
  onApplyPreset: (presetId: McpPermissionPresetId) => void;
  onToggleClientConnected: (clientId: McpClientId) => void;
}

type CategoryFilter = 'all' | McpPermissionCategoryId;

export function McpAgentsSubTab({
  config,
  androidBridgeEnabled,
  auditEntries,
  onChangeConfig,
  onTogglePermission,
  onApplyPreset,
  onToggleClientConnected,
}: McpAgentsSubTabProps) {
  const { t } = useI18n();
  const nativeDesktop = useMemo(() => isNativeDesktop(), []);
  const [pipePath, setPipePath] = useState<string>(MCP_NAMED_PIPE_PATTERN);
  const [selectedClient, setSelectedClient] = useState<McpClientId>('codex');
  const [showClientSnippet, setShowClientSnippet] = useState(false);
  const [categoryFilter, setCategoryFilter] = useState<CategoryFilter>('all');
  const [permissionNotice, setPermissionNotice] = useState<string | null>(null);
  const [clientNotice, setClientNotice] = useState<{
    clientId: McpClientId;
    tone: 'ok' | 'error';
    text: string;
  } | null>(null);
  const [copiedClient, setCopiedClient] = useState<McpClientId | null>(null);
  const copyTimerRef = useRef<number | null>(null);
  const pendingClientToggleRef = useRef<{
    clientId: McpClientId;
    prevConnected: boolean;
    prevTopAuditId: string | null;
  } | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    void nativeMcpGetState().then((res) => {
      if (cancelled || !res.ok || !res.data.pipePath) return;
      setPipePath(res.data.pipePath);
    });
    return () => {
      cancelled = true;
    };
  }, [nativeDesktop]);

  useEffect(() => {
    const pending = pendingClientToggleRef.current;
    if (!pending) return;

    const latestForClient = auditEntries.find(
      (entry) =>
        entry.channel === 'mcp' &&
        entry.client === pending.clientId &&
        entry.id !== pending.prevTopAuditId
    );
    const clientSpec = MCP_CLIENTS.find((c) => c.id === pending.clientId);
    const clientLabel = clientSpec?.name ?? pending.clientId;
    const configLabel = clientSpec?.configPath ?? pending.clientId;

    if (latestForClient) {
      pendingClientToggleRef.current = null;
      if (
        latestForClient.outcome === 'blocked' ||
        latestForClient.action.startsWith('client_connect_failed')
      ) {
        setClientNotice({
          clientId: pending.clientId,
          tone: 'error',
          text: t('settings.connections.mcp.quickConnect.connectFailed', {
            client: clientLabel,
            path: configLabel,
          }),
        });
      } else if (latestForClient.action === 'client_disconnected') {
        setClientNotice({
          clientId: pending.clientId,
          tone: 'ok',
          text: t('settings.connections.mcp.quickConnect.disconnected', { path: configLabel }),
        });
      } else {
        setClientNotice({
          clientId: pending.clientId,
          tone: 'ok',
          text: t('settings.connections.mcp.quickConnect.connected', { path: configLabel }),
        });
      }
      return;
    }

    const currentConnected = Boolean(config.connectedClients[pending.clientId]);
    if (currentConnected !== pending.prevConnected) {
      pendingClientToggleRef.current = null;
      setClientNotice({
        clientId: pending.clientId,
        tone: 'ok',
        text: currentConnected
          ? t('settings.connections.mcp.quickConnect.connected', { path: configLabel })
          : t('settings.connections.mcp.quickConnect.disconnected', { path: configLabel }),
      });
    }
  }, [auditEntries, config.connectedClients, t]);

  const activeCount = countActiveMcpPermissions(config);
  const visibleTools = useMemo(() => getVisibleMcpTools(config), [config]);
  const clientSnippet = useMemo(() => generateMcpClientSnippet(selectedClient), [selectedClient]);
  const scriptRunnerExample = useMemo(
    () => classifyMcpClientExecutable('C:\\Program Files\\nodejs\\node.exe'),
    []
  );

  const visibleCategories = useMemo(() => {
    if (categoryFilter === 'all') return MCP_PERMISSION_CATEGORIES;
    return MCP_PERMISSION_CATEGORIES.filter((cat) => cat.id === categoryFilter);
  }, [categoryFilter]);


  const handleCopySnippet = async (clientId: McpClientId) => {
    try {
      const text = generateMcpClientSnippet(clientId);
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      }
      setCopiedClient(clientId);
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
      copyTimerRef.current = window.setTimeout(() => setCopiedClient(null), 2000);
    } catch {
      setCopiedClient(null);
    }
  };

  const handleApplyPreset = (presetId: McpPermissionPresetId) => {
    onApplyPreset(presetId);
    setPermissionNotice(null);
  };

  const excludedDataItems = useMemo(
    () => [
      t('settings.connections.mcp.quickConnect.excluded.1'),
      t('settings.connections.mcp.quickConnect.excluded.2'),
      t('settings.connections.mcp.quickConnect.excluded.3'),
      t('settings.connections.mcp.quickConnect.excluded.4'),
    ],
    [t]
  );

  return (
    <>
      <SectionGroup
        title={t('settings.connections.mcp.title')}
        subtitle={t('settings.connections.mcp.subtitle')}
      >
        <div className="flex flex-col gap-3 pt-1">
          {/* Hero status + master switch card */}
          <SettingsCard>
            <div
              data-testid="mcp-server-status-line"
              className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5"
            >
              <div className="flex min-w-0 flex-col gap-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span
                    className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold ${
                      config.enabled
                        ? 'border-emerald-400/25 bg-emerald-500/[0.12] text-emerald-300'
                        : 'border-white/[0.1] bg-white/[0.04] text-zinc-300'
                    }`}
                  >
                    {config.enabled ? (
                      <ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />
                    ) : (
                      <ShieldOff className="h-3.5 w-3.5 text-zinc-400" />
                    )}
                    {config.enabled
                      ? t('settings.connections.mcp.statusActive')
                      : t('settings.connections.mcp.statusOff')}
                  </span>
                  <span
                    data-testid="mcp-exposed-count"
                    title={pipePath}
                    className="font-mono-tech tabular-nums text-[11.5px] text-zinc-300"
                  >
                    {t('settings.connections.mcp.statusCount', {
                      active: activeCount,
                      total: MCP_PERMISSIONS.length,
                      tools: visibleTools.length,
                    })}
                  </span>
                </div>
                <span className="text-[11.5px] text-zinc-400">
                  {t('settings.connections.mcp.enableDesc')}
                </span>
              </div>
              <ToggleSwitch
                checked={config.enabled}
                label={t('settings.connections.mcp.enable')}
                onToggle={() => {
                  onChangeConfig({ enabled: !config.enabled });
                  setPermissionNotice(null);
                }}
              />
            </div>

            <CompactSwitchRow
              padded
              title={t('settings.connections.mcp.requireApproval')}
              description={t('settings.connections.mcp.requireApprovalDesc')}
              checked={config.requireApprovalOnSensitive}
              label={t('settings.connections.mcp.requireApprovalAria')}
              onToggle={() =>
                onChangeConfig({
                  requireApprovalOnSensitive: !config.requireApprovalOnSensitive,
                })
              }
            />

            <CompactSwitchRow
              padded
              title={t('settings.connections.mcp.mirrorAndroid')}
              description={t('settings.connections.mcp.mirrorAndroidDesc')}
              hint={androidBridgeEnabled ? undefined : t('settings.connections.mcp.bridgeOffHint')}
              checked={config.mirrorApprovalsToAndroid}
              label={t('settings.connections.mcp.mirrorAndroid')}
              onToggle={() =>
                onChangeConfig({
                  mirrorApprovalsToAndroid: !config.mirrorApprovalsToAndroid,
                })
              }
            />

            <CompactSwitchRow
              padded
              title={t('settings.connections.mcp.autoDenyLock')}
              description={t('settings.connections.mcp.autoDenyLockDesc')}
              checked={config.autoDenyOnSessionLock}
              label={t('settings.connections.mcp.autoDenyLockAria')}
              onToggle={() =>
                onChangeConfig({
                  autoDenyOnSessionLock: !config.autoDenyOnSessionLock,
                })
              }
            />
          </SettingsCard>
        </div>
      </SectionGroup>

      {/* 13 Granular MCP Permissions — Clean Categorized Cards */}
      <SectionGroup
        title={t('settings.connections.mcp.permsTitle', { active: activeCount })}
        subtitle={t('settings.connections.mcp.permsSubtitle')}
      >
        <div className="flex flex-col gap-3 pt-1">
          <div className="flex flex-wrap items-center justify-between gap-2.5">
            <SegmentedControl<CategoryFilter>
              value={categoryFilter}
              ariaLabel={t('settings.connections.mcp.filterAria')}
              options={[
                { id: 'all', label: t('settings.connections.mcp.filterAll') },
                { id: 'read', label: t('settings.connections.mcp.filterRead') },
                { id: 'control', label: t('settings.connections.mcp.filterControl') },
                { id: 'automation', label: t('settings.connections.mcp.filterAuto') },
                { id: 'critical', label: t('settings.connections.mcp.filterCritical') },
              ]}
              onChange={setCategoryFilter}
            />

            <div className="flex flex-wrap items-center gap-1.5">
              <button
                type="button"
                data-testid="mcp-preset-read-only"
                onClick={() => handleApplyPreset('read_only')}
                className="inline-flex h-[28px] shrink-0 items-center rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.09] focus-visible:outline-2 focus-visible:outline-white/60"
              >
                {t('settings.connections.mcp.presetReadOnly')}
              </button>
              <button
                type="button"
                data-testid="mcp-preset-productivity"
                onClick={() => handleApplyPreset('productivity')}
                className="inline-flex h-[28px] shrink-0 items-center rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.09] focus-visible:outline-2 focus-visible:outline-white/60"
              >
                {t('settings.connections.mcp.presetProductivity')}
              </button>
              <button
                type="button"
                data-testid="mcp-preset-revoke-all"
                onClick={() => handleApplyPreset('revoke_all')}
                className="inline-flex h-[28px] shrink-0 items-center gap-1 rounded-[8px] border border-white/[0.1] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-400 transition-colors hover:border-red-400/30 hover:text-red-300 focus-visible:outline-2 focus-visible:outline-white/60"
              >
                <RotateCcw className="h-3 w-3" />
                {t('settings.connections.mcp.presetRevokeAll')}
              </button>
            </div>
          </div>

          {permissionNotice && (
            <div
              role="status"
              data-testid="mcp-permission-notice"
              className="flex items-start gap-2.5 rounded-xl border border-amber-400/25 bg-amber-500/[0.08] px-4 py-2.5 text-[12px] text-amber-200"
            >
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
              <span>{permissionNotice}</span>
            </div>
          )}

          {visibleCategories.map((category) => {
            const categoryPerms = MCP_PERMISSIONS.filter((perm) => perm.category === category.id);
            const categoryActiveCount = categoryPerms.filter(
              (perm) => config.permissions[perm.id]
            ).length;

            return (
              <div
                key={category.id}
                data-testid={`mcp-category-group-${category.id}`}
                className="overflow-hidden rounded-xl border border-white/[0.09] bg-white/[0.02]"
              >
                <div className="flex items-center justify-between gap-4 border-b border-white/[0.06] bg-white/[0.02] px-4 py-2.5">
                  <span className="text-[12px] font-semibold text-zinc-200">
                    {t(`settings.connections.mcp.cat.${category.id}` as TranslationKey)}
                  </span>
                  <span className="font-mono-tech tabular-nums shrink-0 text-[11px] whitespace-nowrap text-zinc-400">
                    {t('settings.connections.mcp.catActiveCount', {
                      active: categoryActiveCount,
                      total: categoryPerms.length,
                    })}
                  </span>
                </div>

                <div className="grid grid-cols-1 gap-2 p-3 sm:grid-cols-2">
                  {categoryPerms.map((perm) => {
                    const checked = Boolean(config.permissions[perm.id]);
                    const prereqMet = canEnableMcpPermission(config.permissions, perm.id);
                    const permTitle = t(`settings.connections.mcp.perm.${perm.id}` as TranslationKey);

                    return (
                      <div
                        key={perm.id}
                        className={`flex items-center justify-between gap-3 rounded-lg border px-3 py-2.5 transition-colors ${
                          checked
                            ? 'border-white/[0.14] bg-white/[0.04]'
                            : 'border-white/[0.06] bg-white/[0.01]'
                        }`}
                      >
                        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                          <span className="text-[12.5px] font-medium text-zinc-100">
                            {permTitle}
                          </span>
                          {!prereqMet && !checked && (
                            <span className="text-[10.5px] text-amber-400">
                              {t('settings.connections.mcp.requiresReadHint')}
                            </span>
                          )}
                        </div>
                        <ToggleSwitch
                          checked={checked}
                          label={permTitle}
                          onToggle={() => {
                            const res = onTogglePermission(perm.id);
                            if (res.blockedReason) {
                              setPermissionNotice(t('settings.connections.mcp.blockedDelete'));
                            } else if (res.autoDisabled.length > 0) {
                              setPermissionNotice(
                                t('settings.connections.mcp.autoDisabledDelete')
                              );
                            } else {
                              setPermissionNotice(null);
                            }
                          }}
                        />
                      </div>
                    );
                  })}
                </div>
              </div>
            );
          })}
        </div>
      </SectionGroup>

      {/* Compact Quick Connect Client Configs */}
      <SectionGroup
        title={t('settings.connections.mcp.quickConnect.title')}
        subtitle={t('settings.connections.mcp.quickConnect.subtitle')}
        action={
          <button
            type="button"
            onClick={() => setShowClientSnippet((open) => !open)}
            className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[9px] border border-white/[0.12] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.09] focus-visible:outline-2 focus-visible:outline-white/60"
          >
            <ChevronDown
              className={`h-3.5 w-3.5 text-zinc-400 transition-transform duration-150 ${
                showClientSnippet ? 'rotate-180' : ''
              }`}
            />
            {showClientSnippet
              ? t('settings.connections.mcp.quickConnect.hideConfig')
              : t('settings.connections.mcp.quickConnect.showConfig')}
          </button>
        }
      >
        <div className="pt-1">
          <SettingsCard className="gap-3.5 divide-y-0 p-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl<McpClientId>
              value={selectedClient}
              ariaLabel={t('settings.connections.mcp.quickConnect.clientAria')}
              options={MCP_CLIENTS.map((c) => ({ id: c.id, label: c.name }))}
              onChange={setSelectedClient}
            />

            <div className="flex items-center gap-2">
              <button
                type="button"
                data-testid={`mcp-connect-toggle-${selectedClient}`}
                onClick={() => {
                  pendingClientToggleRef.current = {
                    clientId: selectedClient,
                    prevConnected: Boolean(config.connectedClients[selectedClient]),
                    prevTopAuditId: auditEntries[0]?.id ?? null,
                  };
                  setClientNotice(null);
                  onToggleClientConnected(selectedClient);
                }}
                className={`inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] px-3 text-[11.5px] font-semibold whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-white/60 ${
                  config.connectedClients[selectedClient]
                    ? 'border border-emerald-400/30 bg-emerald-500/[0.12] text-emerald-300'
                    : 'bg-white text-black hover:opacity-90'
                }`}
              >
                {config.connectedClients[selectedClient] ? (
                  <>
                    <Check className="h-3.5 w-3.5" />
                    {t('settings.connections.mcp.quickConnect.connectedBak')}
                  </>
                ) : (
                  t('settings.connections.mcp.quickConnect.connectBtn')
                )}
              </button>

              <button
                type="button"
                onClick={() => handleCopySnippet(selectedClient)}
                className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.05] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.10]"
              >
                {copiedClient === selectedClient ? (
                  <>
                    <Check className="h-3.5 w-3.5 text-emerald-400" />
                    {t('settings.connections.mcp.quickConnect.copiedBtn')}
                  </>
                ) : (
                  <>
                    <Copy className="h-3.5 w-3.5 text-zinc-400" />
                    {t('settings.connections.mcp.quickConnect.copyBtn')}
                  </>
                )}
              </button>
            </div>
          </div>

          {clientNotice && clientNotice.clientId === selectedClient && (
            <div
              role="status"
              data-testid="mcp-client-notice"
              className={`flex items-start gap-2.5 rounded-xl border px-4 py-2.5 text-[12px] ${
                clientNotice.tone === 'error'
                  ? 'border-red-400/25 bg-red-500/[0.08] text-red-200'
                  : 'border-emerald-400/25 bg-emerald-500/[0.08] text-emerald-200'
              }`}
            >
              {clientNotice.tone === 'error' ? (
                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-red-400" />
              ) : (
                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
              )}
              <span>{clientNotice.text}</span>
            </div>
          )}

          {showClientSnippet && (
            <div className="flex flex-col gap-3 pt-1">
              <pre className="font-mono-tech overflow-x-auto rounded-xl border border-white/[0.08] bg-black/45 p-3.5 text-[11.5px] leading-relaxed text-zinc-200">
                <code>{clientSnippet}</code>
              </pre>

              <div className="flex items-start gap-2.5 rounded-xl border border-white/[0.08] bg-white/[0.02] px-4 py-3 text-[11.5px] leading-relaxed text-zinc-400">
                <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
                <div className="flex flex-col gap-1">
                  <span className="font-medium text-zinc-200">
                    {t('settings.connections.mcp.quickConnect.trustTitle')}
                  </span>
                  <span>
                    {t('settings.connections.mcp.quickConnect.trustWarning', {
                      bin: scriptRunnerExample.executable,
                    })}
                  </span>
                </div>
              </div>

              <div className="flex flex-col gap-1 text-[11.5px] text-zinc-400">
                <span className="font-medium text-zinc-300">
                  {t('settings.connections.mcp.quickConnect.excludedTitle')}
                </span>
                <ul className="list-disc space-y-0.5 pl-4 text-zinc-400">
                  {excludedDataItems.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            </div>
          )}
          </SettingsCard>
        </div>
      </SectionGroup>
    </>
  );
}
