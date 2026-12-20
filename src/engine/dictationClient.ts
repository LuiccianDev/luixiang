import type { DictAgentMode } from '../config/types';
import { formatLocalizedNativeError, translate, type AppLanguage } from '../i18n';
import { buildSmartPastePreview } from './dictation';
import { isNativeDesktop, nativeAiTranscribeAudio } from './nativeIpc';

export interface SmartPasteUndoSnapshot {
  element: HTMLElement;
  kind: 'input' | 'textarea' | 'contenteditable';
  previousValue: string;
  previousSelectionStart: number | null;
  previousSelectionEnd: number | null;
  previousTextContent: string;
  targetLabel: string;
}

const EDITABLE_INPUT_TYPES = new Set([
  '',
  'text',
  'search',
  'url',
  'email',
  'tel',
]);

export function isEditableElement(el: Element | null): el is HTMLElement {
  if (!el || !(el instanceof HTMLElement)) return false;

  if (el instanceof HTMLTextAreaElement) {
    return !el.disabled && !el.readOnly;
  }

  if (el instanceof HTMLInputElement) {
    const t = (el.type || 'text').toLowerCase();
    return EDITABLE_INPUT_TYPES.has(t) && !el.disabled && !el.readOnly;
  }

  if (el.isContentEditable) {
    return true;
  }

  return false;
}

export function describeEditableTarget(el: HTMLElement | null): string {
  if (!el) return 'campo activo';
  const aria = el.getAttribute('aria-label')?.trim();
  if (aria) return aria;
  const placeholder = el.getAttribute('placeholder')?.trim();
  if (placeholder) return placeholder;
  return 'campo activo';
}

function setNativeInputValue(
  el: HTMLInputElement | HTMLTextAreaElement,
  nextValue: string
) {
  const proto =
    el instanceof HTMLTextAreaElement
      ? HTMLTextAreaElement.prototype
      : HTMLInputElement.prototype;
  const descriptor = Object.getOwnPropertyDescriptor(proto, 'value');
  if (descriptor?.set) {
    descriptor.set.call(el, nextValue);
  } else {
    el.value = nextValue;
  }
  el.dispatchEvent(new Event('input', { bubbles: true }));
  el.dispatchEvent(new Event('change', { bubbles: true }));
}

/**
 * Inserts transcribed text into the tracked active editable field (input, textarea, or contenteditable)
 * while dispatching React-compatible input events and returning an undo snapshot.
 */
export function applySmartPasteToElement(
  target: HTMLElement | null,
  text: string
): SmartPasteUndoSnapshot | null {
  const cleanText = text.trim();
  if (!target || !target.isConnected || !isEditableElement(target) || !cleanText) {
    return null;
  }

  const targetLabel = describeEditableTarget(target);

  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) {
    const prevValue = target.value;
    const selStart = target.selectionStart ?? prevValue.length;
    const selEnd = target.selectionEnd ?? selStart;

    const { nextValue, nextCaret } = buildSmartPastePreview(
      prevValue,
      selStart,
      selEnd,
      cleanText
    );

    try {
      target.focus({ preventScroll: true });
    } catch {
      target.focus();
    }
    setNativeInputValue(target, nextValue);
    try {
      target.setSelectionRange(nextCaret, nextCaret);
    } catch {
      // some input types don't support setSelectionRange
    }

    return {
      element: target,
      kind: target instanceof HTMLTextAreaElement ? 'textarea' : 'input',
      previousValue: prevValue,
      previousSelectionStart: selStart,
      previousSelectionEnd: selEnd,
      previousTextContent: prevValue,
      targetLabel,
    };
  }

  // contentEditable fallback
  const previousTextContent = target.textContent ?? '';
  try {
    target.focus({ preventScroll: true });
  } catch {
    target.focus();
  }
  const { nextValue } = buildSmartPastePreview(
    previousTextContent,
    previousTextContent.length,
    previousTextContent.length,
    cleanText
  );
  target.textContent = nextValue;
  target.dispatchEvent(new Event('input', { bubbles: true }));

  return {
    element: target,
    kind: 'contenteditable',
    previousValue: previousTextContent,
    previousSelectionStart: null,
    previousSelectionEnd: null,
    previousTextContent,
    targetLabel,
  };
}

export function undoSmartPaste(snapshot: SmartPasteUndoSnapshot | null): boolean {
  if (!snapshot || !snapshot.element.isConnected) return false;
  const el = snapshot.element;

  if (
    (snapshot.kind === 'input' || snapshot.kind === 'textarea') &&
    (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement)
  ) {
    try {
      el.focus({ preventScroll: true });
    } catch {
      el.focus();
    }
    setNativeInputValue(el, snapshot.previousValue);
    if (
      snapshot.previousSelectionStart !== null &&
      snapshot.previousSelectionEnd !== null
    ) {
      try {
        el.setSelectionRange(
          snapshot.previousSelectionStart,
          snapshot.previousSelectionEnd
        );
      } catch {
        // ignore
      }
    }
    return true;
  }

  if (snapshot.kind === 'contenteditable' && el.isContentEditable) {
    el.textContent = snapshot.previousTextContent;
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }

  return false;
}

export function pickPreferredRecorderMimeType(): string {
  if (typeof MediaRecorder === 'undefined' || typeof MediaRecorder.isTypeSupported !== 'function') {
    return '';
  }
  const candidates = [
    'audio/webm;codecs=opus',
    'audio/webm',
    'audio/ogg;codecs=opus',
    'audio/mp4',
  ];
  for (const mime of candidates) {
    if (MediaRecorder.isTypeSupported(mime)) {
      return mime;
    }
  }
  return '';
}

export function blobToBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result !== 'string') {
        reject(new Error('No se pudo codificar el audio en base64.'));
        return;
      }
      const commaIdx = reader.result.indexOf(',');
      resolve(commaIdx >= 0 ? reader.result.slice(commaIdx + 1) : reader.result);
    };
    reader.onerror = () => {
      reject(new Error('No se pudo leer el clip de audio.'));
    };
    reader.readAsDataURL(blob);
  });
}

export async function transcribeAudioViaApi(params: {
  base64Audio: string;
  mimeType: string;
  fileName?: string;
  agentMode: DictAgentMode;
  durationSec: number;
  language?: AppLanguage;
  signal?: AbortSignal;
}): Promise<{
  text: string;
  agentMode: DictAgentMode;
  durationSec: number;
  model: string;
}> {
  const lang = params.language ?? 'es';
  if (isNativeDesktop()) {
    if (params.signal?.aborted) {
      const abortErr = new Error(translate(lang, 'err.dictation.cancelled'));
      abortErr.name = 'AbortError';
      throw abortErr;
    }

    const res = await nativeAiTranscribeAudio({
      base64Audio: params.base64Audio,
      mimeType: params.mimeType,
      fileName: params.fileName,
      agentMode: params.agentMode,
      durationSec: params.durationSec,
    });

    if (params.signal?.aborted) {
      const abortErr = new Error(translate(lang, 'err.dictation.cancelled'));
      abortErr.name = 'AbortError';
      throw abortErr;
    }

    if (!res.ok) {
      if (res.error.code === 'VAULT_NOT_FOUND') {
        throw new Error(translate(lang, 'err.dictation.vaultMissing'));
      }
      throw new Error(
        formatLocalizedNativeError(
          lang,
          res.error.code,
          res.error.message,
          'err.dictation.transcribeGeneric'
        )
      );
    }

    if (!res.data.text || !res.data.text.trim()) {
      throw new Error(translate(lang, 'err.dictation.emptyTranscript'));
    }

    const normalizedMode: DictAgentMode =
      res.data.agentMode === 'Clean Notes' || res.data.agentMode === 'Parakeet ASR'
        ? res.data.agentMode
        : 'Agent (auto)';

    return {
      text: res.data.text.trim(),
      agentMode: normalizedMode,
      durationSec: res.data.durationSec ?? params.durationSec,
      model: res.data.model ?? 'gemini-2.5-flash',
    };
  }

  throw new Error(
    lang === 'en'
      ? 'SMART dictation requires the native Windows desktop host (Tauri + DPAPI vault).'
      : 'El dictado SMART requiere la aplicación nativa de escritorio (Tauri + bóveda DPAPI).'
  );
}

interface BrowserSpeechRecognitionAlternative {
  transcript?: string;
}

interface BrowserSpeechRecognitionResult {
  isFinal?: boolean;
  length: number;
  [index: number]: BrowserSpeechRecognitionAlternative | undefined;
}

interface BrowserSpeechRecognitionEvent {
  resultIndex: number;
  results: {
    length: number;
    [index: number]: BrowserSpeechRecognitionResult | undefined;
  };
}

interface BrowserSpeechRecognitionInstance {
  continuous: boolean;
  interimResults: boolean;
  lang: string;
  onresult: ((ev: BrowserSpeechRecognitionEvent) => void) | null;
  onerror: ((ev: { error?: string }) => void) | null;
  onend: (() => void) | null;
  start: () => void;
  stop: () => void;
  abort: () => void;
}

type BrowserSpeechRecognitionCtor = new () => BrowserSpeechRecognitionInstance;

function resolveBrowserSpeechRecognitionCtor(): BrowserSpeechRecognitionCtor | null {
  if (typeof window === 'undefined') return null;
  const win = window as unknown as {
    SpeechRecognition?: BrowserSpeechRecognitionCtor;
    webkitSpeechRecognition?: BrowserSpeechRecognitionCtor;
  };
  return win.SpeechRecognition ?? win.webkitSpeechRecognition ?? null;
}

export interface LocalSpeechPreviewHandle {
  stop: () => void;
}

/**
 * Starts a 100% browser-local 0-token live speech preview via Web Speech API.
 * Strictly visual-only: failures or lack of browser support never affect MediaRecorder capture.
 */
export function startLocalSpeechPreview(opts: {
  lang?: string;
  onUpdate: (finalText: string, interimText: string) => void;
  onStatus: (status: 'listening' | 'unsupported' | 'error') => void;
}): LocalSpeechPreviewHandle {
  const Ctor = resolveBrowserSpeechRecognitionCtor();
  if (!Ctor) {
    opts.onStatus('unsupported');
    return { stop: () => {} };
  }

  let stopped = false;
  let accumulatedFinal = '';
  let lastSessionFinal = '';
  let recognition: BrowserSpeechRecognitionInstance | null = null;

  try {
    recognition = new Ctor();
    recognition.continuous = true;
    recognition.interimResults = true;
    recognition.lang =
      opts.lang ||
      (typeof navigator !== 'undefined' && navigator.language ? navigator.language : 'es-ES');

    recognition.onresult = (ev) => {
      if (stopped) return;
      let sessionFinal = '';
      let interim = '';
      for (let i = 0; i < ev.results.length; i++) {
        const res = ev.results[i];
        const transcript = res?.[0]?.transcript ?? '';
        if (!transcript) continue;
        if (res?.isFinal) {
          sessionFinal += `${transcript.trim()} `;
        } else {
          interim += transcript;
        }
      }
      lastSessionFinal = sessionFinal;
      const nextFinal = `${accumulatedFinal}${sessionFinal}`.replace(/\s+/g, ' ').trim();
      opts.onUpdate(nextFinal, interim.trim());
    };

    recognition.onerror = (ev) => {
      if (stopped) return;
      const errCode = ev?.error ?? '';
      // Benign silence pauses shouldn't flip the card into error state
      if (errCode === 'no-speech' || errCode === 'aborted') {
        return;
      }
      stopped = true;
      opts.onStatus('error');
    };

    recognition.onend = () => {
      if (stopped || !recognition) return;
      // Commit last text segment cleanly and keep listening softly if the browser auto-ended on a pause
      const committed = `${accumulatedFinal}${lastSessionFinal}`.replace(/\s+/g, ' ').trim();
      accumulatedFinal = committed ? `${committed} ` : '';
      lastSessionFinal = '';
      try {
        recognition.start();
      } catch {
        // Ignore restart races
      }
    };

    opts.onStatus('listening');
    recognition.start();
  } catch {
    opts.onStatus('unsupported');
    return { stop: () => {} };
  }

  return {
    stop: () => {
      if (stopped) return;
      stopped = true;
      if (recognition) {
        recognition.onresult = null;
        recognition.onerror = null;
        recognition.onend = null;
        try {
          recognition.stop();
        } catch {
          try {
            recognition.abort();
          } catch {
            // ignore
          }
        }
        recognition = null;
      }
      accumulatedFinal = '';
    },
  };
}

