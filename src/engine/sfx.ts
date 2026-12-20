import type { NotchSfxConfig, SfxCategoryId, SfxEventId } from '../config/types';

export const SFX_STORAGE_KEY = 'luixiang_sfx_config_v1';

export const DEFAULT_NOTCH_SFX_CONFIG: NotchSfxConfig = {
  enabled: true,
  volume: 45,
  respectSilentFocus: true,
  categories: {
    moduleOpen: true,
    notifications: true,
    actionRing: true,
    dictation: true,
    clipboard: true,
    battery: true,
  },
};

export interface GlassMarimbaNote {
  freqHz: number;
  harmonicRatio: number;
  harmonicGain: number;
  delaySec: number;
  attackSec: number;
  decaySec: number;
  gainScale: number;
}

export interface SfxCategoryMeta {
  id: SfxCategoryId;
  previewEvent: SfxEventId;
  title: string;
  description: string;
  triggerSummary: string;
  cooldownMs: number;
}

export const SFX_CATEGORY_DEFINITIONS: SfxCategoryMeta[] = [
  {
    id: 'moduleOpen',
    previewEvent: 'module_open',
    title: 'Apertura de módulos del notch',
    description: 'Acorde cristalino suave al expandir el notch superior hacia cualquier módulo activo.',
    triggerSummary: 'isExpanded: false → true',
    cooldownMs: 140,
  },
  {
    id: 'notifications',
    previewEvent: 'notification',
    title: 'Notificaciones y agentes',
    description: 'Doble campanilla Glass Marimba limpia al recibir avisos del sistema, cola o solicitudes de agentes.',
    triggerSummary: 'notif / queue / agents',
    cooldownMs: 180,
  },
  {
    id: 'actionRing',
    previewEvent: 'action_ring',
    title: 'Despliegue del Action Ring',
    description: 'Intervalo ascendente rápido en quinta justa cuando se abre el menú radial.',
    triggerSummary: 'actionRingOpen: false → true',
    cooldownMs: 120,
  },
  {
    id: 'dictation',
    previewEvent: 'dictation_start',
    title: 'Dictado IA (inicio y pegado)',
    description: 'Pulso focal breve al iniciar escucha y cierre armónico cálido al copiar texto limpio.',
    triggerSummary: 'dict_listening / dict_pasted',
    cooldownMs: 160,
  },
  {
    id: 'clipboard',
    previewEvent: 'clipboard_open',
    title: 'Portapapeles visual',
    description: 'Toque vítreo ultra corto al desplegar o consultar tarjetas recientes.',
    triggerSummary: 'clipboardOpen: false → true',
    cooldownMs: 110,
  },
  {
    id: 'battery',
    previewEvent: 'pomodoro_done',
    title: 'Pomodoro y confirmaciones',
    description: 'Acorde ascendente suave al finalizar ciclos de enfoque o verificar biometría.',
    triggerSummary: 'pomodoro_done / hello_verified',
    cooldownMs: 220,
  },
];

export function normalizeNotchSfxConfig(raw: unknown): NotchSfxConfig {
  if (!raw || typeof raw !== 'object') {
    return {
      ...DEFAULT_NOTCH_SFX_CONFIG,
      categories: { ...DEFAULT_NOTCH_SFX_CONFIG.categories },
    };
  }
  const obj = raw as Partial<NotchSfxConfig>;
  const rawVolume = typeof obj.volume === 'number' && Number.isFinite(obj.volume)
    ? obj.volume
    : DEFAULT_NOTCH_SFX_CONFIG.volume;
  const volume = Math.max(0, Math.min(100, Math.round(rawVolume)));
  const rawCats = (obj.categories && typeof obj.categories === 'object'
    ? obj.categories
    : {}) as Partial<Record<SfxCategoryId, unknown>>;

  return {
    enabled: typeof obj.enabled === 'boolean' ? obj.enabled : DEFAULT_NOTCH_SFX_CONFIG.enabled,
    volume,
    respectSilentFocus:
      typeof obj.respectSilentFocus === 'boolean'
        ? obj.respectSilentFocus
        : DEFAULT_NOTCH_SFX_CONFIG.respectSilentFocus,
    categories: {
      moduleOpen:
        typeof rawCats.moduleOpen === 'boolean'
          ? rawCats.moduleOpen
          : DEFAULT_NOTCH_SFX_CONFIG.categories.moduleOpen,
      notifications:
        typeof rawCats.notifications === 'boolean'
          ? rawCats.notifications
          : DEFAULT_NOTCH_SFX_CONFIG.categories.notifications,
      actionRing:
        typeof rawCats.actionRing === 'boolean'
          ? rawCats.actionRing
          : DEFAULT_NOTCH_SFX_CONFIG.categories.actionRing,
      dictation:
        typeof rawCats.dictation === 'boolean'
          ? rawCats.dictation
          : DEFAULT_NOTCH_SFX_CONFIG.categories.dictation,
      clipboard:
        typeof rawCats.clipboard === 'boolean'
          ? rawCats.clipboard
          : DEFAULT_NOTCH_SFX_CONFIG.categories.clipboard,
      battery:
        typeof rawCats.battery === 'boolean'
          ? rawCats.battery
          : DEFAULT_NOTCH_SFX_CONFIG.categories.battery,
    },
  };
}

export function loadInitialNotchSfxConfig(): NotchSfxConfig {
  if (typeof localStorage === 'undefined') {
    return normalizeNotchSfxConfig(null);
  }
  try {
    const raw = localStorage.getItem(SFX_STORAGE_KEY);
    if (!raw) return normalizeNotchSfxConfig(null);
    return normalizeNotchSfxConfig(JSON.parse(raw));
  } catch {
    return normalizeNotchSfxConfig(null);
  }
}

export function getCategoryForSfxEvent(eventId: SfxEventId): SfxCategoryId | null {
  switch (eventId) {
    case 'module_open':
      return 'moduleOpen';
    case 'notification':
      return 'notifications';
    case 'action_ring':
      return 'actionRing';
    case 'dictation_start':
    case 'dictation_done':
      return 'dictation';
    case 'clipboard_open':
      return 'clipboard';
    case 'battery_charge':
    case 'battery_low':
    case 'pomodoro_done':
    case 'hello_verified':
      return 'battery';
    case 'download_done':
    case 'music_track':
      return null;
  }
}

export function getCooldownMsForEvent(eventId: SfxEventId): number {
  const cat = getCategoryForSfxEvent(eventId);
  if (cat) {
    const found = SFX_CATEGORY_DEFINITIONS.find((c) => c.id === cat);
    if (found) return found.cooldownMs;
  }
  return 90;
}

/**
 * Pure Glass Marimba note builder: fundamental sine + gentle crystal overtone (2x..3x)
 * with fast exponential decay and anti-click attack.
 */
export function buildGlassMarimbaNotes(eventId: SfxEventId): GlassMarimbaNote[] {
  switch (eventId) {
    case 'module_open':
      // Gentle warm glass marimba rising interval (G5 -> D6)
      return [
        { freqHz: 783.99, harmonicRatio: 2.0, harmonicGain: 0.18, delaySec: 0, attackSec: 0.006, decaySec: 0.21, gainScale: 0.85 },
        { freqHz: 1174.66, harmonicRatio: 2.0, harmonicGain: 0.22, delaySec: 0.045, attackSec: 0.005, decaySec: 0.26, gainScale: 0.72 },
      ];
    case 'notification':
      // Crisp crystalline two-note notification chime (C6 -> G6)
      return [
        { freqHz: 1046.5, harmonicRatio: 2.0, harmonicGain: 0.24, delaySec: 0, attackSec: 0.004, decaySec: 0.19, gainScale: 0.9 },
        { freqHz: 1567.98, harmonicRatio: 2.0, harmonicGain: 0.20, delaySec: 0.072, attackSec: 0.004, decaySec: 0.30, gainScale: 0.78 },
      ];
    case 'action_ring':
      // Quick glassy bloom (E5 -> B5 -> F#6 whisper)
      return [
        { freqHz: 659.25, harmonicRatio: 2.0, harmonicGain: 0.16, delaySec: 0, attackSec: 0.004, decaySec: 0.14, gainScale: 0.75 },
        { freqHz: 987.77, harmonicRatio: 2.0, harmonicGain: 0.22, delaySec: 0.036, attackSec: 0.004, decaySec: 0.20, gainScale: 0.70 },
      ];
    case 'dictation_start':
      // Focused soft glass tap (A5)
      return [
        { freqHz: 880.0, harmonicRatio: 2.0, harmonicGain: 0.16, delaySec: 0, attackSec: 0.005, decaySec: 0.16, gainScale: 0.8 },
      ];
    case 'dictation_done':
      // Warm clean confirmation (A5 -> E6)
      return [
        { freqHz: 880.0, harmonicRatio: 2.0, harmonicGain: 0.16, delaySec: 0, attackSec: 0.005, decaySec: 0.15, gainScale: 0.78 },
        { freqHz: 1318.51, harmonicRatio: 2.0, harmonicGain: 0.2, delaySec: 0.055, attackSec: 0.005, decaySec: 0.25, gainScale: 0.76 },
      ];
    case 'clipboard_open':
      // Minimalist wooden-glass tick (D6)
      return [
        { freqHz: 1174.66, harmonicRatio: 3.0, harmonicGain: 0.12, delaySec: 0, attackSec: 0.003, decaySec: 0.11, gainScale: 0.68 },
      ];
    case 'battery_charge':
      // Bright power chime (C5 -> G5 -> C6)
      return [
        { freqHz: 523.25, harmonicRatio: 2.0, harmonicGain: 0.15, delaySec: 0, attackSec: 0.005, decaySec: 0.16, gainScale: 0.78 },
        { freqHz: 783.99, harmonicRatio: 2.0, harmonicGain: 0.18, delaySec: 0.055, attackSec: 0.005, decaySec: 0.20, gainScale: 0.80 },
        { freqHz: 1046.5, harmonicRatio: 2.0, harmonicGain: 0.20, delaySec: 0.11, attackSec: 0.005, decaySec: 0.28, gainScale: 0.74 },
      ];
    case 'battery_low':
      // Gentle muted descending warning (E5 -> C5)
      return [
        { freqHz: 659.25, harmonicRatio: 2.0, harmonicGain: 0.1, delaySec: 0, attackSec: 0.007, decaySec: 0.18, gainScale: 0.78 },
        { freqHz: 523.25, harmonicRatio: 2.0, harmonicGain: 0.08, delaySec: 0.11, attackSec: 0.008, decaySec: 0.26, gainScale: 0.74 },
      ];
    case 'pomodoro_done':
      return [
        { freqHz: 523.25, harmonicRatio: 2.0, harmonicGain: 0.15, delaySec: 0, attackSec: 0.006, decaySec: 0.22, gainScale: 0.75 },
        { freqHz: 659.25, harmonicRatio: 2.0, harmonicGain: 0.16, delaySec: 0.075, attackSec: 0.006, decaySec: 0.25, gainScale: 0.78 },
        { freqHz: 783.99, harmonicRatio: 2.0, harmonicGain: 0.19, delaySec: 0.15, attackSec: 0.006, decaySec: 0.36, gainScale: 0.82 },
      ];
    case 'download_done':
      return [
        { freqHz: 698.46, harmonicRatio: 2.0, harmonicGain: 0.16, delaySec: 0, attackSec: 0.004, decaySec: 0.14, gainScale: 0.78 },
        { freqHz: 932.33, harmonicRatio: 2.0, harmonicGain: 0.19, delaySec: 0.06, attackSec: 0.004, decaySec: 0.22, gainScale: 0.76 },
      ];
    case 'hello_verified':
      return [
        { freqHz: 587.33, harmonicRatio: 2.0, harmonicGain: 0.14, delaySec: 0, attackSec: 0.005, decaySec: 0.18, gainScale: 0.76 },
        { freqHz: 880.0, harmonicRatio: 2.0, harmonicGain: 0.17, delaySec: 0.048, attackSec: 0.005, decaySec: 0.22, gainScale: 0.78 },
        { freqHz: 1318.51, harmonicRatio: 2.0, harmonicGain: 0.19, delaySec: 0.096, attackSec: 0.005, decaySec: 0.28, gainScale: 0.72 },
      ];
    case 'music_track':
      return [
        { freqHz: 987.77, harmonicRatio: 2.0, harmonicGain: 0.12, delaySec: 0, attackSec: 0.003, decaySec: 0.075, gainScale: 0.58 },
      ];
  }
}

export interface SfxTriggerPlan {
  eventId: SfxEventId;
  masterGain: number; // 0..0.32 safe ceiling
  lowpassHz: number;
  notes: GlassMarimbaNote[];
}

export function resolveSfxTriggerPlan(params: {
  eventId: SfxEventId;
  config: NotchSfxConfig;
  nowMs: number;
  lastPlayedByEvent: Partial<Record<SfxEventId, number>>;
  silentFocusActive?: boolean;
  bypassSilentFocus?: boolean;
  bypassCooldown?: boolean;
}): SfxTriggerPlan | null {
  const {
    eventId,
    config,
    nowMs,
    lastPlayedByEvent,
    silentFocusActive = false,
    bypassSilentFocus = false,
    bypassCooldown = false,
  } = params;

  if (!config.enabled || config.volume <= 0) {
    return null;
  }

  if (silentFocusActive && config.respectSilentFocus && !bypassSilentFocus) {
    return null;
  }

  const category = getCategoryForSfxEvent(eventId);
  if (category && !config.categories[category]) {
    return null;
  }

  if (!bypassCooldown) {
    const lastMs = lastPlayedByEvent[eventId];
    const cooldownMs = getCooldownMsForEvent(eventId);
    if (typeof lastMs === 'number' && nowMs - lastMs < cooldownMs) {
      return null;
    }
  }

  // Keep output calibrated to gentle desktop levels (max 0.26 peak gain at 100%)
  const normVol = Math.max(0, Math.min(1, config.volume / 100));
  const masterGain = Number((Math.pow(normVol, 1.35) * 0.26).toFixed(4));
  const lowpassHz = eventId === 'battery_low' ? 2400 : 4200;

  return {
    eventId,
    masterGain,
    lowpassHz,
    notes: buildGlassMarimbaNotes(eventId),
  };
}

let sharedSfxAudioCtx: AudioContext | null = null;
const lastPlayedTimestamps: Partial<Record<SfxEventId, number>> = {};

function getOrCreateSfxAudioContext(): AudioContext | null {
  if (typeof window === 'undefined') return null;
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!AudioCtx) return null;

  try {
    if (!sharedSfxAudioCtx || sharedSfxAudioCtx.state === 'closed') {
      sharedSfxAudioCtx = new AudioCtx();
    }
    if (sharedSfxAudioCtx.state === 'suspended') {
      void sharedSfxAudioCtx.resume().catch(() => {});
    }
    return sharedSfxAudioCtx;
  } catch {
    return null;
  }
}

export function prewarmNotchSfxAudioContext(config: NotchSfxConfig): boolean {
  if (!config.enabled || config.volume <= 0) {
    return false;
  }
  const ctx = getOrCreateSfxAudioContext();
  return ctx !== null;
}

export function playNotchSfx(
  eventId: SfxEventId,
  config: NotchSfxConfig,
  options?: {
    silentFocusActive?: boolean;
    bypassSilentFocus?: boolean;
    bypassCooldown?: boolean;
  }
): boolean {
  const nowMs = typeof performance !== 'undefined' ? performance.now() : Date.now();
  const plan = resolveSfxTriggerPlan({
    eventId,
    config,
    nowMs,
    lastPlayedByEvent: lastPlayedTimestamps,
    silentFocusActive: options?.silentFocusActive,
    bypassSilentFocus: options?.bypassSilentFocus,
    bypassCooldown: options?.bypassCooldown,
  });

  if (!plan) return false;

  const ctx = getOrCreateSfxAudioContext();
  if (!ctx) return false;

  lastPlayedTimestamps[eventId] = nowMs;

  try {
    const now = ctx.currentTime;
    const master = ctx.createGain();
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.setValueAtTime(plan.lowpassHz, now);
    filter.Q.setValueAtTime(0.65, now);

    master.gain.setValueAtTime(plan.masterGain, now);
    filter.connect(master);
    master.connect(ctx.destination);

    for (const note of plan.notes) {
      const start = now + note.delaySec;
      const peakAt = start + note.attackSec;
      const end = peakAt + note.decaySec;

      const oscFundamental = ctx.createOscillator();
      const oscHarmonic = ctx.createOscillator();
      const noteEnv = ctx.createGain();
      const harmGain = ctx.createGain();

      oscFundamental.type = 'sine';
      oscFundamental.frequency.setValueAtTime(note.freqHz, start);

      oscHarmonic.type = 'sine';
      oscHarmonic.frequency.setValueAtTime(note.freqHz * note.harmonicRatio, start);

      harmGain.gain.setValueAtTime(note.harmonicGain, start);

      noteEnv.gain.setValueAtTime(0.0001, start);
      noteEnv.gain.linearRampToValueAtTime(note.gainScale, peakAt);
      noteEnv.gain.exponentialRampToValueAtTime(0.0001, end);

      oscFundamental.connect(noteEnv);
      oscHarmonic.connect(harmGain);
      harmGain.connect(noteEnv);
      noteEnv.connect(filter);

      oscFundamental.start(start);
      oscHarmonic.start(start);
      oscFundamental.stop(end + 0.02);
      oscHarmonic.stop(end + 0.02);
    }
    return true;
  } catch {
    return false;
  }
}
