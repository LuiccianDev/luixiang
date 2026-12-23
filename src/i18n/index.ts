import type { TranslationKey } from './en';
import type { AppLanguage, I18nParams } from './types';

export type { AppLanguage, I18nParams, TranslationKey };
export type TranslationDictionary = Record<TranslationKey, string>;

const localeCache: Partial<Record<AppLanguage, TranslationDictionary>> = {};
const inflightLoads: Partial<Record<AppLanguage, Promise<TranslationDictionary>>> = {};

export function isLocaleLoaded(language: AppLanguage): boolean {
  return Boolean(localeCache[language]);
}

export function loadLocaleMessages(language: AppLanguage): Promise<TranslationDictionary> {
  const cached = localeCache[language];
  if (cached) {
    return Promise.resolve(cached);
  }
  const inflight = inflightLoads[language];
  if (inflight) {
    return inflight;
  }

  const loader = (
    language === 'es'
      ? import('./es').then((m) => m.ES_MESSAGES)
      : import('./en').then((m) => m.EN_MESSAGES)
  )
    .then((messages) => {
      localeCache[language] = messages;
      return messages;
    })
    .finally(() => {
      delete inflightLoads[language];
    });

  inflightLoads[language] = loader;
  return loader;
}

export const STORAGE_LANGUAGE_KEY = 'luixiang:language:v1';

export function normalizeAppLanguage(value: unknown): AppLanguage | null {
  if (typeof value !== 'string') return null;
  const normalized = value.trim().toLowerCase();
  if (normalized === 'en' || normalized.startsWith('en-') || normalized.startsWith('en_')) {
    return 'en';
  }
  if (normalized === 'es' || normalized.startsWith('es-') || normalized.startsWith('es_')) {
    return 'es';
  }
  return null;
}

export interface NavigatorLanguageLike {
  language?: string;
  languages?: readonly string[];
}

export function detectSystemLanguage(nav?: NavigatorLanguageLike | null): AppLanguage {
  const source =
    nav ??
    (typeof navigator !== 'undefined'
      ? { language: navigator.language, languages: navigator.languages }
      : null);

  if (!source) return 'en';

  const candidates: string[] = [];
  if (Array.isArray(source.languages)) {
    for (const entry of source.languages) {
      if (typeof entry === 'string' && entry.trim().length > 0) {
        candidates.push(entry);
      }
    }
  }
  if (typeof source.language === 'string' && source.language.trim().length > 0) {
    candidates.push(source.language);
  }

  if (candidates.length === 0) return 'en';
  return normalizeAppLanguage(candidates[0]) === 'es' ? 'es' : 'en';
}

export function resolveInitialLanguage(
  persisted?: unknown,
  nav?: NavigatorLanguageLike | null
): AppLanguage {
  const explicit = normalizeAppLanguage(persisted);
  if (explicit) return explicit;

  if (typeof window !== 'undefined') {
    try {
      const stored = normalizeAppLanguage(window.localStorage.getItem(STORAGE_LANGUAGE_KEY));
      if (stored) return stored;
    } catch {
      // Ignore storage access errors
    }
  }

  return detectSystemLanguage(nav);
}

export function getIntlLocale(language: AppLanguage): 'es-ES' | 'en-US' {
  return language === 'es' ? 'es-ES' : 'en-US';
}

export function translate(
  language: AppLanguage,
  key: TranslationKey,
  params?: I18nParams
): string {
  const dict = localeCache[language] ?? localeCache.en ?? localeCache.es;
  const template = dict?.[key] ?? key;
  if (!params) return template;

  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (match, token: string) => {
    if (Object.prototype.hasOwnProperty.call(params, token)) {
      return String(params[token]);
    }
    return match;
  });
}

const IPC_ERROR_KEY_BY_CODE: Partial<Record<string, TranslationKey>> = {
  VAULT_NOT_FOUND: 'err.ipc.VAULT_NOT_FOUND',
  VAULT_CREDENTIAL_REVOKED: 'err.ipc.VAULT_CREDENTIAL_REVOKED',
  VAULT_HELLO_CANCELLED: 'err.ipc.VAULT_HELLO_CANCELLED',
  VAULT_DPAPI_ERROR: 'err.ipc.VAULT_DPAPI_ERROR',
  INVALID_REQUEST_OR_KEY: 'err.ipc.INVALID_REQUEST_OR_KEY',
  PERMISSION_DENIED: 'err.ipc.PERMISSION_DENIED',
  MODEL_NOT_FOUND: 'err.ipc.MODEL_NOT_FOUND',
  RESOURCE_EXHAUSTED: 'err.ipc.RESOURCE_EXHAUSTED',
  AI_NETWORK_ERROR: 'err.ipc.AI_NETWORK_ERROR',
  GEMINI_API_ERROR: 'err.ipc.GEMINI_API_ERROR',
  EMPTY_AUDIO: 'err.ipc.EMPTY_AUDIO',
  AUDIO_TOO_LARGE: 'err.ipc.AUDIO_TOO_LARGE',
  UNSUPPORTED_FORMAT: 'err.ipc.UNSUPPORTED_FORMAT',
  INTERNAL_TASK_ERROR: 'err.ipc.INTERNAL_TASK_ERROR',
  STORAGE_IO_ERROR: 'err.ipc.STORAGE_IO_ERROR',
  INVALID_PAYLOAD: 'err.ipc.INVALID_PAYLOAD',
};

export function formatLocalizedNativeError(
  language: AppLanguage,
  code?: string | null,
  fallbackMessage?: string | null,
  defaultKey: TranslationKey = 'ai.genericError'
): string {
  const key = code ? IPC_ERROR_KEY_BY_CODE[code] : undefined;
  if (key) {
    return translate(language, key);
  }
  const clean = fallbackMessage?.trim();
  return clean && clean.length > 0 ? clean : translate(language, defaultKey);
}
