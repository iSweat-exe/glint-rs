// Renders the social preview (site/og/og.html -> site/og/og.png, 1200x630)
// and the README banner (assets/banner/banner.html -> banner.png, 3200x1120).
// Run from the repo root: bun site/scripts/render-og.mjs
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { findBrowser } from "./browser.mjs";

const browser = findBrowser();
if (!browser) {
  console.error("No Chromium browser found; set BROWSER_PATH.");
  process.exit(1);
}

const jobs = [
  // Then saved as site/public/og.jpg (JPEG, under 300 kB: WhatsApp drops larger previews).
  { src: "site/og/og.html", out: "site/og/og.png", w: 1200, h: 630, scale: 1 },
  { src: "assets/banner/banner.html", out: "assets/banner/banner.png", w: 1600, h: 560, scale: 2 },
];

for (const j of jobs) {
  execFileSync(browser, [
    "--headless=new",
    "--disable-gpu",
    "--hide-scrollbars",
    `--force-device-scale-factor=${j.scale}`,
    `--window-size=${j.w},${j.h}`,
    "--virtual-time-budget=4000",
    `--screenshot=${resolve(j.out)}`,
    pathToFileURL(resolve(j.src)).href,
  ], { stdio: "ignore" });
  console.log(`${j.out} (${j.w * j.scale}x${j.h * j.scale})`);
}
