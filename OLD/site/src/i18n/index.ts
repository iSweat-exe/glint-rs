/**
 * The website in five languages. English lives at the root (/, /legal.html);
 * each other language under its code (/fr/, /fr/legal.html...), so every page
 * has one stable URL per language for search engines (hreflang, see seo.ts).
 * The language list is the app's (src/i18n/locales.ts).
 *
 * No React here: seo.ts reads this from Node at build time.
 */
import { LOCALES, isLocale, type Locale } from "../../../src/i18n/locales";
import { format, type Vars } from "../../../src/i18n/format";
import { PRICE, VERSION } from "../data";
import { siteDe } from "./de";
import { siteEn, type SiteMessages } from "./en";
import { siteEs } from "./es";
import { siteFr } from "./fr";
import { siteIt } from "./it";

export { LOCALES, isLocale, type Locale };
export type { SiteMessages };

export const SITE_TEXT: Record<Locale, SiteMessages> = { en: siteEn, fr: siteFr, de: siteDe, es: siteEs, it: siteIt };

export type SitePage = "index" | "legal";

/** The address of a page in a language: "/", "/fr/", "/legal.html", "/de/legal.html". */
export function pagePath(page: SitePage, locale: Locale): string {
  const base = locale === "en" ? "/" : `/${locale}/`;
  return page === "index" ? base : `${base}legal.html`;
}

/** The language a page address is in ("/fr/legal.html" -> "fr"). */
export function localeOfPath(path: string): Locale {
  const first = path.split("/").filter(Boolean)[0];
  return isLocale(first) ? first : "en";
}

/** Fills {price}, {version} and any other values in a site message. */
export const fill = (locale: Locale, template: string, vars: Vars = {}): string => format(locale, template, { price: PRICE, version: VERSION, ...vars });
