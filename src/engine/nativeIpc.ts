/**
 * Agnostic Native Desktop IPC Adapter (`docs/IPC_CONTRACTS.md`)
 *
 * Bridges the React frontend (`src/`) to the native Windows Tauri v2 / Win32 host
 * via `@tauri-apps/api` (`withGlobalTauri: false`) with clean browser fallback.
 *
 * Zero-Secrets invariant: never accepts or returns raw API keys or Bearer tokens.
 */

import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import {
  MCP_APPROVAL_TIMEOUT_SEC,
  type AgentPromptKind,
  type AgentPromptRequest,
  type AgentPromptResolution,
  type AndroidBridgeConfig,
  type AndroidSyncCapabilityId,
  type AndroidTransportMode,
  type AuditChannel,
  type AuditOutcome,
  type ConnectionAuditEntry,
  type McpClientId,
  type McpPermissionId,
  type McpPermissionPresetId,
  type McpServerConfig,
  type PairedAndroidDevice,
  type QrPairingSession,
} from './connections';
import type {
  AiAgentMode,
  AskAiModelProfile,
  AudioInputDspConfig,
  FaceIdHelloConfig,
} from '../config/types';
import type { NotchQuickActionId } from './shortcuts';

export interface IpcError {
  code: string;
  message: string;
  recoverable: boolean;
}

export type IpcEnvelope<T> =
  | { ok: true; data: T }
  | { ok: false; error: IpcError };

export type NativeHitRole = 'top' | 'dock' | 'side' | 'overlay';

export interface NativeHitRect {
  x: number;
  y: number;
  width: number;
  height: number;
  role?: NativeHitRole;
}

export interface NativeHoverEvent {
  hovered: boolean;
}

export interface NativeMonitorInfo {
  index: number;
  id: string;
  name: string;
  left: number;
  top: number;
  width: number;
  height: number;
  isPrimary: boolean;
  scaleFactor: number;
}

export interface MonitorChangedEvent {
  displayIndex: number;
  activeMonitor: NativeMonitorInfo;
  monitors: NativeMonitorInfo[];
}

export interface VaultStatusResponse {
  target: string;
  state: 'linked' | 'pending' | 'revoked';
  storage: string;
  helloProtected: boolean;
  updatedAtIso: string | null;
}

export interface VaultPromptStoreResponse {
  state: 'linked';
  updatedAtIso: string;
}

export interface VaultVerifyGeminiResponse {
  reachable: boolean;
  latencyMs: number;
  model: string;
  message: string;
}

export interface VaultRevokeResponse {
  state: 'revoked';
}

export interface HelloAvailabilityResponse {
  available: boolean;
  status: string;
  message: string;
}

export interface HelloVerifyResponse {
  verified: boolean;
  message: string;
}

export interface NativeCursorPos {
  x: number;
  y: number;
}

export interface NativeActionRingConfig {
  ringCount: number;
  holdToRun: boolean;
  openUnderPointer: boolean;
  ring2Actions: string[];
  ring3Actions: string[];
}

export interface NativePersistedSettings {
  schemaVersion: number;
  language?: 'en' | 'es' | null;
  shell: {
    style: 'notch' | 'island';
    theme: 'oled' | 'liquid_glass';
    scaleTier: number;
    sideNotchEdge: 'left' | 'right';
    sideNotchEnabled?: boolean;
    sideDictationScale: number;
    highFrequencyMode: boolean;
    musicBeatSync: boolean;
    brightnessTargetIds?: string[] | null;
    hiddenCarouselModules?: string[];
    displayIndex?: number;
    autoOpenOnAlert?: boolean;
  };
  shortcuts: Record<NotchQuickActionId, string>;
  vaultPolicy: {
    requireWindowsHello: boolean;
    askAiProfile: AskAiModelProfile;
  };
  androidBridge: Partial<AndroidBridgeConfig>;
  mcpServer: Partial<McpServerConfig>;
  ringConfig?: NativeActionRingConfig;
  audioInputDsp?: AudioInputDspConfig;
  faceIdHelloConfig?: FaceIdHelloConfig;
}

interface NativeWindowShape {
  __TAURI_INTERNALS__?: {
    invoke?: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
  };
}

function getNativeWindow(): NativeWindowShape | null {
  if (typeof window === 'undefined') return null;
  return window as unknown as NativeWindowShape;
}

/**
 * Returns true strictly when running inside the native Windows Tauri desktop container
 * (or a unit test harness mocking `window.__TAURI_INTERNALS__.invoke`).
 * Returns false in normal browser / `npm run dev` / Node test environments.
 */
export function isNativeDesktop(): boolean {
  if (isTauri()) return true;
  const win = getNativeWindow();
  return Boolean(win?.__TAURI_INTERNALS__?.invoke);
}

export async function invokeNative<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<IpcEnvelope<T>> {
  if (!isNativeDesktop()) {
    return {
      ok: false,
      error: {
        code: 'NATIVE_HOST_UNAVAILABLE',
        message: 'Ejecutando en modo navegador web sin contenedor nativo Windows.',
        recoverable: true,
      },
    };
  }

  try {
    const res = await invoke<IpcEnvelope<T>>(command, args);
    if (res && typeof res === 'object' && 'ok' in res) {
      return res;
    }
    return { ok: true, data: res as unknown as T };
  } catch (err) {
    return {
      ok: false,
      error: {
        code: 'IPC_INVOKE_ERROR',
        message: err instanceof Error ? err.message : String(err),
        recoverable: true,
      },
    };
  }
}

export async function listenNativeEvent<T>(
  eventName: string,
  handler: (payload: T) => void
): Promise<() => void> {
  if (!isNativeDesktop()) {
    return () => {};
  }
  try {
    return await listen<T>(eventName, (evt) => handler(evt.payload));
  } catch {
    return () => {};
  }
}

// ============================================================================
// Typed IPC helpers
// ============================================================================

export function nativeVaultStatus(target: 'luixiang/gemini_api' | 'luixiang/deskdeck_bridge_token') {
  return invokeNative<VaultStatusResponse>('vault_status', { target });
}

export function nativeVaultPromptStore(
  target: 'luixiang/gemini_api' | 'luixiang/deskdeck_bridge_token'
) {
  return invokeNative<VaultPromptStoreResponse>('vault_prompt_store', {
    target,
  });
}

export function nativeVaultVerifyGemini(target: 'luixiang/gemini_api', model: string) {
  return invokeNative<VaultVerifyGeminiResponse>('vault_verify_gemini', { target, model });
}

export function nativeVaultRevoke(
  target: 'luixiang/gemini_api' | 'luixiang/deskdeck_bridge_token'
) {
  return invokeNative<VaultRevokeResponse>('vault_revoke', { target });
}

export function nativeHelloAvailability() {
  return invokeNative<HelloAvailabilityResponse>('vault_hello_availability');
}

export function nativeHelloVerify(reason: string) {
  return invokeNative<HelloVerifyResponse>('vault_hello_verify', { reason });
}

export function nativeGetSettings() {
  return invokeNative<NativePersistedSettings>('notch_get_settings');
}

export function nativePatchSettings(patch: Record<string, unknown>) {
  return invokeNative<{ saved: boolean }>('notch_patch_settings', { patch });
}

export function nativeSyncHotkeys(shortcuts: Record<NotchQuickActionId, string>) {
  return invokeNative<{ registered: string[]; failed: string[] }>('notch_sync_hotkeys', {
    shortcuts,
  });
}

export interface PairedAndroidDeviceRecord {
  id: string;
  name: string;
  model: string;
  transport: 'usb_adb' | 'wifi_wss' | 'bluetooth_rfcomm';
  protocolVersion: '1.1' | '1.2';
  lastSeenIso: string;
  fingerprintPrefix?: string | null;
}

export interface BluetoothAdapterStatusResponse {
  available: boolean;
  adapterName?: string | null;
  address?: string | null;
  serviceUuid: string;
  rfcommChannel?: number | null;
}

export interface BridgeStateResponse {
  config: {
    enabled: boolean;
    autoStartWithNotch: boolean;
    transport: 'usb_adb' | 'wifi_wss' | 'bluetooth_rfcomm';
    port: number;
    lanHostHint?: string;
    requireNotchConfirmForPowerAndKill: boolean;
    capabilities: Record<string, boolean>;
    pairedDevices: PairedAndroidDeviceRecord[];
  };
  listening: boolean;
  activeClients: number;
  qrSession?: QrPairingSession | null;
  bluetooth?: BluetoothAdapterStatusResponse | null;
  error?: string | null;
}

export interface BridgeFirewallStatusResponse {
  rulePresent: boolean;
  profilePrivateOnly: boolean;
  commandPreview: string;
}

export interface BridgeStatusChangedEvent {
  listening: boolean;
  transport: 'usb_adb' | 'wifi_wss' | 'bluetooth_rfcomm';
  activeClients: number;
  port: number;
  error?: string | null;
}

export interface BridgeDevicePairedEvent {
  device: PairedAndroidDeviceRecord;
}

export interface BridgeDevicePresenceEvent {
  deviceId: string;
  connected: boolean;
  batteryPercent?: number;
  isCharging?: boolean;
}

export interface BridgeNotchControlEvent {
  action: 'open_view' | 'collapse' | 'toggle_shell_style' | 'start_dictation' | 'toggle_clipboard';
  viewId?: string | null;
}

export interface BridgeShelfPushEvent {
  itemId?: string;
  kind: string;
  title: string;
  content: string;
  addedAtMs?: number;
}

export interface BridgeNoteUpsertEvent {
  noteId: string;
  title: string;
  body: string;
  pinned: boolean;
  updatedAtMs?: number;
}

export interface BridgeNoteDeletedEvent {
  noteId: string;
}

export interface BridgeStayAwakeEvent {
  enabled: boolean;
  durationMinutes?: number;
  remainingSeconds?: number;
}

export interface BridgePomodoroControlEvent {
  command: string;
  durationMinutes?: number | null;
}

export interface BridgeAudioOutputSelectedEvent {
  outputDevice: string;
}

export interface BridgeMacroActionEvent {
  id: string;
  label: string;
  actionType: string;
  payload?: string;
}

export interface BridgeObsToggledEvent {
  onAir: boolean;
}

export interface BridgeRuleToggledEvent {
  ruleId: string;
  active: boolean;
}

export interface BridgePowerProfileSetEvent {
  profile: 'gaming' | 'silent' | 'performance' | string;
}

export interface McpRingPresetTriggeredEvent {
  presetId: string;
  label?: string | null;
}

export interface NotchSettingsWindowOpenedEvent {
  initialTab?: string | null;
}

export interface AgentPromptResolvedEvent {
  requestId: string;
  resolution: string;
  choiceLabel?: string | null;
  resolvedBy: 'notch' | 'android' | 'system';
}

export interface NativePendingApproval {
  requestId: string;
  channel: 'mcp' | 'android' | 'local_notch' | string;
  clientName: string;
  signerVerified: boolean;
  isScriptRunner: boolean;
  kind: AgentPromptKind | string;
  summary: string;
  choices: string[];
  selectedChoice?: string | null;
  remainingSecs: number;
  mirroredToAndroid: boolean;
  state: AgentPromptResolution | string;
  clientExecutable?: string;
  signerLabel?: string;
  title?: string;
  commandPreview?: string | null;
  timeoutSecs?: number;
}

export interface NativeStoredAuditEntry {
  id: string;
  timestampUtcMs: number;
  channel: AuditChannel | string;
  client: string;
  action: string;
  outcome: AuditOutcome | string;
  payloadStored: boolean;
}

export interface McpStateResponse {
  config: McpServerConfig;
  pipePath: string;
  visibleTools: string[];
}

export interface McpConnectClientResponse {
  clientId: McpClientId | string;
  connected: boolean;
  configPath: string;
  backupPath: string | null;
  cliCommandPreview?: string;
}

export interface AgentPromptOpenedEvent {
  prompt: NativePendingApproval;
}

export interface AgentPromptTickEvent {
  requestId: string;
  remainingSec: number;
}

export interface AuditEntryAppendedEvent {
  entry: NativeStoredAuditEntry;
}

export interface McpTodoCreatedEvent {
  todo: {
    todoId: string;
    text: string;
    done: boolean;
    createdAtMs: number;
  };
}

export interface McpShelfItemDto {
  itemId: string;
  kind: 'file' | 'link' | 'text' | string;
  title: string;
  refValue: string;
  addedAtMs: number;
}

export type McpShelfUpdatedEvent =
  | { action: 'add'; item: McpShelfItemDto }
  | { action: 'delete'; itemId: string }
  | { action: 'clear'; deletedCount: number };

export interface McpItemsDeletedEvent {
  kind: 'todo' | 'note' | 'shelf' | string;
  id: string;
  deleted: boolean;
}

export interface McpNotchNotifyEvent {
  id?: string;
  source?: string;
  title: string;
  message: string;
  level: 'info' | 'success' | 'warning' | 'error' | string;
  copyText?: string | null;
  openTarget?: string | null;
  createdAtMs?: number;
}

export interface StoredNotificationDto {
  id: string;
  source: string;
  title: string;
  message: string;
  level: 'info' | 'success' | 'warning' | 'error' | string;
  copyText?: string | null;
  openTarget?: string | null;
  createdAtMs: number;
}

export interface OpenTargetResponseDto {
  opened: boolean;
  kind: 'url' | 'file' | 'directory' | string;
  target: string;
}

export interface StoredHydrationBucketDto {
  h: string;
  ml: number;
}

export interface StoredHydrationDayDto {
  dateKey: string;
  totalMl: number;
  goalMl: number;
  hourly: StoredHydrationBucketDto[];
  updatedAt: string;
}

export interface McpWaterLoggedEvent {
  amountMl: number;
  totalMl: number;
  reset: boolean;
  day?: StoredHydrationDayDto | null;
}

export interface McpNotchStatusBannerEvent {
  text: string;
  badge?: string | null;
  durationSec: number;
}

export interface McpSettingsPatchedEvent {
  shell?: Partial<NativePersistedSettings['shell']>;
  askAiProfile?: 'fast' | 'balanced';
}

export interface McpPluginToggledEvent {
  pluginId: string;
  enabled: boolean;
}

const VALID_AGENT_RESOLUTIONS = new Set<AgentPromptResolution>([
  'pending',
  'allowed',
  'always_allowed',
  'denied',
  'choice_selected',
  'expired',
  'locked_out',
]);

export function mapNativePendingApproval(raw: NativePendingApproval): AgentPromptRequest {
  const kind: AgentPromptKind = raw.kind === 'choice' ? 'choice' : 'permission';
  const resolution: AgentPromptResolution = VALID_AGENT_RESOLUTIONS.has(
    raw.state as AgentPromptResolution
  )
    ? (raw.state as AgentPromptResolution)
    : 'pending';
  const timeoutSec =
    typeof raw.timeoutSecs === 'number' && Number.isFinite(raw.timeoutSecs) && raw.timeoutSecs > 0
      ? raw.timeoutSecs
      : MCP_APPROVAL_TIMEOUT_SEC;
  const remainingSec =
    typeof raw.remainingSecs === 'number' && Number.isFinite(raw.remainingSecs)
      ? Math.max(0, raw.remainingSecs)
      : 0;
  const signerLabel =
    raw.signerLabel && raw.signerLabel.trim().length > 0
      ? raw.signerLabel
      : raw.isScriptRunner
        ? 'Script runner (concede acceso a cualquier script ejecutado)'
        : raw.signerVerified
          ? 'Firma Authenticode verificada'
          : 'Cliente local sin firma Authenticode';

  const mapped: AgentPromptRequest = {
    requestId: raw.requestId,
    source: raw.requestId.startsWith('hook-') ? 'agent_hook' : 'mcp_tool',
    kind,
    clientName: raw.clientName,
    clientExecutable: raw.clientExecutable ?? '',
    signerLabel,
    isScriptRunner: Boolean(raw.isScriptRunner),
    title:
      raw.title && raw.title.trim().length > 0
        ? raw.title
        : kind === 'choice'
          ? 'Decisión de agente'
          : 'Solicitud de permiso',
    detail: raw.summary,
    timeoutSec,
    remainingSec,
    mirroredToAndroid: Boolean(raw.mirroredToAndroid),
    resolution,
  };

  if (raw.commandPreview && raw.commandPreview.length > 0) {
    mapped.commandPreview = raw.commandPreview;
  }
  if (Array.isArray(raw.choices) && raw.choices.length > 0) {
    mapped.choices = raw.choices;
  }
  if (raw.selectedChoice && raw.selectedChoice.length > 0) {
    mapped.selectedChoice = raw.selectedChoice;
  }

  return mapped;
}

export function mapNativeAuditEntry(
  raw: NativeStoredAuditEntry,
  locale: 'es-ES' | 'en-US' = 'es-ES'
): ConnectionAuditEntry {
  const date = new Date(
    typeof raw.timestampUtcMs === 'number' && Number.isFinite(raw.timestampUtcMs)
      ? raw.timestampUtcMs
      : Date.now()
  );
  const timestamp = date.toLocaleTimeString(locale, {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hour12: false,
  });
  const channel: AuditChannel = raw.channel === 'android' ? 'android' : 'mcp';
  const outcome: AuditOutcome =
    raw.outcome === 'ok' ||
    raw.outcome === 'denied' ||
    raw.outcome === 'expired' ||
    raw.outcome === 'blocked'
      ? raw.outcome
      : 'blocked';

  return {
    id: raw.id,
    timestamp,
    channel,
    client: raw.client,
    action: raw.action,
    outcome,
    payloadStored: false,
  };
}

export function mapNativePairedDevice(record: PairedAndroidDeviceRecord): PairedAndroidDevice {
  const transport: AndroidTransportMode =
    record.transport === 'wifi_wss'
      ? 'wifi_wss'
      : record.transport === 'bluetooth_rfcomm'
        ? 'bluetooth_rfcomm'
        : 'usb_adb';
  const defaultFp = transport === 'bluetooth_rfcomm' ? 'BT-RFCOMM' : 'USB-ADB';
  return {
    id: record.id,
    name: record.name,
    model: record.model,
    transport,
    fingerprintShort: record.fingerprintPrefix ?? defaultFp,
    protocolVersion: record.protocolVersion === '1.1' ? '1.1' : '1.2',
    lastSeenLabel: 'Conectado',
    connected: true,
  };
}

export function nativeBridgeGetState() {
  return invokeNative<BridgeStateResponse>('bridge_get_state');
}

export function nativeBridgeUpdateConfig(patch: Partial<AndroidBridgeConfig>) {
  return invokeNative<BridgeStateResponse>('bridge_update_config', { patch });
}

export function nativeBridgeToggleCapability(
  capabilityId: AndroidSyncCapabilityId,
  enabled: boolean
) {
  return invokeNative<Record<string, boolean>>('bridge_toggle_capability', {
    capabilityId,
    enabled,
  });
}

export function nativeBridgeRevokeDevice(deviceId: string) {
  return invokeNative<AndroidBridgeConfig>('bridge_revoke_device', { deviceId });
}

export function nativeBridgeRotateQr() {
  return invokeNative<QrPairingSession>('bridge_rotate_qr');
}

export function nativeBridgeFirewallStatus(port?: number) {
  return invokeNative<BridgeFirewallStatusResponse>('bridge_firewall_status', {
    port: port ?? null,
  });
}

export function nativeMcpGetState() {
  return invokeNative<McpStateResponse>('mcp_get_state');
}

export function nativeMcpUpdateConfig(patch: Partial<McpServerConfig>) {
  return invokeNative<McpStateResponse>('mcp_update_config', { patch });
}

export function nativeMcpConnectClient(clientId: McpClientId, connect: boolean) {
  return invokeNative<McpConnectClientResponse>('mcp_connect_client', { clientId, connect });
}

export interface McpTogglePermissionResponse {
  permissions: Record<McpPermissionId, boolean>;
  visibleTools: string[];
  blockedReason: string | null;
  autoDisabled: McpPermissionId[];
}

export function nativeMcpTogglePermission(permissionId: McpPermissionId) {
  return invokeNative<McpTogglePermissionResponse>('mcp_toggle_permission', { permissionId });
}

export function nativeMcpApplyPreset(presetId: McpPermissionPresetId) {
  return invokeNative<McpTogglePermissionResponse>('mcp_apply_preset', { presetId });
}

export function nativeAgentGetPending() {
  return invokeNative<{ prompt: NativePendingApproval | null }>('agent_get_pending');
}

export function nativeAgentResolvePrompt(
  requestId: string,
  decision: 'allow' | 'always_allow' | 'deny' | 'choice' | 'lock_session',
  choiceLabel?: string
) {
  return invokeNative<{ requestId: string; resolution: string }>('agent_resolve_prompt', {
    requestId,
    decision,
    choiceLabel: choiceLabel ?? null,
  });
}

export function nativeAuditList(
  channel: AuditChannel | 'all' = 'all',
  outcome: AuditOutcome | 'all' = 'all',
  limit = 200
) {
  return invokeNative<{ entries: NativeStoredAuditEntry[] }>('audit_list', {
    channel,
    outcome,
    limit,
  });
}

export function nativeAuditRecord(
  channel: AuditChannel,
  client: string,
  action: string,
  outcome: AuditOutcome
) {
  return invokeNative<NativeStoredAuditEntry>('audit_record', {
    channel,
    client,
    action,
    outcome,
  });
}

export function nativeAuditClear() {
  return invokeNative<{ cleared: boolean }>('audit_clear');
}

export function extractTopNotchHitRects(rects: readonly NativeHitRect[]): NativeHitRect[] {
  return rects
    .filter((r) => (r.role ? r.role === 'top' || r.role === 'dock' : r.y <= 140))
    .map(({ x, y, width, height }) => ({ x, y, width, height }));
}

export function nativeSetHitRegions(
  rects: NativeHitRect[],
  fullCapture: boolean,
  topRects: NativeHitRect[] = extractTopNotchHitRects(rects)
) {
  const wireRects = rects.map(({ x, y, width, height }) => ({ x, y, width, height }));
  const wireTopRects = topRects.map(({ x, y, width, height }) => ({ x, y, width, height }));
  return invokeNative<{ saved: boolean }>('window_set_hit_regions', {
    payload: { rects: wireRects, topRects: wireTopRects, fullCapture },
  });
}

export function nativeSetWindowFocusable(focusable: boolean) {
  return invokeNative<{ saved: boolean }>('window_set_focusable', { focusable });
}

export function nativeGetCursorPosition() {
  return invokeNative<NativeCursorPos>('window_get_cursor_pos');
}

export function nativeSetCompactIdleStrip(compact: boolean) {
  return invokeNative<{ saved: boolean }>('window_set_compact_idle_strip', { compact });
}

export interface NativeDictationInjectResult {
  injected: boolean;
  method: 'unicode' | 'paste_restore' | 'clipboard_only';
  copiedToClipboard: boolean;
  targetLabel: string | null;
  reason: string;
}

export function nativeDictationInjectText(text: string, keepClipboardBackup: boolean) {
  return invokeNative<NativeDictationInjectResult>('dictation_inject_text', {
    text,
    keepClipboardBackup,
  });
}


export function nativeRevealMainWindow() {
  return invokeNative<{ saved: boolean }>('window_reveal_main');
}

export function nativeSetCursorGazeEnabled(enabled: boolean) {
  return invokeNative<{ saved: boolean }>('window_set_cursor_gaze_enabled', { enabled });
}

export function nativeListDisplayMonitors() {
  return invokeNative<NativeMonitorInfo[]>('window_list_monitors');
}

export function nativeSetDisplayMonitor(displayIndex: number) {
  return invokeNative<MonitorChangedEvent>('window_set_monitor', { displayIndex });
}

export function nativeOpenSettingsWindow(initialTab?: string, triggerCalibration?: boolean) {
  return invokeNative<{ saved: boolean }>('window_open_settings', {
    initialTab: initialTab ?? null,
    triggerCalibration: triggerCalibration ?? false,
  });
}

export function nativeCloseSettingsWindow() {
  return invokeNative<{ saved: boolean }>('window_close_settings');
}

export function nativeControlSettingsWindow(
  action: 'start_dragging' | 'minimize' | 'toggle_maximize' | 'close'
) {
  return invokeNative<{ saved: boolean }>('window_settings_control', { action });
}

export function nativeRelaySettingsEvent(
  target: 'main' | 'settings',
  eventName: string,
  payload: unknown
) {
  return invokeNative<{ saved: boolean }>('window_settings_relay', {
    target,
    eventName,
    payload,
  });
}

// ============================================================================
// Domain 6 — Live Windows Hardware (Telemetry, Stay Awake, WASAPI, GSMTC, Clipboard)
// ============================================================================

export interface WindowsTelemetrySnapshot {
  cpuPercent: number;
  ramUsedGb: number;
  ramTotalGb: number;
  ramPercent: number;
}

export interface WasapiSessionDto {
  id: string;
  pid: number;
  name: string;
  channel: 'output' | 'input';
  volume: number;
  muted: boolean;
  accent: string;
  glyph: 'music' | 'call' | 'browser' | 'podcast' | 'mic';
}

export interface DisplayBrightnessDto {
  percent: number;
  supported: boolean;
  backend: 'wmi' | 'ddc_ci' | 'unsupported';
}

export interface BrightnessMonitorDto {
  id: string;
  name: string;
  deviceName: string;
  isPrimary: boolean;
  supported: boolean;
  backend: 'wmi' | 'ddc_ci' | 'unsupported';
  percent: number | null;
}

export interface LyricLineDto {
  timestampMs: number;
  text: string;
}

export interface GsmtcNowPlayingDto {
  active: boolean;
  title: string;
  artist: string;
  album: string;
  sourceApp?: string;
  isPlaying: boolean;
  positionSec: number;
  durationSec: number;
  artworkDataUrl?: string | null;
  artworkHash?: string | null;
  dominantColorHex?: string | null;
  volume?: number;
  isMuted?: boolean;
  lyrics?: LyricLineDto[];
  lyricsStatus?: 'idle' | 'loading' | 'synced' | 'plain' | 'unavailable';
  activeLyricIndex?: number | null;
}

export interface MediaPositionTickDto {
  positionSec: number;
  durationSec: number;
  activeLyricIndex?: number | null;
}

export interface StoredNoteDto {
  noteId: string;
  title: string;
  body: string;
  pinned: boolean;
  updatedAtMs: number;
}

export interface StoredShelfItemDto {
  itemId: string;
  kind: string;
  title: string;
  refValue: string;
  addedAtMs: number;
}

export interface ClipboardCapturedEvent {
  entryId: string;
  kind: 'text' | 'link' | 'color' | 'code';
  title: string;
  preview: string;
  sourceApp: string;
  capturedAtMs: number;
}

export interface StoredTodoDto {
  todoId: string;
  text: string;
  done: boolean;
  createdAtMs: number;
}

export interface AiTranscribeResponseDto {
  text: string;
  agentMode: string;
  durationSec: number;
  model: string;
}

export interface AiAskResponseDto {
  answer: string;
  model: string;
  profile: AskAiModelProfile;
  latencyMs: number;
}

export interface StoredClipboardEntryDto {
  entryId: string;
  kind: string;
  preview: string;
  pinned: boolean;
  capturedAtMs: number;
}

export interface WindowsWallpaperDto {
  path: string;
  exists: boolean;
  dataUrl: string | null;
}

export interface AutostartStatusDto {
  enabled: boolean;
  executablePath: string;
}

export function nativeGetTelemetry() {
  return invokeNative<WindowsTelemetrySnapshot>('hw_get_telemetry');
}

export function nativeSetStayAwake(enabled: boolean, durationMinutes?: number) {
  return invokeNative<boolean>('hw_set_stay_awake', {
    enabled,
    durationMinutes: durationMinutes ?? null,
  });
}

export function nativeListAudioSessions() {
  return invokeNative<WasapiSessionDto[]>('hw_list_audio_sessions');
}

export function nativeSetAudioSession(
  sessionId: string,
  options: { volume?: number; muted?: boolean }
) {
  return invokeNative<{ saved: boolean }>('hw_set_audio_session', {
    sessionId,
    volume: options.volume ?? null,
    muted: options.muted ?? null,
  });
}

export function nativeGetBrightness() {
  return invokeNative<DisplayBrightnessDto>('hw_get_brightness');
}

export function nativeListBrightnessMonitors(forceRefresh = false) {
  return invokeNative<BrightnessMonitorDto[]>('hw_list_brightness_monitors', {
    forceRefresh,
  });
}

export function nativeSetBrightness(percent: number, targetIds?: string[] | null) {
  return invokeNative<DisplayBrightnessDto>('hw_set_brightness', {
    percent: Math.max(0, Math.min(100, Math.round(percent))),
    targetIds: targetIds ?? null,
  });
}

export function nativeGetNowPlaying() {
  return invokeNative<GsmtcNowPlayingDto>('hw_get_now_playing');
}

export function nativeMediaCommand(
  command: 'toggle_play' | 'next' | 'previous' | 'seek',
  seekSeconds?: number
) {
  return invokeNative<boolean>('hw_media_command', {
    command,
    seekSeconds: seekSeconds ?? null,
  });
}

export function nativeListClipboard(limit = 40) {
  return invokeNative<StoredClipboardEntryDto[]>('hw_list_clipboard', { limit });
}

export function nativeClipboardSetPinned(entryId: string, pinned: boolean) {
  return invokeNative<{ saved: boolean }>('hw_clipboard_set_pinned', { entryId, pinned });
}

export function nativeClipboardDelete(entryId: string) {
  return invokeNative<{ saved: boolean }>('hw_clipboard_delete', { entryId });
}

export function nativeGetWindowsWallpaper() {
  return invokeNative<WindowsWallpaperDto>('hw_get_windows_wallpaper');
}

export function nativeSetWindowsWallpaper(dataUrl: string, name: string) {
  return invokeNative<WindowsWallpaperDto>('hw_set_windows_wallpaper', { dataUrl, name });
}

export function nativeGetAutostart() {
  return invokeNative<AutostartStatusDto>('hw_get_autostart');
}

export function nativeSetAutostart(enabled: boolean) {
  return invokeNative<AutostartStatusDto>('hw_set_autostart', { enabled });
}

export function nativeNotesList() {
  return invokeNative<StoredNoteDto[]>('notes_list');
}

export function nativeNotesUpsert(input: {
  noteId: string;
  title: string;
  body: string;
  pinned: boolean;
}) {
  return invokeNative<StoredNoteDto[]>('notes_upsert', input);
}

export function nativeNotesDelete(noteId: string) {
  return invokeNative<StoredNoteDto[]>('notes_delete', { noteId });
}

export function nativeShelfList() {
  return invokeNative<StoredShelfItemDto[]>('shelf_list');
}

export function nativeShelfUpsert(input: {
  itemId?: string;
  kind: string;
  title: string;
  refValue: string;
}) {
  return invokeNative<StoredShelfItemDto>('shelf_upsert', {
    itemId: input.itemId ?? null,
    kind: input.kind,
    title: input.title,
    refValue: input.refValue,
  });
}

export function nativeShelfDelete(itemId: string) {
  return invokeNative<{ saved: boolean }>('shelf_delete', { itemId });
}

export function nativeTodosList() {
  return invokeNative<StoredTodoDto[]>('todos_list');
}

export function nativeTodosUpsert(input: { todoId?: string; text: string; done: boolean }) {
  return invokeNative<StoredTodoDto>('todos_upsert', {
    todoId: input.todoId ?? null,
    text: input.text,
    done: input.done,
  });
}

export function nativeTodosDelete(todoId: string) {
  return invokeNative<{ saved: boolean }>('todos_delete', { todoId });
}

export function nativeWaterGetToday() {
  return invokeNative<StoredHydrationDayDto>('water_get_today');
}

export function nativeWaterAdd(input: { amountMl: number; hourSlot?: string; goalMl?: number }) {
  return invokeNative<StoredHydrationDayDto>('water_add', {
    amountMl: input.amountMl,
    hourSlot: input.hourSlot ?? null,
    goalMl: input.goalMl ?? null,
  });
}

export function nativeWaterReset(goalMl?: number) {
  return invokeNative<StoredHydrationDayDto>('water_reset', {
    goalMl: goalMl ?? null,
  });
}

export function nativeListNotifications(limit = 50) {
  return invokeNative<StoredNotificationDto[]>('notifications_list', { limit });
}

export function nativeDeleteNotification(id: string) {
  return invokeNative<{ saved: boolean }>('notifications_delete', { id });
}

export function nativeClearNotifications() {
  return invokeNative<{ saved: boolean }>('notifications_clear');
}

export function nativeOpenNotificationTarget(target: string) {
  return invokeNative<OpenTargetResponseDto>('notifications_open_target', { target });
}

export function notificationDotForLevel(level?: string): string {
  switch (level) {
    case 'success':
      return '#34D399';
    case 'warning':
      return '#F59E0B';
    case 'error':
      return '#F43F5E';
    default:
      return '#818CF8';
  }
}

export function shouldAutoOpenNotchOnAlert(params: {
  autoOpenOnAlert: boolean;
  isSilentFocusActive: boolean;
  currentView: string;
}): boolean {
  if (!params.autoOpenOnAlert) return false;
  if (params.isSilentFocusActive) return false;
  if (params.currentView.startsWith('dict_') || params.currentView === 'agents') {
    return false;
  }
  return true;
}

export function nativeAiTranscribeAudio(input: {
  base64Audio: string;
  mimeType: string;
  fileName?: string;
  agentMode: string;
  durationSec: number;
}) {
  return invokeNative<AiTranscribeResponseDto>('ai_transcribe_audio', {
    base64Audio: input.base64Audio,
    mimeType: input.mimeType,
    fileName: input.fileName ?? null,
    agentMode: input.agentMode,
    durationSec: Math.max(1, Math.round(input.durationSec)),
  });
}

export function nativeAiAsk(input: {
  prompt: string;
  agentMode: AiAgentMode;
  profile: AskAiModelProfile;
}) {
  return invokeNative<AiAskResponseDto>('ai_ask', {
    prompt: input.prompt,
    agentMode: input.agentMode,
    profile: input.profile,
  });
}

export function nativeSyncPomodoroState(input: {
  isRunning: boolean;
  remainingSeconds: number;
  totalSeconds: number;
  modeLabel: string;
}) {
  return invokeNative<{ saved: boolean }>('bridge_sync_pomodoro_state', input);
}

export function hasNowPlayingChanged(
  prev: GsmtcNowPlayingDto | null,
  next: GsmtcNowPlayingDto,
  options?: { ignorePositionWhenIdle?: boolean }
): boolean {
  if (!prev) return true;
  if (
    prev.active !== next.active ||
    prev.isPlaying !== next.isPlaying ||
    prev.title !== next.title ||
    prev.artist !== next.artist ||
    prev.album !== next.album ||
    prev.sourceApp !== next.sourceApp ||
    prev.durationSec !== next.durationSec ||
    prev.artworkHash !== next.artworkHash ||
    prev.dominantColorHex !== next.dominantColorHex ||
    prev.lyricsStatus !== next.lyricsStatus ||
    (prev.lyrics?.length ?? 0) !== (next.lyrics?.length ?? 0) ||
    prev.activeLyricIndex !== next.activeLyricIndex
  ) {
    return true;
  }
  if (options?.ignorePositionWhenIdle && (!next.active || !next.isPlaying)) {
    return false;
  }
  return prev.positionSec !== next.positionSec;
}

/**
 * Merges a lightweight `media:position` tick into the last hydrated `GsmtcNowPlayingDto`
 * snapshot without mutating artwork, lyrics, or metadata fields.
 */
export function applyMediaPositionTick(
  prev: GsmtcNowPlayingDto | null,
  tick: MediaPositionTickDto
): GsmtcNowPlayingDto | null {
  if (!prev || !prev.active) return prev;
  const nextActiveLyricIndex =
    tick.activeLyricIndex === undefined ? prev.activeLyricIndex : tick.activeLyricIndex;
  if (
    prev.positionSec === tick.positionSec &&
    prev.durationSec === tick.durationSec &&
    prev.activeLyricIndex === nextActiveLyricIndex
  ) {
    return prev;
  }
  return {
    ...prev,
    positionSec: tick.positionSec,
    durationSec: tick.durationSec,
    activeLyricIndex: nextActiveLyricIndex,
  };
}

/**
 * Pure helper to serialize and diff hit-region arrays so we only send IPC updates
 * when interactive bounding rects actually change.
 */
export function buildHitRegionSignature(rects: NativeHitRect[], fullCapture: boolean): string {
  if (fullCapture) return 'FULL';
  return rects
    .map((r) => {
      const coords = `${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.width)},${Math.round(r.height)}`;
      return r.role ? `${coords}:${r.role}` : coords;
    })
    .join('|');
}

/**
 * Collects logical viewport rects for all visible interactive Notch surfaces marked with
 * `data-notch-hit="true"`. Must only be called outside `rAF` (on layout/state transitions).
 */
export function collectInteractiveHitRects(root: Document | null = typeof document !== 'undefined' ? document : null): NativeHitRect[] {
  if (!root) return [];
  const elements = root.querySelectorAll<HTMLElement>('[data-notch-hit="true"]');
  const rects: NativeHitRect[] = [];
  elements.forEach((el) => {
    const r = el.getBoundingClientRect();
    if (r.width >= 4 && r.height >= 4) {
      const roleAttr = el.dataset.notchHitRole;
      const role: NativeHitRole | undefined =
        roleAttr === 'top' || roleAttr === 'dock' || roleAttr === 'side' || roleAttr === 'overlay'
          ? roleAttr
          : undefined;
      rects.push({
        x: Math.round(r.left),
        y: Math.round(r.top),
        width: Math.round(r.width),
        height: Math.round(r.height),
        ...(role ? { role } : {}),
      });
    }
  });
  return rects;
}
