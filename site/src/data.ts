import type { DockStyle } from "../../src/store/layoutModel";
import type { SizeKey } from "../../src/widgets/types";

/** Offer and links. Change the price here only: every mention on the page reads it. */
export const PRICE = "$6.99";
export const VERSION = "0.1.0";

// TODO before launch: replace with the Polar or Lemon Squeezy checkout link.
export const CHECKOUT = "#checkout";
// The free installer stays on GitHub Releases.
export const DOWNLOAD = "https://github.com/iSweat-exe/Glint/releases/latest";
export const RELEASES = "https://github.com/iSweat-exe/Glint/releases";
export const ISSUES = "https://github.com/iSweat-exe/Glint/issues";

// The page's words live in site/src/i18n (one dictionary per language); this
// file keeps what is the same in every language: links, files, flags.

/** Page sections in the nav, by their key in `nav` of the dictionary. */
export const NAV = [
  { href: "#glass", key: "glass" },
  { href: "#widgets", key: "widgets" },
  { href: "#behavior", key: "behavior" },
  { href: "#launcher", key: "launcher" },
  { href: "#personalize", key: "personalize" },
  { href: "#pricing", key: "pricing" },
  { href: "#faq", key: "faq" },
] as const;

/** Behavior videos, in the order of `behavior.features` in the dictionary. */
export const FEATURE_FILES = ["magnification.mp4", "window-previews.mp4", "attention-bounce.mp4", "smart-hide.mp4", "multi-monitor.mp4"];

/** Which rows of `pricing.plan` (same order) are in the free version. */
export const PLAN_FREE = [true, true, true, true, true, true, false, false, false];

/** The app's three dock styles (src/styles/tokens.ts `dockStyles`); names in `personalize.styles`. */
export const STYLES: { id: DockStyle; pro: boolean }[] = [
  { id: "clear", pro: false },
  { id: "black", pro: true },
  { id: "white", pro: true },
];

/** Real widgets shown in the Personalize stage. */
export const LOOK_ITEMS: { id: string; size: SizeKey }[] = [
  { id: "clock-weather", size: "small" },
  { id: "day-progress", size: "medium" },
  { id: "now-playing", size: "large" },
  { id: "battery", size: "small" },
];
