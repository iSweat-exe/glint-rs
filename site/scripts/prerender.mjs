// Prerenders the built site to static HTML, then finishes robots.txt, sitemap.xml
// and the agent manifests.
//
// Most AI crawlers (and many other bots) read only the first HTML response and
// never run JavaScript, so a client-rendered page looks empty to them. This
// builds site/src/ssr.tsx for Node, renders each page with React
// (renderToString) and writes the result into its HTML file. In the browser,
// React takes that HTML over (hydrateRoot) instead of painting the page again.
// The real dock and widgets are not prerendered: their stand-ins are, and the
// browser loads them after.
//
// Run after `vite build`, from the repo root. SITE_URL (or VITE_SITE_URL) is the
// public origin, e.g. https://glint.example: it is needed for the sitemap and
// for the absolute URLs in canonical / Open Graph tags and the agent manifests.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { build } from "vite";

const DIST = resolve("site/dist");
const SSR_OUT = resolve("site/dist-ssr");
const PAGES = [
  { file: "index.html", page: "index", priority: "1.0" },
  { file: "legal.html", page: "legal", priority: "0.3" },
];
const SITE = (process.env.SITE_URL || process.env.VITE_SITE_URL || "").replace(/\/$/, "");

// 1. Server build of the page trees.
await build({
  configFile: resolve("site/vite.config.ts"),
  logLevel: "warn",
  build: {
    ssr: "src/ssr.tsx",
    outDir: SSR_OUT,
    emptyOutDir: true,
    rollupOptions: { input: "src/ssr.tsx", output: { entryFileNames: "ssr.mjs" } },
  },
});

let LOCALES = ["en"];
let pagePath = (page) => (page === "index" ? "/" : "/legal.html");
try {
  const ssr = await import(pathToFileURL(resolve(SSR_OUT, "ssr.mjs")).href);
  LOCALES = ssr.LOCALES;
  pagePath = ssr.pagePath;
  // 2. Render each page in each language. English replaces the built file;
  // the others go to /<lang>/<file>, each with its own <html lang> and <head>.
  for (const p of PAGES) {
    const template = readFileSync(resolve(DIST, p.file), "utf8");
    if (!template.includes('<div id="root"></div>')) throw new Error(`${p.file}: no empty #root to fill`);
    if (!/<!--seo:start-->[\s\S]*<!--seo:end-->/.test(template)) throw new Error(`${p.file}: no SEO markers`);
    for (const locale of LOCALES) {
      const body = ssr.render[p.file](locale);
      const html = template
        .replace(/<html lang="[a-z]+">/, `<html lang="${locale}">`)
        .replace(/<!--seo:start-->[\s\S]*<!--seo:end-->/, () => `<!--seo:start-->${ssr.head(p.file, locale, SITE)}<!--seo:end-->`)
        .replace('<div id="root"></div>', () => `<div id="root">${body}</div>`);
      const out = resolve(DIST, "." + pagePath(p.page, locale) + (p.page === "index" ? "index.html" : ""));
      mkdirSync(dirname(out), { recursive: true });
      writeFileSync(out, html);
      console.log(`[prerender] ${locale}/${p.file}: ${Math.round(body.length / 1024)} kB of HTML`);
    }
  }
} finally {
  rmSync(SSR_OUT, { recursive: true, force: true });
}

// 3. The agent manifests (ARD) carry relative URLs in site/public; make them absolute.
if (SITE) {
  for (const f of [".well-known/ai-catalog.json", ".well-known/ard.json"]) {
    const p = resolve(DIST, f);
    const m = JSON.parse(readFileSync(p, "utf8"));
    for (const k of ["documentationUrl", "logoUrl"]) if (m.host?.[k]?.startsWith("/")) m.host[k] = SITE + m.host[k];
    writeFileSync(p, JSON.stringify(m, null, 2) + "\n");
  }
}

// 4. robots.txt comes from site/public; point it at the sitemap once the origin is known.
if (SITE) {
  const robotsPath = resolve(DIST, "robots.txt");
  writeFileSync(robotsPath, readFileSync(robotsPath, "utf8").trimEnd() + `\n\nSitemap: ${SITE}/sitemap.xml\n`);
}

// 5. sitemap.xml
if (SITE) {
  const today = new Date().toISOString().slice(0, 10);
  // One <url> per page and language, each listing every language version (hreflang).
  const urls = PAGES.flatMap((p) => {
    const alts = [...LOCALES.map((l) => [l, pagePath(p.page, l)]), ["x-default", pagePath(p.page, "en")]]
      .map(([l, path]) => `    <xhtml:link rel="alternate" hreflang="${l}" href="${SITE}${path}" />`)
      .join("\n");
    return LOCALES.map((l) => `  <url>\n    <loc>${SITE}${pagePath(p.page, l)}</loc>\n${alts}\n    <lastmod>${today}</lastmod>\n    <priority>${p.priority}</priority>\n  </url>`);
  }).join("\n");
  writeFileSync(
    resolve(DIST, "sitemap.xml"),
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls}\n</urlset>\n`,
  );
  console.log(`[prerender] sitemap.xml for ${SITE}`);
} else {
  console.warn("[prerender] SITE_URL is not set: no sitemap.xml, and no canonical or absolute Open Graph URLs.");
}

// Sanity check: the landing page must carry its main text in the raw HTML.
if (!readFileSync(resolve(DIST, "index.html"), "utf8").includes("The dock Windows deserved")) throw new Error("index.html: prerendered text missing");
for (const l of LOCALES.filter((x) => x !== "en")) {
  if (!readFileSync(resolve(DIST, l, "index.html"), "utf8").includes(`<html lang="${l}">`)) throw new Error(`${l}/index.html: not prerendered`);
}
