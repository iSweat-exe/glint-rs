/**
 * Glint's translations: a typed dictionary per language and a tiny store
 * holding the language in use.
 *
 * Home-made rather than i18next: the dock starts with Windows and must paint
 * fast, the whole need is "pick the dictionary, fill in a value, pick a plural
 * form", and plain objects give compile-time checks for free (a dictionary
 * missing a key, or with a key English doesn't have, fails `tsc`). i18next
 * would add ~40 kB and needs extra typing glue to get the same checks.
 *
 * Usage: `const m = useMessages()` then `m.settings.title`, and
 * `fmt(m.dock.items, { n })` for messages with values.
 */
import { create } from "zustand";
import { de } from "./de";
import { en, type Messages } from "./en";
import { es } from "./es";
import { fr } from "./fr";
import { format, type Vars } from "./format";
import { it } from "./it";
import { matchLocale, type Locale } from "./locales";

export { LOCALES, LOCALE_NAMES, isLocale, matchLocale, type Locale, type Translated } from "./locales";
export type { Messages } from "./en";
export { rich, type Vars } from "./format";

export const DICTIONARIES: Record<Locale, Messages> = { en, fr, de, es, it };

/** The browser's (WebView2: Windows') preferred languages, best first. */
export function browserLocale(): Locale {
  if (typeof navigator === "undefined") return "en";
  return matchLocale(navigator.languages?.length ? navigator.languages : [navigator.language ?? "en"]);
}

interface I18nState {
  locale: Locale;
}

export const useI18n = create<I18nState>(() => ({ locale: browserLocale() }));

export const getLocale = (): Locale => useI18n.getState().locale;

export function setLocale(locale: Locale): void {
  if (getLocale() === locale) return;
  useI18n.setState({ locale });
  if (typeof document !== "undefined") document.documentElement.lang = locale;
}

/** The language in use; components re-render when it changes. */
export const useLocale = (): Locale => useI18n((s) => s.locale);

/** The dictionary in use (outside React: `messages()`). */
export const useMessages = (): Messages => DICTIONARIES[useLocale()];
export const messages = (): Messages => DICTIONARIES[getLocale()];

/** Fills a message's `{values}` and plural forms for the language in use. */
export const fmt = (template: string, vars?: Vars): string => format(getLocale(), template, vars);

/**
 * Strings that belong to one widget (its folder's `i18n.ts`), English first.
 * Every language must have the same keys, checked like the main dictionary.
 */
export type LocalStrings<T extends Record<string, string>> = { en: T } & Record<Exclude<Locale, "en">, Record<keyof T, string>>;

/** Declares a widget's strings: English sets the keys every language must have. */
export function localStrings<T extends Record<string, string>>(s: { en: T } & Record<Exclude<Locale, "en">, Record<keyof NoInfer<T>, string>>): LocalStrings<T> {
  return s;
}

export function useStrings<T extends Record<string, string>>(strings: LocalStrings<T>): T {
  return strings[useLocale()] as T;
}
export function strings<T extends Record<string, string>>(s: LocalStrings<T>): T {
  return s[getLocale()] as T;
}
