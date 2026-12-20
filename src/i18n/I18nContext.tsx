import { createContext, useContext, useEffect, useMemo, type ReactNode } from 'react';
import {
  getIntlLocale,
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
  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = language;
    }
  }, [language]);

  const value = useMemo<I18nContextValue>(
    () => ({
      language,
      locale: getIntlLocale(language),
      t: (key, params) => translate(language, key, params),
    }),
    [language]
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  return useContext(I18nContext);
}
