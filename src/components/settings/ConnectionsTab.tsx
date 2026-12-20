import { useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  KeyRound,
  Loader2,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  ShieldOff,
} from 'lucide-react';
import { GEMINI_TRANSCRIBE_MODEL } from '../../engine/dictation';
import {
  isNativeDesktop,
  nativeVaultPromptStore,
  nativeVaultRevoke,
  nativeVaultStatus,
  nativeVaultVerifyGemini,
} from '../../engine/nativeIpc';
import type { AskAiModelProfile } from '../../config/types';
import type {
  AndroidBridgeConfig,
  AndroidSyncCapabilityId,
  AuditOutcome,
  ConnectionAuditEntry,
  ConnectionsSubTabId,
  McpClientId,
  McpPermissionId,
  McpPermissionPresetId,
  McpServerConfig,
} from '../../engine/connections';
import { AndroidBridgeSubTab } from './connections/AndroidBridgeSubTab';
import { AuditSubTab } from './connections/AuditSubTab';
import { McpAgentsSubTab } from './connections/McpAgentsSubTab';
import { formatLocalizedNativeError } from '../../i18n';
import { useI18n } from '../../i18n/I18nContext';
import { SectionGroup, SegmentedControl } from './ui';

interface VerificationReport {
  ok: boolean;
  tone: 'nominal' | 'warning' | 'error';
  headline: string;
  detail: string;
  timestamp: string;
  latencyMs: number;
}

function formatClockTime(date: Date, locale: 'es-ES' | 'en-US'): string {
  return date.toLocaleTimeString(locale, {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hour12: false,
  });
}

export interface ConnectionsTabProps {
  askAiProfile: AskAiModelProfile;
  vaultRequireWindowsHello: boolean;
  androidBridge: AndroidBridgeConfig;
  mcpConfig: McpServerConfig;
  auditEntries: ConnectionAuditEntry[];
  onSelectAskAiProfile: (profile: AskAiModelProfile) => void;
  onChangeAndroidBridge: (patch: Partial<AndroidBridgeConfig>) => void;
  onToggleAndroidCapability: (id: AndroidSyncCapabilityId) => void;
  onRevokeAndroidDevice: (deviceId: string) => void;
  onChangeMcpConfig: (patch: Partial<McpServerConfig>) => void;
  onToggleMcpPermission: (id: McpPermissionId) => {
    blockedReason: string | null;
    autoDisabled: McpPermissionId[];
  };
  onApplyMcpPermissionPreset: (presetId: McpPermissionPresetId) => void;
  onToggleMcpClientConnected: (clientId: McpClientId) => void;
  onRecordAndroidAudit: (action: string, outcome: AuditOutcome, client: string) => void;
  onClearConnectionAudit: () => void;
}

export function ConnectionsTab({
  askAiProfile,
  vaultRequireWindowsHello,
  androidBridge,
  mcpConfig,
  auditEntries,
  onSelectAskAiProfile,
  onChangeAndroidBridge,
  onToggleAndroidCapability,
  onRevokeAndroidDevice,
  onChangeMcpConfig,
  onToggleMcpPermission,
  onApplyMcpPermissionPreset,
  onToggleMcpClientConnected,
  onRecordAndroidAudit,
  onClearConnectionAudit,
}: ConnectionsTabProps) {
  const { language, locale, t } = useI18n();
  const [activeSubTab, setActiveSubTab] = useState<ConnectionsSubTabId>('ai_vault');
  const [vaultSlotState, setVaultSlotState] = useState<'linked' | 'revoked'>('linked');
  const [checking, setChecking] = useState<boolean>(false);
  const [nativeFlowOpen, setNativeFlowOpen] = useState<boolean>(false);
  const [report, setReport] = useState<VerificationReport | null>(null);

  const verifyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    let cancelled = false;
    if (isNativeDesktop()) {
      void nativeVaultStatus('luixiang/gemini_api').then((res) => {
        if (cancelled || !res.ok) return;
        setVaultSlotState(res.data.state === 'linked' ? 'linked' : 'revoked');
      });
    }
    return () => {
      cancelled = true;
      if (verifyTimerRef.current !== null) window.clearTimeout(verifyTimerRef.current);
    };
  }, []);

  const handleVerifyBridge = async () => {
    if (checking) return;
    setChecking(true);
    const startedAt = performance.now();

    if (isNativeDesktop()) {
      const res = await nativeVaultVerifyGemini('luixiang/gemini_api', GEMINI_TRANSCRIBE_MODEL);
      const latencyMs = Math.max(1, Math.round(performance.now() - startedAt));
      const now = formatClockTime(new Date(), locale);
      if (res.ok) {
        setVaultSlotState('linked');
        setReport({
          ok: res.data.reachable,
          tone: res.data.reachable ? 'nominal' : 'warning',
          headline: res.data.reachable
            ? t('settings.connections.vault.report.verified')
            : t('settings.connections.vault.report.rejected'),
          detail: res.data.message,
          timestamp: now,
          latencyMs: res.data.latencyMs || latencyMs,
        });
      } else {
        if (res.error.code === 'VAULT_NOT_FOUND' || res.error.code === 'VAULT_CREDENTIAL_REVOKED') {
          setVaultSlotState('revoked');
        }
        setReport({
          ok: false,
          tone: res.error.code === 'VAULT_HELLO_CANCELLED' ? 'warning' : 'error',
          headline: `DPAPI: ${res.error.code}`,
          detail: formatLocalizedNativeError(language, res.error.code, res.error.message),
          timestamp: now,
          latencyMs,
        });
      }
      setChecking(false);
      return;
    }

    verifyTimerRef.current = window.setTimeout(() => {
      const latencyMs = Math.max(1, Math.round(performance.now() - startedAt));
      const now = formatClockTime(new Date(), locale);

      if (vaultSlotState === 'linked') {
        setReport({
          ok: true,
          tone: 'nominal',
          headline: t('settings.connections.vault.report.protoReady'),
          detail: vaultRequireWindowsHello
            ? t('settings.connections.vault.report.protoHello')
            : t('settings.connections.vault.report.protoDirect'),
          timestamp: now,
          latencyMs,
        });
      } else {
        setReport({
          ok: false,
          tone: 'error',
          headline: t('settings.connections.vault.report.protoRevoked'),
          detail: t('settings.connections.vault.report.protoRevokedDesc'),
          timestamp: now,
          latencyMs,
        });
      }
      setChecking(false);
    }, 180);
  };

  const handleNativePromptStore = async () => {
    if (!isNativeDesktop()) {
      setNativeFlowOpen((open) => !open);
      return;
    }
    if (checking) return;
    setChecking(true);
    const startedAt = performance.now();
    const res = await nativeVaultPromptStore('luixiang/gemini_api');
    const latencyMs = Math.max(1, Math.round(performance.now() - startedAt));
    const now = formatClockTime(new Date(), locale);
    if (res.ok) {
      setVaultSlotState('linked');
      setNativeFlowOpen(false);
      setReport({
        ok: true,
        tone: 'nominal',
        headline: t('settings.connections.vault.report.storeOk'),
        detail: t('settings.connections.vault.report.storeOkDetail', {
          iso: res.data.updatedAtIso,
        }),
        timestamp: now,
        latencyMs,
      });
    } else {
      setReport({
        ok: false,
        tone: res.error.code === 'VAULT_HELLO_CANCELLED' ? 'warning' : 'error',
        headline: t('settings.connections.vault.report.storeErr', { code: res.error.code }),
        detail: formatLocalizedNativeError(language, res.error.code, res.error.message),
        timestamp: now,
        latencyMs,
      });
    }
    setChecking(false);
  };

  const handleRevokeSlot = async () => {
    setNativeFlowOpen(false);
    if (isNativeDesktop()) {
      const res = await nativeVaultRevoke('luixiang/gemini_api');
      if (!res.ok) {
        setReport({
          ok: false,
          tone: 'warning',
          headline: t('settings.connections.vault.report.revokeCancel', { code: res.error.code }),
          detail: formatLocalizedNativeError(language, res.error.code, res.error.message),
          timestamp: formatClockTime(new Date(), locale),
          latencyMs: 1,
        });
        return;
      }
    }
    setVaultSlotState('revoked');
    setReport({
      ok: false,
      tone: 'warning',
      headline: isNativeDesktop()
        ? t('settings.connections.vault.report.revokeOkNative')
        : t('settings.connections.vault.report.revokeOkProto'),
      detail: isNativeDesktop()
        ? t('settings.connections.vault.report.revokeOkDetailNative')
        : t('settings.connections.vault.report.revokeOkDetailProto'),
      timestamp: formatClockTime(new Date(), locale),
      latencyMs: 1,
    });
  };

  const resolvedStatus = (() => {
    if (checking) {
      return {
        label: t('settings.connections.vault.statusChecking'),
        toneClass: 'text-zinc-200',
        icon: <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-zinc-300" />,
      };
    }
    if (vaultSlotState === 'linked') {
      return {
        label: t('settings.connections.vault.statusLinked'),
        toneClass: 'text-emerald-400',
        icon: <ShieldCheck className="h-3.5 w-3.5 shrink-0 text-emerald-400" />,
      };
    }
    return {
      label: t('settings.connections.vault.statusRevoked'),
      toneClass: 'text-red-400',
      icon: <ShieldOff className="h-3.5 w-3.5 shrink-0 text-red-400" />,
    };
  })();

  return (
    <>
      <div
        data-testid="connections-subtabs"
        className="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] pb-3.5"
      >
        <SegmentedControl<ConnectionsSubTabId>
          value={activeSubTab}
          ariaLabel={t('settings.connections.subtabsAria')}
          options={[
            { id: 'ai_vault', label: t('settings.connections.subtab.vault') },
            { id: 'android_bridge', label: t('settings.connections.subtab.android') },
            { id: 'mcp_agents', label: t('settings.connections.subtab.mcp') },
            { id: 'audit', label: t('settings.connections.subtab.audit') },
          ]}
          onChange={setActiveSubTab}
        />

        <div className="flex flex-wrap items-center gap-x-3 text-[11.5px] text-zinc-400">
          <span className="inline-flex items-center gap-1.5">
            <span
              aria-hidden="true"
              className={`h-1.5 w-1.5 rounded-full ${
                androidBridge.enabled ? 'bg-emerald-400' : 'bg-zinc-600'
              }`}
            />
            <span>
              Bridge:{' '}
              <span className={androidBridge.enabled ? 'font-medium text-zinc-200' : 'text-zinc-500'}>
                {androidBridge.enabled
                  ? t('settings.connections.statusOn')
                  : t('settings.connections.statusOff')}
              </span>
            </span>
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span
              aria-hidden="true"
              className={`h-1.5 w-1.5 rounded-full ${
                mcpConfig.enabled ? 'bg-emerald-400' : 'bg-zinc-600'
              }`}
            />
            <span>
              MCP:{' '}
              <span className={mcpConfig.enabled ? 'font-medium text-zinc-200' : 'text-zinc-500'}>
                {mcpConfig.enabled
                  ? t('settings.connections.statusOn')
                  : t('settings.connections.statusOff')}
              </span>
            </span>
          </span>
        </div>
      </div>

      {activeSubTab === 'android_bridge' && (
        <AndroidBridgeSubTab
          config={androidBridge}
          onChangeConfig={onChangeAndroidBridge}
          onToggleCapability={onToggleAndroidCapability}
          onRevokeDevice={onRevokeAndroidDevice}
          onRecordAudit={onRecordAndroidAudit}
        />
      )}

      {activeSubTab === 'mcp_agents' && (
        <McpAgentsSubTab
          config={mcpConfig}
          androidBridgeEnabled={androidBridge.enabled}
          auditEntries={auditEntries}
          onChangeConfig={onChangeMcpConfig}
          onTogglePermission={onToggleMcpPermission}
          onApplyPreset={onApplyMcpPermissionPreset}
          onToggleClientConnected={onToggleMcpClientConnected}
        />
      )}

      {activeSubTab === 'audit' && (
        <AuditSubTab auditEntries={auditEntries} onClearAudit={onClearConnectionAudit} />
      )}

      {activeSubTab === 'ai_vault' && (
        <SectionGroup
          title={t('settings.connections.vault.title')}
          subtitle={t('settings.connections.vault.subtitle')}
          action={
            <span
              title={`DPAPI: vault_${vaultSlotState}`}
              className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.09] bg-white/[0.03] px-2.5 py-1 text-[11px] font-medium text-zinc-300"
            >
              <CheckCircle2 className="h-3.5 w-3.5 text-emerald-400" />
              <span>
                {vaultRequireWindowsHello
                  ? t('settings.connections.vault.helloProtected')
                  : t('settings.connections.vault.directAccess')}
              </span>
            </span>
          }
        >
          <div className="pt-1">
            <div
              data-testid="gemini-connection-slot"
              className="flex flex-col divide-y divide-white/[0.06] overflow-hidden rounded-xl border border-white/[0.09] bg-white/[0.02]"
            >
              <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-4">
                <div className="flex min-w-0 flex-col gap-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span
                      title="luixiang/gemini_api"
                      className="text-[14px] font-semibold tracking-[-0.01em] text-white"
                    >
                      Gemini IA
                    </span>
                    <span
                      className={`inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${
                        checking
                          ? 'border-white/15 bg-white/[0.06] text-zinc-200'
                          : vaultSlotState === 'linked'
                            ? 'border-emerald-400/25 bg-emerald-500/[0.12] text-emerald-300'
                            : 'border-red-400/25 bg-red-500/[0.12] text-red-300'
                      }`}
                    >
                      {resolvedStatus.icon}
                      <span>{resolvedStatus.label}</span>
                    </span>
                  </div>
                  <span className="max-w-[58ch] text-[12px] leading-relaxed text-zinc-400">
                    {t('settings.connections.vault.geminiDesc')}
                  </span>
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
                <div className="flex min-w-[200px] flex-1 flex-col gap-0.5">
                  <span className="text-[12.5px] font-medium text-white">
                    {t('settings.connections.vault.dictationLabel')}
                  </span>
                  <span className="font-mono-tech text-[11.5px] text-zinc-400">
                    {GEMINI_TRANSCRIBE_MODEL} → gemini-2.5-flash
                  </span>
                </div>

                <div className="flex items-center gap-2.5">
                  <span className="text-[11.5px] font-medium text-zinc-400">Ask AI:</span>
                  <SegmentedControl<AskAiModelProfile>
                    value={askAiProfile}
                    ariaLabel={t('settings.connections.vault.askAiAria')}
                    options={[
                      { id: 'fast', label: t('settings.connections.vault.profileFast') },
                      { id: 'balanced', label: t('settings.connections.vault.profileBalanced') },
                    ]}
                    onChange={onSelectAskAiProfile}
                  />
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-3 bg-white/[0.015] px-4 py-3.5">
                <div className="flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    data-testid="verify-connection-btn"
                    disabled={checking}
                    onClick={handleVerifyBridge}
                    title={t('settings.connections.vault.verifyBtn')}
                    className="inline-flex h-[32px] shrink-0 items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-opacity hover:opacity-90 disabled:opacity-55 focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    {checking ? (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    ) : (
                      <RefreshCw className="h-3.5 w-3.5" />
                    )}
                    {t('settings.connections.vault.verifyBtn')}
                  </button>

                  <button
                    type="button"
                    data-testid="request-native-prompt-btn"
                    disabled={checking}
                    onClick={() => {
                      void handleNativePromptStore();
                    }}
                    title={t('settings.connections.vault.setupBtn')}
                    className="inline-flex h-[32px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.09] disabled:opacity-55 focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <KeyRound className="h-3.5 w-3.5 text-zinc-400" />
                    {t('settings.connections.vault.setupBtn')}
                  </button>

                  <button
                    type="button"
                    data-testid="revoke-connection-btn"
                    onClick={handleRevokeSlot}
                    title={t('settings.connections.vault.revokeBtn')}
                    className="inline-flex h-[32px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.09] bg-transparent px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-400 transition-colors hover:border-red-400/35 hover:text-red-300 focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                    {t('settings.connections.vault.revokeBtn')}
                  </button>
                </div>
              </div>

              {nativeFlowOpen && (
                <div
                  data-testid="native-vault-flow-panel"
                  className="flex flex-col gap-2 bg-white/[0.025] px-4 py-3 text-[12px] text-zinc-300"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-semibold text-white">
                      {t('settings.connections.vault.nativeFlowTitle')}
                    </span>
                    <button
                      type="button"
                      onClick={() => setNativeFlowOpen(false)}
                      className="text-[11.5px] text-zinc-400 hover:text-white"
                    >
                      {t('common.close')}
                    </button>
                  </div>
                  <p className="text-[11.5px] text-zinc-400">
                    {vaultRequireWindowsHello
                      ? t('settings.connections.vault.nativeFlowHelloDesc')
                      : t('settings.connections.vault.nativeFlowDirectDesc')}
                  </p>
                </div>
              )}

              {report && (
                <div
                  role="status"
                  aria-live="polite"
                  className="flex flex-wrap items-start justify-between gap-3 bg-black/35 px-4 py-3"
                >
                  <div className="flex min-w-0 flex-col gap-0.5">
                    <span
                      className={`text-[12px] font-medium ${
                        report.tone === 'nominal'
                          ? 'text-emerald-400'
                          : report.tone === 'warning'
                            ? 'text-amber-400'
                            : 'text-red-400'
                      }`}
                    >
                      {report.headline}
                    </span>
                    <span className="text-[11.5px] text-zinc-400">{report.detail}</span>
                  </div>
                  <div className="font-mono-tech tabular-nums flex shrink-0 items-center gap-2 text-[11px] text-zinc-500">
                    <span>{report.latencyMs} ms</span>
                    <span aria-hidden="true">·</span>
                    <span>{report.timestamp}</span>
                  </div>
                </div>
              )}
            </div>
          </div>
        </SectionGroup>
      )}
    </>
  );
}
