/**
 * The languages Glint speaks. English is the reference: every other language
 * must carry exactly its keys (checked by the type system and i18n.test.ts).
 */
export const LOCALES = ["en", "fr", "de", "es", "it"] as const;
export type Locale = (typeof LOCALES)[number];
export type Translated = Exclude<Locale, "en">;

/** Each language named in itself, as a language picker should show it. */
export const LOCALE_NAMES: Record<Locale, string> = {
  en: "English",
  fr: "Français",
  de: "Deutsch",
  es: "Español",
  it: "Italiano",
};

export const isLocale = (v: unknown): v is Locale => typeof v === "string" && (LOCALES as readonly string[]).includes(v);

/**
 * First supported language among BCP 47 tags in preference order
 * ("fr-CH", "de-AT"...), English when none matches.
 */
export function matchLocale(tags: readonly string[]): Locale {
  for (const tag of tags) {
    const primary = tag.toLowerCase().split(/[-_]/)[0];
    if (isLocale(primary)) return primary;
  }
  return "en";
}
