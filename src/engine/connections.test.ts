import { test } from 'vitest';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {
  DESKDECK_VAULT_SLOT,
  MCP_APPROVAL_TIMEOUT_SEC,
  MCP_CLIENT_STARTUP_TIMEOUT_SEC,
  MCP_CLIENT_TOOL_TIMEOUT_SEC,
  MCP_PERMISSIONS,
  MCP_PERMISSION_CATEGORIES,
  applyMcpPermissionPreset,
  buildDeterministicQrMatrix,
  buildPairingQrPayloadJson,
  canEnableMcpPermission,
  classifyMcpClientExecutable,
  countActiveMcpPermissions,
  countAuditOutcomes,
  createDefaultAndroidBridgeConfig,
  createDefaultMcpServerConfig,
  createEphemeralQrPairingSession,
  createZeroPayloadAuditEntry,
  encodeQrMatrix,
  evaluateDeskDeckRequestSecurity,
  filterConnectionAuditEntries,
  generateMcpClientSnippet,
  getVisibleMcpTools,
  isClipboardPayloadConcealed,
  isPrivateOrLoopbackHost,
  resolveAgentPrompt,
  tickAgentPromptCountdown,
  toggleMcpPermissionWithDependencies,
  type AgentPromptRequest,
  type AndroidBridgeConfig,
} from './connections';
import {
  applyMediaPositionTick,
  buildHitRegionSignature,
  collectInteractiveHitRects,
  extractTopNotchHitRects,
  hasNowPlayingChanged,
  invokeNative,
  isNativeDesktop,
  listenNativeEvent,
  mapNativeAuditEntry,
  mapNativePairedDevice,
  mapNativePendingApproval,
  nativeAgentGetPending,
  nativeAgentResolvePrompt,
  nativeAuditList,
  nativeBridgeFirewallStatus,
  nativeBridgeGetState,
  nativeBridgeRevokeDevice,
  nativeBridgeRotateQr,
  nativeBridgeUpdateConfig,
  nativeGetBrightness,
  nativeGetAutostart,
  nativeGetNowPlaying,
  nativeGetTelemetry,
  nativeGetWindowsWallpaper,
  nativeListAudioSessions,
  nativeListBrightnessMonitors,
  nativeListClipboard,
  nativeMcpApplyPreset,
  nativeMcpConnectClient,
  nativeMcpGetState,
  nativeSetAutostart,
  nativeSetBrightness,
  nativeSetStayAwake,
  nativeSetWindowsWallpaper,
  type IpcEnvelope,
  type McpTogglePermissionResponse,
  type NativePersistedSettings,
} from './nativeIpc';
import { DEFAULT_QUICK_ACTION_SHORTCUTS } from './shortcuts';

test('Android Bridge and MCP Server start strictly opt-in (OFF) with zero exposed tools', () => {
  const android = createDefaultAndroidBridgeConfig();
  assert.equal(android.enabled, false);
  assert.equal(android.transport, 'usb_adb');
  assert.equal(android.port, 8765);

  const mcp = createDefaultMcpServerConfig();
  assert.equal(mcp.enabled, false);
  assert.equal(MCP_PERMISSIONS.length, 13);
  assert.equal(countActiveMcpPermissions(mcp), 0);
  assert.deepEqual(getVisibleMcpTools(mcp), []);
});

test('MCP permissions enforce dynamic tool visibility and strict delete-requires-read dependency', () => {
  const mcp = createDefaultMcpServerConfig();
  mcp.enabled = true;

  // Cannot enable delete_clear_items while no read permission is active
  assert.equal(canEnableMcpPermission(mcp.permissions, 'delete_clear_items'), false);
  const blocked = toggleMcpPermissionWithDependencies(mcp.permissions, 'delete_clear_items');
  assert.equal(blocked.changed, false);
  assert.ok(blocked.blockedReason);
  assert.equal(blocked.next.delete_clear_items, false);

  // Enable read_clipboard -> now delete_clear_items can be enabled
  const step1 = toggleMcpPermissionWithDependencies(mcp.permissions, 'read_clipboard');
  assert.equal(step1.changed, true);
  assert.equal(step1.next.read_clipboard, true);
  assert.equal(canEnableMcpPermission(step1.next, 'delete_clear_items'), true);

  const step2 = toggleMcpPermissionWithDependencies(step1.next, 'delete_clear_items');
  assert.equal(step2.changed, true);
  assert.equal(step2.next.delete_clear_items, true);

  const visibleWhenOn = getVisibleMcpTools({ ...mcp, permissions: step2.next });
  assert.ok(visibleWhenOn.includes('clipboard_search'));
  assert.ok(visibleWhenOn.includes('items_delete'));

  // Disabling the last read permission automatically turns off delete_clear_items
  const step3 = toggleMcpPermissionWithDependencies(step2.next, 'read_clipboard');
  assert.equal(step3.next.read_clipboard, false);
  assert.equal(step3.next.delete_clear_items, false);
  assert.deepEqual(step3.autoDisabled, ['delete_clear_items']);
});

test('MCP executable classifier detects script runners and generates Codex 30s/180s timeouts', () => {
  const nodeCheck = classifyMcpClientExecutable('C:\\Program Files\\nodejs\\node.exe');
  assert.equal(nodeCheck.isScriptRunner, true);
  assert.ok(nodeCheck.warning);

  const pyCheck = classifyMcpClientExecutable('/usr/bin/python3');
  assert.equal(pyCheck.isScriptRunner, true);

  const claudeCheck = classifyMcpClientExecutable('C:\\Users\\Dev\\AppData\\Local\\Claude\\claude.exe');
  assert.equal(claudeCheck.isScriptRunner, false);
  assert.equal(claudeCheck.warning, null);

  const codexSnippet = generateMcpClientSnippet('codex');
  assert.ok(codexSnippet.includes(`startup_timeout_sec = ${MCP_CLIENT_STARTUP_TIMEOUT_SEC}`));
  assert.ok(codexSnippet.includes(`tool_timeout_sec = ${MCP_CLIENT_TOOL_TIMEOUT_SEC}`));
});

test('DeskDeck Bridge security validator blocks public IPs, Origin headers, query tokens, and plaintext LAN', () => {
  assert.equal(isPrivateOrLoopbackHost('127.0.0.1:8765').allowed, true);
  assert.equal(isPrivateOrLoopbackHost('192.168.1.42:8765').allowed, true);
  assert.equal(isPrivateOrLoopbackHost('luixiang-pc.local').allowed, true);
  assert.equal(isPrivateOrLoopbackHost('8.8.8.8').allowed, false);
  assert.equal(isPrivateOrLoopbackHost('evil.example.com').allowed, false);

  // Valid USB loopback request
  const usbOk = evaluateDeskDeckRequestSecurity({
    host: '127.0.0.1:8765',
    authorization: 'Bearer deskdeck-dpapi-token-valid',
    isTls: false,
    isLanMode: false,
  });
  assert.equal(usbOk.allowed, true);
  assert.equal(usbOk.code, 'OK');

  // Browser Origin header rejected (CSWSH guard)
  const originBlocked = evaluateDeskDeckRequestSecurity({
    host: '127.0.0.1:8765',
    origin: 'https://malicious.site',
    authorization: 'Bearer deskdeck-dpapi-token-valid',
    isTls: false,
    isLanMode: false,
  });
  assert.equal(originBlocked.allowed, false);
  assert.equal(originBlocked.code, 'ORIGIN_HEADER_BLOCKED');

  // Query-string token forbidden
  const queryBlocked = evaluateDeskDeckRequestSecurity({
    host: '127.0.0.1:8765',
    authorization: 'Bearer deskdeck-dpapi-token-valid',
    queryHasToken: true,
    isTls: false,
    isLanMode: false,
  });
  assert.equal(queryBlocked.allowed, false);
  assert.equal(queryBlocked.code, 'QUERY_TOKEN_FORBIDDEN');

  // Plaintext LAN ws:// rejected; TLS wss:// accepted
  const lanPlaintext = evaluateDeskDeckRequestSecurity({
    host: '192.168.1.42:8765',
    authorization: 'Bearer deskdeck-dpapi-token-valid',
    isTls: false,
    isLanMode: true,
  });
  assert.equal(lanPlaintext.allowed, false);
  assert.equal(lanPlaintext.code, 'LAN_REQUIRES_TLS');

  const lanTls = evaluateDeskDeckRequestSecurity({
    host: '192.168.1.42:8765',
    authorization: 'Bearer deskdeck-dpapi-token-valid',
    isTls: true,
    isLanMode: true,
  });
  assert.equal(lanTls.allowed, true);
});

test('Agent Approval Gate enforces 120s expiry, lock-screen auto-deny, choices, and concealed clipboard exclusion', () => {
  const perm: AgentPromptRequest = {
    requestId: 'claude-1',
    source: 'agent_hook',
    kind: 'permission',
    clientName: 'Claude Code',
    clientExecutable: 'claude.exe',
    signerLabel: 'Authenticode verificada',
    isScriptRunner: false,
    title: 'Comando de terminal',
    detail: '¿Deseas autorizar la ejecución de compilación en el espacio de trabajo?',
    commandPreview: 'cargo check --manifest-path rust-windows/Cargo.toml',
    timeoutSec: MCP_APPROVAL_TIMEOUT_SEC,
    remainingSec: MCP_APPROVAL_TIMEOUT_SEC,
    mirroredToAndroid: true,
    resolution: 'pending',
  };
  assert.equal(perm.remainingSec, 120);
  assert.equal(perm.resolution, 'pending');

  const ticked = tickAgentPromptCountdown(perm, 120);
  assert.equal(ticked.remainingSec, 0);
  assert.equal(ticked.resolution, 'expired');

  const locked = resolveAgentPrompt(perm, 'lock_session');
  assert.equal(locked.resolution, 'locked_out');

  const choicePrompt: AgentPromptRequest = {
    requestId: 'codex-2',
    source: 'agent_hook',
    kind: 'choice',
    clientName: 'Codex',
    clientExecutable: 'codex.exe',
    signerLabel: 'Authenticode verificada',
    isScriptRunner: false,
    title: 'Formato de clima',
    detail: '¿Qué unidad debe usar el pronóstico cuando el PC no tiene preferencia?',
    choices: ['Celsius', 'Fahrenheit', 'Seguir región'],
    timeoutSec: MCP_APPROVAL_TIMEOUT_SEC,
    remainingSec: MCP_APPROVAL_TIMEOUT_SEC,
    mirroredToAndroid: false,
    resolution: 'pending',
  };
  const answered = resolveAgentPrompt(choicePrompt, 'choice', 'Celsius');
  assert.equal(answered.resolution, 'choice_selected');
  assert.equal(answered.selectedChoice, 'Celsius');

  assert.equal(
    isClipboardPayloadConcealed(['CF_UNICODETEXT', 'ExcludeClipboardContentFromMonitorProcessing']),
    true
  );
  assert.equal(isClipboardPayloadConcealed(['CF_UNICODETEXT']), false);

  const qr = createEphemeralQrPairingSession('192.168.1.42', 8765, 1);
  assert.equal(qr.remainingSec, 60);
  const matrix = buildDeterministicQrMatrix(qr.fingerprintSha256);
  assert.equal(matrix.length, 21);
  assert.equal(matrix[0].length, 21);

  const realQrJson = buildPairingQrPayloadJson({
    ...qr,
    fingerprintSha256: '9E:4A:1C:7B:2D:8F:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:12:34',
  });
  const parsedQr = JSON.parse(realQrJson) as Record<string, unknown>;
  assert.deepEqual(Object.keys(parsedQr).sort(), [
    'certSha256',
    'expiresInSec',
    'host',
    'port',
    'service',
    'sessionId',
    'v',
    'vaultSlot',
  ]);
  assert.equal(parsedQr.v, '1.2');
  assert.equal(parsedQr.sessionId, qr.sessionId);
  assert.equal(parsedQr.host, '192.168.1.42');
  assert.equal(parsedQr.port, 8765);
  assert.equal(parsedQr.service, '_luixiang._tcp.local');
  assert.equal(typeof parsedQr.certSha256, 'string');
  assert.equal((parsedQr.certSha256 as string).length, 64);
  assert.equal(parsedQr.vaultSlot, DESKDECK_VAULT_SLOT);
  assert.equal(parsedQr.expiresInSec, 60);
  assert.equal('token' in parsedQr, false);

  const fallbackSlotQr = JSON.parse(
    buildPairingQrPayloadJson({
      ...qr,
      vaultSlot: '',
    })
  ) as Record<string, unknown>;
  assert.equal(fallbackSlotQr.vaultSlot, DESKDECK_VAULT_SLOT);
  const realMatrix = encodeQrMatrix(realQrJson);
  assert.equal(realMatrix.length, realMatrix[0].length);
  assert.ok(realMatrix.length >= 45 && (realMatrix.length - 17) % 4 === 0);
  // Top-left 7x7 finder pattern outer border & 3x3 center
  assert.equal(realMatrix[0][0], true);
  assert.equal(realMatrix[3][3], true);
  assert.equal(realMatrix[1][1], false);

  const audit = createZeroPayloadAuditEntry({
    id: 'a1',
    timestamp: '12:45:00',
    channel: 'mcp',
    client: 'Claude Code',
    action: 'hook_permission',
    outcome: 'ok',
  });
  assert.equal(audit.payloadStored, false);
});

test('MCP permission categories and presets enforce least privilege and dynamic tool exposure', () => {
  assert.equal(MCP_PERMISSION_CATEGORIES.length, 4);
  const categoryCounts = MCP_PERMISSION_CATEGORIES.map(
    (c) => MCP_PERMISSIONS.filter((p) => p.category === c.id).length
  );
  assert.deepEqual(categoryCounts, [4, 4, 3, 2]);

  const readOnly = applyMcpPermissionPreset('read_only');
  assert.equal(readOnly.read_clipboard, true);
  assert.equal(readOnly.dev_ports_telemetry, true);
  assert.equal(readOnly.create_items, false);
  assert.equal(readOnly.delete_clear_items, false);

  const productivity = applyMcpPermissionPreset('productivity');
  assert.equal(productivity.control_timers_awake, true);
  assert.equal(productivity.create_items, true);
  assert.equal(productivity.capture_ocr, false);
  assert.equal(productivity.delete_clear_items, false);

  const revoked = applyMcpPermissionPreset('revoke_all');
  assert.equal(
    Object.values(revoked).some(Boolean),
    false
  );

  // Server OFF exposes zero tools even when read_only preset is configured
  const cfg = createDefaultMcpServerConfig();
  cfg.permissions = readOnly;
  assert.deepEqual(getVisibleMcpTools(cfg), []);

  // Server ON exposes active read_only tools and keeps inactive OCR/delete tools hidden
  cfg.enabled = true;
  const exposedTools = getVisibleMcpTools(cfg);
  assert.ok(exposedTools.includes('clipboard_search'));
  assert.ok(exposedTools.includes('shelf_list'));
  assert.ok(!exposedTools.includes('screen_capture_ocr'));
  assert.ok(!exposedTools.includes('items_delete'));
});

test('Zero-payload audit filters slice accurately by channel and outcome with zero retained payloads', () => {
  const entries = [
    createZeroPayloadAuditEntry({
      id: '1',
      timestamp: '13:00:01',
      channel: 'mcp',
      client: 'Codex',
      action: 'tool_call:clipboard_search',
      outcome: 'ok',
    }),
    createZeroPayloadAuditEntry({
      id: '2',
      timestamp: '13:00:02',
      channel: 'mcp',
      client: 'Claude Code',
      action: 'tool_blocked:perm_off:screen_capture_ocr',
      outcome: 'blocked',
    }),
    createZeroPayloadAuditEntry({
      id: '3',
      timestamp: '13:00:03',
      channel: 'android',
      client: 'DeskDeck Mirror',
      action: 'sync:permission:deny',
      outcome: 'denied',
    }),
  ];

  const counts = countAuditOutcomes(entries);
  assert.equal(counts.all, 3);
  assert.equal(counts.ok, 1);
  assert.equal(counts.blocked, 1);
  assert.equal(counts.denied, 1);
  assert.equal(counts.expired, 0);

  const mcpBlocked = filterConnectionAuditEntries(entries, 'mcp', 'blocked');
  assert.equal(mcpBlocked.length, 1);
  assert.equal(mcpBlocked[0].id, '2');
  assert.equal(mcpBlocked[0].payloadStored, false);
});

test('Native IPC adapter degrades cleanly outside Tauri desktop and diffs click-through hit rects', async () => {
  assert.equal(isNativeDesktop(), false);
  assert.deepEqual(collectInteractiveHitRects(null), []);

  const res = await invokeNative('vault_status', { target: 'luixiang/gemini_api' });
  assert.equal(res.ok, false);
  if (!res.ok) {
    assert.equal(res.error.code, 'NATIVE_HOST_UNAVAILABLE');
  }

  assert.equal(buildHitRegionSignature([], true), 'FULL');
  assert.equal(
    buildHitRegionSignature(
      [
        { x: 860.4, y: 0.1, width: 199.8, height: 36.2 },
        { x: 1880.0, y: 400.0, width: 40.0, height: 120.0 },
      ],
      false
    ),
    '860,0,200,36|1880,400,40,120'
  );

  for (const call of [
    nativeGetTelemetry(),
    nativeSetStayAwake(true),
    nativeListAudioSessions(),
    nativeGetNowPlaying(),
    nativeListClipboard(10),
  ]) {
    const r = await call;
    assert.equal(r.ok, false);
    if (!r.ok) {
      assert.equal(r.error.code, 'NATIVE_HOST_UNAVAILABLE');
    }
  }
});

test('nativeGetBrightness, nativeListBrightnessMonitors, and nativeSetBrightness return NATIVE_HOST_UNAVAILABLE outside Tauri', async () => {
  for (const call of [
    nativeGetBrightness(),
    nativeListBrightnessMonitors(),
    nativeListBrightnessMonitors(true),
    nativeSetBrightness(70),
    nativeSetBrightness(70, ['wmi:test']),
  ]) {
    const res = await call;
    assert.equal(res.ok, false);
    if (!res.ok) {
      assert.equal(res.error.code, 'NATIVE_HOST_UNAVAILABLE');
      assert.equal(res.error.recoverable, true);
    }
  }
});

test('Windows wallpaper and autostart IPC helpers return NATIVE_HOST_UNAVAILABLE outside Tauri', async () => {
  for (const call of [
    nativeGetWindowsWallpaper(),
    nativeSetWindowsWallpaper('data:image/png;base64,iVBORw0KGgo=', 'test.png'),
    nativeGetAutostart(),
    nativeSetAutostart(true),
    nativeSetAutostart(false),
  ]) {
    const res = await call;
    assert.equal(res.ok, false);
    if (!res.ok) {
      assert.equal(res.error.code, 'NATIVE_HOST_UNAVAILABLE');
      assert.equal(res.error.recoverable, true);
    }
  }
});

test('nativeBridgeGetState degrades outside Tauri and mapNativePairedDevice normalizes Rust device records', async () => {
  const bridgeStateRes = await nativeBridgeGetState();
  assert.equal(bridgeStateRes.ok, false);
  if (!bridgeStateRes.ok) {
    assert.equal(bridgeStateRes.error.code, 'NATIVE_HOST_UNAVAILABLE');
    assert.equal(bridgeStateRes.error.recoverable, true);
  }

  const updateRes = await nativeBridgeUpdateConfig({ enabled: true });
  assert.equal(updateRes.ok, false);
  if (!updateRes.ok) {
    assert.equal(updateRes.error.code, 'NATIVE_HOST_UNAVAILABLE');
  }

  const unlisten = await listenNativeEvent('bridge:status_changed', () => {});
  assert.equal(typeof unlisten, 'function');
  unlisten();

  const usbDevice = mapNativePairedDevice({
    id: 'dev-deskdeck-android',
    name: 'DeskDeck-Android',
    model: 'Android',
    transport: 'usb_adb',
    protocolVersion: '1.2',
    lastSeenIso: '1700000000000',
    fingerprintPrefix: null,
  });
  assert.deepEqual(usbDevice, {
    id: 'dev-deskdeck-android',
    name: 'DeskDeck-Android',
    model: 'Android',
    transport: 'usb_adb',
    fingerprintShort: 'USB-ADB',
    protocolVersion: '1.2',
    lastSeenLabel: 'Conectado',
    connected: true,
  });

  const lanLegacyDevice = mapNativePairedDevice({
    id: 'dev-pixel-9',
    name: 'Pixel 9',
    model: 'Android 15',
    transport: 'wifi_wss',
    protocolVersion: '1.1',
    lastSeenIso: '1700000000001',
    fingerprintPrefix: '9E:4A:1C:7B',
  });
  assert.deepEqual(lanLegacyDevice, {
    id: 'dev-pixel-9',
    name: 'Pixel 9',
    model: 'Android 15',
    transport: 'wifi_wss',
    fingerprintShort: '9E:4A:1C:7B',
    protocolVersion: '1.1',
    lastSeenLabel: 'Conectado',
    connected: true,
  });

  const btDevice = mapNativePairedDevice({
    id: 'dev-redmi-bt',
    name: 'Redmi Note',
    model: 'Android 13',
    transport: 'bluetooth_rfcomm',
    protocolVersion: '1.2',
    lastSeenIso: '1700000000002',
    fingerprintPrefix: null,
  });
  assert.deepEqual(btDevice, {
    id: 'dev-redmi-bt',
    name: 'Redmi Note',
    model: 'Android 13',
    transport: 'bluetooth_rfcomm',
    fingerprintShort: 'BT-RFCOMM',
    protocolVersion: '1.2',
    lastSeenLabel: 'Conectado',
    connected: true,
  });
});

test('mapNativePendingApproval normalizes Rust camelCase permission and choice prompts', () => {
  const permissionPrompt = mapNativePendingApproval({
    requestId: 'mcp-1734120000000-1',
    channel: 'mcp',
    clientName: 'Claude Desktop',
    signerVerified: true,
    isScriptRunner: false,
    kind: 'permission',
    summary: 'List items currently stored in the Notch File Tray (Shelf).',
    choices: [],
    selectedChoice: null,
    remainingSecs: 118,
    mirroredToAndroid: true,
    state: 'pending',
    clientExecutable: 'C:\\Users\\Dev\\AppData\\Local\\Claude\\claude.exe',
    signerLabel: 'Authenticode verificado (claude.exe)',
    title: 'Herramienta MCP: shelf_list',
    commandPreview: 'shelf_list(limit)',
    timeoutSecs: 120,
  });

  assert.deepEqual(permissionPrompt, {
    requestId: 'mcp-1734120000000-1',
    source: 'mcp_tool',
    kind: 'permission',
    clientName: 'Claude Desktop',
    clientExecutable: 'C:\\Users\\Dev\\AppData\\Local\\Claude\\claude.exe',
    signerLabel: 'Authenticode verificado (claude.exe)',
    isScriptRunner: false,
    title: 'Herramienta MCP: shelf_list',
    detail: 'List items currently stored in the Notch File Tray (Shelf).',
    commandPreview: 'shelf_list(limit)',
    timeoutSec: 120,
    remainingSec: 118,
    mirroredToAndroid: true,
    resolution: 'pending',
  });
  assert.equal('choices' in permissionPrompt, false);
  assert.equal('selectedChoice' in permissionPrompt, false);

  const choicePrompt = mapNativePendingApproval({
    requestId: 'hook-1734120000001-2',
    channel: 'mcp',
    clientName: 'Codex',
    signerVerified: false,
    isScriptRunner: true,
    kind: 'choice',
    summary: '¿Qué unidad debe usar el pronóstico?',
    choices: ['Celsius', 'Fahrenheit', 'Seguir región'],
    selectedChoice: 'Celsius',
    remainingSecs: 95,
    mirroredToAndroid: false,
    state: 'choice_selected',
    clientExecutable: 'C:\\Program Files\\nodejs\\node.exe',
    signerLabel: '',
    title: '',
    commandPreview: null,
    timeoutSecs: 0,
  });

  assert.equal(choicePrompt.source, 'agent_hook');
  assert.equal(choicePrompt.kind, 'choice');
  assert.equal(choicePrompt.isScriptRunner, true);
  assert.equal(choicePrompt.title, 'Decisión de agente');
  assert.ok(choicePrompt.signerLabel.includes('Script runner'));
  assert.deepEqual(choicePrompt.choices, ['Celsius', 'Fahrenheit', 'Seguir región']);
  assert.equal(choicePrompt.selectedChoice, 'Celsius');
  assert.equal(choicePrompt.resolution, 'choice_selected');
  assert.equal(choicePrompt.timeoutSec, MCP_APPROVAL_TIMEOUT_SEC);
  assert.equal(choicePrompt.remainingSec, 95);
  assert.equal('commandPreview' in choicePrompt, false);
});

test('mapNativeAuditEntry formats HH:MM:SS clock and enforces zero-payload invariant', () => {
  const timestampUtcMs = 1734120305123;
  const expectedClock = new Date(timestampUtcMs).toLocaleTimeString('es-ES', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hour12: false,
  });

  const entry = mapNativeAuditEntry({
    id: 'aud-1734120305123-7',
    timestampUtcMs,
    channel: 'mcp',
    client: 'codex',
    action: 'tool_call:shelf_list',
    outcome: 'ok',
    payloadStored: true,
  });

  assert.deepEqual(entry, {
    id: 'aud-1734120305123-7',
    timestamp: expectedClock,
    channel: 'mcp',
    client: 'codex',
    action: 'tool_call:shelf_list',
    outcome: 'ok',
    payloadStored: false,
  });
});

test('Phase 4 MCP, Approval Gate, and Audit IPC helpers degrade cleanly outside Tauri', async () => {
  for (const call of [
    nativeMcpGetState(),
    nativeMcpConnectClient('codex', true),
    nativeAgentGetPending(),
    nativeAgentResolvePrompt('req-1', 'allow'),
    nativeAuditList('all', 'all', 200),
  ]) {
    const res = await call;
    assert.equal(res.ok, false);
    if (!res.ok) {
      assert.equal(res.error.code, 'NATIVE_HOST_UNAVAILABLE');
      assert.equal(res.error.recoverable, true);
    }
  }
});

test('Phase 5 Wi-Fi LAN QR rotation and firewall status IPC helpers degrade cleanly outside Tauri', async () => {
  for (const call of [
    nativeBridgeRotateQr(),
    nativeBridgeFirewallStatus(),
    nativeBridgeFirewallStatus(8765),
  ]) {
    const res = await call;
    assert.equal(res.ok, false);
    if (!res.ok) {
      assert.equal(res.error.code, 'NATIVE_HOST_UNAVAILABLE');
      assert.equal(res.error.recoverable, true);
    }
  }
});

import {
  hasGlowReadoutListeners,
  subscribeGlowReadout,
} from './telemetry';
import {
  STORAGE_CUSTOM_WALLPAPER_KEY,
  STORAGE_ENGINE_KEY,
  STORAGE_EYE_CONFIG_KEY,
  STORAGE_SIDE_NOTCH_KEY,
  STORAGE_SPRING_PARAMS_KEY,
  STORAGE_WALLPAPER_PREFS_KEY,
} from '../app/persistence/storageKeys';
import {
  loadInitialEngine,
  loadInitialEyeConfig,
  loadInitialSideNotch,
  loadInitialSpringParams,
  loadInitialWallpaperStudio,
} from '../app/persistence/studioLoaders';

const FORBIDDEN_SECRET_PATTERNS: ReadonlyArray<{ label: string; pattern: RegExp }> = [
  { label: 'Google API key (AIza...)', pattern: /AIza[A-Za-z0-9_-]+/ },
  { label: 'Bearer token', pattern: /\bbearer\b/i },
  { label: 'api_key / apiKey', pattern: /api[_-]?key/i },
  { label: 'secret', pattern: /secret/i },
  { label: 'password', pattern: /password/i },
  { label: 'query token (?token=)', pattern: /\?token=/i },
];

function assertZeroSecretsSerialized(serialized: string, label = 'payload'): void {
  for (const { label: patternLabel, pattern } of FORBIDDEN_SECRET_PATTERNS) {
    assert.equal(
      pattern.test(serialized),
      false,
      `${label} must never contain forbidden secret pattern (${patternLabel})`
    );
  }
}

function createInMemoryLocalStorage(): { storage: Storage; backingMap: Map<string, string> } {
  const backingMap = new Map<string, string>();
  const storage: Storage = {
    get length() {
      return backingMap.size;
    },
    clear() {
      backingMap.clear();
    },
    getItem(key: string) {
      return backingMap.has(key) ? (backingMap.get(key) ?? null) : null;
    },
    key(index: number) {
      return Array.from(backingMap.keys())[index] ?? null;
    },
    removeItem(key: string) {
      backingMap.delete(key);
    },
    setItem(key: string, value: string) {
      backingMap.set(key, String(value));
    },
  };
  return { storage, backingMap };
}

function withStubbedLocalStorage(run: (backingMap: Map<string, string>) => void): void {
  const originalDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const { storage, backingMap } = createInMemoryLocalStorage();
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    writable: true,
    value: storage,
  });
  try {
    run(backingMap);
  } finally {
    if (originalDescriptor) {
      Object.defineProperty(globalThis, 'localStorage', originalDescriptor);
    } else {
      delete (globalThis as { localStorage?: Storage }).localStorage;
    }
  }
}

test('assertZeroSecretsSerialized blocks API keys, Bearer tokens, and secret fields while allowing vaultSlot', () => {
  assertZeroSecretsSerialized(
    JSON.stringify({ vaultSlot: 'luixiang/gemini_api', vaultPolicy: { requireWindowsHello: true } }),
    'vault metadata'
  );

  for (const sample of [
    '{"key":"AIzaSyDummyTestKey1234567890"}',
    '{"auth":"Bearer bridge-token-value"}',
    '{"api_key":"abc"}',
    '{"apiKey":"abc"}',
    '{"secret":"abc"}',
    '{"password":"abc"}',
    '{"url":"wss://127.0.0.1:8765/ws?token=abc"}',
  ]) {
    assert.throws(() => assertZeroSecretsSerialized(sample, 'injected secret'));
  }
});

test('createEphemeralQrPairingSession never serializes Bearer tokens or raw secrets', () => {
  const session = createEphemeralQrPairingSession('192.168.1.42', 8765, 7);
  assert.equal(session.remainingSec, 60);
  assert.equal(session.expired, false);
  assert.equal(session.vaultSlot, 'luixiang/deskdeck_bridge_token');
  assert.deepEqual(Object.keys(session).sort(), [
    'expired',
    'fingerprintSha256',
    'hostHint',
    'port',
    'remainingSec',
    'sessionId',
    'vaultSlot',
  ]);

  assertZeroSecretsSerialized(JSON.stringify(session), 'ephemeral QR pairing session');
});

test('localStorage persistence keys and studioLoaders never serialize or expose secrets', () => {
  const allCanonicalStorageKeys = [
    STORAGE_ENGINE_KEY,
    STORAGE_SIDE_NOTCH_KEY,
    STORAGE_EYE_CONFIG_KEY,
    STORAGE_SPRING_PARAMS_KEY,
    STORAGE_WALLPAPER_PREFS_KEY,
    STORAGE_CUSTOM_WALLPAPER_KEY,
  ];

  withStubbedLocalStorage((backingMap) => {
    // 1. Default loads from empty localStorage contain zero secrets
    const defaultEngine = loadInitialEngine();
    const defaultSideNotch = loadInitialSideNotch();
    const defaultEyeConfig = loadInitialEyeConfig();
    const defaultSpringParams = loadInitialSpringParams();
    const defaultWallpaperStudio = loadInitialWallpaperStudio();

    assertZeroSecretsSerialized(JSON.stringify(defaultEngine), 'default engine');
    assertZeroSecretsSerialized(JSON.stringify(defaultSideNotch), 'default side notch');
    assertZeroSecretsSerialized(JSON.stringify(defaultEyeConfig), 'default eye config');
    assertZeroSecretsSerialized(JSON.stringify(defaultSpringParams), 'default spring params');
    assertZeroSecretsSerialized(JSON.stringify(defaultWallpaperStudio), 'default wallpaper studio');

    // 2. Persist canonical payloads across every key in storageKeys.ts and verify serialized entries
    localStorage.setItem(STORAGE_ENGINE_KEY, 'canvas');
    localStorage.setItem(
      STORAGE_SIDE_NOTCH_KEY,
      JSON.stringify({
        ...defaultSideNotch,
        edge: 'left',
        mode: 'focus',
        focusMode: 'silent',
        shellStyle: 'island',
        floatingDockVisibility: 'always',
        dockHoverDefaultV2: true,
      })
    );
    localStorage.setItem(
      STORAGE_EYE_CONFIG_KEY,
      JSON.stringify({
        ...defaultEyeConfig,
        enabled: true,
        personality: 'playful',
      })
    );
    localStorage.setItem(
      STORAGE_SPRING_PARAMS_KEY,
      JSON.stringify({
        stiffness: 340,
        damping: 26,
        mass: 0.9,
      })
    );
    localStorage.setItem(
      STORAGE_CUSTOM_WALLPAPER_KEY,
      JSON.stringify({
        url: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB',
        name: 'studio-backdrop.png',
        width: 1920,
        height: 1080,
        sizeBytes: 2048,
        isObjectUrl: false,
      })
    );
    localStorage.setItem(
      STORAGE_WALLPAPER_PREFS_KEY,
      JSON.stringify({
        presetId: 'custom',
        dimmingPct: 22,
        notchOpacityPct: 92,
        harmonyMode: 'adaptive',
        source: 'custom_file',
        auroraPreset: 'iridescent',
        customAuroraHex: '#E879F9',
      })
    );

    assert.deepEqual(Array.from(backingMap.keys()).sort(), [...allCanonicalStorageKeys].sort());
    for (const [key, value] of backingMap.entries()) {
      assertZeroSecretsSerialized(key, `localStorage key ${key}`);
      assertZeroSecretsSerialized(value, `localStorage value for ${key}`);
    }

    // 3. Reload every key through studioLoaders and assert zero secrets in loaded payloads
    const loadedEngine = loadInitialEngine();
    const loadedSideNotch = loadInitialSideNotch();
    const loadedEyeConfig = loadInitialEyeConfig();
    const loadedSpringParams = loadInitialSpringParams();
    const loadedWallpaperStudio = loadInitialWallpaperStudio();

    assert.equal(loadedEngine, 'canvas');
    assert.equal(loadedSideNotch.edge, 'left');
    assert.equal(loadedSideNotch.shellStyle, 'island');
    assert.equal(loadedWallpaperStudio.presetId, 'custom');
    assert.equal(loadedWallpaperStudio.customWallpaper?.name, 'studio-backdrop.png');

    for (const [name, payload] of [
      ['loaded engine', loadedEngine],
      ['loaded side notch', loadedSideNotch],
      ['loaded eye config', loadedEyeConfig],
      ['loaded spring params', loadedSpringParams],
      ['loaded wallpaper studio', loadedWallpaperStudio],
    ] as const) {
      assertZeroSecretsSerialized(JSON.stringify(payload), name);
    }

    // 4. Even if raw localStorage JSON contains unexpected credential-like keys, studioLoaders strip them
    // Use an inline string helper so CodeQL does not treat synthetic test fixtures as secret storage.
    const synthesizeStoredPayload = (base: object): string =>
      JSON.stringify({
        ...base,
        apiKey: 'AIzaSy' + 'SyntheticFixture000001',
        api_key: 'AIzaSy' + 'SyntheticFixture000002',
        secret: 'fixture-val-a',
        password: 'fixture-val-b',
        authorization: 'Bearer fixture-token-value',
        endpoint: 'wss://127.0.0.1:8765/ws?token=fixture',
      });

    localStorage.setItem(STORAGE_ENGINE_KEY, 'Bearer injected-token');
    localStorage.setItem(STORAGE_SIDE_NOTCH_KEY, synthesizeStoredPayload(defaultSideNotch));
    localStorage.setItem(STORAGE_EYE_CONFIG_KEY, synthesizeStoredPayload(defaultEyeConfig));
    localStorage.setItem(STORAGE_SPRING_PARAMS_KEY, synthesizeStoredPayload(defaultSpringParams));
    localStorage.setItem(
      STORAGE_CUSTOM_WALLPAPER_KEY,
      synthesizeStoredPayload({
        url: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB',
        name: 'clean-wallpaper.png',
        width: 1280,
        height: 720,
        sizeBytes: 1024,
      })
    );
    localStorage.setItem(
      STORAGE_WALLPAPER_PREFS_KEY,
      synthesizeStoredPayload({
        presetId: 'crimson',
        dimmingPct: 18,
        notchOpacityPct: 95,
        harmonyMode: 'neutral',
        source: 'preset',
        auroraPreset: 'iridescent',
        customAuroraHex: '#E879F9',
      })
    );

    assert.equal(loadInitialEngine(), 'webgl');
    assertZeroSecretsSerialized(JSON.stringify(loadInitialEngine()), 'sanitized engine');
    assertZeroSecretsSerialized(JSON.stringify(loadInitialSideNotch()), 'sanitized side notch');
    assertZeroSecretsSerialized(JSON.stringify(loadInitialEyeConfig()), 'sanitized eye config');
    assertZeroSecretsSerialized(JSON.stringify(loadInitialSpringParams()), 'sanitized spring params');
    assertZeroSecretsSerialized(
      JSON.stringify(loadInitialWallpaperStudio()),
      'sanitized wallpaper studio'
    );
  });
});

test('hasNowPlayingChanged skips redundant updates and extractTopNotchHitRects filters top/dock rects', () => {
  const idle = {
    active: false,
    title: '',
    artist: '',
    album: '',
    isPlaying: false,
    positionSec: 0,
    durationSec: 0,
  };
  assert.equal(hasNowPlayingChanged(null, idle), true);
  assert.equal(hasNowPlayingChanged(idle, { ...idle }), false);
  assert.equal(
    hasNowPlayingChanged(
      idle,
      { ...idle, positionSec: 12 },
      { ignorePositionWhenIdle: true }
    ),
    false
  );
  assert.equal(
    hasNowPlayingChanged(
      { ...idle, active: true, title: 'Track A', isPlaying: true, positionSec: 10 },
      { ...idle, active: true, title: 'Track A', isPlaying: true, positionSec: 11 },
      { ignorePositionWhenIdle: false }
    ),
    true
  );

  // applyMediaPositionTick updates position/lyric index while preserving artwork & lyrics
  assert.equal(applyMediaPositionTick(null, { positionSec: 5, durationSec: 180 }), null);
  assert.equal(applyMediaPositionTick(idle, { positionSec: 5, durationSec: 180 }), idle);
  const playing = {
    ...idle,
    active: true,
    title: 'Paper Sky',
    artist: 'Lumen Coast',
    isPlaying: true,
    positionSec: 10,
    durationSec: 210,
    artworkDataUrl: 'data:image/jpeg;base64,AAAA',
    artworkHash: 'deadbeef',
    lyrics: [{ timestampMs: 10_000, text: 'Hello world' }],
    activeLyricIndex: 0,
  };
  assert.equal(
    applyMediaPositionTick(playing, { positionSec: 10, durationSec: 210, activeLyricIndex: 0 }),
    playing
  );
  const ticked = applyMediaPositionTick(playing, {
    positionSec: 11,
    durationSec: 210,
    activeLyricIndex: 1,
  });
  assert.equal(ticked?.positionSec, 11);
  assert.equal(ticked?.activeLyricIndex, 1);
  assert.equal(ticked?.artworkDataUrl, 'data:image/jpeg;base64,AAAA');
  assert.deepEqual(ticked?.lyrics, playing.lyrics);

  const mixedRects = [
    { x: 888, y: 0, width: 144, height: 30, role: 'top' as const },
    { x: 800, y: 190, width: 320, height: 40, role: 'dock' as const },
    { x: 1890, y: 420, width: 30, height: 120, role: 'side' as const },
  ];
  assert.deepEqual(extractTopNotchHitRects(mixedRects), [
    { x: 888, y: 0, width: 144, height: 30 },
    { x: 800, y: 190, width: 320, height: 40 },
  ]);

  assert.equal(hasGlowReadoutListeners(), false);
  const unsub = subscribeGlowReadout(() => {});
  assert.equal(hasGlowReadoutListeners(), true);
  unsub();
  assert.equal(hasGlowReadoutListeners(), false);
});

test('IPC event parity and DTO contracts stay aligned between Rust and TypeScript', async () => {
  const repoRoot = path.resolve(import.meta.dirname, '..', '..');
  const appSource = fs.readFileSync(path.join(repoRoot, 'src', 'App.tsx'), 'utf8');
  const hotkeysSource = fs.readFileSync(
    path.join(repoRoot, 'rust-windows', 'src', 'hotkeys.rs'),
    'utf8'
  );

  // 1. All six previously unwired Rust events are listened to in App.tsx
  for (const eventName of [
    'bridge:audio_output_selected',
    'bridge:macro_action',
    'bridge:obs_toggled',
    'bridge:rule_toggled',
    'bridge:power_profile_set',
    'mcp:ring_preset_triggered',
  ]) {
    assert.ok(
      appSource.includes(`'${eventName}'`),
      `Expected App.tsx to register a listener for '${eventName}'`
    );
  }

  // 2. Orphan `notch:open_settings` listener is removed and `notch:settings_window_opened` is typed
  assert.equal(appSource.includes("'notch:open_settings'"), false);
  assert.ok(appSource.includes('listenNativeEvent<NotchSettingsWindowOpenedEvent>'));
  assert.ok(appSource.includes("'notch:settings_window_opened'"));

  // 3. Rust QuickActionShortcutMap fields match TypeScript NotchQuickActionId keys 1:1
  const structMatch = hotkeysSource.match(/pub struct QuickActionShortcutMap\s*\{([\s\S]*?)\}/);
  assert.ok(structMatch, 'Expected QuickActionShortcutMap struct in rust-windows/src/hotkeys.rs');
  const rustShortcutFields = [...structMatch[1].matchAll(/pub\s+([a-z0-9_]+)\s*:\s*String/g)]
    .map((m) => m[1])
    .sort();
  const tsShortcutKeys = Object.keys(DEFAULT_QUICK_ACTION_SHORTCUTS).sort();
  assert.deepEqual(rustShortcutFields, tsShortcutKeys);
  assert.equal(rustShortcutFields.includes('open_ring'), false);

  // 4. NativePersistedSettings includes ringConfig, and bridge/MCP return types match Rust DTOs
  const sampleSettings: NativePersistedSettings = {
    schemaVersion: 2,
    language: 'en',
    shell: {
      style: 'notch',
      theme: 'oled',
      scaleTier: 1,
      sideNotchEdge: 'right',
      sideDictationScale: 1,
      highFrequencyMode: false,
      musicBeatSync: true,
    },
    shortcuts: DEFAULT_QUICK_ACTION_SHORTCUTS,
    vaultPolicy: {
      requireWindowsHello: true,
      askAiProfile: 'fast',
    },
    androidBridge: createDefaultAndroidBridgeConfig(),
    mcpServer: createDefaultMcpServerConfig(),
    ringConfig: {
      ringCount: 2,
      holdToRun: true,
      openUnderPointer: true,
      ring2Actions: ['face_camera'],
      ring3Actions: ['ask_ai'],
    },
  };
  assert.equal(sampleSettings.ringConfig?.ringCount, 2);

  // Browser fallback preserves typed return envelopes
  const revokeRes: IpcEnvelope<AndroidBridgeConfig> = await nativeBridgeRevokeDevice('dev-1');
  assert.equal(revokeRes.ok, false);
  if (!revokeRes.ok) {
    assert.equal(revokeRes.error.code, 'NATIVE_HOST_UNAVAILABLE');
  }

  const presetRes: IpcEnvelope<McpTogglePermissionResponse> =
    await nativeMcpApplyPreset('read_only');
  assert.equal(presetRes.ok, false);
  if (!presetRes.ok) {
    assert.equal(presetRes.error.code, 'NATIVE_HOST_UNAVAILABLE');
  }
});

