/**
 * Everything search engines and AI assistants read about the page: title,
 * description, Open Graph / X cards and schema.org structured data. The Vite
 * plugin in site/vite.config.ts writes it into each page's <head> at build
 * time, so it is in the raw HTML (most AI crawlers never run JavaScript).
 *
 * The text reuses the page's own data (price, FAQ) so they never disagree.
 */
import { DOWNLOAD, FAQS, ISSUES, PRICE, RELEASES, VERSION } from "./data";

export interface PageSeo {
  path: string;
  title: string;
  description: string;
  /** Pages that should not show up in results. */
  noindex?: boolean;
  jsonLd?: object[];
}

const NAME = "Glint";
const PRICE_NUMBER = PRICE.replace(/[^0-9.]/g, "");

const FEATURES = [
  "Floating dock that replaces the Windows 11 taskbar",
  "Clear Glass: real-time refraction of the wallpaper and windows behind the dock",
  "More than 70 live widgets: clock and weather, now playing, CPU, RAM, battery, calendar, focus timer, Claude and Codex usage, GitHub, crypto, osu!",
  "Alt + Space app launcher",
  "Icon magnification, live window previews, smart hide",
  "One dock across several monitors",
  "Dock on the bottom or top edge, three bar sizes",
  "Light and dark themes, accent colors, three dock styles",
  "Automatic updates",
];

function landingJsonLd(site: string): object[] {
  const url = site ? site + "/" : undefined;
  const image = site ? `${site}/og.jpg` : undefined;
  return [
    {
      "@context": "https://schema.org",
      "@type": "SoftwareApplication",
      name: NAME,
      alternateName: ["Glint dock", "Glint for Windows 11"],
      description:
        "Glint is a free floating dock for Windows 11 that replaces the taskbar. It is drawn in real refractive Clear Glass and carries pinned apps, more than 70 live widgets and an Alt + Space launcher. Glint Pro unlocks every widget and style with a one-time purchase.",
      applicationCategory: "UtilitiesApplication",
      applicationSubCategory: "Taskbar replacement, dock",
      operatingSystem: "Windows 11",
      softwareVersion: VERSION,
      downloadUrl: DOWNLOAD,
      releaseNotes: RELEASES,
      softwareHelp: ISSUES,
      isAccessibleForFree: true,
      featureList: FEATURES,
      ...(url ? { url } : {}),
      ...(image ? { image, screenshot: image } : {}),
      offers: [
        { "@type": "Offer", name: "Glint", price: "0", priceCurrency: "USD", availability: "https://schema.org/InStock", ...(url ? { url } : {}) },
        {
          "@type": "Offer",
          name: "Glint Pro (lifetime license)",
          description: "One-time purchase. Unlocks every widget, every dock style and every accent color. All future updates included.",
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
      mainEntity: [
        ...FAQS.filter((f) => !f.mobileOnly),
        { q: "I found a bug. Where do I report it?", a: `Open an issue on GitHub: ${ISSUES}` },
      ].map((f) => ({ "@type": "Question", name: f.q, acceptedAnswer: { "@type": "Answer", text: f.a } })),
    },
    {
      "@context": "https://schema.org",
      "@type": "WebSite",
      name: NAME,
      ...(url ? { url } : {}),
      description: "Glint, the free Clear Glass dock for Windows 11.",
      inLanguage: "en",
    },
  ];
}

export function pagesSeo(site: string): Record<string, PageSeo> {
  return {
    "index.html": {
      path: "/",
      title: "Glint: Free Dock for Windows 11 with Live Widgets",
      description: `Glint is a free floating dock that replaces the Windows 11 taskbar, with Clear Glass, 70+ live widgets and an Alt + Space launcher. Pro is ${PRICE}, once.`,
      jsonLd: landingJsonLd(site),
    },
    "legal.html": {
      path: "/legal.html",
      title: "Legal notice, terms, refunds and privacy · Glint",
      description: "Legal notice, terms of sale, right of withdrawal and refunds, privacy policy and cookies for Glint, the dock for Windows 11.",
    },
  };
}

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** The <head> tags for one page. `site` is the public origin without a trailing slash, or "". */
export function headTags(page: PageSeo, site: string): string {
  const url = site ? site + page.path : "";
  const image = site ? `${site}/og.jpg` : "/og.jpg";
  const tags = [
    `<title>${esc(page.title)}</title>`,
    `<meta name="description" content="${esc(page.description)}" />`,
    `<meta name="robots" content="${page.noindex ? "noindex, follow" : "index, follow, max-image-preview:large, max-snippet:-1"}" />`,
    url ? `<link rel="canonical" href="${url}" />` : "",
    `<meta name="application-name" content="${NAME}" />`,
    `<meta name="author" content="${NAME}" />`,
    // Open Graph (Facebook, LinkedIn, Discord, Slack, iMessage…) and X.
    `<meta property="og:type" content="website" />`,
    `<meta property="og:site_name" content="${NAME}" />`,
    `<meta property="og:locale" content="en_US" />`,
    `<meta property="og:title" content="${esc(page.title)}" />`,
    `<meta property="og:description" content="${esc(page.description)}" />`,
    url ? `<meta property="og:url" content="${url}" />` : "",
    // The preview card on X, Discord, Facebook, LinkedIn, WhatsApp, iMessage, Slack, Telegram.
    `<meta property="og:image" content="${image}" />`,
    url ? `<meta property="og:image:secure_url" content="${image}" />` : "",
    `<meta property="og:image:type" content="image/jpeg" />`,
    `<meta property="og:image:width" content="1200" />`,
    `<meta property="og:image:height" content="630" />`,
    `<meta property="og:image:alt" content="Glint, a Clear Glass dock for Windows 11" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
    `<meta name="twitter:title" content="${esc(page.title)}" />`,
    `<meta name="twitter:description" content="${esc(page.description)}" />`,
    `<meta name="twitter:image" content="${image}" />`,
    `<meta name="twitter:image:alt" content="Glint, a Clear Glass dock for Windows 11" />`,
    `<link rel="alternate" type="text/plain" title="Glint for AI assistants" href="/llms.txt" />`,
    ...(page.jsonLd ?? []).map((d) => `<script type="application/ld+json">${JSON.stringify(d).replace(/</g, "\\u003c")}</script>`),
  ];
  return tags.filter(Boolean).join("\n    ");
}
