import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Bluetooth,
  Check,
  Copy,
  KeyRound,
  QrCode,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
  Smartphone,
  Trash2,
  Usb,
  Wifi,
} from 'lucide-react';
import {
  ANDROID_SYNC_CAPABILITIES,
  DESKDECK_BT_SERVICE_UUID,
  DESKDECK_VAULT_SLOT,
  buildPairingQrPayloadJson,
  createEphemeralQrPairingSession,
  encodeQrMatrix,
  type AndroidBridgeConfig,
  type AndroidSyncCapabilityId,
  type AndroidTransportMode,
  type QrPairingSession,
} from '../../../engine/connections';
import {
  isNativeDesktop,
  listenNativeEvent,
  nativeBridgeFirewallStatus,
  nativeBridgeGetState,
  nativeBridgeRotateQr,
  nativeVaultPromptStore,
  nativeVaultStatus,
  type BluetoothAdapterStatusResponse,
  type BridgeFirewallStatusResponse,
  type BridgeStatusChangedEvent,
} from '../../../engine/nativeIpc';
import { formatLocalizedNativeError } from '../../../i18n';
import { useI18n } from '../../../i18n/I18nContext';
import type { TranslationKey } from '../../../i18n/en';
import { CompactSwitchRow, SectionGroup, ToggleSwitch } from '../ui';

interface AndroidBridgeSubTabProps {
  config: AndroidBridgeConfig;
  onChangeConfig: (patch: Partial<AndroidBridgeConfig>) => void;
  onToggleCapability: (id: AndroidSyncCapabilityId) => void;
  onRevokeDevice: (deviceId: string) => void;
  onRecordAudit: (action: string, outcome: 'ok' | 'denied' | 'expired' | 'blocked', client: string) => void;
}

function formatShortFingerprint(fp: string): string {
  const clean = fp.trim();
  if (clean.length <= 23) return clean;
  return `${clean.slice(0, 11)}…${clean.slice(-11)}`;
}

export function AndroidBridgeSubTab({
  config,
  onChangeConfig,
  onToggleCapability,
  onRevokeDevice,
  onRecordAudit,
}: AndroidBridgeSubTabProps) {
  const { language, t } = useI18n();
  const nativeDesktop = useMemo(() => isNativeDesktop(), []);
  const [liveStatus, setLiveStatus] = useState<BridgeStatusChangedEvent | null>(null);
  const [btStatus, setBtStatus] = useState<BluetoothAdapterStatusResponse | null>(null);
  const [firewallStatus, setFirewallStatus] = useState<BridgeFirewallStatusResponse | null>(null);
  const [tokenLinked, setTokenLinked] = useState<boolean | null>(null);
  const [storingToken, setStoringToken] = useState(false);
  const [rotatingQr, setRotatingQr] = useState(false);
  const [vaultError, setVaultError] = useState<string | null>(null);
  const [qrSeed, setQrSeed] = useState(1);
  const [qrSession, setQrSession] = useState<QrPairingSession>(() =>
    createEphemeralQrPairingSession(config.lanHostHint, config.port, 1)
  );
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const copyTimerRef = useRef<number | null>(null);
  const syncedExpirySessionRef = useRef<string | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    let unlistenStatus: (() => void) | null = null;

    void nativeBridgeGetState().then((res) => {
      if (cancelled || !res.ok) return;
      setLiveStatus({
        listening: res.data.listening,
        transport: res.data.config.transport,
        activeClients: res.data.activeClients,
        port: res.data.config.port,
        error: res.data.error ?? null,
      });
      if (res.data.qrSession) {
        setQrSession(res.data.qrSession);
      }
      if (res.data.bluetooth) {
        setBtStatus(res.data.bluetooth);
      }
    });

    void nativeVaultStatus(DESKDECK_VAULT_SLOT).then((res) => {
      if (cancelled) return;
      setTokenLinked(res.ok ? res.data.state === 'linked' : false);
    });

    void listenNativeEvent<BridgeStatusChangedEvent>('bridge:status_changed', (payload) => {
      if (cancelled || !payload) return;
      setLiveStatus({
        listening: payload.listening,
        transport: payload.transport,
        activeClients: payload.activeClients,
        port: payload.port,
        error: payload.error ?? null,
      });
      if ((payload.transport === 'wifi_wss' || payload.transport === 'bluetooth_rfcomm') && payload.listening) {
        void nativeBridgeGetState().then((stateRes) => {
          if (cancelled || !stateRes.ok) return;
          if (stateRes.data.qrSession) {
            setQrSession(stateRes.data.qrSession);
          }
          if (stateRes.data.bluetooth) {
            setBtStatus(stateRes.data.bluetooth);
          }
        });
      }
    }).then((fn) => {
      if (cancelled) {
        fn();
      } else {
        unlistenStatus = fn;
      }
    });

    return () => {
      cancelled = true;
      if (unlistenStatus) {
        unlistenStatus();
      }
    };
  }, [nativeDesktop]);

  useEffect(() => {
    if (!nativeDesktop || !config.enabled || config.transport !== 'wifi_wss') {
      setFirewallStatus(null);
      return;
    }
    let cancelled = false;
    void nativeBridgeFirewallStatus(config.port).then((res) => {
      if (cancelled || !res.ok) return;
      setFirewallStatus(res.data);
    });
    return () => {
      cancelled = true;
    };
  }, [nativeDesktop, config.enabled, config.transport, config.port]);

  const qrReachedZero = qrSession.remainingSec <= 0;

  useEffect(() => {
    if (!config.enabled || config.transport !== 'wifi_wss' || qrSession.expired) return;

    if (nativeDesktop && qrReachedZero) {
      if (syncedExpirySessionRef.current === qrSession.sessionId) {
        setQrSession((prev) =>
          prev.expired ? prev : { ...prev, remainingSec: 0, expired: true }
        );
        return;
      }
      syncedExpirySessionRef.current = qrSession.sessionId;
      let cancelled = false;
      void nativeBridgeGetState().then((res) => {
        if (cancelled) return;
        if (res.ok && res.data.qrSession) {
          const nextQr = res.data.qrSession;
          setQrSession(
            nextQr.remainingSec <= 0 && !nextQr.expired
              ? { ...nextQr, remainingSec: 0, expired: true }
              : nextQr
          );
        } else {
          setQrSession((prev) => ({ ...prev, remainingSec: 0, expired: true }));
        }
      });
      return () => {
        cancelled = true;
      };
    }

    const timer = window.setInterval(() => {
      setQrSession((prev) => {
        if (prev.remainingSec <= 1) {
          return nativeDesktop
            ? { ...prev, remainingSec: 0 }
            : { ...prev, remainingSec: 0, expired: true };
        }
        return { ...prev, remainingSec: prev.remainingSec - 1 };
      });
    }, 1000);
    return () => window.clearInterval(timer);
  }, [
    nativeDesktop,
    config.enabled,
    config.transport,
    qrSession.expired,
    qrReachedZero,
    qrSession.sessionId,
  ]);

  const qrPayloadJson = useMemo(
    () =>
      buildPairingQrPayloadJson({
        ...qrSession,
        remainingSec: 60,
      }),
    [qrSession.sessionId, qrSession.hostHint, qrSession.port, qrSession.fingerprintSha256]
  );

  const qrMatrix = useMemo(() => encodeQrMatrix(qrPayloadJson), [qrPayloadJson]);

  const activeCapabilitiesCount = useMemo(
    () => ANDROID_SYNC_CAPABILITIES.filter((c) => config.capabilities[c.id]).length,
    [config.capabilities]
  );

  const handleCopy = async (text: string, key: string) => {
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      }
      setCopiedKey(key);
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
      copyTimerRef.current = window.setTimeout(() => setCopiedKey(null), 2000);
    } catch {
      setCopiedKey(null);
    }
  };

  const handleSelectTransport = (next: AndroidTransportMode) => {
    if (next === config.transport) return;
    setVaultError(null);
    onChangeConfig({ transport: next });
    if (!nativeDesktop && next === 'wifi_wss') {
      setQrSession(
        createEphemeralQrPairingSession(config.lanHostHint, config.port, qrSeed + 1)
      );
      setQrSeed((s) => s + 1);
    }
  };

  const handleRegenerateQr = async () => {
    if (nativeDesktop) {
      if (rotatingQr) return;
      setRotatingQr(true);
      try {
        const res = await nativeBridgeRotateQr();
        if (res.ok) {
          setVaultError(null);
          setQrSession(res.data);
          onRecordAudit('qr_pairing_rotated', 'ok', 'DeskDeck Bridge');
        } else {
          setVaultError(
            `${res.error.code}: ${formatLocalizedNativeError(language, res.error.code, res.error.message)}`
          );
        }
      } finally {
        setRotatingQr(false);
      }
      return;
    }

    const nextSeed = qrSeed + 1;
    setQrSeed(nextSeed);
    setQrSession(createEphemeralQrPairingSession(config.lanHostHint, config.port, nextSeed));
    onRecordAudit('qr_pairing_rotated', 'ok', 'DeskDeck Bridge');
  };

  const handleConfigureToken = async () => {
    if (!nativeDesktop || storingToken) return;
    setStoringToken(true);
    setVaultError(null);
    try {
      const res = await nativeVaultPromptStore(DESKDECK_VAULT_SLOT);
      if (res.ok) {
        setTokenLinked(true);
        onRecordAudit('bridge_token_stored', 'ok', 'DeskDeck Vault');
      } else {
        setVaultError(
          `${res.error.code}: ${formatLocalizedNativeError(language, res.error.code, res.error.message)}`
        );
      }
    } finally {
      setStoringToken(false);
    }
  };

  const adbCommand = `adb reverse tcp:${config.port} tcp:${config.port}`;

  const socketBanner = (() => {
    if (!nativeDesktop || liveStatus === null) {
      return {
        active: config.enabled,
        hasError: false,
        text: config.enabled
          ? config.transport === 'usb_adb'
            ? t('settings.connections.android.bannerActiveUsb')
            : t('settings.connections.android.bannerActiveWifi', {
                host: config.lanHostHint,
                port: config.port,
              })
          : t('settings.connections.android.bannerOff'),
      };
    }

    if (liveStatus.error) {
      return {
        active: false,
        hasError: true,
        text: t('settings.connections.android.bannerErr', { error: liveStatus.error }),
      };
    }

    if (liveStatus.listening) {
      const clientLabel =
        liveStatus.activeClients === 1
          ? t('settings.connections.android.clientOne')
          : t('settings.connections.android.clientMany', { count: liveStatus.activeClients });
      const endpointLabel =
        liveStatus.transport === 'usb_adb'
          ? `USB 127.0.0.1:${liveStatus.port}`
          : liveStatus.transport === 'bluetooth_rfcomm'
            ? liveStatus.port > 0
              ? `Bluetooth RFCOMM CH ${liveStatus.port}`
              : 'Bluetooth RFCOMM'
            : `Wi-Fi ${qrSession.hostHint || config.lanHostHint}:${liveStatus.port}`;
      return {
        active: true,
        hasError: false,
        text: t('settings.connections.android.bannerListening', {
          endpoint: endpointLabel,
          clients: clientLabel,
        }),
      };
    }

    return {
      active: false,
      hasError: false,
      text: t('settings.connections.android.bannerOff'),
    };
  })();

  const qrViewBoxSize = qrMatrix.length + 8;

  return (
    <div className="flex flex-col gap-6">
      {/* 1. Hero Status + Master Toggle + Security Token Card */}
      <SectionGroup
        title={t('settings.connections.android.title')}
        subtitle={t('settings.connections.android.subtitle')}
      >
        <div className="py-4">
          <div className="flex flex-col divide-y divide-white/[0.06] rounded-xl border border-white/[0.09] bg-white/[0.02]">
            {/* Status & Master Switch */}
            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
              <div className="flex min-w-0 flex-col gap-1">
                <span className="text-[13.5px] font-semibold text-white">
                  {t('settings.connections.android.enableSwitch')}
                </span>
                <div
                  data-testid="android-bridge-status-line"
                  className={`inline-flex items-center gap-1.5 text-[12px] font-medium ${
                    socketBanner.hasError
                      ? 'text-red-400'
                      : socketBanner.active
                        ? 'text-emerald-400'
                        : 'text-zinc-400'
                  }`}
                >
                  {socketBanner.active ? (
                    <ShieldCheck className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                  ) : (
                    <ShieldOff
                      className={`h-3.5 w-3.5 shrink-0 ${
                        socketBanner.hasError ? 'text-red-400' : 'text-zinc-500'
                      }`}
                    />
                  )}
                  <span className="truncate">{socketBanner.text}</span>
                </div>
              </div>

              <ToggleSwitch
                checked={config.enabled}
                label={t('settings.connections.android.enableAria')}
                onToggle={() => {
                  const next = !config.enabled;
                  onChangeConfig({ enabled: next });
                  onRecordAudit(
                    next ? 'bridge_enabled' : 'bridge_disabled',
                    'ok',
                    'DeskDeck Bridge'
                  );
                }}
              />
            </div>

            {/* Security Token Row (native desktop) */}
            {nativeDesktop && (
              <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                <div className="flex min-w-0 items-center gap-2.5">
                  <KeyRound className="h-4 w-4 shrink-0 text-zinc-400" />
                  <div className="flex min-w-0 flex-col">
                    <div className="flex items-center gap-2">
                      <span
                        className="text-[12.5px] font-medium text-zinc-100"
                        title={DESKDECK_VAULT_SLOT}
                      >
                        {t('settings.connections.android.securityTokenTitle')}
                      </span>
                      <span
                        data-testid="bridge-token-vault-badge"
                        title={DESKDECK_VAULT_SLOT}
                        className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[10.5px] font-medium ${
                          tokenLinked === true
                            ? 'border-emerald-400/25 bg-emerald-400/10 text-emerald-300'
                            : tokenLinked === false
                              ? 'border-amber-400/25 bg-amber-400/10 text-amber-300'
                              : 'border-white/[0.1] bg-white/[0.04] text-zinc-400'
                        }`}
                      >
                        {tokenLinked === true
                          ? t('settings.connections.android.tokenLinked')
                          : tokenLinked === false
                            ? t('settings.connections.android.tokenMissing')
                            : t('settings.connections.android.tokenChecking')}
                      </span>
                    </div>
                    <span className="text-[11px] text-zinc-500">
                      {t('settings.connections.android.securityTokenDesc')}
                    </span>
                  </div>
                </div>

                <button
                  type="button"
                  data-testid="configure-bridge-token-btn"
                  disabled={storingToken}
                  onClick={() => {
                    void handleConfigureToken();
                  }}
                  className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.09] disabled:opacity-55 focus-visible:outline-2 focus-visible:outline-white/60"
                >
                  <KeyRound className="h-3.5 w-3.5 text-zinc-400" />
                  {t('settings.connections.android.configureToken')}
                </button>
              </div>
            )}

            {nativeDesktop && vaultError && (
              <div
                className="flex items-center gap-2 bg-amber-500/[0.06] px-4 py-2.5 text-[11.5px] text-amber-300"
                role="status"
              >
                <ShieldAlert className="h-3.5 w-3.5 shrink-0" />
                <span>{vaultError}</span>
              </div>
            )}
          </div>
        </div>

        {/* 2. Clear 2-Card Connection Mode Selector */}
        <div className="flex flex-col gap-3 py-4">
          <div className="flex flex-col gap-0.5">
            <span className="text-[13px] font-medium text-white">
              {t('settings.connections.android.transportTitle')}
            </span>
            <span className="text-[11.5px] text-zinc-400">
              {t('settings.connections.android.transportDesc')}
            </span>
          </div>

          <div
            role="radiogroup"
            aria-label={t('settings.connections.android.transportAria')}
            className="grid grid-cols-1 gap-2.5 sm:grid-cols-3"
          >
            {(
              [
                {
                  id: 'usb_adb' as const,
                  icon: Usb,
                  label: t('settings.connections.android.transportUsb'),
                  desc: t('settings.connections.android.transportUsbDesc'),
                },
                {
                  id: 'wifi_wss' as const,
                  icon: Wifi,
                  label: t('settings.connections.android.transportWifi'),
                  desc: t('settings.connections.android.transportWifiDesc'),
                },
                {
                  id: 'bluetooth_rfcomm' as const,
                  icon: Bluetooth,
                  label: t('settings.connections.android.transportBt'),
                  desc: t('settings.connections.android.transportBtDesc'),
                },
              ] as const
            ).map((opt) => {
              const Icon = opt.icon;
              const selected = config.transport === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  onClick={() => handleSelectTransport(opt.id)}
                  className={`flex items-start gap-3 rounded-xl border p-3.5 text-left transition-all focus-visible:outline-2 focus-visible:outline-white/60 ${
                    selected
                      ? 'border-white/35 bg-white/[0.08] shadow-[inset_0_1px_0_rgba(255,255,255,0.08)]'
                      : 'border-white/[0.08] bg-white/[0.02] hover:border-white/[0.16] hover:bg-white/[0.04]'
                  }`}
                >
                  <div
                    className={`mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg ${
                      selected ? 'bg-white text-black' : 'bg-white/[0.06] text-zinc-300'
                    }`}
                  >
                    <Icon className="h-4 w-4" />
                  </div>
                  <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-[13px] font-semibold text-white">{opt.label}</span>
                      {selected && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-white px-2 py-0.5 text-[10px] font-semibold text-black">
                          <Check className="h-2.5 w-2.5" />
                          {t('settings.connections.android.activeBadge')}
                        </span>
                      )}
                    </div>
                    <span className="text-[11.5px] leading-snug text-zinc-400">{opt.desc}</span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* 3. Immediate Pairing / Connection Box (ABOVE THE FOLD when enabled) */}
        {config.enabled && (
          <div className="py-4">
            {config.transport === 'usb_adb' ? (
              <div className="flex flex-col gap-3 rounded-xl border border-white/[0.09] bg-white/[0.025] p-4">
                <div className="flex flex-col gap-0.5">
                  <span className="text-[13px] font-semibold text-white">
                    {t('settings.connections.android.usbTitle')}
                  </span>
                  <span className="text-[11.5px] text-zinc-400">
                    {t('settings.connections.android.usbStepHint')}
                  </span>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2.5 rounded-lg border border-white/[0.08] bg-black/45 px-3 py-2.5">
                  <code className="font-mono-tech text-[12px] font-medium text-emerald-300">
                    {adbCommand}
                  </code>
                  <button
                    type="button"
                    onClick={() => handleCopy(adbCommand, 'adb-cmd')}
                    className="inline-flex h-[28px] shrink-0 items-center gap-1.5 rounded-[7px] border border-white/[0.12] bg-white/[0.06] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-100 transition-colors hover:bg-white/[0.12] focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    {copiedKey === 'adb-cmd' ? (
                      <>
                        <Check className="h-3.5 w-3.5 text-emerald-400" />
                        {t('settings.connections.android.copied')}
                      </>
                    ) : (
                      <>
                        <Copy className="h-3.5 w-3.5 text-zinc-400" />
                        {t('settings.connections.android.copyCmd')}
                      </>
                    )}
                  </button>
                </div>
              </div>
            ) : config.transport === 'bluetooth_rfcomm' ? (
              <div
                data-testid="android-bt-pairing-panel"
                className="flex flex-col gap-3 rounded-xl border border-white/[0.09] bg-white/[0.025] p-4"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex flex-col gap-0.5">
                    <span className="text-[13px] font-semibold text-white">
                      {t('settings.connections.android.btTitle')}
                    </span>
                    <span className="text-[11.5px] text-zinc-400">
                      {t('settings.connections.android.btStepHint')}
                    </span>
                  </div>
                  <span className="inline-flex items-center gap-1 rounded-full border border-emerald-500/25 bg-emerald-500/10 px-2.5 py-1 text-[10.5px] font-medium text-emerald-300">
                    <ShieldCheck className="h-3 w-3" />
                    {t('settings.connections.android.btNoFirewallBadge')}
                  </span>
                </div>

                {nativeDesktop && btStatus && !btStatus.available ? (
                  <div className="flex items-center gap-2 rounded-lg border border-amber-500/25 bg-amber-500/[0.08] px-3 py-2.5 text-[11.5px] text-amber-200">
                    <ShieldAlert className="h-3.5 w-3.5 shrink-0" />
                    <span>{t('settings.connections.android.btUnavailable')}</span>
                  </div>
                ) : (
                  <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    <div className="flex flex-col gap-0.5 rounded-lg border border-white/[0.08] bg-black/45 px-3 py-2">
                      <span className="text-[10.5px] text-zinc-400">
                        {t('settings.connections.android.btAdapterLabel')}
                      </span>
                      <span className="font-mono-tech text-[12px] font-medium text-white">
                        {btStatus?.adapterName || 'Windows Bluetooth'}
                        {btStatus?.rfcommChannel ? ` · CH ${btStatus.rfcommChannel}` : ''}
                      </span>
                    </div>
                    <div className="flex items-center justify-between gap-2 rounded-lg border border-white/[0.08] bg-black/45 px-3 py-2">
                      <div className="flex min-w-0 flex-col gap-0.5">
                        <span className="text-[10.5px] text-zinc-400">
                          {t('settings.connections.android.btAddressLabel')}
                        </span>
                        <span className="font-mono-tech truncate text-[12px] font-medium text-emerald-300">
                          {btStatus?.address || DESKDECK_BT_SERVICE_UUID}
                        </span>
                      </div>
                      {btStatus?.address && (
                        <button
                          type="button"
                          onClick={() => handleCopy(btStatus.address!, 'bt-mac')}
                          className="inline-flex h-[26px] shrink-0 items-center gap-1 rounded-[6px] border border-white/[0.12] bg-white/[0.06] px-2 text-[11px] font-medium text-zinc-100 hover:bg-white/[0.12]"
                        >
                          {copiedKey === 'bt-mac' ? (
                            <Check className="h-3 w-3 text-emerald-400" />
                          ) : (
                            <Copy className="h-3 w-3 text-zinc-400" />
                          )}
                        </button>
                      )}
                    </div>
                  </div>
                )}
              </div>
            ) : (
              <div
                data-testid="android-qr-pairing-panel"
                className="flex flex-col gap-4 rounded-xl border border-white/[0.09] bg-white/[0.025] p-4 sm:flex-row sm:items-center"
              >
                {/* Real ISO/IEC 18004 Scannable QR Code with 4-module Quiet Zone */}
                <div
                  aria-label={t('settings.connections.android.qrAria')}
                  className="relative flex h-[164px] w-[164px] shrink-0 items-center justify-center self-center rounded-xl border border-white/[0.14] bg-white p-1.5 shadow-sm sm:self-auto"
                >
                  {qrSession.expired ? (
                    <div className="flex flex-col items-center gap-2 text-center text-black">
                      <QrCode className="h-6 w-6 text-zinc-500" />
                      <span className="text-[11px] font-semibold text-zinc-700">
                        {t('settings.connections.android.qrExpired')}
                      </span>
                      <button
                        type="button"
                        disabled={rotatingQr}
                        onClick={() => {
                          void handleRegenerateQr();
                        }}
                        className="inline-flex h-[26px] items-center gap-1 rounded-md bg-black px-2.5 text-[11px] font-semibold text-white hover:bg-zinc-800 disabled:opacity-55"
                      >
                        <RefreshCw className="h-3 w-3" />
                        {t('settings.connections.android.regenQr')}
                      </button>
                    </div>
                  ) : (
                    <svg
                      viewBox={`-4 -4 ${qrViewBoxSize} ${qrViewBoxSize}`}
                      className="h-full w-full"
                      shapeRendering="crispEdges"
                      aria-hidden="true"
                    >
                      <rect
                        x={-4}
                        y={-4}
                        width={qrViewBoxSize}
                        height={qrViewBoxSize}
                        fill="#FFFFFF"
                      />
                      {qrMatrix.map((row, rIdx) =>
                        row.map((cell, cIdx) =>
                          cell ? (
                            <rect
                              key={`${rIdx}-${cIdx}`}
                              x={cIdx}
                              y={rIdx}
                              width={1}
                              height={1}
                              fill="#000000"
                            />
                          ) : null
                        )
                      )}
                    </svg>
                  )}
                </div>

                {/* Pairing Details & Actions */}
                <div className="flex min-w-0 flex-1 flex-col gap-2.5">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-[13px] font-semibold text-white">
                      {t('settings.connections.android.wifiTitle')}
                    </span>
                    <span
                      className={`font-mono-tech tabular-nums inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${
                        qrSession.expired || qrSession.remainingSec <= 15
                          ? 'border-amber-400/30 bg-amber-400/10 text-amber-300'
                          : 'border-white/[0.1] bg-white/[0.05] text-zinc-300'
                      }`}
                    >
                      {qrSession.expired
                        ? t('settings.connections.android.expired')
                        : t('settings.connections.android.expiresIn', {
                            sec: qrSession.remainingSec,
                          })}
                    </span>
                  </div>

                  <p className="text-[11.5px] leading-relaxed text-zinc-400">
                    {t('settings.connections.android.wifiStepHint')}
                  </p>

                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.07] bg-black/35 px-3 py-2 text-[11.5px]">
                    <div className="flex items-center gap-2 font-mono-tech text-zinc-100">
                      <Wifi className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                      <span className="truncate">
                        wss://{qrSession.hostHint}:{qrSession.port}/ws
                      </span>
                    </div>
                    <div className="flex items-center justify-between gap-2 font-mono-tech text-[11px] text-zinc-400">
                      <span className="truncate" title={qrSession.fingerprintSha256}>
                        SHA-256: {formatShortFingerprint(qrSession.fingerprintSha256)}
                      </span>
                      <button
                        type="button"
                        onClick={() => handleCopy(qrSession.fingerprintSha256, 'sha256-pin')}
                        className="inline-flex shrink-0 items-center gap-1 text-[10.5px] text-zinc-400 hover:text-white"
                      >
                        {copiedKey === 'sha256-pin' ? (
                          <Check className="h-3 w-3 text-emerald-400" />
                        ) : (
                          <Copy className="h-3 w-3" />
                        )}
                        {copiedKey === 'sha256-pin'
                          ? t('settings.connections.android.copied')
                          : t('settings.connections.android.copyPin')}
                      </button>
                    </div>
                  </div>

                  {nativeDesktop && firewallStatus && (
                    <div className="flex flex-wrap items-center justify-between gap-2 text-[11px]">
                      <span
                        className={`inline-flex items-center gap-1.5 font-medium ${
                          firewallStatus.rulePresent && firewallStatus.profilePrivateOnly
                            ? 'text-emerald-400'
                            : 'text-amber-400'
                        }`}
                      >
                        <span
                          aria-hidden="true"
                          className={`h-1.5 w-1.5 rounded-full ${
                            firewallStatus.rulePresent && firewallStatus.profilePrivateOnly
                              ? 'bg-emerald-400'
                              : 'bg-amber-400'
                          }`}
                        />
                        {firewallStatus.rulePresent && firewallStatus.profilePrivateOnly
                          ? t('settings.connections.android.fwActive')
                          : t('settings.connections.android.fwMissing')}
                      </span>
                      <button
                        type="button"
                        data-testid="copy-firewall-cmd-btn"
                        onClick={() => handleCopy(firewallStatus.commandPreview, 'firewall-cmd')}
                        title={firewallStatus.commandPreview}
                        className="inline-flex h-[24px] shrink-0 items-center gap-1 rounded-[6px] border border-white/[0.12] bg-white/[0.04] px-2 text-[11px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.09] focus-visible:outline-2 focus-visible:outline-white/60"
                      >
                        {copiedKey === 'firewall-cmd' ? (
                          <>
                            <Check className="h-3 w-3 text-emerald-400" />
                            {t('settings.connections.android.copied')}
                          </>
                        ) : (
                          <>
                            <Copy className="h-3 w-3 text-zinc-400" />
                            {t('settings.connections.android.copyCmd')}
                          </>
                        )}
                      </button>
                    </div>
                  )}

                  <div className="flex flex-wrap items-center gap-2 pt-0.5">
                    <button
                      type="button"
                      data-testid="regenerate-qr-btn"
                      disabled={rotatingQr}
                      onClick={() => {
                        void handleRegenerateQr();
                      }}
                      className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] bg-white px-3 text-[11.5px] font-semibold whitespace-nowrap text-black transition-opacity hover:opacity-90 disabled:opacity-55 focus-visible:outline-2 focus-visible:outline-white/60"
                    >
                      <RefreshCw className={`h-3.5 w-3.5 ${rotatingQr ? 'animate-spin' : ''}`} />
                      {t('settings.connections.android.regenQr')}
                    </button>

                    <button
                      type="button"
                      data-testid="copy-qr-json-btn"
                      disabled={qrSession.expired}
                      onClick={() => handleCopy(qrPayloadJson, 'qr-json')}
                      className="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.12] bg-white/[0.04] px-3 text-[11.5px] font-medium whitespace-nowrap text-zinc-200 transition-colors hover:bg-white/[0.09] disabled:opacity-45 focus-visible:outline-2 focus-visible:outline-white/60"
                    >
                      {copiedKey === 'qr-json' ? (
                        <>
                          <Check className="h-3.5 w-3.5 text-emerald-400" />
                          {t('settings.connections.android.copied')}
                        </>
                      ) : (
                        <>
                          <Copy className="h-3.5 w-3.5 text-zinc-400" />
                          {t('settings.connections.android.copyJson')}
                        </>
                      )}
                    </button>
                  </div>
                </div>
              </div>
            )}
          </div>
        )}
      </SectionGroup>

      {/* 4. Behavior & Safety Preferences */}
      <SectionGroup
        title={t('settings.connections.android.prefsTitle')}
        subtitle={t('settings.connections.android.prefsSubtitle')}
      >
        <CompactSwitchRow
          title={t('settings.connections.android.autoStart')}
          checked={config.autoStartWithNotch}
          label={t('settings.connections.android.autoStartAria')}
          onToggle={() =>
            onChangeConfig({ autoStartWithNotch: !config.autoStartWithNotch })
          }
        />

        <CompactSwitchRow
          title={t('settings.connections.android.confirmCritical')}
          checked={config.requireNotchConfirmForPowerAndKill}
          label={t('settings.connections.android.confirmCritical')}
          onToggle={() =>
            onChangeConfig({
              requireNotchConfirmForPowerAndKill: !config.requireNotchConfirmForPowerAndKill,
            })
          }
        />
      </SectionGroup>

      {/* 5. Synchronized Notch Capabilities (2-column compact grid) */}
      <SectionGroup
        title={t('settings.connections.android.capsTitle', {
          active: activeCapabilitiesCount,
          total: ANDROID_SYNC_CAPABILITIES.length,
        })}
        subtitle={t('settings.connections.android.capsSubtitle')}
      >
        <div className="grid grid-cols-1 gap-2 py-3.5 sm:grid-cols-2">
          {ANDROID_SYNC_CAPABILITIES.map((cap) => {
            const title = t(`settings.connections.android.cap.${cap.id}` as TranslationKey);
            const checked = config.capabilities[cap.id];
            return (
              <div
                key={cap.id}
                className="flex items-center justify-between gap-3 rounded-lg border border-white/[0.07] bg-white/[0.02] px-3.5 py-2.5"
              >
                <span className="min-w-0 truncate text-[12.5px] font-medium text-zinc-100">
                  {title}
                </span>
                <ToggleSwitch
                  checked={checked}
                  label={title}
                  onToggle={() => onToggleCapability(cap.id)}
                />
              </div>
            );
          })}
        </div>
      </SectionGroup>

      {/* 6. Paired Android Devices */}
      <SectionGroup
        title={t('settings.connections.android.devicesTitle')}
        subtitle={t('settings.connections.android.devicesSubtitle')}
      >
        <div className="py-3.5">
          {config.pairedDevices.length === 0 ? (
            <div className="rounded-xl border border-white/[0.08] bg-white/[0.02] px-4 py-4 text-[12px] text-zinc-400">
              {t('settings.connections.android.noDevices')}
            </div>
          ) : (
            <div className="divide-y divide-white/[0.06] rounded-xl border border-white/[0.08]">
              {config.pairedDevices.map((dev) => (
                <div
                  key={dev.id}
                  className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                >
                  <div className="flex min-w-0 items-center gap-3">
                    <Smartphone className="h-4 w-4 shrink-0 text-zinc-300" />
                    <div className="flex min-w-0 flex-col gap-0.5">
                      <span className="text-[13px] font-medium text-white">{dev.name}</span>
                      <span className="font-mono-tech text-[11px] text-zinc-400">
                        {dev.model} · v{dev.protocolVersion} · Pin {dev.fingerprintShort} ·{' '}
                        {dev.lastSeenLabel}
                      </span>
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => onRevokeDevice(dev.id)}
                    aria-label={t('settings.connections.android.revokeAria', { name: dev.name })}
                    className="inline-flex h-[28px] shrink-0 items-center gap-1.5 rounded-[8px] border border-white/[0.1] px-2.5 text-[11.5px] font-medium whitespace-nowrap text-zinc-400 transition-colors hover:border-red-400/35 hover:text-red-300 focus-visible:outline-2 focus-visible:outline-white/60"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                    {t('settings.connections.android.revokeBtn')}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </SectionGroup>
    </div>
  );
}
