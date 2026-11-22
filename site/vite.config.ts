import { defineConfig, loadEnv, type Plugin } from "vite";

// Just what the middleware below uses (the site has no Node type definitions).
interface Req {
  url?: string;
  originalUrl?: string;
  headers: { host?: string };
}
interface Res {
  setHeader(name: string, value: string): void;
  end(body: string): void;
}
interface Middlewares {
  middlewares: { use(fn: (req: object, res: object, next: () => void) => void): unknown };
}
import react from "@vitejs/plugin-react";
import { headTags, pagesSeo } from "./src/seo";
import { LOCALES, localeOfPath } from "./src/i18n";

/**
 * Writes each page's SEO head (title, description, Open Graph, hreflang,
 * structured data) into its HTML, where the `<!-- seo -->` marker sits,
 * between `<!--seo:start-->` and `<!--seo:end-->` so the prerender can swap
 * in each language's (site/scripts/prerender.mjs). SITE_URL / VITE_SITE_URL
 * is the public origin, for canonical and absolute image URLs.
 */
function seoHead(site: string): Plugin {
  return {
    name: "glint-seo-head",
    transformIndexHtml(html, ctx) {
      const locale = localeOfPath(ctx.originalUrl ?? ctx.path);
      const file = ctx.path.endsWith("legal.html") ? "legal.html" : "index.html";
      const page = pagesSeo(site, locale)[file]!;
      return html.replace("<!-- seo -->", `<!--seo:start-->${headTags(page, site)}<!--seo:end-->`).replace('<html lang="en">', `<html lang="${locale}">`);
    },
  };
}

/**
 * The other languages' pages (/fr/, /de/legal.html...) are written by the
 * prerender; the dev server answers those addresses with the English HTML,
 * and the page takes its language from the address.
 */
function localizedPages(): Plugin {
  const serve = (server: Middlewares): void => {
    server.middlewares.use((rawReq, _res, next) => {
      const req = rawReq as Req;
      const [path = "/", query] = (req.url ?? "/").split("?");
      const m = /^\/([a-z]{2})(\/.*)?$/.exec(path);
      if (m && m[1] !== "en" && (LOCALES as readonly string[]).includes(m[1]!)) {
        const rest = m[2] ?? "/";
        const target = rest === "/" || rest === "/index.html" ? "/index.html" : rest === "/legal.html" ? "/legal.html" : null;
        if (target) req.url = target + (query ? "?" + query : "");
      }
      next();
    });
  };
  return { name: "glint-localized-pages", configureServer: serve };
}

/**
 * The agent manifests (/.well-known/ai-catalog.json and ard.json) must use
 * absolute URLs ("format: uri"). The build makes them absolute from SITE_URL
 * (site/scripts/prerender.mjs); the dev and preview servers use the address
 * the page is opened at, so Lighthouse passes locally too.
 */
function agentManifests(site: string): Plugin {
  const serve = (server: Middlewares): void => {
    server.middlewares.use((rawReq, rawRes, next) => {
      const req = rawReq as Req;
      const res = rawRes as Res;
      const path = (req.url ?? "").split("?")[0];
      if (path !== "/.well-known/ai-catalog.json" && path !== "/.well-known/ard.json") return next();
      const origin = site || `http://${req.headers.host ?? "localhost"}`;
      const body = {
        specVersion: "1.0",
        host: { displayName: "Glint", documentationUrl: `${origin}/llms.txt`, logoUrl: `${origin}/apple-touch-icon.png` },
        entries: [],
      };
      res.setHeader("Content-Type", "application/json; charset=utf-8");
      res.end(JSON.stringify(body, null, 2));
    });
  };
  return { name: "glint-agent-manifests", configureServer: serve, configurePreviewServer: serve };
}

/** The site's real pages; any other page address is a 404. */
const PAGES = new Set([
  ...["/", "/index.html", "/legal.html", "/400.html", "/404.html", "/500.html", "/offline.html"],
  ...LOCALES.filter((l) => l !== "en").flatMap((l) => [`/${l}`, `/${l}/`, `/${l}/index.html`, `/${l}/legal.html`]),
]);

/**
 * Unknown page addresses get 404.html with a 404 status in dev and preview, as
 * the host does in production (most static hosts serve /404.html on their own).
 * Files (anything with an extension) and Vite's own paths are left alone.
 */
function notFoundPage(): Plugin {
  const serve = (server: Middlewares): void => {
    server.middlewares.use((rawReq, rawRes, next) => {
      const req = rawReq as Req;
      const res = rawRes as Res & { statusCode: number };
      const path = (req.url ?? "").split("?")[0] ?? "/";
      const isPage = !/^\/(@|src\/|node_modules\/|assets\/)/.test(path) && (!/\.[a-z0-9]+$/i.test(path) || path.endsWith(".html"));
      if (!isPage || PAGES.has(path)) return next();
      // @ts-expect-error The site has no Node type definitions; Vite runs this in Node.
      import("node:fs").then((fs: { readFileSync(p: string, e: string): string }) => {
        res.statusCode = 404;
        res.setHeader("Content-Type", "text/html; charset=utf-8");
        res.end(fs.readFileSync("site/public/404.html", "utf8"));
      }, next);
    });
  };
  return { name: "glint-404", configureServer: serve, configurePreviewServer: serve };
}

// The public landing page. Separate from the dock app: own root, own port, own build.
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, "site", "");
  // With no prefix, loadEnv also reads the shell environment (SITE_URL=… bun run site:build).
  const site = (env.SITE_URL || env.VITE_SITE_URL || "").replace(/\/$/, "");
  return {
    root: "site", // scripts run from the repo root
    plugins: [react(), localizedPages(), seoHead(site), agentManifests(site), notFoundPage()],
    server: { port: 1430, strictPort: true },
    build: {
      outDir: "dist",
      emptyOutDir: true,
      target: "es2020",
      // Two pages: the landing page and the legal page.
      rollupOptions: { input: { main: "site/index.html", legal: "site/legal.html" } },
    },
  };
});
