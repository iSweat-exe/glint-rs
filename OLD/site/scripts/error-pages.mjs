// Writes the error pages into site/public: 400.html, 404.html, 500.html, offline.html.
// Run from the repo root after changing the copy: node site/scripts/error-pages.mjs
//
// They are self-contained on purpose (inline CSS and SVG, no React, no web font):
// a 500 must show even when the site's own files fail, and the offline page is
// served by the service worker (site/public/sw.js) with no network at all.
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";

const DOWNLOAD = "https://github.com/iSweat-exe/Glint/releases/latest";
const ISSUES = "https://github.com/iSweat-exe/Glint/issues";
const SPARK = "M12 0C12.9 7.6 16.4 11.1 24 12C16.4 12.9 12.9 16.4 12 24C11.1 16.4 7.6 12.9 0 12C7.6 11.1 11.1 7.6 12 0Z";

const PAGES = {
  400: {
    code: "400",
    title: "That link didn't come through right.",
    text: "The address was cut or garbled on the way here. Head back to the home page and try again from there.",
    actions: ["home", "download"],
  },
  404: {
    code: "404",
    title: "This page isn't here.",
    text: "It may have moved, or the link has a typo. Everything about Glint is one click away.",
    actions: ["home", "download"],
  },
  500: {
    code: "500",
    title: "Something went wrong on our side.",
    text: "Not on yours. Give it a moment and try again. If it keeps happening, tell us on GitHub.",
    actions: ["retry", "home", "issue"],
  },
  offline: {
    code: "Offline",
    title: "Can't reach the internet.",
    text: "This page needs a connection. Check your Wi-Fi or network, then try again. The Glint app itself keeps running on your PC.",
    actions: ["retry", "home"],
  },
};

const ACTION = {
  home: '<a class="btn" href="/">Back to Glint</a>',
  download: `<a class="link" href="${DOWNLOAD}">Download Glint free <span aria-hidden="true">›</span></a>`,
  retry: '<button class="btn" type="button" onclick="location.reload()">Try again</button>',
  issue: `<a class="link" href="${ISSUES}">Report an issue <span aria-hidden="true">›</span></a>`,
};

const page = (key, p) => {
  // The first action is the main button; the rest are quieter.
  const [first, ...rest] = p.actions;
  const main = ACTION[first];
  const others = rest.map((a) => ACTION[a].replace('class="btn"', 'class="link"')).join("\n        ");
  const label = key === "offline" ? "You're offline" : `Error ${p.code}`;
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="robots" content="noindex">
<meta name="theme-color" content="#2A5BDF">
<title>${label} · Glint</title>
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<style>
  :root { --navy: #0d1b3e; --blue: #2a5bdf; --mist: #f4f5f9; --grey: #6e6e73; --ink2: #424245; }
  * { box-sizing: border-box; }
  html, body { margin: 0; height: 100%; }
  body {
    display: flex; flex-direction: column; min-height: 100%;
    background: #fff; color: var(--navy);
    font-family: "Inter Variable", "Inter", system-ui, -apple-system, "Segoe UI", sans-serif;
    -webkit-font-smoothing: antialiased; text-rendering: optimizeLegibility;
  }
  header { height: 56px; border-bottom: 1px solid rgba(0,0,0,.08); }
  header a { max-width: 1120px; margin: 0 auto; height: 100%; padding: 0 clamp(16px, 4vw, 32px); display: flex; align-items: center; gap: 10px; color: var(--navy); text-decoration: none; font-weight: 700; font-size: 22px; letter-spacing: -.035em; }
  .tile { display: flex; align-items: center; justify-content: center; background: linear-gradient(180deg, #2a5bdf 0%, #0d1b3e 100%); }
  main { flex: 1; display: flex; align-items: center; justify-content: center; padding: 56px 16px 72px; }
  .box { max-width: 560px; text-align: center; display: flex; flex-direction: column; align-items: center; }
  .icon { width: 72px; height: 72px; border-radius: 20px; box-shadow: 0 14px 30px rgba(13,27,62,.25); margin-bottom: 28px; animation: rise .8s cubic-bezier(.22,1,.36,1) both; }
  .code { margin: 0; font-size: clamp(64px, 14vw, 120px); line-height: .95; font-weight: 700; letter-spacing: -.05em; background: linear-gradient(180deg, #2a5bdf, #0d1b3e); -webkit-background-clip: text; background-clip: text; color: transparent; animation: rise .8s .06s cubic-bezier(.22,1,.36,1) both; }
  h1 { margin: 20px 0 0; font-size: clamp(26px, 4vw, 34px); line-height: 1.12; font-weight: 700; letter-spacing: -.03em; animation: rise .8s .12s cubic-bezier(.22,1,.36,1) both; }
  p { margin: 14px 0 0; max-width: 40ch; font-size: 17px; line-height: 1.5; color: var(--grey); animation: rise .8s .18s cubic-bezier(.22,1,.36,1) both; }
  .actions { margin-top: 32px; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 14px 28px; animation: rise .8s .24s cubic-bezier(.22,1,.36,1) both; }
  .btn { display: inline-flex; align-items: center; min-height: 50px; padding: 0 28px; border: 0; border-radius: 999px; background: var(--blue); color: #fff; font-family: inherit; font-size: 17px; font-weight: 600; line-height: 1; text-decoration: none; cursor: pointer; transition: background-color .2s, transform .25s cubic-bezier(.22,1,.36,1); }
  .btn:hover { background: #2450c8; }
  .btn:active { transform: scale(.97); }
  .link { display: inline-flex; align-items: center; gap: 4px; min-height: 44px; color: var(--blue); font-size: 17px; font-weight: 500; text-decoration: none; }
  .link:hover { text-decoration: underline; }
  :focus-visible { outline: 3px solid #336dff; outline-offset: 3px; border-radius: 10px; }
  footer { padding: 20px 16px 28px; text-align: center; font-size: 12px; color: var(--grey); background: var(--mist); }
  @keyframes rise { from { opacity: 0; transform: translateY(12px); } to { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { * { animation: none !important; transition: none !important; } }
  @media (max-width: 640px) { .btn { width: 100%; justify-content: center; min-height: 52px; } .actions { flex-direction: column; align-items: stretch; width: 100%; } }
</style>
</head>
<body>
  <header>
    <a href="/" aria-label="Glint home">
      <span class="tile" aria-hidden="true" style="width:30px;height:30px;border-radius:9px"><svg width="16" height="16" viewBox="0 0 24 24"><path d="${SPARK}" fill="#fff"/></svg></span>
      glint
    </a>
  </header>
  <main>
    <div class="box">
      <span class="tile icon" aria-hidden="true"><svg width="36" height="36" viewBox="0 0 24 24"><path d="${SPARK}" fill="#fff"/></svg></span>
      <p class="code" aria-hidden="true">${p.code}</p>
      <h1>${p.title}</h1>
      <p>${p.text}</p>
      <div class="actions">
        ${main}
        ${others}
      </div>
    </div>
  </main>
  <footer>© 2026 · Glint · Not affiliated with Apple Inc. or Microsoft Corporation.</footer>
</body>
</html>
`;
};

for (const [key, p] of Object.entries(PAGES)) {
  const file = resolve("site/public", `${key}.html`);
  writeFileSync(file, page(key, p));
  console.log(`site/public/${key}.html`);
}
