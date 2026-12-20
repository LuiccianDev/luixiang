import type {
  DictAgentMode,
  DictationAudioTuning,
  DictationAutoStopDelayMs,
  DictationPlacement,
  DictationSilencePreset,
} from '../config/types.ts';
import { translate, type AppLanguage } from '../i18n';

export const GEMINI_TRANSCRIBE_MODEL = 'gemini-transcribe-1';
export const DEFAULT_DICTATION_PLACEMENT: DictationPlacement = 'top_pill';
export const MAX_DICTATION_AUDIO_BYTES = 18 * 1024 * 1024;

/**
 * Normalizes stored or incoming dictation placement values.
 * Legacy `'top'` values default cleanly to `'top_pill'` (compact Dictation Pill).
 */
export function normalizeDictationPlacement(raw: unknown): DictationPlacement {
  if (raw === 'side') return 'side';
  if (raw === 'top_card') return 'top_card';
  return DEFAULT_DICTATION_PLACEMENT;
}

/**
 * Resolves the active top-notch recording view for a given placement.
 */
export function resolveTopDictationView(
  placement: DictationPlacement
): 'dict_compact' | 'dict_listening' {
  return placement === 'top_card' ? 'dict_listening' : 'dict_compact';
}
export const ALLOWED_AUDIO_EXTENSIONS = [
  '.mp3',
  '.wav',
  '.webm',
  '.m4a',
  '.mp4',
  '.ogg',
  '.opus',
  '.aac',
  '.flac',
] as const;

const EXTENSION_MIME_MAP: Record<string, string> = {
  '.mp3': 'audio/mp3',
  '.wav': 'audio/wav',
  '.webm': 'audio/webm',
  '.m4a': 'audio/mp4',
  '.mp4': 'audio/mp4',
  '.ogg': 'audio/ogg',
  '.opus': 'audio/ogg',
  '.aac': 'audio/aac',
  '.flac': 'audio/flac',
};

const SUPPORTED_BASE_MIMES = new Set<string>([
  'audio/mp3',
  'audio/mpeg',
  'audio/wav',
  'audio/x-wav',
  'audio/wave',
  'audio/webm',
  'video/webm',
  'audio/ogg',
  'audio/opus',
  'audio/mp4',
  'audio/m4a',
  'audio/x-m4a',
  'audio/aac',
  'audio/flac',
  'audio/x-flac',
]);

/**
 * Normalizes browser or file audio MIME types (stripping codec suffixes like `;codecs=opus`)
 * into a clean IANA audio MIME type accepted by Gemini multimodal `inlineData`.
 */
export function normalizeAudioMimeType(
  rawMime: string | undefined | null,
  fileName?: string
): string | null {
  const base = (rawMime ?? '').split(';')[0].trim().toLowerCase();

  if (base && SUPPORTED_BASE_MIMES.has(base)) {
    if (base === 'audio/mpeg') return 'audio/mp3';
    if (base === 'audio/x-wav' || base === 'audio/wave') return 'audio/wav';
    if (base === 'audio/x-m4a' || base === 'audio/m4a') return 'audio/mp4';
    if (base === 'video/webm') return 'audio/webm';
    if (base === 'audio/opus') return 'audio/ogg';
    if (base === 'audio/x-flac') return 'audio/flac';
    return base;
  }

  if (fileName) {
    const lowerName = fileName.trim().toLowerCase();
    const dotIdx = lowerName.lastIndexOf('.');
    if (dotIdx !== -1) {
      const ext = lowerName.slice(dotIdx);
      if (EXTENSION_MIME_MAP[ext]) {
        return EXTENSION_MIME_MAP[ext];
      }
    }
  }

  return null;
}

export function validateAudioUploadCandidate(
  file: {
    name: string;
    type?: string;
    size: number;
  },
  language: AppLanguage = 'es'
): { valid: boolean; mimeType?: string; error?: string } {
  if (!file || typeof file.size !== 'number' || file.size <= 0) {
    return {
      valid: false,
      error: translate(language, 'err.dictation.uploadEmpty'),
    };
  }
  if (file.size > MAX_DICTATION_AUDIO_BYTES) {
    return {
      valid: false,
      error: translate(language, 'err.dictation.uploadTooLarge'),
    };
  }
  const mimeType = normalizeAudioMimeType(file.type, file.name);
  if (!mimeType) {
    return {
      valid: false,
      error: translate(language, 'err.dictation.uploadFormat'),
    };
  }
  return { valid: true, mimeType };
}

/**
 * Builds a bilingual (Spanish & English) SMART transcription & cleanup instruction
 * tailored to the active user cleanup profile so a single request returns ready-to-paste text.
 */
export function buildSmartDictationPrompt(agentMode: DictAgentMode): string {
  if (agentMode === 'Clean Notes') {
    return [
      'Transcribe this voice recording in SMART Clean Notes mode.',
      'Auto-detect Spanish, English, or mixed Spanish/English speech and keep the exact language(s) spoken without translating.',
      'Remove filler words, pauses, stutters, and false starts ("eh", "este", "o sea", "mmm", "um", "uh", "like", "you know").',
      'Apply crisp punctuation, casing, and format distinct items or action points as concise bullet lines ("- ...") when appropriate; otherwise write clean structured sentences.',
      'Output ONLY the final ready-to-use text with no preamble, labels, or surrounding quotes. If there is no intelligible speech, output an empty string.',
    ].join(' ');
  }

  if (agentMode === 'Parakeet ASR') {
    return [
      'Transcribe this voice recording accurately in near-literal ASR mode.',
      'Auto-detect Spanish, English, or mixed Spanish/English speech and preserve the speaker\'s exact wording and language without translating.',
      'Add accurate punctuation and proper capitalization while removing only non-speech noise.',
      'Output ONLY the transcribed text with no preamble, commentary, or surrounding quotes. If there is no intelligible speech, output an empty string.',
    ].join(' ');
  }

  // Default: 'Agent (auto)' — Bilingual SMART cleanup ready to copy/paste immediately
  return [
    'Transcribe this voice recording in SMART dictation mode.',
    'Auto-detect Spanish, English, or code-switched Spanish/English and preserve the spoken language(s) without translating.',
    'Fix punctuation, capitalization, and natural phrasing; resolve self-corrections cleanly; remove hesitations, repeated words, and filler words ("eh", "este", "pues", "o sea", "bueno", "mmm", "um", "uh", "like", "you know").',
    'Output ONLY the clean, ready-to-paste final text with no commentary, metadata, markdown fences, or surrounding quotes. If there is no intelligible speech, output an empty string.',
  ].join(' ');
}

/**
 * Cleans incidental whitespace or wrapping quotes/fences returned around a transcript.
 */
export function sanitizeTranscribedText(raw: string): string {
  let cleaned = (raw ?? '').trim();
  if (!cleaned) return '';

  // Remove accidental fenced code blocks if present
  cleaned = cleaned.replace(/^```[a-zA-Z]*\s*\n?([\s\S]*?)\n?```$/g, '$1').trim();

  // Strip symmetric wrapping double quotes only when the entire output was quoted
  if (
    cleaned.length >= 2 &&
    ((cleaned.startsWith('"') && cleaned.endsWith('"')) ||
      (cleaned.startsWith('“') && cleaned.endsWith('”')))
  ) {
    cleaned = cleaned.slice(1, -1).trim();
  }

  // Normalize line endings and collapse trailing horizontal whitespace per line
  cleaned = cleaned
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((line) => line.replace(/[ \t]+$/g, ''))
    .join('\n')
    .trim();

  return cleaned;
}

export function countTranscriptWords(text: string): number {
  const trimmed = text.trim();
  if (!trimmed) return 0;
  return trimmed.split(/\s+/).filter(Boolean).length;
}

/**
 * Computes Smart Paste insertion string & resulting caret offset inside a plain text value,
 * adding smart boundary spacing when inserting mid-sentence.
 */
export function buildSmartPastePreview(
  currentValue: string,
  selectionStart: number,
  selectionEnd: number,
  insertText: string
): { nextValue: string; nextCaret: number } {
  const cleanInsert = insertText.trim();
  if (!cleanInsert) {
    return { nextValue: currentValue, nextCaret: selectionEnd };
  }

  const safeStart = Math.max(0, Math.min(currentValue.length, selectionStart));
  const safeEnd = Math.max(safeStart, Math.min(currentValue.length, selectionEnd));

  const before = currentValue.slice(0, safeStart);
  const after = currentValue.slice(safeEnd);

  const needsLeadingSpace =
    before.length > 0 &&
    !/[\s(\[{"'¡¿]$/.test(before) &&
    !/^[,.;:!?)\]}"'\n]/.test(cleanInsert);

  const needsTrailingSpace =
    after.length > 0 &&
    !/^[\s,.;:!?)\]}"']/.test(after) &&
    !/[\s\n]$/.test(cleanInsert);

  const piece = `${needsLeadingSpace ? ' ' : ''}${cleanInsert}${needsTrailingSpace ? ' ' : ''}`;
  const nextValue = `${before}${piece}${after}`;
  const nextCaret = before.length + (needsLeadingSpace ? 1 : 0) + cleanInsert.length;

  return { nextValue, nextCaret };
}

export const DICTATION_SILENCE_PRESET_DB: Record<
  Exclude<DictationSilencePreset, 'custom'>,
  number
> = {
  soft: -50,
  balanced: -42,
  strict: -32,
};

export const MIN_SILENCE_THRESHOLD_DB = -60;
export const MAX_SILENCE_THRESHOLD_DB = -20;
export const MIN_MANUAL_GAIN_DB = 0;
export const MAX_MANUAL_GAIN_DB = 12;
export const MIN_SPEECH_ACTIVE_MS = 180;
export const AUTO_STOP_MIN_SPEECH_MS = 240;

export const DEFAULT_DICTATION_AUDIO_TUNING: DictationAudioTuning = {
  silencePreset: 'balanced',
  silenceThresholdDb: DICTATION_SILENCE_PRESET_DB.balanced,
  blockSilentClips: true,
  autoStopOnSilence: false,
  autoStopSilenceMs: 2500,
  manualGainDb: 0,
};

export function resolveSilencePresetForDb(db: number): DictationSilencePreset {
  const rounded = Math.round(db);
  if (rounded === DICTATION_SILENCE_PRESET_DB.soft) return 'soft';
  if (rounded === DICTATION_SILENCE_PRESET_DB.balanced) return 'balanced';
  if (rounded === DICTATION_SILENCE_PRESET_DB.strict) return 'strict';
  return 'custom';
}

export function normalizeDictationAudioTuning(raw: unknown): DictationAudioTuning {
  if (!raw || typeof raw !== 'object') {
    return { ...DEFAULT_DICTATION_AUDIO_TUNING };
  }
  const obj = raw as Record<string, unknown>;
  const rawDb =
    typeof obj.silenceThresholdDb === 'number' && Number.isFinite(obj.silenceThresholdDb)
      ? Math.round(
          Math.max(MIN_SILENCE_THRESHOLD_DB, Math.min(MAX_SILENCE_THRESHOLD_DB, obj.silenceThresholdDb))
        )
      : DEFAULT_DICTATION_AUDIO_TUNING.silenceThresholdDb;

  const silencePreset = resolveSilencePresetForDb(rawDb);

  const validDelays: DictationAutoStopDelayMs[] = [1500, 2500, 4000];
  const autoStopSilenceMs: DictationAutoStopDelayMs = validDelays.includes(
    obj.autoStopSilenceMs as DictationAutoStopDelayMs
  )
    ? (obj.autoStopSilenceMs as DictationAutoStopDelayMs)
    : DEFAULT_DICTATION_AUDIO_TUNING.autoStopSilenceMs;

  const manualGainDb =
    typeof obj.manualGainDb === 'number' && Number.isFinite(obj.manualGainDb)
      ? Math.round(Math.max(MIN_MANUAL_GAIN_DB, Math.min(MAX_MANUAL_GAIN_DB, obj.manualGainDb)))
      : DEFAULT_DICTATION_AUDIO_TUNING.manualGainDb;

  return {
    silencePreset,
    silenceThresholdDb: rawDb,
    blockSilentClips:
      typeof obj.blockSilentClips === 'boolean'
        ? obj.blockSilentClips
        : DEFAULT_DICTATION_AUDIO_TUNING.blockSilentClips,
    autoStopOnSilence:
      typeof obj.autoStopOnSilence === 'boolean'
        ? obj.autoStopOnSilence
        : DEFAULT_DICTATION_AUDIO_TUNING.autoStopOnSilence,
    autoStopSilenceMs,
    manualGainDb,
  };
}

/**
 * Converts normalized linear time-domain RMS (0..1) into dBFS (-96..0).
 */
export function rmsToDbfs(rms: number): number {
  if (!Number.isFinite(rms) || rms <= 1e-6) return -96;
  const clamped = Math.min(1, Math.max(1e-6, rms));
  return Math.max(-96, Math.min(0, 20 * Math.log10(clamped)));
}

/**
 * Converts manual input boost in dB (+0..+12 dB) into a safe linear Web Audio gain factor.
 */
export function dbToLinearGain(gainDb: number): number {
  const safeDb = Number.isFinite(gainDb)
    ? Math.max(MIN_MANUAL_GAIN_DB, Math.min(MAX_MANUAL_GAIN_DB, gainDb))
    : 0;
  return Math.pow(10, safeDb / 20);
}

export interface SilenceGateTrackerState {
  speechDetectedMs: number;
  trailingSilenceMs: number;
  peakDb: number;
  hasSpoken: boolean;
}

export function createSilenceGateState(): SilenceGateTrackerState {
  return {
    speechDetectedMs: 0,
    trailingSilenceMs: 0,
    peakDb: -96,
    hasSpoken: false,
  };
}

/**
 * Advances real-time Push-to-Talk VAD silence state for a single sample step.
 * Never triggers auto-stop until sustained speech has been detected first.
 */
export function stepSilenceGateState(
  prev: SilenceGateTrackerState,
  params: {
    rms: number;
    dtMs: number;
    tuning: DictationAudioTuning;
  }
): { nextState: SilenceGateTrackerState; shouldAutoStop: boolean } {
  const safeDt = Math.max(0, Math.min(500, params.dtMs));
  const levelDb = rmsToDbfs(params.rms);
  const peakDb = Math.max(prev.peakDb, levelDb);
  const aboveThreshold = levelDb >= params.tuning.silenceThresholdDb;

  const speechDetectedMs = aboveThreshold ? prev.speechDetectedMs + safeDt : prev.speechDetectedMs;
  const hasSpoken = prev.hasSpoken || speechDetectedMs >= AUTO_STOP_MIN_SPEECH_MS;
  const trailingSilenceMs = aboveThreshold
    ? 0
    : hasSpoken
      ? prev.trailingSilenceMs + safeDt
      : 0;

  const shouldAutoStop =
    params.tuning.autoStopOnSilence &&
    hasSpoken &&
    trailingSilenceMs >= params.tuning.autoStopSilenceMs;

  return {
    nextState: {
      speechDetectedMs,
      trailingSilenceMs,
      peakDb,
      hasSpoken,
    },
    shouldAutoStop,
  };
}

/**
 * Returns true when a completed Push-to-Talk clip contained no meaningful voice above
 * the user's configured threshold and should be discarded locally (0 Gemini tokens).
 */
export function shouldSkipSilentRecording(
  state: SilenceGateTrackerState,
  tuning: DictationAudioTuning
): boolean {
  if (!tuning.blockSilentClips) return false;
  return state.speechDetectedMs < MIN_SPEECH_ACTIVE_MS && state.peakDb < tuning.silenceThresholdDb;
}

export const AMBIENT_CALIBRATION_DURATION_MS = 2000;
export const AMBIENT_CALIBRATION_HEADROOM_DB = 8;

export type AcousticEnvironmentProfile =
  | 'studio_quiet'
  | 'everyday_room'
  | 'noisy_ambient'
  | 'echo_bleed';

export interface AmbientCalibrationOptions {
  headroomDb?: number;
  isPlaybackActive?: boolean;
}

export interface AmbientCalibrationResult {
  noiseFloorDb: number;
  medianDb: number;
  peakDb: number;
  dynamicSpreadDb: number;
  environmentProfile: AcousticEnvironmentProfile;
  environmentLabel: string;
  recommendedThresholdDb: number;
  recommendedPreset: DictationSilencePreset;
  recommendedEchoCancellation: boolean;
  recommendedNoiseSuppression: boolean;
  recommendedAutoStopMs: DictationAutoStopDelayMs;
  sampleCount: number;
}

const ENVIRONMENT_LABELS: Record<AcousticEnvironmentProfile, string> = {
  studio_quiet: 'Estudio silencioso',
  everyday_room: 'Habitación equilibrada',
  noisy_ambient: 'Ambiente ruidoso',
  echo_bleed: 'Eco o altavoces activos',
};

/**
 * Analyzes captured 2-second ambient dBFS frames (p50 median, p85 stable floor, p95 peaks)
 * alongside active desktop playback to optimize Echo Cancellation (AEC), Noise Suppression (NS),
 * auto-stop silence delay, and the Gemini SMART silence gate threshold.
 */
export function computeCalibratedSilenceThreshold(
  samplesDb: ReadonlyArray<number>,
  optionsOrHeadroom: number | AmbientCalibrationOptions = AMBIENT_CALIBRATION_HEADROOM_DB
): AmbientCalibrationResult | null {
  const finite = samplesDb.filter((v) => Number.isFinite(v) && v >= -96 && v <= 0);
  if (finite.length === 0) {
    return null;
  }

  const opts: AmbientCalibrationOptions =
    typeof optionsOrHeadroom === 'number'
      ? { headroomDb: optionsOrHeadroom }
      : (optionsOrHeadroom ?? {});

  const nonDropout = finite.filter((v) => v > -94);
  const pool = (nonDropout.length >= 3 ? nonDropout : finite).slice().sort((a, b) => a - b);

  const p50Idx = Math.min(pool.length - 1, Math.floor((pool.length - 1) * 0.5));
  const p85Idx = Math.min(pool.length - 1, Math.floor((pool.length - 1) * 0.85));
  const p95Idx = Math.min(pool.length - 1, Math.floor((pool.length - 1) * 0.95));

  const medianDb = Math.round(pool[p50Idx]);
  const rawFloorDb = pool[p85Idx];
  const noiseFloorDb = Math.round(rawFloorDb);
  const peakDb = Math.round(pool[p95Idx]);
  const dynamicSpreadDb = Math.max(0, peakDb - medianDb);

  const isPlaybackActive = Boolean(opts.isPlaybackActive);
  const isEchoBleed = isPlaybackActive || dynamicSpreadDb >= 9;
  const isStudioQuiet = !isEchoBleed && rawFloorDb <= -52 && dynamicSpreadDb < 6;
  const isNoisyAmbient = !isEchoBleed && rawFloorDb >= -46;

  const environmentProfile: AcousticEnvironmentProfile = isEchoBleed
    ? 'echo_bleed'
    : isNoisyAmbient
      ? 'noisy_ambient'
      : isStudioQuiet
        ? 'studio_quiet'
        : 'everyday_room';

  const hasExplicitHeadroom =
    typeof opts.headroomDb === 'number' && Number.isFinite(opts.headroomDb);
  const defaultHeadroom = isEchoBleed
    ? AMBIENT_CALIBRATION_HEADROOM_DB + 2
    : AMBIENT_CALIBRATION_HEADROOM_DB;
  const safeHeadroom = hasExplicitHeadroom
    ? Math.max(4, Math.min(18, opts.headroomDb!))
    : defaultHeadroom;

  const rawRecommended =
    rawFloorDb <= -62 && !isEchoBleed
      ? DICTATION_SILENCE_PRESET_DB.soft
      : noiseFloorDb + safeHeadroom;

  const recommendedThresholdDb = Math.round(
    Math.max(MIN_SILENCE_THRESHOLD_DB, Math.min(MAX_SILENCE_THRESHOLD_DB, rawRecommended))
  );

  const recommendedEchoCancellation = !isStudioQuiet;
  const recommendedNoiseSuppression = !isStudioQuiet;
  const recommendedAutoStopMs: DictationAutoStopDelayMs =
    isEchoBleed || rawFloorDb >= -40 ? 1500 : 2500;

  return {
    noiseFloorDb,
    medianDb,
    peakDb,
    dynamicSpreadDb,
    environmentProfile,
    environmentLabel: ENVIRONMENT_LABELS[environmentProfile],
    recommendedThresholdDb,
    recommendedPreset: resolveSilencePresetForDb(recommendedThresholdDb),
    recommendedEchoCancellation,
    recommendedNoiseSuppression,
    recommendedAutoStopMs,
    sampleCount: pool.length,
  };
}

