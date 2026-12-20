export const DEFAULT_CAMERA_VOICE_SHORTCUT_KEY = 'Ctrl+K';

export type NotchQuickActionId =
  | 'camera_voice'
  | 'open_camera'
  | 'toggle_expand'
  | 'play_pause'
  | 'start_dictation'
  | 'toggle_clipboard';

export interface QuickActionShortcutDefinition {
  id: NotchQuickActionId;
  title: string;
  description: string;
  defaultShortcut: string;
}

export const QUICK_ACTION_SHORTCUT_DEFINITIONS: ReadonlyArray<QuickActionShortcutDefinition> = [
  {
    id: 'camera_voice',
    title: 'Comando de voz «Abrir cámara»',
    description: 'Activa el reconocimiento de voz rápido para desplegar Face Camera.',
    defaultShortcut: DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
  },
  {
    id: 'open_camera',
    title: 'Abrir Face Camera directamente',
    description: 'Despliega de inmediato la vista de cámara en el notch superior.',
    defaultShortcut: 'Alt+F',
  },
  {
    id: 'toggle_expand',
    title: 'Expandir o fijar el notch superior',
    description: 'Alterna entre mantener el notch abierto o volver al modo reposo.',
    defaultShortcut: 'Alt+N',
  },
  {
    id: 'play_pause',
    title: 'Reproducir o pausar música',
    description: 'Alterna la reproducción de la pista activa y el ritmo del Living Glow.',
    defaultShortcut: 'Alt+P',
  },
  {
    id: 'start_dictation',
    title: 'Iniciar dictado de voz IA',
    description: 'Comienza la transcripción en la ubicación activa (Superior o Lateral).',
    defaultShortcut: 'Alt+D',
  },
  {
    id: 'toggle_clipboard',
    title: 'Mostrar u ocultar Portapapeles visual',
    description: 'Abre o cierra la tira rápida con el historial de portapapeles.',
    defaultShortcut: 'Ctrl+Shift+V',
  },
];

export const DEFAULT_QUICK_ACTION_SHORTCUTS: Record<NotchQuickActionId, string> = {
  camera_voice: DEFAULT_CAMERA_VOICE_SHORTCUT_KEY,
  open_camera: 'Alt+F',
  toggle_expand: 'Alt+N',
  play_pause: 'Alt+P',
  start_dictation: 'Alt+D',
  toggle_clipboard: 'Ctrl+Shift+V',
};

export interface CameraVoiceMatchResult {
  matched: boolean;
  normalized: string;
  canonicalCommand: 'Abrir cámara';
}

export interface ParsedCameraVoiceShortcut {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  key: string;
  canonical: string;
  tokens: string[];
}

export interface ShortcutKeyboardEventLike {
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  key: string;
  code?: string;
}

const IGNORED_MODIFIER_KEYS = new Set([
  'control',
  'shift',
  'alt',
  'meta',
  'altgraph',
  'capslock',
  'os',
  'super',
  'fn',
  'escape',
  'tab',
  'enter',
  'backspace',
  'delete',
  'space',
  ' ',
]);

/**
 * Parses a shortcut string into structured modifiers (`Ctrl`, `Alt`, `Ctrl+Shift`, `Alt+Shift`)
 * and a single alphanumeric key (`A-Z` or `0-9`). Supports legacy single-character strings like `'K'`.
 */
export function parseCameraVoiceShortcut(value: unknown): ParsedCameraVoiceShortcut | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  if (!trimmed) return null;

  // Backward compatibility: bare letter or digit (e.g. "K") normalizes to "Ctrl+K"
  if (/^[a-zA-Z0-9]$/.test(trimmed)) {
    const key = trimmed.toUpperCase();
    return {
      ctrl: true,
      alt: false,
      shift: false,
      key,
      canonical: `Ctrl+${key}`,
      tokens: ['Ctrl', key],
    };
  }

  const parts = trimmed
    .split('+')
    .map((part) => part.trim())
    .filter(Boolean);

  if (parts.length < 2 || parts.length > 3) return null;

  let ctrl = false;
  let alt = false;
  let shift = false;
  let mainKey: string | null = null;

  for (const part of parts) {
    const lower = part.toLowerCase();
    if (lower === 'ctrl' || lower === 'control' || lower === 'cmd' || lower === 'meta') {
      ctrl = true;
    } else if (lower === 'alt' || lower === 'option') {
      alt = true;
    } else if (lower === 'shift') {
      shift = true;
    } else if (/^[a-zA-Z0-9]$/.test(part) && mainKey === null) {
      mainKey = part.toUpperCase();
    } else {
      return null;
    }
  }

  // Require exclusively Ctrl or Alt as base modifier (with optional Shift), plus an A-Z/0-9 key
  if (!mainKey) return null;
  if ((ctrl && alt) || (!ctrl && !alt)) return null;

  const tokens: string[] = [];
  if (ctrl) tokens.push('Ctrl');
  if (alt) tokens.push('Alt');
  if (shift) tokens.push('Shift');
  tokens.push(mainKey);

  return {
    ctrl,
    alt,
    shift,
    key: mainKey,
    canonical: tokens.join('+'),
    tokens,
  };
}

/**
 * Normalizes a shortcut combination (`Ctrl`, `Alt`, `Ctrl+Shift`, or `Alt+Shift` + `A-Z`/`0-9`).
 */
export function normalizeCameraVoiceShortcutKey(
  value: unknown,
  fallback: string = DEFAULT_CAMERA_VOICE_SHORTCUT_KEY
): string {
  const parsed = parseCameraVoiceShortcut(value);
  if (parsed) return parsed.canonical;
  const parsedFallback = parseCameraVoiceShortcut(fallback);
  return parsedFallback ? parsedFallback.canonical : DEFAULT_CAMERA_VOICE_SHORTCUT_KEY;
}

/**
 * Formats the display label for the configured shortcut (e.g. `Ctrl+K`, `Alt+1`, `Ctrl+Shift+M`).
 */
export function formatCameraVoiceShortcutLabel(shortcut: string): string {
  return normalizeCameraVoiceShortcutKey(shortcut);
}

/**
 * Splits a normalized shortcut into individual keycap tokens (e.g. `['Ctrl', 'K']`, `['Alt', '1']`).
 */
export function splitCameraVoiceShortcutKeys(shortcut: string): string[] {
  const parsed = parseCameraVoiceShortcut(shortcut);
  return parsed ? parsed.tokens : ['Ctrl', 'K'];
}

/**
 * Normalizes a full map of custom quick-action shortcuts, preserving legacy `cameraVoiceShortcutKey`.
 */
export function normalizeQuickActionShortcuts(
  rawMap: unknown,
  legacyCameraShortcut?: unknown
): Record<NotchQuickActionId, string> {
  const source =
    rawMap && typeof rawMap === 'object' ? (rawMap as Partial<Record<NotchQuickActionId, unknown>>) : {};

  const result: Record<NotchQuickActionId, string> = {
    ...DEFAULT_QUICK_ACTION_SHORTCUTS,
  };

  for (const def of QUICK_ACTION_SHORTCUT_DEFINITIONS) {
    const candidate =
      def.id === 'camera_voice' && source.camera_voice === undefined
        ? legacyCameraShortcut
        : source[def.id];
    result[def.id] = normalizeCameraVoiceShortcutKey(candidate, def.defaultShortcut);
  }

  return result;
}

/**
 * Updates a quick-action shortcut while automatically swapping if another quick action already uses that key combination.
 */
export function assignQuickActionShortcut(
  current: Record<NotchQuickActionId, string>,
  actionId: NotchQuickActionId,
  nextShortcut: string
): {
  updated: Record<NotchQuickActionId, string>;
  swappedWith: NotchQuickActionId | null;
} {
  const normalizedNext = normalizeCameraVoiceShortcutKey(
    nextShortcut,
    DEFAULT_QUICK_ACTION_SHORTCUTS[actionId]
  );
  const previousForTarget = current[actionId] ?? DEFAULT_QUICK_ACTION_SHORTCUTS[actionId];
  const updated: Record<NotchQuickActionId, string> = { ...current };

  let swappedWith: NotchQuickActionId | null = null;
  for (const def of QUICK_ACTION_SHORTCUT_DEFINITIONS) {
    if (def.id !== actionId && updated[def.id] === normalizedNext) {
      updated[def.id] = previousForTarget;
      swappedWith = def.id;
      break;
    }
  }

  updated[actionId] = normalizedNext;
  return { updated, swappedWith };
}

/**
 * Extracts an alphanumeric key (`A-Z` or `0-9`) from a keyboard event using `code` first, then `key`.
 */
export function extractAlphanumericKeyFromEvent(e: {
  key: string;
  code?: string;
}): string | null {
  const rawKey = typeof e.key === 'string' ? e.key : '';
  if (IGNORED_MODIFIER_KEYS.has(rawKey.toLowerCase())) {
    return null;
  }

  if (typeof e.code === 'string' && e.code.length > 0) {
    const letterMatch = /^Key([A-Z])$/i.exec(e.code);
    if (letterMatch) {
      return letterMatch[1].toUpperCase();
    }
    const digitMatch = /^(?:Digit|Numpad)([0-9])$/i.exec(e.code);
    if (digitMatch) {
      return digitMatch[1];
    }
  }

  if (/^[a-zA-Z0-9]$/.test(rawKey)) {
    return rawKey.toUpperCase();
  }

  return null;
}

/**
 * Captures a valid shortcut combination (`Ctrl`, `Alt`, `Ctrl+Shift`, or `Alt+Shift` + `A-Z`/`0-9`)
 * from a KeyboardEvent during click-to-record capture. Returns `null` if the keypress is incomplete or invalid.
 */
export function captureCameraVoiceShortcutFromEvent(
  e: ShortcutKeyboardEventLike
): string | null {
  const alphaKey = extractAlphanumericKeyFromEvent(e);
  if (!alphaKey) return null;

  const hasCtrl = Boolean(e.ctrlKey || e.metaKey);
  const hasAlt = Boolean(e.altKey);
  const hasShift = Boolean(e.shiftKey);

  // Require either Ctrl or Alt (not both simultaneously, and not bare key or Shift alone)
  if ((hasCtrl && hasAlt) || (!hasCtrl && !hasAlt)) {
    return null;
  }

  const tokens: string[] = [];
  if (hasCtrl) tokens.push('Ctrl');
  if (hasAlt) tokens.push('Alt');
  if (hasShift) tokens.push('Shift');
  tokens.push(alphaKey);

  return tokens.join('+');
}

/**
 * Returns a live modifier preview string while the user holds modifier keys during recording
 * (e.g. `Ctrl + …`, `Alt + …`, `Ctrl + Shift + …`), or `null` if no valid modifier combination is held.
 */
export function formatLiveModifierPreview(e: {
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}): string | null {
  const hasCtrl = Boolean(e.ctrlKey || e.metaKey);
  const hasAlt = Boolean(e.altKey);
  const hasShift = Boolean(e.shiftKey);

  if (hasCtrl && !hasAlt) {
    return hasShift ? 'Ctrl + Shift + …' : 'Ctrl + …';
  }
  if (hasAlt && !hasCtrl) {
    return hasShift ? 'Alt + Shift + …' : 'Alt + …';
  }
  return null;
}

/**
 * Evaluates whether a keyboard event matches the configured shortcut.
 */
export function doesKeyEventMatchCameraShortcut(
  e: ShortcutKeyboardEventLike,
  shortcut: string
): boolean {
  const normalized = normalizeCameraVoiceShortcutKey(shortcut);
  const captured = captureCameraVoiceShortcutFromEvent(e);
  return captured !== null && captured === normalized;
}

/**
 * Finds which quick action (if any) matches a keyboard event.
 */
export function findMatchingQuickActionShortcut(
  e: ShortcutKeyboardEventLike,
  shortcuts: Record<NotchQuickActionId, string>
): NotchQuickActionId | null {
  const captured = captureCameraVoiceShortcutFromEvent(e);
  if (!captured) return null;

  for (const def of QUICK_ACTION_SHORTCUT_DEFINITIONS) {
    const normalized = normalizeCameraVoiceShortcutKey(
      shortcuts[def.id],
      def.defaultShortcut
    );
    if (captured === normalized) {
      return def.id;
    }
  }
  return null;
}

/**
 * Strips diacritics and punctuation to evaluate spoken phrases reliably in Spanish and English.
 */
export function normalizeVoiceTranscript(raw: string): string {
  return raw
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9\s]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

const CAMERA_COMMAND_PATTERNS: ReadonlyArray<RegExp> = [
  /\b(abrir|abre|abreme|activar|activa|encender|enciende|mostrar|muestra|iniciar|inicia|poner|pon|ir a|ver)\b.*\b(camara|webcam|face cam|face camera)\b/,
  /\b(open|start|show|launch|enable|turn on)\b.*\b(camera|webcam|face cam|face camera)\b/,
  /^(abrir camara|abre la camara|camara|face camera|face cam|open camera)$/,
];

/**
 * Evaluates whether a spoken transcript matches the voice command to open the Face Camera module.
 */
export function matchCameraVoiceCommand(transcript: string): CameraVoiceMatchResult {
  const normalized = normalizeVoiceTranscript(transcript);
  if (!normalized) {
    return {
      matched: false,
      normalized: '',
      canonicalCommand: 'Abrir cámara',
    };
  }

  const matched = CAMERA_COMMAND_PATTERNS.some((pattern) => pattern.test(normalized));
  return {
    matched,
    normalized,
    canonicalCommand: 'Abrir cámara',
  };
}
