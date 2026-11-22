/**
 * Everything search engines and AI assistants read about the page: title,
 * description, Open Graph / X cards and schema.org structured data. The Vite
 * plugin in site/vite.config.ts writes it into each page's <head> at build
 * time, so it is in the raw HTML (most AI crawlers never run JavaScript).
 *
 * The text reuses the page's own data (price, FAQ) so they never disagree.
 */
import { DOWNLOAD, ISSUES, PRICE, RELEASES, VERSION } from "./data";
import { fill, LOCALES, pagePath, SITE_TEXT, type Locale, type SitePage } from "./i18n";

export interface PageSeo {
  page: SitePage;
  locale: Locale;
  path: string;
  title: string;
  description: string;
  /** Pages that should not show up in results. */
  noindex?: boolean;
  jsonLd?: object[];
}

const NAME = "Glint";
const PRICE_NUMBER = PRICE.replace(/[^0-9.]/g, "");

function landingJsonLd(site: string, locale: Locale): object[] {
  const t = SITE_TEXT[locale];
  const f = (m: string) => fill(locale, m);
  const url = site ? site + pagePath("index", locale) : undefined;
  const image = site ? `${site}/og.jpg` : undefined;
  return [
    {
      "@context": "https://schema.org",
      "@type": "SoftwareApplication",
      name: NAME,
      alternateName: ["Glint dock", "Glint for Windows 11"],
      description: t.seo.appDescription,
      applicationCategory: "UtilitiesApplication",
      applicationSubCategory: t.seo.subCategory,
      inLanguage: LOCALES,
      operatingSystem: "Windows 11",
      softwareVersion: VERSION,
      downloadUrl: DOWNLOAD,
      releaseNotes: RELEASES,
      softwareHelp: ISSUES,
      isAccessibleForFree: true,
      featureList: t.seo.features,
      ...(url ? { url } : {}),
      ...(image ? { image, screenshot: image } : {}),
      offers: [
        { "@type": "Offer", name: "Glint", price: "0", priceCurrency: "USD", availability: "https://schema.org/InStock", ...(url ? { url } : {}) },
        {
          "@type": "Offer",
          name: t.seo.proOffer,
          description: t.seo.proOfferDescription,
          price: PRICE_NUMBER,
          priceCurrency: "USD",
          availability: "https://schema.org/InStock",
          ...(url ? { url: url + "#pricing" } : {}),
        },
      ],
    },
    {
      "@context": "https://schema.org",
      "@type": "FAQPage",
      inLanguage: locale,
      mainEntity: [
        ...t.faq.items.filter((x) => !x.mobileOnly).map((x) => ({ q: x.q, a: f(x.a) })),
        { q: t.faq.bugQ, a: fill(locale, t.faq.bugAPlain, { url: ISSUES }) },
      ].map((x) => ({ "@type": "Question", name: x.q, acceptedAnswer: { "@type": "Answer", text: x.a } })),
    },
    {
      "@context": "https://schema.org",
      "@type": "WebSite",
      name: NAME,
      ...(url ? { url } : {}),
      description: t.seo.websiteDescription,
      inLanguage: locale,
    },
  ];
}

/** The SEO of each page in `locale` (English when omitted). */
export function pagesSeo(site: string, locale: Locale = "en"): Record<string, PageSeo> {
  const t = SITE_TEXT[locale].seo;
  return {
    "index.html": {
      page: "index",
      locale,
      path: pagePath("index", locale),
      title: t.title,
      description: fill(locale, t.description),
      jsonLd: landingJsonLd(site, locale),
    },
    "legal.html": {
      page: "legal",
      locale,
      path: pagePath("legal", locale),
      title: t.legalTitle,
      description: t.legalDescription,
    },
  };
}

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** The <head> tags for one page. `site` is the public origin without a trailing slash, or "". */
export function headTags(page: PageSeo, site: string): string {
  const url = site ? site + page.path : "";
  const t = SITE_TEXT[page.locale];
  // The same page in every language, and x-default (English) for anyone else.
  const alternates = [...LOCALES.map((l) => [l, pagePath(page.page, l)] as const), ["x-default", pagePath(page.page, "en")] as const].map(
    ([lang, path]) => `<link rel="alternate" hreflang="${lang}" href="${site}${path}" />`,
  );
  const image = site ? `${site}/og.jpg` : "/og.jpg";
  const tags = [
    `<title>${esc(page.title)}</title>`,
    `<meta name="description" content="${esc(page.description)}" />`,
    `<meta name="robots" content="${page.noindex ? "noindex, follow" : "index, follow, max-image-preview:large, max-snippet:-1"}" />`,
    url ? `<link rel="canonical" href="${url}" />` : "",
    ...alternates,
    `<meta name="application-name" content="${NAME}" />`,
    `<meta name="author" content="${NAME}" />`,
    // Open Graph (Facebook, LinkedIn, Discord, Slack, iMessage…) and X.
    `<meta property="og:type" content="website" />`,
    `<meta property="og:site_name" content="${NAME}" />`,
    `<meta property="og:locale" content="${t.ogLocale}" />`,
    ...LOCALES.filter((l) => l !== page.locale).map((l) => `<meta property="og:locale:alternate" content="${SITE_TEXT[l].ogLocale}" />`),
    `<meta property="og:title" content="${esc(page.title)}" />`,
    `<meta property="og:description" content="${esc(page.description)}" />`,
    url ? `<meta property="og:url" content="${url}" />` : "",
    // The preview card on X, Discord, Facebook, LinkedIn, WhatsApp, iMessage, Slack, Telegram.
    `<meta property="og:image" content="${image}" />`,
    url ? `<meta property="og:image:secure_url" content="${image}" />` : "",
    `<meta property="og:image:type" content="image/jpeg" />`,
    `<meta property="og:image:width" content="1200" />`,
    `<meta property="og:image:height" content="630" />`,
    `<meta property="og:image:alt" content="${esc(t.seo.ogAlt)}" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
    `<meta name="twitter:title" content="${esc(page.title)}" />`,
    `<meta name="twitter:description" content="${esc(page.description)}" />`,
    `<meta name="twitter:image" content="${image}" />`,
    `<meta name="twitter:image:alt" content="${esc(t.seo.ogAlt)}" />`,
    `<link rel="alternate" type="text/plain" title="${esc(t.seo.llms)}" href="/llms.txt" />`,
    ...(page.jsonLd ?? []).map((d) => `<script type="application/ld+json">${JSON.stringify(d).replace(/</g, "\\u003c")}</script>`),
  ];
  return tags.filter(Boolean).join("\n    ");
}
