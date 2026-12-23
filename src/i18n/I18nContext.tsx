import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from 'react';
import {
  getIntlLocale,
  isLocaleLoaded,
  loadLocaleMessages,
  translate,
  type AppLanguage,
  type I18nParams,
  type TranslationKey,
} from './index';

export type { AppLanguage, I18nParams, TranslationKey };

export interface I18nContextValue {
  language: AppLanguage;
  locale: 'es-ES' | 'en-US';
  t: (key: TranslationKey, params?: I18nParams) => string;
}

const DEFAULT_I18N_VALUE: I18nContextValue = {
  language: 'en',
  locale: 'en-US',
  t: (key, params) => translate('en', key, params),
};

const I18nContext = createContext<I18nContextValue>(DEFAULT_I18N_VALUE);

export function I18nProvider({
  language,
  children,
}: {
  language: AppLanguage;
  children: ReactNode;
}) {
  const [committedLanguage, setCommittedLanguage] = useState<AppLanguage>(language);
  const [loadedVersion, setLoadedVersion] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (isLocaleLoaded(language)) {
      setCommittedLanguage(language);
      return;
    }
    void loadLocaleMessages(language).then(() => {
      if (!cancelled) {
        setCommittedLanguage(language);
        setLoadedVersion((v) => v + 1);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [language]);

  const activeLanguage = isLocaleLoaded(language) ? language : committedLanguage;

  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = activeLanguage;
    }
  }, [activeLanguage]);

  const value = useMemo<I18nContextValue>(
    () => ({
      language: activeLanguage,
      locale: getIntlLocale(activeLanguage),
      t: (key, params) => translate(activeLanguage, key, params),
    }),
    [activeLanguage, loadedVersion]
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  return useContext(I18nContext);
}
