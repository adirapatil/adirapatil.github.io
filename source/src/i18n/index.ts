import type { Locale, LocalizedText } from '../contracts';
import { en } from './en';
import { hi } from './hi';
import type {
  LocaleChangeListener,
  RouteTitleContext,
  TranslationDictionary,
  TranslationKey,
} from './types';

export const LOCALE_STORAGE_KEY = 'webgpu_arcade_locale';

const DICTIONARIES: Record<Locale, TranslationDictionary> = {
  en,
  hi,
};

const NUMBER_FORMATTER = new Intl.NumberFormat('en-US', {
  maximumFractionDigits: 0,
});

function readStoredLocale(): Locale {
  try {
    const raw = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    if (raw === 'hi' || raw === 'en') {
      return raw;
    }
  } catch {
    // Ignore storage errors in restricted contexts
  }
  return 'en';
}

function writeStoredLocale(locale: Locale): void {
  try {
    window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // Ignore storage errors in restricted contexts
  }
}

let currentLocale: Locale = typeof window !== 'undefined' ? readStoredLocale() : 'en';
let currentTitleContext: RouteTitleContext = { view: 'dashboard' };
const listeners = new Set<LocaleChangeListener>();

export function getDictionaries(): Record<Locale, TranslationDictionary> {
  return DICTIONARIES;
}

export function getLocale(): Locale {
  return currentLocale;
}

export function t(key: TranslationKey, locale: Locale = currentLocale): string {
  return DICTIONARIES[locale][key];
}

export function formatTemplate(
  key: TranslationKey,
  params: Record<string, string>,
  locale: Locale = currentLocale,
): string {
  let out = t(key, locale);
  for (const [k, v] of Object.entries(params)) {
    out = out.replaceAll(`{${k}}`, v);
  }
  return out;
}

export function pickLocalized(text: LocalizedText, locale: Locale = currentLocale): string {
  return locale === 'hi' ? text.hi : text.en;
}

export function formatSignedScore(score: number, _locale: Locale = currentLocale): string {
  const safe = Number.isFinite(score) ? Math.trunc(score) : 0;
  if (safe === 0) {
    return '0';
  }
  const formattedAbs = NUMBER_FORMATTER.format(Math.abs(safe));
  return safe > 0 ? `+${formattedAbs}` : `-${formattedAbs}`;
}

export function syncDocumentLocale(
  context: RouteTitleContext = currentTitleContext,
  locale: Locale = currentLocale,
): void {
  currentTitleContext = context;
  if (typeof document === 'undefined') {
    return;
  }
  document.documentElement.lang = locale;
  if (context.view === 'dashboard') {
    document.title = t('dashboardPageTitle', locale);
  } else {
    const gameTitle = pickLocalized(context.gameMeta.title, locale);
    document.title = `${gameTitle} | ${t('gamePageTitleSuffix', locale)}`;
  }
}

export function setLocale(locale: Locale): void {
  currentLocale = locale;
  writeStoredLocale(locale);
  syncDocumentLocale(currentTitleContext, locale);
  for (const listener of listeners) {
    listener(locale);
  }
}

export function toggleLocale(): Locale {
  const next: Locale = currentLocale === 'en' ? 'hi' : 'en';
  setLocale(next);
  return next;
}

export function onLocaleChange(listener: LocaleChangeListener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export type { TranslationDictionary, TranslationKey, RouteTitleContext };
