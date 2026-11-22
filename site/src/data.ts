import type { DockStyle } from "../../src/store/layoutModel";
import type { AccentId } from "../../src/styles/tokens";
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

export const NAV = [
  { href: "#glass", label: "Clear Glass" },
  { href: "#widgets", label: "Widgets" },
  { href: "#behavior", label: "Behavior" },
  { href: "#launcher", label: "Launcher" },
  { href: "#personalize", label: "Personalize" },
  { href: "#pricing", label: "Free vs Pro" },
  { href: "#faq", label: "FAQ" },
] as const;

export interface Feature {
  title: string;
  text: string;
  file: string;
  alt: string;
}

export const FEATURES: Feature[] = [
  { title: "Icons that lean in.", text: "Icons swell smoothly under your cursor, so the one you want is always the biggest.", file: "magnification.mp4", alt: "icons magnify under the cursor" },
  { title: "See before you switch.", text: "Hover an app to see live previews of its open windows.", file: "window-previews.mp4", alt: "live window previews on hover" },
  { title: "A gentle nudge.", text: "When an app needs you, its icon bounces until you look.", file: "attention-bounce.mp4", alt: "an icon bounces to ask for attention" },
  { title: "There when you need it.", text: "The dock steps aside when a window covers it, and comes back when you push the cursor to the edge.", file: "smart-hide.mp4", alt: "the dock hides behind a window and returns at the screen edge" },
  { title: "One dock, every screen.", text: "With several monitors, a single dock follows the screen you are working on.", file: "multi-monitor.mp4", alt: "one dock following the active monitor" },
];

export interface WidgetGroup {
  title: string;
  items: { name: string; pro: boolean }[];
}

// Items starting with '*' are Pro.
const G: [string, string[]][] = [
  ["Time & weather", ["Clock & Weather", "Today", "Calendar", "Day timeline", "Day, month & year progress", "Sunrise & sunset", "Weather: hourly, details, forecast"]],
  ["System", ["CPU & RAM", "*Top processes", "Storage & network", "Temperature", "Battery, in five looks", "Brightness, audio & microphone", "Quick toggles & Do Not Disturb", "Tray & notifications"]],
  ["Media", ["Now Playing, in four sizes", "*Wallpaper gallery, compatible with Wallpaper Engine", "Screenshot"]],
  ["Focus", ["Notes", "To-dos", "Timer & stopwatch", "Focus timer", "*App usage", "Search & commands", "*Widget stack"]],
  ["AI", ["*Claude Usage", "*Claude Cost", "*Codex Usage", "*AI Limits"]],
  ["Creators & developers", ["*GitHub, in three views", "*YouTube", "*X", "*TikTok", "*Instagram", "*Plausible, Datafast & Dub", "*Search Console", "*Gmail", "*LeetCode"]],
  ["Games & markets", ["*osu!: profile, rank, recent, best", "*Crypto"]],
];

export const GROUPS: WidgetGroup[] = G.map(([title, items]) => ({
  title,
  items: items.map((n) => (n.startsWith("*") ? { name: n.slice(1), pro: true } : { name: n, pro: false })),
}));

export interface PlanRow {
  feature: string;
  free: boolean;
  note: string;
}

export const PLAN: PlanRow[] = [
  { feature: "The dock", free: true, note: "Magnification, window previews, smart hide, multi-monitor" },
  { feature: "Clear Glass", free: true, note: "" },
  { feature: "Alt + Space launcher", free: true, note: "" },
  { feature: "Light and dark, with cross-fade", free: true, note: "" },
  { feature: "Essential widgets", free: true, note: "Clock, weather, calendar, system, Now Playing, notes, to-dos, timers" },
  { feature: "Automatic updates", free: true, note: "" },
  { feature: "Every widget, more than 70", free: false, note: "Claude & Codex usage, GitHub, YouTube, X, TikTok, Instagram, osu!, crypto, app usage" },
  { feature: "Dark and White styles", free: false, note: "" },
  { feature: "Every accent color", free: false, note: "" },
];


/** Names for the app's accent ids (src/styles/tokens.ts `accents`). */
export const ACCENT_NAMES: Record<AccentId, string> = {
  blue: "Blue", purple: "Purple", pink: "Pink", red: "Red", orange: "Orange",
  yellow: "Yellow", green: "Green", graphite: "Graphite", indigo: "Indigo", teal: "Teal",
};

/** The app's three dock styles (src/styles/tokens.ts `dockStyles`). */
export const STYLES: { id: DockStyle; name: string; desc: string; pro: boolean }[] = [
  { id: "clear", name: "Clear", desc: "Clear Glass, follows light and dark", pro: false },
  { id: "black", name: "Dark", desc: "Solid, always dark", pro: true },
  { id: "white", name: "White", desc: "Solid, always light", pro: true },
];

/** Real widgets shown in the Personalize stage. */
export const LOOK_ITEMS: { id: string; size: SizeKey }[] = [
  { id: "clock-weather", size: "small" },
  { id: "day-progress", size: "medium" },
  { id: "now-playing", size: "large" },
  { id: "battery", size: "small" },
];

export interface Faq {
  q: string;
  a: string;
  mobileOnly?: boolean;
}

export const FAQS: Faq[] = [
  {
    q: "What is Glint?",
    a: `Glint is a free dock for Windows 11 that replaces the taskbar. It floats at the bottom or top of the screen, is drawn in real refractive Clear Glass, and holds your apps plus live widgets such as the clock and weather, the song that's playing, CPU and battery. Glint Pro unlocks every widget and style for ${PRICE}, once.`,
  },
  {
    q: "How do I replace the Windows 11 taskbar with a dock?",
    a: "Download Glint for free and run the installer. Glint hides the Windows taskbar while it runs and shows its dock instead, with your pinned apps and widgets. Quit Glint and the taskbar comes back exactly as it was.",
  },
  { q: "Is Glint free?", a: "Yes. The dock, Clear Glass, the launcher and the essential widgets are free, with no time limit. Pro unlocks every widget, every style and every accent color." },
  { q: "Is Pro a subscription?", a: `No. You pay ${PRICE} once, and Pro is yours for life, future updates included.` },
  { q: "How do I upgrade?", a: "Buy Pro, and your license key arrives by email. Paste it in Settings and everything unlocks. No reinstall." },
  { q: "Can I buy Pro from my phone?", a: "Yes. Your license key arrives by email. Install the free app on your PC, paste the key in Settings, and everything unlocks.", mobileOnly: true },
  { q: "What happens to the Windows taskbar?", a: "Glint hides it while it runs. Quit Glint and the taskbar comes back exactly as it was." },
  { q: "Does it work on Windows 10?", a: "Glint is made for Windows 11." },
  { q: "Can I put the dock at the top of the screen?", a: "Yes. The dock sits on the bottom or the top edge, as a floating pill, a smaller pill, or a full-width bar." },
  { q: "Does Glint work with several monitors?", a: "Yes. There is one dock: push the cursor against the bottom edge of another screen and it moves there. The Windows taskbars stay hidden on every screen." },
  { q: "Does Glint send my data anywhere?", a: "No. Your layout and settings stay on your PC. Glint only contacts outside services for features you turn on, such as the weather, and checks GitHub for updates." },
];
