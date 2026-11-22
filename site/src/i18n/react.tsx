/**
 * The page's language for its components: set once at the root (the page's
 * address decides it, see LandingTree / LegalTree), read with `useSite()`.
 */
import { createContext, useContext, type ReactNode } from "react";
import { rich } from "../../../src/i18n/format";
import type { Vars } from "../../../src/i18n/format";
import { fill, SITE_TEXT, type Locale, type SiteMessages } from "./index";

const LocaleContext = createContext<Locale>("en");

export function SiteLocale({ locale, children }: { locale: Locale; children: ReactNode }) {
  return <LocaleContext.Provider value={locale}>{children}</LocaleContext.Provider>;
}

export const useSiteLocale = (): Locale => useContext(LocaleContext);

/** The page's text, and `f()` to fill {price}, {version} and other values. */
export function useSite(): { t: SiteMessages; locale: Locale; f: (template: string, vars?: Vars) => string; r: (template: string, nodes: Record<string, ReactNode>) => ReactNode[] } {
  const locale = useSiteLocale();
  return {
    t: SITE_TEXT[locale],
    locale,
    f: (template, vars) => fill(locale, template, vars),
    r: (template, nodes) => rich(fill(locale, template, Object.fromEntries(Object.keys(nodes).map((k) => [k, `{${k}}`]))), nodes),
  };
}
