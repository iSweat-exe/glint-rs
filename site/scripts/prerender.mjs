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
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { build } from "vite";

const DIST = resolve("site/dist");
const SSR_OUT = resolve("site/dist-ssr");
const PAGES = [
  { file: "index.html", path: "/", priority: "1.0" },
  { file: "legal.html", path: "/legal.html", priority: "0.3" },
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

try {
  const { render } = await import(pathToFileURL(resolve(SSR_OUT, "ssr.mjs")).href);
  // 2. Render each page into its built HTML.
  for (const p of PAGES) {
    const file = resolve(DIST, p.file);
    const html = readFileSync(file, "utf8");
    const body = render[p.file]();
    if (!html.includes('<div id="root"></div>')) throw new Error(`${p.file}: no empty #root to fill`);
    writeFileSync(file, html.replace('<div id="root"></div>', `<div id="root">${body}</div>`));
    console.log(`[prerender] ${p.file}: ${Math.round(body.length / 1024)} kB of HTML`);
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
  const urls = PAGES.map((p) => `  <url>\n    <loc>${SITE}${p.path}</loc>\n    <lastmod>${today}</lastmod>\n    <priority>${p.priority}</priority>\n  </url>`).join("\n");
  writeFileSync(resolve(DIST, "sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`);
  console.log(`[prerender] sitemap.xml for ${SITE}`);
} else {
  console.warn("[prerender] SITE_URL is not set: no sitemap.xml, and no canonical or absolute Open Graph URLs.");
}

// Sanity check: the landing page must carry its main text in the raw HTML.
if (!readFileSync(resolve(DIST, "index.html"), "utf8").includes("The dock Windows deserved")) throw new Error("index.html: prerendered text missing");
