/**
 * The page in another language: plain links (one URL per language, so it
 * works without JavaScript and crawlers follow it), in a native disclosure.
 */
import { LOCALES, pagePath, SITE_TEXT, type SitePage } from "./i18n";
import { useSite } from "./i18n/react";

export function LanguageMenu({ page }: { page: SitePage }) {
  const { t, locale } = useSite();
  return (
    <details className="od-lang">
      <summary aria-label={t.nav.language}>
        <span aria-hidden="true">{locale.toUpperCase()}</span>
      </summary>
      <ul>
        {LOCALES.map((l) => (
          <li key={l}>
            <a href={pagePath(page, l)} hrefLang={l} lang={l} aria-current={l === locale ? "page" : undefined}>
              {SITE_TEXT[l].languageName}
            </a>
          </li>
        ))}
      </ul>
    </details>
  );
}
