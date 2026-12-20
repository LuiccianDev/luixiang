import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type Dispatch,
  type MutableRefObject,
  type SetStateAction,
} from 'react';
import type {
  FaceIdHelloConfig,
  HelloCapabilityInfo,
  ViewId,
} from '../config/types';
import { formatLocalizedNativeError, getIntlLocale, translate, type AppLanguage } from '../i18n';
import {
  applyMcpPermissionPreset,
  createDefaultAndroidBridgeConfig,
  createDefaultMcpServerConfig,
  createInitialAuditEntries,
  createZeroPayloadAuditEntry,
  resolveAgentPrompt,
  tickAgentPromptCountdown,
  toggleMcpPermissionWithDependencies,
  type AgentPromptRequest,
  type AndroidBridgeConfig,
  type AndroidSyncCapabilityId,
  type AuditChannel,
  type AuditOutcome,
  type ConnectionAuditEntry,
  type McpClientId,
  type McpPermissionId,
  type McpPermissionPresetId,
  type McpServerConfig,
  type PairedAndroidDevice,
} from '../engine/connections';
import {
  INITIAL_FACE_ID_HELLO_CONFIG,
  probeWindowsHelloCapability,
  shouldGuardClipboardWithHello,
  verifyWithWindowsHello,
} from '../engine/devices';
import {
  listenNativeEvent,
  mapNativeAuditEntry,
  mapNativePairedDevice,
  mapNativePendingApproval,
  nativeAgentGetPending,
  nativeAgentResolvePrompt,
  nativeAuditClear,
  nativeAuditList,
  nativeAuditRecord,
  nativeBridgeGetState,
  nativeBridgeRevokeDevice,
  nativeBridgeToggleCapability,
  nativeBridgeUpdateConfig,
  nativeMcpApplyPreset,
  nativeMcpConnectClient,
  nativeMcpGetState,
  nativeMcpTogglePermission,
  nativeMcpUpdateConfig,
  type AgentPromptOpenedEvent,
  type AgentPromptResolvedEvent,
  type AgentPromptTickEvent,
  type AuditEntryAppendedEvent,
  type BridgeDevicePairedEvent,
  type BridgeDevicePresenceEvent,
  type McpPluginToggledEvent,
  type NativePersistedSettings,
  type PairedAndroidDeviceRecord,
} from '../engine/nativeIpc';

const STORAGE_HELLO_ENABLED_KEY = 'luixiang_hello_enabled_v1';
const STORAGE_VAULT_REQUIRE_HELLO_KEY = 'luixiang_vault_require_hello_v1';

function loadInitialFaceIdHelloEnabled(): boolean {
  try {
    const raw = localStorage.getItem(STORAGE_HELLO_ENABLED_KEY);
    if (raw === 'true') return true;
    if (raw === 'false') return false;
    const legacy = localStorage.getItem('luixiang_studio_plugins_v1');
    if (legacy) {
      const parsed = JSON.parse(legacy);
      if (Array.isArray(parsed)) {
        const match = parsed.find((p: { id?: string; enabled?: unknown }) => p?.id === 'face_id_hello');
        if (typeof match?.enabled === 'boolean') return match.enabled;
      }
    }
  } catch {
    // ignore storage errors
  }
  return false;
}

function loadInitialVaultRequireWindowsHello(): boolean {
  try {
    const raw = localStorage.getItem(STORAGE_VAULT_REQUIRE_HELLO_KEY);
    if (raw === 'false') return false;
    if (raw === 'true') return true;
  } catch {
    // ignore storage errors
  }
  return true;
}

export interface UseConnectionsRuntimeParams {
  nativeDesktop: boolean;
  language?: AppLanguage;
  view: ViewId;
  lastModule: ViewId;
  clipboardOpen: boolean;
  viewRef: MutableRefObject<ViewId>;
  lastModuleRef: MutableRefObject<ViewId>;
  setView: Dispatch<SetStateAction<ViewId>>;
  selectViewRef: MutableRefObject<(v: ViewId) => void>;
  setIsPinned: Dispatch<SetStateAction<boolean>>;
  showToast: (msg: string) => void;
}

export function useConnectionsRuntime({
  nativeDesktop,
  language = 'es',
  view,
  lastModule,
  clipboardOpen,
  viewRef,
  lastModuleRef,
  setView,
  selectViewRef,
  setIsPinned,
  showToast,
}: UseConnectionsRuntimeParams) {
  const languageRef = useRef<AppLanguage>(language);
  languageRef.current = language;
  const [faceIdHelloEnabled, setFaceIdHelloEnabled] = useState<boolean>(
    loadInitialFaceIdHelloEnabled
  );
  const [vaultRequireWindowsHello, setVaultRequireWindowsHello] = useState<boolean>(
    loadInitialVaultRequireWindowsHello
  );
  const [faceIdHelloConfig, setFaceIdHelloConfig] = useState<FaceIdHelloConfig>(() => {
    try {
      const raw = localStorage.getItem('luixiang_face_id_hello_v1');
      if (raw) {
        const parsed = JSON.parse(raw);
        return {
          protectClipboard:
            typeof parsed.protectClipboard === 'boolean'
              ? parsed.protectClipboard
              : INITIAL_FACE_ID_HELLO_CONFIG.protectClipboard,
          confirmCriticalActions:
            typeof parsed.confirmCriticalActions === 'boolean'
              ? parsed.confirmCriticalActions
              : INITIAL_FACE_ID_HELLO_CONFIG.confirmCriticalActions,
          autoLockMinutes:
            parsed.autoLockMinutes === 0 ||
            parsed.autoLockMinutes === 2 ||
            parsed.autoLockMinutes === 5 ||
            parsed.autoLockMinutes === 15
              ? parsed.autoLockMinutes
              : INITIAL_FACE_ID_HELLO_CONFIG.autoLockMinutes,
        };
      }
    } catch {
      // ignore storage errors
    }
    return INITIAL_FACE_ID_HELLO_CONFIG;
  });
  const [helloCapability, setHelloCapability] = useState<HelloCapabilityInfo>({
    available: false,
    mode: 'prototype_fallback',
    providerLabel: 'Windows Hello (Experimental)',
    detail: 'Comprobando disponibilidad de Windows Hello / WebAuthn...',
  });
  const [helloUnlocked, setHelloUnlocked] = useState(false);
  const [helloVerifying, setHelloVerifying] = useState(false);
  const prevClipboardOpenRef = useRef(clipboardOpen);

  /* Unified Connections: DeskDeck Android Bridge (opt-in), Local MCP & Notch Agent Approvals */
  const [androidBridge, setAndroidBridge] = useState<AndroidBridgeConfig>(() =>
    createDefaultAndroidBridgeConfig()
  );
  const [mcpConfig, setMcpConfig] = useState<McpServerConfig>(() =>
    createDefaultMcpServerConfig()
  );
  const [connectionAudit, setConnectionAudit] = useState<ConnectionAuditEntry[]>(() =>
    createInitialAuditEntries()
  );
  const [activeAgentPrompt, setActiveAgentPrompt] = useState<AgentPromptRequest | null>(null);
  const activeAgentPromptRef = useRef(activeAgentPrompt);
  activeAgentPromptRef.current = activeAgentPrompt;
  const mcpConnectInFlightRef = useRef<Set<McpClientId>>(new Set());

  const appendConnectionAudit = useCallback(
    (channel: AuditChannel, client: string, action: string, outcome: AuditOutcome) => {
      const now = new Date();
      const timestamp = now.toLocaleTimeString(getIntlLocale(languageRef.current), {
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
      });
      const entry = createZeroPayloadAuditEntry({
        id: `audit-${now.getTime()}-${Math.random().toString(36).slice(2, 6)}`,
        timestamp,
        channel,
        client,
        action,
        outcome,
      });
      setConnectionAudit((prev) => [entry, ...prev].slice(0, 40));
    },
    []
  );

  useEffect(() => {
    if (
      nativeDesktop ||
      !activeAgentPrompt ||
      activeAgentPrompt.resolution !== 'pending' ||
      view !== 'agents'
    ) {
      return;
    }
    const timer = window.setInterval(() => {
      setActiveAgentPrompt((prev) => {
        if (!prev || prev.resolution !== 'pending') return prev;
        const next = tickAgentPromptCountdown(prev, 1);
        if (next.resolution === 'expired') {
          appendConnectionAudit('mcp', next.clientName, next.title, 'expired');
          showToast(
            translate(languageRef.current, 'toast.mcpPromptExpired', {
              client: next.clientName,
            })
          );
          setView(lastModule);
          return null;
        }
        return next;
      });
    }, 1000);
    return () => window.clearInterval(timer);
  }, [nativeDesktop, activeAgentPrompt, view, lastModule, appendConnectionAudit, setView, showToast]);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_HELLO_ENABLED_KEY, String(faceIdHelloEnabled));
    } catch {
      // ignore
    }
  }, [faceIdHelloEnabled]);

  useEffect(() => {
    try {
      localStorage.setItem(
        STORAGE_VAULT_REQUIRE_HELLO_KEY,
        String(vaultRequireWindowsHello)
      );
    } catch {
      // ignore
    }
  }, [vaultRequireWindowsHello]);

  useEffect(() => {
    void probeWindowsHelloCapability(language).then(setHelloCapability);
  }, [language]);

  useEffect(() => {
    try {
      localStorage.setItem('luixiang_face_id_hello_v1', JSON.stringify(faceIdHelloConfig));
    } catch {
      // ignore quota errors
    }
  }, [faceIdHelloConfig]);

  // Auto-lock Windows Hello session immediately on clipboard close (`0` min) or after `autoLockMinutes`
  useEffect(() => {
    const wasOpen = prevClipboardOpenRef.current;
    prevClipboardOpenRef.current = clipboardOpen;
    if (
      wasOpen &&
      !clipboardOpen &&
      helloUnlocked &&
      faceIdHelloEnabled &&
      faceIdHelloConfig.protectClipboard &&
      faceIdHelloConfig.autoLockMinutes === 0
    ) {
      setHelloUnlocked(false);
    }
  }, [
    clipboardOpen,
    helloUnlocked,
    faceIdHelloEnabled,
    faceIdHelloConfig.protectClipboard,
    faceIdHelloConfig.autoLockMinutes,
  ]);

  useEffect(() => {
    if (
      !helloUnlocked ||
      !faceIdHelloEnabled ||
      !faceIdHelloConfig.protectClipboard ||
      faceIdHelloConfig.autoLockMinutes <= 0
    ) {
      return;
    }
    const timeoutMs = faceIdHelloConfig.autoLockMinutes * 60_000;
    const timer = window.setTimeout(() => {
      setHelloUnlocked(false);
      showToast(translate(languageRef.current, 'toast.helloAutoLocked'));
    }, timeoutMs);
    return () => {
      window.clearTimeout(timer);
    };
  }, [
    helloUnlocked,
    faceIdHelloEnabled,
    faceIdHelloConfig.protectClipboard,
    faceIdHelloConfig.autoLockMinutes,
    showToast,
  ]);

  const isClipboardLockedByHello = shouldGuardClipboardWithHello({
    pluginInstalled: faceIdHelloEnabled,
    pluginEnabled: faceIdHelloEnabled,
    protectClipboard: faceIdHelloConfig.protectClipboard,
    isUnlocked: helloUnlocked,
  });

  const isHelloClipboardGuardActive =
    faceIdHelloEnabled && faceIdHelloConfig.protectClipboard;

  const runWindowsHelloVerification = useCallback(
    async (reasonLabel: string): Promise<boolean> => {
      if (helloVerifying) return false;
      setHelloVerifying(true);
      try {
        const res = await verifyWithWindowsHello(reasonLabel, languageRef.current);
        if (res.verified) {
          setHelloUnlocked(true);
        }
        showToast(res.message);
        return res.verified;
      } finally {
        setHelloVerifying(false);
      }
    },
    [helloVerifying, showToast]
  );

  const hydrateConnectionsFromSettings = useCallback((cfg: NativePersistedSettings) => {
    if (typeof cfg.vaultPolicy?.requireWindowsHello === 'boolean') {
      setVaultRequireWindowsHello(cfg.vaultPolicy.requireWindowsHello);
    }
    if (cfg.faceIdHelloConfig) {
      setFaceIdHelloConfig((prev) => ({
        protectClipboard:
          typeof cfg.faceIdHelloConfig?.protectClipboard === 'boolean'
            ? cfg.faceIdHelloConfig.protectClipboard
            : prev.protectClipboard,
        confirmCriticalActions:
          typeof cfg.faceIdHelloConfig?.confirmCriticalActions === 'boolean'
            ? cfg.faceIdHelloConfig.confirmCriticalActions
            : prev.confirmCriticalActions,
        autoLockMinutes:
          cfg.faceIdHelloConfig?.autoLockMinutes === 0 ||
          cfg.faceIdHelloConfig?.autoLockMinutes === 2 ||
          cfg.faceIdHelloConfig?.autoLockMinutes === 5 ||
          cfg.faceIdHelloConfig?.autoLockMinutes === 15
            ? cfg.faceIdHelloConfig.autoLockMinutes
            : prev.autoLockMinutes,
      }));
    }
    if (cfg.androidBridge) {
      const rawPaired = cfg.androidBridge.pairedDevices as
        | Array<PairedAndroidDeviceRecord | PairedAndroidDevice>
        | undefined;
      setAndroidBridge((prev) => ({
        ...prev,
        ...cfg.androidBridge,
        capabilities: {
          ...prev.capabilities,
          ...(cfg.androidBridge.capabilities ?? {}),
        },
        pairedDevices: Array.isArray(rawPaired)
          ? rawPaired.map((d) =>
              'fingerprintShort' in d
                ? d
                : {
                    ...mapNativePairedDevice(d),
                    connected: false,
                    lastSeenLabel: translate(languageRef.current, 'toast.androidDeviceReadyAdb'),
                  }
            )
          : prev.pairedDevices,
      }));
    }
    if (cfg.mcpServer) {
      setMcpConfig((prev) => ({
        ...prev,
        ...cfg.mcpServer,
        permissions: {
          ...prev.permissions,
          ...(cfg.mcpServer.permissions ?? {}),
        },
        connectedClients: {
          ...prev.connectedClients,
          ...(cfg.mcpServer.connectedClients ?? {}),
        },
      }));
    }
  }, []);

  /* Native runtime subscriptions for Android Bridge, MCP Server, Agent Approvals, Audit & WTS Session Lock */
  useEffect(() => {
    if (!nativeDesktop) return;
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    void nativeBridgeGetState().then((res) => {
      if (cancelled || !res.ok) return;
      const bridgeCfg = res.data.config;
      const isOnline = res.data.listening && res.data.activeClients > 0;
      setAndroidBridge((prev) => ({
        ...prev,
        enabled: bridgeCfg.enabled,
        autoStartWithNotch: bridgeCfg.autoStartWithNotch,
        transport: bridgeCfg.transport,
        port: bridgeCfg.port,
        lanHostHint: bridgeCfg.lanHostHint ?? prev.lanHostHint,
        requireNotchConfirmForPowerAndKill: bridgeCfg.requireNotchConfirmForPowerAndKill,
        capabilities: {
          ...prev.capabilities,
          ...(bridgeCfg.capabilities as Partial<Record<AndroidSyncCapabilityId, boolean>>),
        },
        pairedDevices: bridgeCfg.pairedDevices.map((rec) => {
          const mapped = mapNativePairedDevice(rec);
          return isOnline
            ? mapped
            : {
                ...mapped,
                connected: false,
                lastSeenLabel: translate(languageRef.current, 'toast.androidDeviceReadyAdb'),
              };
        }),
      }));
    });

    void nativeMcpGetState().then((res) => {
      if (cancelled || !res.ok) return;
      const nextCfg = res.data.config;
      setMcpConfig((prev) => ({
        ...prev,
        ...nextCfg,
        permissions: {
          ...prev.permissions,
          ...(nextCfg.permissions ?? {}),
        },
        connectedClients: {
          ...prev.connectedClients,
          ...(nextCfg.connectedClients ?? {}),
        },
      }));
    });

    void nativeAuditList('all', 'all', 200).then((res) => {
      if (cancelled || !res.ok) return;
      const loc = getIntlLocale(languageRef.current);
      const mapped = res.data.entries.map((entry) => mapNativeAuditEntry(entry, loc));
      setConnectionAudit((prev) => {
        const seen = new Set<string>();
        const merged: ConnectionAuditEntry[] = [];
        for (const item of [...prev, ...mapped]) {
          if (seen.has(item.id)) continue;
          seen.add(item.id);
          merged.push(item);
        }
        return merged.slice(0, 200);
      });
    });

    void nativeAgentGetPending().then((res) => {
      if (cancelled || !res.ok || !res.data.prompt) return;
      const mapped = mapNativePendingApproval(res.data.prompt);
      if (mapped.resolution !== 'pending') return;
      setActiveAgentPrompt((prev) => (prev?.requestId === mapped.requestId ? prev : mapped));
      selectViewRef.current('agents');
      setIsPinned(true);
    });

    void Promise.all([
      listenNativeEvent<{ locked: boolean }>('notch:session_locked', (payload) => {
        if (payload?.locked) {
          setHelloUnlocked(false);
        }
      }),
      listenNativeEvent<BridgeDevicePairedEvent>('bridge:device_paired', (payload) => {
        if (!payload?.device) return;
        const mapped = mapNativePairedDevice(payload.device);
        setAndroidBridge((prev) => {
          const exists = prev.pairedDevices.some((d) => d.id === mapped.id);
          return {
            ...prev,
            pairedDevices: exists
              ? prev.pairedDevices.map((d) => (d.id === mapped.id ? mapped : d))
              : [mapped, ...prev.pairedDevices],
          };
        });
      }),
      listenNativeEvent<BridgeDevicePresenceEvent>('bridge:device_presence', (payload) => {
        if (!payload?.deviceId) return;
        setAndroidBridge((prev) => ({
          ...prev,
          pairedDevices: prev.pairedDevices.map((d) =>
            d.id === payload.deviceId
              ? {
                  ...d,
                  connected: payload.connected,
                  lastSeenLabel: payload.connected
                    ? translate(languageRef.current, 'toast.androidDeviceConnected')
                    : translate(languageRef.current, 'toast.androidDeviceDisconnected'),
                }
              : d
          ),
        }));
      }),
      listenNativeEvent<AgentPromptOpenedEvent>('agent:prompt_opened', (payload) => {
        if (!payload?.prompt) return;
        const mapped = mapNativePendingApproval(payload.prompt);
        setActiveAgentPrompt(mapped);
        selectViewRef.current('agents');
        setIsPinned(true);
      }),
      listenNativeEvent<AgentPromptTickEvent>('agent:prompt_tick', (payload) => {
        if (!payload?.requestId) return;
        setActiveAgentPrompt((prev) => {
          if (!prev || prev.requestId !== payload.requestId) return prev;
          return {
            ...prev,
            remainingSec: Math.max(0, payload.remainingSec),
          };
        });
      }),
      listenNativeEvent<AgentPromptResolvedEvent>('agent:prompt_resolved', (payload) => {
        if (!payload?.requestId) return;
        const currentPrompt = activeAgentPromptRef.current;
        const matchesActive = Boolean(
          currentPrompt && currentPrompt.requestId === payload.requestId
        );
        if (matchesActive) {
          setActiveAgentPrompt(null);
          setIsPinned(false);
          if (viewRef.current === 'agents') {
            setView(lastModuleRef.current);
          }
        }
        if (payload.resolvedBy === 'android' || (matchesActive && payload.resolvedBy === 'system')) {
          const sourceLabel =
            payload.resolvedBy === 'android'
              ? translate(languageRef.current, 'toast.agentSourceAndroid')
              : translate(languageRef.current, 'toast.agentSourceSystem');
          showToast(
            translate(languageRef.current, 'toast.agentResolved', {
              source: sourceLabel,
              res: payload.resolution,
            })
          );
        }
      }),
      listenNativeEvent<AuditEntryAppendedEvent>('audit:entry_appended', (payload) => {
        if (!payload?.entry) return;
        const mapped = mapNativeAuditEntry(
          payload.entry,
          getIntlLocale(languageRef.current)
        );
        setConnectionAudit((prev) => {
          if (prev.some((e) => e.id === mapped.id)) return prev;
          return [mapped, ...prev].slice(0, 200);
        });
      }),
      listenNativeEvent<McpPluginToggledEvent>('mcp:plugin_toggled', (payload) => {
        if (!payload?.pluginId || typeof payload.enabled !== 'boolean') return;
        if (payload.pluginId === 'face_id_hello') {
          setFaceIdHelloEnabled(payload.enabled);
          if (!payload.enabled) {
            setHelloUnlocked(false);
          }
        }
        showToast(
          translate(languageRef.current, 'toast.pluginToggled', {
            id: payload.pluginId,
            state: translate(
              languageRef.current,
              payload.enabled ? 'toast.pluginStateOn' : 'toast.pluginStateOff'
            ),
          })
        );
      }),
    ]).then((fns) => {
      if (cancelled) {
        fns.forEach((fn) => fn());
      } else {
        unlisteners.push(...fns);
      }
    });

    return () => {
      cancelled = true;
      unlisteners.forEach((fn) => fn());
    };
  }, [nativeDesktop, lastModuleRef, selectViewRef, setIsPinned, setView, showToast, viewRef]);

  const toggleFaceIdHelloEnabled = useCallback(() => {
    setFaceIdHelloEnabled((prev) => {
      const next = !prev;
      if (!next) {
        setHelloUnlocked(false);
      }
      showToast(
        translate(languageRef.current, next ? 'toast.helloEnabled' : 'toast.helloDisabled')
      );
      return next;
    });
  }, [showToast]);

  const changeFaceIdHelloConfig = useCallback((patch: Partial<FaceIdHelloConfig>) => {
    setFaceIdHelloConfig((prev) => ({ ...prev, ...patch }));
  }, []);

  const toggleVaultRequireWindowsHello = useCallback(() => {
    setVaultRequireWindowsHello((prev) => {
      const next = !prev;
      showToast(
        translate(languageRef.current, next ? 'toast.vaultHelloOn' : 'toast.vaultHelloOff')
      );
      return next;
    });
  }, [showToast]);

  const testWindowsHello = useCallback(() => {
    void runWindowsHelloVerification(translate(languageRef.current, 'toast.helloTestReason'));
  }, [runWindowsHelloVerification]);

  const lockWindowsHello = useCallback(() => {
    setHelloUnlocked(false);
    showToast(translate(languageRef.current, 'toast.helloLocked'));
  }, [showToast]);

  const changeAndroidBridge = useCallback(
    (patch: Partial<AndroidBridgeConfig>) => {
      setAndroidBridge((prev) => ({ ...prev, ...patch }));
      if (nativeDesktop) {
        void nativeBridgeUpdateConfig(patch).then((res) => {
          if (!res.ok) {
            showToast(
              translate(languageRef.current, 'toast.bridgeErrPrefix', {
                code: res.error.code,
                msg: formatLocalizedNativeError(
                  languageRef.current,
                  res.error.code,
                  res.error.message
                ),
              })
            );
          }
        });
      }
    },
    [nativeDesktop, showToast]
  );

  const toggleAndroidCapability = useCallback(
    (id: AndroidSyncCapabilityId) => {
      setAndroidBridge((prev) => {
        const nextEnabled = !prev.capabilities[id];
        if (nativeDesktop) {
          void nativeBridgeToggleCapability(id, nextEnabled);
        }
        return {
          ...prev,
          capabilities: {
            ...prev.capabilities,
            [id]: nextEnabled,
          },
        };
      });
    },
    [nativeDesktop]
  );

  const revokeAndroidDevice = useCallback(
    (deviceId: string) => {
      const removed = androidBridge.pairedDevices.find((d) => d.id === deviceId);
      if (nativeDesktop) {
        void nativeBridgeRevokeDevice(deviceId);
      }
      setAndroidBridge((prev) => ({
        ...prev,
        pairedDevices: prev.pairedDevices.filter((d) => d.id !== deviceId),
      }));
      if (removed) {
        if (nativeDesktop) {
          void nativeAuditRecord('android', removed.name, 'device_revoked', 'ok');
        } else {
          appendConnectionAudit('android', removed.name, 'device_revoked', 'ok');
        }
        showToast(
          translate(languageRef.current, 'toast.androidDeviceRevoked', { name: removed.name })
        );
      }
    },
    [androidBridge.pairedDevices, appendConnectionAudit, nativeDesktop, showToast]
  );

  const changeMcpConfig = useCallback(
    (patch: Partial<McpServerConfig>) => {
      const prevEnabled = mcpConfig.enabled;
      setMcpConfig((prev) => ({ ...prev, ...patch }));
      if (nativeDesktop) {
        void nativeMcpUpdateConfig(patch).then((res) => {
          if (res.ok) {
            setMcpConfig((prev) => ({
              ...prev,
              ...res.data.config,
              permissions: {
                ...prev.permissions,
                ...(res.data.config.permissions ?? {}),
              },
              connectedClients: {
                ...prev.connectedClients,
                ...(res.data.config.connectedClients ?? {}),
              },
            }));
            if (patch.enabled !== undefined && patch.enabled !== prevEnabled) {
              const action = patch.enabled ? 'mcp_server_enabled' : 'mcp_server_disabled';
              void nativeAuditRecord('mcp', 'luixiang-mcp', action, 'ok');
            }
          } else {
            setMcpConfig((prev) => ({ ...prev, enabled: prevEnabled }));
            showToast(
              translate(languageRef.current, 'toast.mcpErrPrefix', {
                code: res.error.code,
                msg: formatLocalizedNativeError(
                  languageRef.current,
                  res.error.code,
                  res.error.message
                ),
              })
            );
          }
        });
      } else if (patch.enabled !== undefined && patch.enabled !== prevEnabled) {
        const action = patch.enabled ? 'mcp_server_enabled' : 'mcp_server_disabled';
        appendConnectionAudit('mcp', 'luixiang-mcp', action, 'ok');
      }
    },
    [appendConnectionAudit, mcpConfig.enabled, nativeDesktop, showToast]
  );

  const toggleMcpPermission = useCallback(
    (id: McpPermissionId) => {
      const result = toggleMcpPermissionWithDependencies(mcpConfig.permissions, id);
      if (result.changed) {
        setMcpConfig((prev) => ({
          ...prev,
          permissions: result.next,
        }));
        const action = `perm:${id}:${result.next[id] ? 'on' : 'off'}`;
        if (nativeDesktop) {
          void nativeMcpTogglePermission(id).then((res) => {
            if (res.ok) {
              setMcpConfig((prev) => ({
                ...prev,
                permissions: {
                  ...prev.permissions,
                  ...res.data.permissions,
                },
              }));
            } else {
              showToast(
                translate(languageRef.current, 'toast.mcpErrPrefix', {
                  code: res.error.code,
                  msg: formatLocalizedNativeError(
                    languageRef.current,
                    res.error.code,
                    res.error.message
                  ),
                })
              );
            }
          });
          void nativeAuditRecord('mcp', 'luixiang-mcp', action, 'ok');
        } else {
          appendConnectionAudit('mcp', 'luixiang-mcp', action, 'ok');
        }
      }
      return {
        blockedReason: result.blockedReason,
        autoDisabled: result.autoDisabled,
      };
    },
    [appendConnectionAudit, mcpConfig.permissions, nativeDesktop, showToast]
  );

  const applyMcpPreset = useCallback(
    (presetId: McpPermissionPresetId) => {
      const nextPermissions = applyMcpPermissionPreset(presetId);
      setMcpConfig((prev) => ({
        ...prev,
        permissions: nextPermissions,
      }));
      const outcome = presetId === 'revoke_all' ? 'denied' : 'ok';
      if (nativeDesktop) {
        void nativeMcpApplyPreset(presetId).then((res) => {
          if (res.ok) {
            setMcpConfig((prev) => ({
              ...prev,
              permissions: {
                ...prev.permissions,
                ...res.data.permissions,
              },
            }));
          } else {
            showToast(
              translate(languageRef.current, 'toast.mcpErrPrefix', {
                code: res.error.code,
                msg: formatLocalizedNativeError(
                  languageRef.current,
                  res.error.code,
                  res.error.message
                ),
              })
            );
          }
        });
        void nativeAuditRecord('mcp', 'luixiang-mcp', `preset:${presetId}`, outcome);
      } else {
        appendConnectionAudit('mcp', 'luixiang-mcp', `preset:${presetId}`, outcome);
      }
      const presetKey =
        presetId === 'read_only'
          ? 'toast.mcpPresetReadOnly'
          : presetId === 'productivity'
            ? 'toast.mcpPresetProductivity'
            : 'settings.connections.mcp.presetRevokedToast';
      showToast(translate(languageRef.current, presetKey));
    },
    [appendConnectionAudit, nativeDesktop, showToast]
  );

  const toggleMcpClientConnected = useCallback(
    (clientId: McpClientId) => {
      if (nativeDesktop) {
        if (mcpConnectInFlightRef.current.has(clientId)) return;
        mcpConnectInFlightRef.current.add(clientId);
        const nextVal = !mcpConfig.connectedClients[clientId];
        void nativeMcpConnectClient(clientId, nextVal)
          .then((res) => {
            if (res.ok) {
              setMcpConfig((prev) => ({
                ...prev,
                connectedClients: {
                  ...prev.connectedClients,
                  [clientId]: res.data.connected,
                },
              }));
              const action = res.data.connected
                ? 'client_connect_injected'
                : 'client_disconnected';
              void nativeAuditRecord('mcp', clientId, action, 'ok');
              const lang = languageRef.current;
              showToast(
                res.data.connected
                  ? res.data.backupPath
                    ? translate(lang, 'toast.mcpConnectedBak', {
                        path: res.data.configPath,
                        bak: res.data.backupPath,
                      })
                    : translate(lang, 'toast.mcpConnected', { path: res.data.configPath })
                  : res.data.backupPath
                    ? translate(lang, 'toast.mcpDisconnectedBak', {
                        path: res.data.configPath,
                        bak: res.data.backupPath,
                      })
                    : translate(lang, 'toast.mcpDisconnected', { path: res.data.configPath })
              );
            } else {
              void nativeAuditRecord('mcp', clientId, 'client_connect_failed', 'blocked');
              showToast(
                translate(languageRef.current, 'toast.mcpErrPrefix', {
                  code: res.error.code,
                  msg: formatLocalizedNativeError(
                    languageRef.current,
                    res.error.code,
                    res.error.message
                  ),
                })
              );
            }
          })
          .finally(() => {
            mcpConnectInFlightRef.current.delete(clientId);
          });
        return;
      }
      setMcpConfig((prev) => {
        const nextVal = !prev.connectedClients[clientId];
        const action = nextVal ? 'client_connect_injected' : 'client_disconnected';
        appendConnectionAudit('mcp', clientId, action, 'ok');
        showToast(
          translate(
            languageRef.current,
            nextVal ? 'toast.mcpProtoClientReady' : 'toast.mcpProtoClientRemoved',
            { client: clientId }
          )
        );
        return {
          ...prev,
          connectedClients: {
            ...prev.connectedClients,
            [clientId]: nextVal,
          },
        };
      });
    },
    [appendConnectionAudit, mcpConfig.connectedClients, nativeDesktop, showToast]
  );

  const recordAndroidAudit = useCallback(
    (action: string, outcome: AuditOutcome, client: string) => {
      if (nativeDesktop) {
        void nativeAuditRecord('android', client, action, outcome);
      } else {
        appendConnectionAudit('android', client, action, outcome);
      }
    },
    [appendConnectionAudit, nativeDesktop]
  );

  const clearConnectionAudit = useCallback(() => {
    setConnectionAudit([]);
    if (nativeDesktop) {
      void nativeAuditClear();
    }
    showToast(translate(languageRef.current, 'toast.mcpAuditCleared'));
  }, [nativeDesktop, showToast]);

  const respondAgentPrompt = useCallback(
    (
      decision: 'allow' | 'always_allow' | 'deny' | 'choice' | 'lock_session',
      choiceLabel?: string
    ) => {
      if (!activeAgentPrompt) return;
      if (nativeDesktop) {
        const promptSnapshot = activeAgentPrompt;
        void nativeAgentResolvePrompt(
          promptSnapshot.requestId,
          decision,
          choiceLabel
        ).then((res) => {
          const lang = languageRef.current;
          if (res.ok) {
            setActiveAgentPrompt((cur) =>
              cur?.requestId === promptSnapshot.requestId ? null : cur
            );
            setIsPinned(false);
            setView((cur) => (cur === 'agents' ? lastModuleRef.current : cur));
            const r = res.data.resolution;
            if (r === 'choice_selected') {
              showToast(
                translate(lang, 'toast.agentApprovedChoice', {
                  client: promptSnapshot.clientName,
                  choice: choiceLabel ?? promptSnapshot.choices?.[0] ?? '',
                })
              );
            } else if (r === 'always_allowed') {
              showToast(
                translate(lang, 'toast.agentApprovedAlways', {
                  client: promptSnapshot.clientName,
                })
              );
            } else if (r === 'allowed') {
              showToast(
                translate(lang, 'toast.agentApprovedOnce', {
                  client: promptSnapshot.clientName,
                })
              );
            } else if (r === 'locked_out') {
              showToast(translate(lang, 'toast.agentSessionLocked'));
            } else {
              showToast(
                translate(lang, 'toast.agentDenied', {
                  client: promptSnapshot.clientName,
                })
              );
            }
          } else {
            if (
              res.error.code === 'APPROVAL_NOT_FOUND' ||
              res.error.code === 'APPROVAL_EXPIRED' ||
              res.error.code === 'APPROVAL_LOCKED_OUT'
            ) {
              setActiveAgentPrompt((cur) =>
                cur?.requestId === promptSnapshot.requestId ? null : cur
              );
              setIsPinned(false);
              setView((cur) => (cur === 'agents' ? lastModuleRef.current : cur));
            }
            showToast(
              translate(lang, 'toast.approvalErrPrefix', {
                code: res.error.code,
                msg: formatLocalizedNativeError(lang, res.error.code, res.error.message),
              })
            );
          }
        });
        return;
      }
      const resolved = resolveAgentPrompt(
        activeAgentPrompt,
        decision,
        choiceLabel
      );
      const outcome: AuditOutcome =
        resolved.resolution === 'allowed' ||
        resolved.resolution === 'always_allowed' ||
        resolved.resolution === 'choice_selected'
          ? 'ok'
          : resolved.resolution === 'locked_out'
            ? 'blocked'
            : 'denied';
      const actionLabel =
        resolved.resolution === 'choice_selected'
          ? `choice:${resolved.selectedChoice ?? 'option'}`
          : resolved.resolution === 'always_allowed'
            ? 'permission:always_allow'
            : resolved.resolution === 'allowed'
              ? 'permission:allow'
              : resolved.resolution === 'locked_out'
                ? 'session_lock_auto_deny'
                : 'permission:deny';
      appendConnectionAudit('mcp', resolved.clientName, actionLabel, outcome);
      if (resolved.mirroredToAndroid) {
        appendConnectionAudit(
          'android',
          'DeskDeck Mirror',
          `sync:${actionLabel}`,
          outcome
        );
      }
      setActiveAgentPrompt(null);
      setIsPinned(false);
      setView(lastModule);
      const lang = languageRef.current;
      if (resolved.resolution === 'choice_selected') {
        showToast(
          translate(lang, 'toast.agentApprovedChoice', {
            client: resolved.clientName,
            choice: resolved.selectedChoice ?? '',
          })
        );
      } else if (resolved.resolution === 'always_allowed') {
        showToast(translate(lang, 'toast.agentApprovedAlways', { client: resolved.clientName }));
      } else if (resolved.resolution === 'allowed') {
        showToast(translate(lang, 'toast.agentApprovedOnce', { client: resolved.clientName }));
      } else if (resolved.resolution === 'locked_out') {
        showToast(translate(lang, 'toast.agentSessionLocked'));
      } else {
        showToast(translate(lang, 'toast.agentDenied', { client: resolved.clientName }));
      }
    },
    [
      activeAgentPrompt,
      appendConnectionAudit,
      lastModule,
      lastModuleRef,
      nativeDesktop,
      setIsPinned,
      setView,
      showToast,
    ]
  );

  const resetConnectionsSecurity = useCallback(() => {
    setFaceIdHelloEnabled(false);
    setFaceIdHelloConfig(INITIAL_FACE_ID_HELLO_CONFIG);
    setVaultRequireWindowsHello(true);
    setHelloUnlocked(false);
  }, []);

  return {
    faceIdHelloEnabled,
    faceIdHelloConfig,
    vaultRequireWindowsHello,
    helloCapability,
    helloUnlocked,
    setHelloUnlocked,
    helloVerifying,
    isClipboardLockedByHello,
    isHelloClipboardGuardActive,
    runWindowsHelloVerification,
    androidBridge,
    mcpConfig,
    connectionAudit,
    activeAgentPrompt,
    hydrateConnectionsFromSettings,
    toggleFaceIdHelloEnabled,
    changeFaceIdHelloConfig,
    toggleVaultRequireWindowsHello,
    testWindowsHello,
    lockWindowsHello,
    changeAndroidBridge,
    toggleAndroidCapability,
    revokeAndroidDevice,
    changeMcpConfig,
    toggleMcpPermission,
    applyMcpPreset,
    toggleMcpClientConnected,
    recordAndroidAudit,
    clearConnectionAudit,
    respondAgentPrompt,
    resetConnectionsSecurity,
  };
}
