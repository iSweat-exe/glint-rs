/** Build-time prerender entry (site/scripts/prerender.mjs): each page as HTML, in each language. */
import { renderToString } from "react-dom/server";
import { setLocale } from "../../src/i18n";
import { headTags, pagesSeo } from "./seo";
import type { Locale } from "./i18n";
import { LandingTree, LegalTree } from "./pages";

export { LOCALES, pagePath } from "./i18n";

export const render = {
  "index.html": (locale: Locale) => {
    setLocale(locale);
    return renderToString(<LandingTree locale={locale} />);
  },
  "legal.html": (locale: Locale) => {
    setLocale(locale);
    return renderToString(<LegalTree locale={locale} />);
  },
};

/** The <head> SEO tags of a page in a language (`site`: public origin or ""). */
export const head = (file: "index.html" | "legal.html", locale: Locale, site: string) => headTags(pagesSeo(site, locale)[file]!, site);
