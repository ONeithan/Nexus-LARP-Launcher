import { createContext, useContext, useMemo, type ReactNode } from 'react';
import { ptBR, type Translations } from './pt-BR';
import { enUS } from './en-US';

export type AppLang = 'pt-BR' | 'en-US';

interface I18nContextValue {
  lang: AppLang;
  isEn: boolean;
  setLang: (next: AppLang) => void;
  t: Translations;
  tr: (pt: string, en: string) => string;
}

const I18nContext = createContext<I18nContextValue>({
  lang: 'pt-BR',
  isEn: false,
  setLang: () => {},
  t: ptBR,
  tr: (pt) => pt,
});

export function I18nProvider({
  language,
  onChangeLanguage,
  children,
}: {
  language: string;
  onChangeLanguage: (next: AppLang) => void;
  children: ReactNode;
}) {
  const lang: AppLang = language === 'en-US' ? 'en-US' : 'pt-BR';
  const value = useMemo<I18nContextValue>(
    () => ({
      lang,
      isEn: lang === 'en-US',
      setLang: onChangeLanguage,
      t: lang === 'en-US' ? enUS : ptBR,
      tr: (pt: string, en: string) => (lang === 'en-US' ? en : pt),
    }),
    [lang, onChangeLanguage],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  return useContext(I18nContext);
}
