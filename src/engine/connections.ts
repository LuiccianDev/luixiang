/**
 * Pure domain engine for Luixiang Unified Connections:
 * 1. Opt-in Android Companion Bridge (DeskDeck Protocol v1.1 retrocompatible + v1.2 Notch Edition)
 * 2. Opt-in Local MCP Server & Agent Hooks (stdio + Windows Named Pipe DACL + Authenticode)
 * 3. Unified Notch Approval Gate (120s timeout, lock-screen auto-deny, zero-payload Activity audit)
 *
 * Security invariants:
 * - Zero raw secrets in frontend state or localStorage (vault slot references only).
 * - Both services start disabled (opt-in) with zero open sockets / pipes.
 * - Destructive MCP actions always require their matching read permission + explicit approval.
 * - Windows concealed clipboard entries (password managers) are strictly excluded.
 */

export type ConnectionsSubTabId = 'ai_vault' | 'android_bridge' | 'mcp_agents' | 'audit';

export type AndroidTransportMode = 'usb_adb' | 'wifi_wss' | 'bluetooth_rfcomm';

export const DESKDECK_BT_SERVICE_UUID = '94f39d29-7d6d-437d-973b-fba39e49d4ee';

export type AndroidSyncCapabilityId =
  | 'system_stats'
  | 'media_lyrics'
  | 'audio_mixer'
  | 'notes_sync'
  | 'stay_awake_pomodoro'
  | 'notch_controls'
  | 'agents_mirror';

export interface AndroidSyncCapabilitySpec {
  id: AndroidSyncCapabilityId;
  title: string;
  description: string;
  protocolVersion: 'v1.1' | 'v1.2';
  defaultEnabled: boolean;
}

export interface PairedAndroidDevice {
  id: string;
  name: string;
  model: string;
  transport: AndroidTransportMode;
  fingerprintShort: string;
  protocolVersion: '1.1' | '1.2';
  lastSeenLabel: string;
  connected: boolean;
}

export interface QrPairingSession {
  sessionId: string;
  hostHint: string;
  port: number;
  fingerprintSha256: string;
  vaultSlot: string;
  remainingSec: number;
  expired: boolean;
}

export interface AndroidBridgeConfig {
  enabled: boolean;
  autoStartWithNotch: boolean;
  transport: AndroidTransportMode;
  port: number;
  lanHostHint: string;
  requireNotchConfirmForPowerAndKill: boolean;
  capabilities: Record<AndroidSyncCapabilityId, boolean>;
  pairedDevices: PairedAndroidDevice[];
}

export type McpPermissionId =
  | 'read_clipboard'
  | 'read_files_shelf'
  | 'read_calendar_todo_notes'
  | 'control_timers_awake'
  | 'show_notch_alerts'
  | 'control_media_audio'
  | 'change_notch_settings'
  | 'manage_plugins'
  | 'capture_ocr'
  | 'dev_ports_telemetry'
  | 'run_quick_actions'
  | 'create_items'
  | 'delete_clear_items';

export type McpPermissionCategoryId = 'read' | 'control' | 'automation' | 'critical';

export type McpPermissionPresetId = 'read_only' | 'productivity' | 'revoke_all';

export interface McpPermissionSpec {
  id: McpPermissionId;
  category: McpPermissionCategoryId;
  title: string;
  description: string;
  tools: string[];
  sensitiveApproval: boolean;
  requiresAnyOf?: McpPermissionId[];
}

export type McpClientId =
  | 'claude_desktop'
  | 'claude_code'
  | 'cursor'
  | 'codex'
  | 'antigravity';

export interface McpClientSpec {
  id: McpClientId;
  name: string;
  configPath: string;
  supportsHooks: boolean;
  startupTimeoutSec: number;
  toolTimeoutSec: number;
}

export interface McpServerConfig {
  enabled: boolean;
  autoLaunchHelper: boolean;
  requireApprovalOnSensitive: boolean;
  mirrorApprovalsToAndroid: boolean;
  autoDenyOnSessionLock: boolean;
  approvalTimeoutSec: number;
  permissions: Record<McpPermissionId, boolean>;
  connectedClients: Record<McpClientId, boolean>;
}

export type AgentPromptKind = 'permission' | 'choice';

export type AgentPromptResolution =
  | 'pending'
  | 'allowed'
  | 'always_allowed'
  | 'denied'
  | 'choice_selected'
  | 'expired'
  | 'locked_out';

export interface AgentPromptRequest {
  requestId: string;
  source: 'mcp_tool' | 'agent_hook';
  kind: AgentPromptKind;
  clientName: string;
  clientExecutable: string;
  signerLabel: string;
  isScriptRunner: boolean;
  title: string;
  detail: string;
  commandPreview?: string;
  choices?: string[];
  selectedChoice?: string;
  timeoutSec: number;
  remainingSec: number;
  mirroredToAndroid: boolean;
  resolution: AgentPromptResolution;
}

export type AuditChannel = 'mcp' | 'android';

export type AuditOutcome = 'ok' | 'denied' | 'expired' | 'blocked';

export interface ConnectionAuditEntry {
  id: string;
  timestamp: string;
  channel: AuditChannel;
  client: string;
  action: string;
  outcome: AuditOutcome;
  /** Explicitly never stores request arguments or response payloads. */
  payloadStored: false;
}

export interface DeskDeckRequestHeaders {
  host: string;
  origin?: string | null;
  authorization?: string | null;
  queryHasToken?: boolean;
  isTls: boolean;
  isLanMode: boolean;
}

export interface SecurityValidationResult {
  allowed: boolean;
  code:
    | 'OK'
    | 'ORIGIN_HEADER_BLOCKED'
    | 'QUERY_TOKEN_FORBIDDEN'
    | 'PUBLIC_HOST_BLOCKED'
    | 'LAN_REQUIRES_TLS'
    | 'MISSING_BEARER_TOKEN'
    | 'INVALID_HOST_HEADER';
  reason: string;
}

export interface ExecutableTrustReport {
  executable: string;
  isScriptRunner: boolean;
  warning: string | null;
}

export const DESKDECK_VAULT_SLOT = 'luixiang/deskdeck_bridge_token';
export const MCP_NAMED_PIPE_PATTERN = '\\\\.\\pipe\\luixiang-mcp-<USER_SID>';
export const MCP_APPROVAL_TIMEOUT_SEC = 120;
export const MCP_CLIENT_STARTUP_TIMEOUT_SEC = 30;
export const MCP_CLIENT_TOOL_TIMEOUT_SEC = 180;
export const QR_PAIRING_TTL_SEC = 60;

export const ANDROID_SYNC_CAPABILITIES: AndroidSyncCapabilitySpec[] = [
  {
    id: 'system_stats',
    title: 'System Stats y Puertos Dev',
    description: 'Envía CPU, GPU, RAM, discos y puertos locales activos cada 1 s solo con un móvil conectado.',
    protocolVersion: 'v1.1',
    defaultEnabled: true,
  },
  {
    id: 'media_lyrics',
    title: 'Now Playing y Letras en vivo',
    description: 'Sincroniza pista activa, progreso, controles de reproducción y letras del Notch.',
    protocolVersion: 'v1.2',
    defaultEnabled: true,
  },
  {
    id: 'audio_mixer',
    title: 'Mezclador de Audio WASAPI',
    description: 'Ajuste de volumen y silencio por aplicación y micrófono con confirmación ACK.',
    protocolVersion: 'v1.1',
    defaultEnabled: true,
  },
  {
    id: 'notes_sync',
    title: 'Notas sincronizadas con el Notch',
    description: 'Escribe una nota rápida en Android y encuéntrala al instante en Luixiang.',
    protocolVersion: 'v1.2',
    defaultEnabled: true,
  },
  {
    id: 'stay_awake_pomodoro',
    title: 'Stay Awake y Pomodoro',
    description: 'Mantén el PC despierto o controla sesiones de enfoque desde el sofá.',
    protocolVersion: 'v1.2',
    defaultEnabled: true,
  },
  {
    id: 'notch_controls',
    title: 'Controles del Notch y File Shelf',
    description: 'Cambia vistas, dispara dictado o comparte enlaces desde el Share Sheet de Android.',
    protocolVersion: 'v1.2',
    defaultEnabled: true,
  },
  {
    id: 'agents_mirror',
    title: 'Espejo de aprobaciones de Agentes',
    description: 'Replica las tarjetas Deny/Allow y preguntas de agentes en DeskDeck para responder con un toque.',
    protocolVersion: 'v1.2',
    defaultEnabled: true,
  },
];

export const MCP_PERMISSION_CATEGORIES: Array<{
  id: McpPermissionCategoryId;
  label: string;
  description: string;
}> = [
  {
    id: 'read',
    label: 'Lectura e Inspección',
    description: 'Consultas de solo lectura sobre portapapeles, bandeja, notas y telemetría.',
  },
  {
    id: 'control',
    label: 'Control del Entorno',
    description: 'Temporizadores, alertas del Notch, audio WASAPI y preferencias visuales.',
  },
  {
    id: 'automation',
    label: 'Automatización y Captura',
    description: 'Complementos, OCR en pantalla y atajos rápidos con confirmación.',
  },
  {
    id: 'critical',
    label: 'Escritura y Acciones Críticas',
    description: 'Creación de ítems, borrado protegido por lectura previa y cierre de procesos.',
  },
];

export const MCP_PERMISSIONS: McpPermissionSpec[] = [
  {
    id: 'read_clipboard',
    category: 'read',
    title: 'Leer historial del portapapeles',
    description: 'Busca copias recientes y fijadas. Excluye automáticamente ítems marcados como ocultos por gestores de contraseñas.',
    tools: ['clipboard_search', 'clipboard_recent'],
    sensitiveApproval: false,
  },
  {
    id: 'read_files_shelf',
    category: 'read',
    title: 'Leer archivos en Bandeja (Shelf)',
    description: 'Lista y localiza archivos depositados en el File Tray del Notch.',
    tools: ['shelf_list', 'shelf_inspect'],
    sensitiveApproval: true,
  },
  {
    id: 'read_calendar_todo_notes',
    category: 'read',
    title: 'Leer agenda, tareas y notas',
    description: 'Consulta eventos próximos, lista de tareas y notas sincronizadas.',
    tools: ['agenda_list', 'todo_list', 'notes_read'],
    sensitiveApproval: false,
  },
  {
    id: 'control_timers_awake',
    category: 'control',
    title: 'Controlar Pomodoro, hidratación y Stay Awake',
    description: 'Inicia, pausa o detiene Pomodoro, recordatorios de agua y prevención de suspensión.',
    tools: ['pomodoro_control', 'stay_awake_set', 'water_log'],
    sensitiveApproval: false,
  },
  {
    id: 'show_notch_alerts',
    category: 'control',
    title: 'Mostrar alertas en el Notch',
    description: 'Envía avisos visuales directos al Notch (ideal al terminar builds o pruebas).',
    tools: ['notch_notify', 'notch_status_banner'],
    sensitiveApproval: false,
  },
  {
    id: 'control_media_audio',
    category: 'control',
    title: 'Controlar multimedia y mezclador WASAPI',
    description: 'Reproduce, pausa, cambia de pista y ajusta el volumen por aplicación.',
    tools: ['media_control', 'audio_mixer_set'],
    sensitiveApproval: false,
  },
  {
    id: 'change_notch_settings',
    category: 'control',
    title: 'Leer y ajustar preferencias del Notch',
    description: 'Modifica estilo de carcasa, escala o dock flotante. Nunca accede a bóveda ni credenciales.',
    tools: ['settings_get', 'settings_patch'],
    sensitiveApproval: false,
  },
  {
    id: 'manage_plugins',
    category: 'automation',
    title: 'Explorar y gestionar complementos',
    description: 'Consulta módulos instalados y activa o desactiva complementos de Luixiang.',
    tools: ['plugins_list', 'plugins_toggle'],
    sensitiveApproval: true,
  },
  {
    id: 'capture_ocr',
    category: 'automation',
    title: 'Capturar pantalla y extraer texto (OCR)',
    description: 'Usa Windows Media OCR para reconocer texto en pantalla bajo aprobación explícita.',
    tools: ['screen_capture_ocr'],
    sensitiveApproval: true,
  },
  {
    id: 'dev_ports_telemetry',
    category: 'read',
    title: 'Consultar telemetría y cuotas IA',
    description: 'Lee CPU/RAM/GPU y consumo de cuotas de desarrollo.',
    tools: ['telemetry_snapshot', 'ai_quotas_read'],
    sensitiveApproval: false,
  },
  {
    id: 'run_quick_actions',
    category: 'automation',
    title: 'Ejecutar acciones rápidas y Action Ring',
    description: 'Dispara atajos registrados y flujos del anillo de acciones bajo confirmación.',
    tools: ['quick_action_run', 'ring_preset_trigger'],
    sensitiveApproval: true,
  },
  {
    id: 'create_items',
    category: 'critical',
    title: 'Crear notas, tareas y añadir a File Tray',
    description: 'Agrega nuevas tareas, notas rápidas o referencias de archivos a la bandeja.',
    tools: ['todo_create', 'notes_upsert', 'shelf_add'],
    sensitiveApproval: false,
  },
  {
    id: 'delete_clear_items',
    category: 'critical',
    title: 'Borrar ítems o limpiar File Tray',
    description: 'Nunca opera aislado: exige tener activo al menos un permiso de lectura y pide aprobación cada vez.',
    tools: ['items_delete', 'shelf_clear'],
    sensitiveApproval: true,
    requiresAnyOf: [
      'read_clipboard',
      'read_files_shelf',
      'read_calendar_todo_notes',
      'dev_ports_telemetry',
    ],
  },
];

export const MCP_CLIENTS: McpClientSpec[] = [
  {
    id: 'claude_desktop',
    name: 'Claude Desktop',
    configPath: '%APPDATA%\\Claude\\claude_desktop_config.json',
    supportsHooks: false,
    startupTimeoutSec: MCP_CLIENT_STARTUP_TIMEOUT_SEC,
    toolTimeoutSec: MCP_CLIENT_TOOL_TIMEOUT_SEC,
  },
  {
    id: 'claude_code',
    name: 'Claude Code',
    configPath: 'claude mcp add --scope user luixiang -- luixiang-mcp.exe',
    supportsHooks: true,
    startupTimeoutSec: MCP_CLIENT_STARTUP_TIMEOUT_SEC,
    toolTimeoutSec: MCP_CLIENT_TOOL_TIMEOUT_SEC,
  },
  {
    id: 'cursor',
    name: 'Cursor',
    configPath: '%USERPROFILE%\\.cursor\\mcp.json',
    supportsHooks: true,
    startupTimeoutSec: MCP_CLIENT_STARTUP_TIMEOUT_SEC,
    toolTimeoutSec: MCP_CLIENT_TOOL_TIMEOUT_SEC,
  },
  {
    id: 'codex',
    name: 'Codex',
    configPath: '%USERPROFILE%\\.codex\\config.toml',
    supportsHooks: true,
    startupTimeoutSec: MCP_CLIENT_STARTUP_TIMEOUT_SEC,
    toolTimeoutSec: MCP_CLIENT_TOOL_TIMEOUT_SEC,
  },
  {
    id: 'antigravity',
    name: 'Antigravity',
    configPath: '%USERPROFILE%\\.gemini\\antigravity\\mcp_config.json',
    supportsHooks: true,
    startupTimeoutSec: MCP_CLIENT_STARTUP_TIMEOUT_SEC,
    toolTimeoutSec: MCP_CLIENT_TOOL_TIMEOUT_SEC,
  },
];

const SCRIPT_RUNNER_BINARIES = new Set([
  'node',
  'node.exe',
  'python',
  'python.exe',
  'python3',
  'python3.exe',
  'pwsh',
  'pwsh.exe',
  'powershell',
  'powershell.exe',
  'cmd',
  'cmd.exe',
  'deno',
  'deno.exe',
  'bun',
  'bun.exe',
]);

export const EXCLUDED_CLIPBOARD_FORMATS = [
  'ExcludeClipboardContentFromMonitorProcessing',
  'CanIncludeInClipboardHistory',
  'org.nspasteboard.ConcealedType',
] as const;

export const STRICTLY_EXCLUDED_DATA_DOMAINS = [
  'Windows Credential Manager (luixiang/gemini_api, luixiang/deskdeck_bridge_token)',
  'Claves de emparejamiento TLS / Ed25519 de Android',
  'Copias marcadas como ocultas por gestores de contraseñas (ExcludeClipboardContentFromMonitorProcessing)',
  'Licencia, datos de cuenta o facturación',
] as const;

export function createDefaultAndroidBridgeConfig(): AndroidBridgeConfig {
  const capabilities = {} as Record<AndroidSyncCapabilityId, boolean>;
  for (const cap of ANDROID_SYNC_CAPABILITIES) {
    capabilities[cap.id] = cap.defaultEnabled;
  }

  return {
    enabled: false,
    autoStartWithNotch: false,
    transport: 'usb_adb',
    port: 8765,
    lanHostHint: '192.168.1.42',
    requireNotchConfirmForPowerAndKill: true,
    capabilities,
    pairedDevices: [
      {
        id: 'deskdeck-pixel-01',
        name: 'Pixel Fold · DeskDeck',
        model: 'Android 15 · Ktor Bridge',
        transport: 'usb_adb',
        fingerprintShort: '9E:4A:1C:7B',
        protocolVersion: '1.2',
        lastSeenLabel: 'Listo vía adb reverse',
        connected: false,
      },
    ],
  };
}

export function createDefaultMcpServerConfig(): McpServerConfig {
  const permissions = {} as Record<McpPermissionId, boolean>;
  for (const perm of MCP_PERMISSIONS) {
    permissions[perm.id] = false;
  }

  return {
    enabled: false,
    autoLaunchHelper: true,
    requireApprovalOnSensitive: true,
    mirrorApprovalsToAndroid: true,
    autoDenyOnSessionLock: true,
    approvalTimeoutSec: MCP_APPROVAL_TIMEOUT_SEC,
    permissions,
    connectedClients: {
      claude_desktop: false,
      claude_code: false,
      cursor: false,
      codex: false,
      antigravity: false,
    },
  };
}

export function createInitialAuditEntries(): ConnectionAuditEntry[] {
  return [];
}

/**
 * Checks if a permission's prerequisite permissions are currently satisfied.
 */
export function canEnableMcpPermission(
  permissions: Record<McpPermissionId, boolean>,
  permissionId: McpPermissionId
): boolean {
  const spec = MCP_PERMISSIONS.find((p) => p.id === permissionId);
  if (!spec || !spec.requiresAnyOf || spec.requiresAnyOf.length === 0) {
    return true;
  }
  return spec.requiresAnyOf.some((req) => Boolean(permissions[req]));
}

/**
 * Toggles an MCP permission while enforcing strict dependency invariants:
 * - Cannot enable `delete_clear_items` without at least one matching read permission.
 * - Disabling the last matching read permission automatically disables `delete_clear_items`.
 */
export function toggleMcpPermissionWithDependencies(
  current: Record<McpPermissionId, boolean>,
  permissionId: McpPermissionId
): {
  next: Record<McpPermissionId, boolean>;
  changed: boolean;
  blockedReason: string | null;
  autoDisabled: McpPermissionId[];
} {
  const targetVal = !current[permissionId];
  if (targetVal && !canEnableMcpPermission(current, permissionId)) {
    return {
      next: current,
      changed: false,
      blockedReason:
        'Activa primero al menos un permiso de lectura (portapapeles, bandeja, notas o puertos) antes de habilitar borrado.',
      autoDisabled: [],
    };
  }

  const next: Record<McpPermissionId, boolean> = {
    ...current,
    [permissionId]: targetVal,
  };
  const autoDisabled: McpPermissionId[] = [];

  for (const spec of MCP_PERMISSIONS) {
    if (next[spec.id] && !canEnableMcpPermission(next, spec.id)) {
      next[spec.id] = false;
      autoDisabled.push(spec.id);
    }
  }

  return {
    next,
    changed: true,
    blockedReason: null,
    autoDisabled,
  };
}

/**
 * Returns the exact list of MCP tool names visible in `tools/list`.
 * When the server is OFF, zero tools are exposed.
 */
export function getVisibleMcpTools(config: McpServerConfig): string[] {
  if (!config.enabled) return [];
  const tools: string[] = [];
  for (const spec of MCP_PERMISSIONS) {
    if (config.permissions[spec.id]) {
      tools.push(...spec.tools);
    }
  }
  return tools;
}

export function countActiveMcpPermissions(config: McpServerConfig): number {
  if (!config.enabled) return 0;
  return MCP_PERMISSIONS.filter((p) => config.permissions[p.id]).length;
}

/**
 * Applies a quick permission preset while strictly preserving security invariants.
 */
export function applyMcpPermissionPreset(
  presetId: McpPermissionPresetId
): Record<McpPermissionId, boolean> {
  const next = Object.fromEntries(
    MCP_PERMISSIONS.map((perm) => [perm.id, false])
  ) as Record<McpPermissionId, boolean>;

  if (presetId === 'revoke_all') {
    return next;
  }

  if (presetId === 'read_only') {
    for (const perm of MCP_PERMISSIONS) {
      if (perm.category === 'read') {
        next[perm.id] = true;
      }
    }
    return next;
  }

  // 'productivity': read + safe daily controls & creation; leaves OCR, plugins, quick actions, settings & delete OFF
  const productivityIds: McpPermissionId[] = [
    'read_clipboard',
    'read_files_shelf',
    'read_calendar_todo_notes',
    'dev_ports_telemetry',
    'control_timers_awake',
    'show_notch_alerts',
    'control_media_audio',
    'create_items',
  ];
  for (const id of productivityIds) {
    next[id] = true;
  }
  return next;
}

/**
 * Identifies whether a parent client executable is a generic script runner
 * (which requires an explicit security warning per Droppy MCP best practices).
 */
export function classifyMcpClientExecutable(executablePath: string): ExecutableTrustReport {
  const normalized = executablePath.trim().replace(/\\/g, '/');
  const basename = (normalized.split('/').pop() ?? '').toLowerCase();
  const isScriptRunner = SCRIPT_RUNNER_BINARIES.has(basename);
  return {
    executable: basename || executablePath,
    isScriptRunner,
    warning: isScriptRunner
      ? `Advertencia de intérprete (${basename}): aprobar un script runner concede acceso a cualquier script que ejecute bajo este binario.`
      : null,
  };
}

/**
 * Generates ready-to-paste client configuration with safe backup guidance and
 * 30s startup / 180s tool timeouts so agents wait during the 120s Notch approval window.
 */
export function generateMcpClientSnippet(clientId: McpClientId): string {
  const helperPath = 'C:\\\\Program Files\\\\Luixiang\\\\helpers\\\\luixiang-mcp.exe';

  if (clientId === 'codex') {
    return `# Backup previo automático: config.toml.bak
[mcp_servers.luixiang]
command = "${helperPath}"
args = ["--stdio"]
startup_timeout_sec = ${MCP_CLIENT_STARTUP_TIMEOUT_SEC}
tool_timeout_sec = ${MCP_CLIENT_TOOL_TIMEOUT_SEC}`;
  }

  if (clientId === 'claude_code') {
    return `# Registro local (stdio, cero puertos abiertos) + Hook opcional de aprobación en Notch
claude mcp add --scope user luixiang -- "${helperPath}" --stdio

# Hook opcional (~/.claude/settings.json) para espejar Deny/Allow en Notch + Android:
# "PermissionRequest": [{ "command": "${helperPath} --hook-approve" }]`;
  }

  if (clientId === 'cursor') {
    return `// Backup previo automático: ~/.cursor/mcp.json.bak
{
  "mcpServers": {
    "luixiang": {
      "command": "${helperPath}",
      "args": ["--stdio"],
      "timeout": ${MCP_CLIENT_TOOL_TIMEOUT_SEC * 1000}
    }
  }
}`;
  }

  if (clientId === 'antigravity') {
    return `// Backup previo automático: mcp_config.json.bak
{
  "mcpServers": {
    "luixiang": {
      "command": "${helperPath}",
      "args": ["--stdio"],
      "startupTimeoutSec": ${MCP_CLIENT_STARTUP_TIMEOUT_SEC},
      "toolTimeoutSec": ${MCP_CLIENT_TOOL_TIMEOUT_SEC}
    }
  }
}`;
  }

  // claude_desktop
  return `// Backup previo automático: claude_desktop_config.json.bak
{
  "mcpServers": {
    "luixiang": {
      "command": "${helperPath}",
      "args": ["--stdio"]
    }
  }
}`;
}

/**
 * Validates whether a host is strictly local/loopback or private RFC 1918 LAN (.local).
 * Mirrors DeskDeck's BridgeEndpointValidator so public IPs/domains are always blocked.
 */
export function isPrivateOrLoopbackHost(rawHost: string): {
  allowed: boolean;
  isLoopback: boolean;
  normalizedHost: string;
} {
  const trimmed = rawHost.trim().toLowerCase();
  if (!trimmed || trimmed.includes('://') || trimmed.includes('/') || trimmed.includes('@')) {
    return { allowed: false, isLoopback: false, normalizedHost: trimmed };
  }

  // Strip optional :port (handling IPv6 bracketed [::1]:8765)
  let hostOnly = trimmed;
  if (hostOnly.startsWith('[')) {
    const closeIdx = hostOnly.indexOf(']');
    if (closeIdx === -1) return { allowed: false, isLoopback: false, normalizedHost: trimmed };
    hostOnly = hostOnly.slice(1, closeIdx);
  } else {
    const colonCount = (hostOnly.match(/:/g) ?? []).length;
    if (colonCount === 1) {
      hostOnly = hostOnly.split(':')[0];
    }
  }

  if (hostOnly === '127.0.0.1' || hostOnly === 'localhost' || hostOnly === '::1') {
    return { allowed: true, isLoopback: true, normalizedHost: hostOnly };
  }

  if (hostOnly.endsWith('.local') && /^[a-z0-9-]+(\.[a-z0-9-]+)*\.local$/.test(hostOnly)) {
    return { allowed: true, isLoopback: false, normalizedHost: hostOnly };
  }

  const ipv4Match = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(hostOnly);
  if (!ipv4Match) {
    return { allowed: false, isLoopback: false, normalizedHost: hostOnly };
  }

  const octets = ipv4Match.slice(1).map((n) => Number(n));
  if (octets.some((o) => Number.isNaN(o) || o < 0 || o > 255)) {
    return { allowed: false, isLoopback: false, normalizedHost: hostOnly };
  }

  const [a, b] = octets;
  if (a === 127) return { allowed: true, isLoopback: true, normalizedHost: hostOnly };
  if (a === 10) return { allowed: true, isLoopback: false, normalizedHost: hostOnly };
  if (a === 172 && b >= 16 && b <= 31) {
    return { allowed: true, isLoopback: false, normalizedHost: hostOnly };
  }
  if (a === 192 && b === 168) return { allowed: true, isLoopback: false, normalizedHost: hostOnly };
  if (a === 169 && b === 254) return { allowed: true, isLoopback: false, normalizedHost: hostOnly };

  return { allowed: false, isLoopback: false, normalizedHost: hostOnly };
}

/**
 * Evaluates inbound DeskDeck Bridge HTTP/WebSocket security guards:
 * 1. Rejects any request carrying a browser `Origin` header (blocks CSWSH / cross-origin localhost probing).
 * 2. Rejects query-string tokens (`?token=...`).
 * 3. Validates `Host` strictly against loopback or private RFC 1918 LAN.
 * 4. Requires TLS (`wss://` / `https://`) when operating in LAN mode.
 * 5. Requires `Authorization: Bearer <token>` header.
 */
export function evaluateDeskDeckRequestSecurity(
  req: DeskDeckRequestHeaders
): SecurityValidationResult {
  if (req.origin && req.origin.trim().length > 0) {
    return {
      allowed: false,
      code: 'ORIGIN_HEADER_BLOCKED',
      reason: 'Petición rechazada: el Bridge bloquea headers Origin provenientes de navegadores.',
    };
  }

  if (req.queryHasToken) {
    return {
      allowed: false,
      code: 'QUERY_TOKEN_FORBIDDEN',
      reason: 'Nunca se aceptan tokens en la URL; usa el header Authorization: Bearer.',
    };
  }

  const hostCheck = isPrivateOrLoopbackHost(req.host);
  if (!hostCheck.allowed) {
    return {
      allowed: false,
      code: 'PUBLIC_HOST_BLOCKED',
      reason: 'Host rechazado: solo se permiten direcciones loopback (127.0.0.1) o LAN privada RFC 1918.',
    };
  }

  if (!req.isLanMode && !hostCheck.isLoopback) {
    return {
      allowed: false,
      code: 'INVALID_HOST_HEADER',
      reason: 'En modo USB (adb reverse) solo se acepta Host loopback 127.0.0.1.',
    };
  }

  if (req.isLanMode && !req.isTls) {
    return {
      allowed: false,
      code: 'LAN_REQUIRES_TLS',
      reason: 'El modo Wi-Fi LAN exige TLS 1.3 (wss://) con certificado fijado por QR.',
    };
  }

  const auth = (req.authorization ?? '').trim();
  if (!auth.startsWith('Bearer ') || auth.slice('Bearer '.length).trim().length < 8) {
    return {
      allowed: false,
      code: 'MISSING_BEARER_TOKEN',
      reason: 'Falta header Authorization: Bearer válido (verificado en tiempo constante desde DPAPI).',
    };
  }

  return {
    allowed: true,
    code: 'OK',
    reason: req.isLanMode
      ? 'Sesión Wi-Fi LAN verificada sobre TLS 1.3 + Bearer DPAPI.'
      : 'Sesión USB loopback verificada sobre 127.0.0.1 + Bearer DPAPI.',
  };
}

/**
 * Checks whether a Windows clipboard format list indicates a password-manager concealed item.
 */
export function isClipboardPayloadConcealed(formats: string[]): boolean {
  const lower = new Set(formats.map((f) => f.trim().toLowerCase()));
  return EXCLUDED_CLIPBOARD_FORMATS.some((fmt) => lower.has(fmt.toLowerCase()));
}

/**
 * Generates an ephemeral, non-secret QR pairing session (60s TTL) for DeskDeck Wi-Fi WSS pinning.
 * Notice: no raw API secret or bearer token is embedded in browser state; the real pairing nonce
 * is minted by Windows Rust + DPAPI on desktop.
 */
export function createEphemeralQrPairingSession(
  hostHint: string,
  port: number,
  seedCounter: number
): QrPairingSession {
  const hexByte = (n: number) => ((n & 0xff) >>> 0).toString(16).toUpperCase().padStart(2, '0');
  const bytes: string[] = [];
  let h = (0x811c9dc5 ^ (seedCounter * 2654435761)) >>> 0;
  for (let i = 0; i < 8; i++) {
    h = Math.imul(h ^ (port + i * 31), 0x01000193) >>> 0;
    bytes.push(hexByte(h >>> 16));
  }
  const sessionId = `pair-${(seedCounter + 1000).toString(36)}`;
  return {
    sessionId,
    hostHint,
    port,
    fingerprintSha256: bytes.join(':'),
    vaultSlot: DESKDECK_VAULT_SLOT,
    remainingSec: QR_PAIRING_TTL_SEC,
    expired: false,
  };
}

export { encodeQrMatrix } from './qrCode';

/**
 * Serializes an ephemeral Wi-Fi LAN QR pairing session into the exact JSON schema
 * expected by DeskDeck Android's `QrPairingParser` (Protocol v1.2).
 * Never includes plaintext Bearer tokens.
 */
export function buildPairingQrPayloadJson(session: QrPairingSession): string {
  const compactSha256 = session.fingerprintSha256.replace(/[^0-9a-fA-F]/g, '').toUpperCase();
  const payload = {
    v: '1.2',
    sessionId: session.sessionId,
    host: session.hostHint,
    port: session.port,
    service: '_luixiang._tcp.local',
    certSha256: compactSha256 || session.fingerprintSha256,
    vaultSlot: session.vaultSlot || DESKDECK_VAULT_SLOT,
    expiresInSec: Math.max(1, Math.round(session.remainingSec || QR_PAIRING_TTL_SEC)),
  };
  return JSON.stringify(payload);
}

/**
 * Builds a deterministic 21x21 boolean QR-style matrix for clean SVG rendering of pairing metadata.
 */
export function buildDeterministicQrMatrix(seedText: string): boolean[][] {
  const size = 21;
  const grid: boolean[][] = Array.from({ length: size }, () =>
    Array.from({ length: size }, () => false)
  );

  const drawFinder = (ox: number, oy: number) => {
    for (let r = 0; r < 7; r++) {
      for (let c = 0; c < 7; c++) {
        const isBorder = r === 0 || r === 6 || c === 0 || c === 6;
        const isCenter = r >= 2 && r <= 4 && c >= 2 && c <= 4;
        grid[oy + r][ox + c] = isBorder || isCenter;
      }
    }
  };

  drawFinder(0, 0);
  drawFinder(size - 7, 0);
  drawFinder(0, size - 7);

  let hash = 2166136261;
  for (let i = 0; i < seedText.length; i++) {
    hash ^= seedText.charCodeAt(i);
    hash = Math.imul(hash, 16777619) >>> 0;
  }

  for (let r = 0; r < size; r++) {
    for (let c = 0; c < size; c++) {
      const inTopLeft = r < 8 && c < 8;
      const inTopRight = r < 8 && c >= size - 8;
      const inBottomLeft = r >= size - 8 && c < 8;
      if (inTopLeft || inTopRight || inBottomLeft) continue;
      if (r === 6 || c === 6) {
        grid[r][c] = (r + c) % 2 === 0;
        continue;
      }
      hash ^= (r * 31 + c * 17) >>> 0;
      hash = Math.imul(hash, 16777619) >>> 0;
      grid[r][c] = (hash & 1) === 1;
    }
  }

  return grid;
}

export function tickAgentPromptCountdown(
  prompt: AgentPromptRequest,
  elapsedSec = 1
): AgentPromptRequest {
  if (prompt.resolution !== 'pending') return prompt;
  const nextRemaining = Math.max(0, prompt.remainingSec - Math.max(0, elapsedSec));
  if (nextRemaining === 0) {
    return {
      ...prompt,
      remainingSec: 0,
      resolution: 'expired',
    };
  }
  return {
    ...prompt,
    remainingSec: nextRemaining,
  };
}

export function resolveAgentPrompt(
  prompt: AgentPromptRequest,
  decision: 'allow' | 'always_allow' | 'deny' | 'choice' | 'lock_session',
  choiceLabel?: string
): AgentPromptRequest {
  if (prompt.resolution !== 'pending') return prompt;

  if (decision === 'lock_session') {
    return { ...prompt, resolution: 'locked_out' };
  }
  if (decision === 'deny') {
    return { ...prompt, resolution: 'denied' };
  }
  if (decision === 'always_allow') {
    return { ...prompt, resolution: 'always_allowed' };
  }
  if (decision === 'choice') {
    return {
      ...prompt,
      resolution: 'choice_selected',
      selectedChoice: choiceLabel ?? prompt.choices?.[0],
    };
  }
  return { ...prompt, resolution: 'allowed' };
}

export type AuditChannelFilter = 'all' | AuditChannel;
export type AuditOutcomeFilter = 'all' | AuditOutcome;

export function filterConnectionAuditEntries(
  entries: ConnectionAuditEntry[],
  channel: AuditChannelFilter,
  outcome: AuditOutcomeFilter
): ConnectionAuditEntry[] {
  return entries.filter((entry) => {
    if (channel !== 'all' && entry.channel !== channel) return false;
    if (outcome !== 'all' && entry.outcome !== outcome) return false;
    return true;
  });
}

export function countAuditOutcomes(
  entries: ConnectionAuditEntry[]
): Record<AuditOutcomeFilter, number> {
  const counts: Record<AuditOutcomeFilter, number> = {
    all: entries.length,
    ok: 0,
    denied: 0,
    expired: 0,
    blocked: 0,
  };
  for (const entry of entries) {
    counts[entry.outcome] += 1;
  }
  return counts;
}

/**
 * Creates a strictly zero-payload Activity audit entry (never stores arguments or content).
 */
export function createZeroPayloadAuditEntry(params: {
  id: string;
  timestamp: string;
  channel: AuditChannel;
  client: string;
  action: string;
  outcome: AuditOutcome;
}): ConnectionAuditEntry {
  return {
    id: params.id,
    timestamp: params.timestamp,
    channel: params.channel,
    client: params.client,
    action: params.action,
    outcome: params.outcome,
    payloadStored: false,
  };
}
