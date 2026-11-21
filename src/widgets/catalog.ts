/**
 * Manifests for widgets that are planned but not implemented yet. They make
 * the gallery's counts and categories realistic and show as "coming soon".
 * When a folder `widgets/<id>/` exists, its real manifest replaces the entry
 * here (matching by id), so implementing one never requires editing this file.
 */
import type { CategoryId, GridSize, SizeKey, WidgetManifest } from "./types";
import type { DataSourceId } from "../data/types";

export const SIZE_UNITS: Record<SizeKey, GridSize> = {
  small: { w: 1, h: 1 },
  medium: { w: 2, h: 1 },
  large: { w: 3, h: 1 },
  xlarge: { w: 5, h: 1 },
};

/** `id` when it is not the slug of the name (a widget renamed after its id was set). */
type Row = [name: string, category: CategoryId, size: SizeKey, icon: string, sources?: DataSourceId[], id?: string];

export const slug = (name: string) =>
  name
    .toLowerCase()
    .replace(/&/g, " ")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/(^-|-$)/g, "");

const ROWS: Row[] = [
  // Clocks
  ["Clock", "clocks", "medium", "🕒"],
  ["Flip Clock", "clocks", "large", "🕓"],
  ["World Clocks", "clocks", "large", "🌐"],
  ["7 Days", "clocks", "xlarge", "📅"],
  ["World Time", "clocks", "large", "🌍"],
  ["Today", "clocks", "large", "☀️"],
  ["Date", "clocks", "large", "📆"],
  ["Day Number", "clocks", "small", "🔢"],
  ["Analog Minimal", "clocks", "small", "🕰️"],
  ["Segment Clock", "clocks", "large", "📟"],
  ["Clock & Weather", "clocks", "small", "⛅"],

  // Productivity
  ["App Usage", "productivity", "large", "⌚", undefined, "screen-time"],
  ["Focus Timer", "productivity", "large", "🍅", undefined, "pomodoro"],
  ["Timer", "productivity", "large", "⏲️"],
  ["Stopwatch", "productivity", "large", "⏱️"],
  ["Todos", "productivity", "large", "✅"],
  ["Notes", "productivity", "large", "📝"],
  ["Calendar", "productivity", "large", "🗓️"],
  ["Currency", "productivity", "large", "💱"],
  ["Day Timeline", "productivity", "xlarge", "📏"],
  ["Linear", "productivity", "large", "📐"],

  // System
  ["CPU", "system", "small", "🔲", ["system"]],
  ["RAM", "system", "small", "🧮", ["system"]],
  ["Temperature", "system", "large", "🌡️"],
  ["Network", "system", "large", "📶"],
  ["Battery", "system", "small", "🔋", ["system"]],
  ["Battery Ring", "system", "small", "⭕", ["system"]],
  ["Battery Core", "system", "small", "🔋", ["system"]],
  ["Battery Dots", "system", "medium", "⚫", ["system"]],
  ["Battery Gauge", "system", "small", "🎚️", ["system"]],
  ["Quick Toggles", "system", "xlarge", "🎛️"],
  ["Brightness", "system", "large", "🔆"],
  ["Theme Toggle", "system", "small", "🌓"],
  ["Do Not Disturb", "system", "small", "🌙"],
  ["Notifications", "system", "small", "🔔"],
  ["Show Desktop", "system", "small", "🖥️"],
  ["Keyboard", "system", "small", "⌨️"],
  ["Tray", "system", "small", "⌃"],
  ["Language", "system", "small", "🔤"],
  ["Top CPU", "system", "large", "📊", ["system"]],
  ["Top RAM", "system", "large", "📊", ["system"]],
  ["Month Progress", "system", "medium", "🗓️"],
  ["Day Progress", "system", "medium", "⏳"],
  ["Year Progress", "system", "medium", "📈"],

  // Apps & Files
  ["Apps", "apps-files", "large", "🧩", ["apps"]],
  ["Recently Opened", "apps-files", "large", "🕘"],
  ["Recycle Bin", "apps-files", "small", "🗑️"],
  ["Search", "apps-files", "large", "🔍"],
  ["Commands", "apps-files", "large", "⌘"],
  ["Storage", "apps-files", "large", "💽"],
  ["Screenshot Capture", "apps-files", "medium", "📸"],
  ["Wallpaper Gallery", "apps-files", "large", "🖼️"],

  // Media & Audio
  ["Now Playing", "media-audio", "xlarge", "🎵"],
  ["Now Playing Compact", "media-audio", "xlarge", "🎶"],
  ["Now Playing Mini", "media-audio", "small", "💿"],
  ["Now Playing Bar", "media-audio", "xlarge", "🎚️"],
  ["Audio Output", "media-audio", "large", "🔊"],
  ["Microphone", "media-audio", "small", "🎙️"],

  // AI
  ["Claude Usage", "ai", "medium", "✳️"],
  ["Codex Usage", "ai", "medium", "🌀"],
  ["Gemini Usage", "ai", "large", "✦"],
  ["DeepSeek Balance", "ai", "medium", "🐋"],

  // Analytics
  ["GitHub Activity", "analytics", "large", "🟩"],
  ["GitHub", "analytics", "medium", "🐙"],
  ["GitHub Overview", "analytics", "large", "🐙"],
  ["Search Console", "analytics", "large", "🔎"],
  ["DataFast Chart", "analytics", "large", "📉"],
  ["Plausible", "analytics", "large", "📈"],
  ["Dub", "analytics", "medium", "🔗"],
  ["LeetCode Stats", "analytics", "large", "🧠"],

  // Social
  ["X Profile", "social", "medium", "𝕏"],
  ["TikTok", "social", "medium", "🎬"],
  ["YouTube", "social", "medium", "▶️"],
  ["Instagram", "social", "medium", "📷"],
  ["WhatsApp", "social", "medium", "💬"],

  // Stocks
  ["Stock Chart", "stocks", "large", "📈"],
  ["Stock Watchlist", "stocks", "large", "📋"],
  ["Crypto", "stocks", "medium", "₿"],

  // Finance
  ["Stripe", "finance", "medium", "💳"],
  ["Stripe Charts", "finance", "large", "💳"],
  ["Polar", "finance", "medium", "🐻‍❄️"],
  ["Polar Charts", "finance", "large", "🐻‍❄️"],
  ["Dodo Payments", "finance", "medium", "🦤"],
  ["Dodo Payments Charts", "finance", "large", "🦤"],
  ["Shopify", "finance", "medium", "🛍️"],
  ["Shopify Charts", "finance", "large", "🛍️"],
  ["Lemon Squeezy", "finance", "medium", "🍋"],
  ["Lemon Squeezy Chart", "finance", "large", "🍋"],
  ["Paddle", "finance", "medium", "🏓"],
  ["Paddle Chart", "finance", "large", "🏓"],
  ["Gumroad", "finance", "medium", "🌸"],
  ["Gumroad Chart", "finance", "large", "🌸"],
  ["Total Revenue", "finance", "large", "💰"],

  // Weather
  ["Weather", "weather", "medium", "⛅", ["weather"]],
  ["Weather Details", "weather", "large", "🌤️", ["weather"]],
  ["Weather Today & Forecast", "weather", "xlarge", "🌦️", ["weather"]],
  ["Weather Status", "weather", "small", "☁️", ["weather"]],
  ["Weather Hourly", "weather", "xlarge", "🕐", ["weather"]],
  ["Sunrise & Sunset", "weather", "large", "🌅", ["weather"]],

  // Online & Mail
  ["Gmail", "online-mail", "medium", "✉️"],
  ["Resend", "online-mail", "medium", "📨"],
  ["Supabase", "online-mail", "large", "⚡"],
];

export const CATALOG: WidgetManifest[] = ROWS.map(([name, category, size, icon, sources, id]) => ({
  id: id ?? slug(name),
  name,
  category,
  icon,
  sizes: { [size]: SIZE_UNITS[size] },
  defaultSize: size,
  ...(sources ? { dataSources: sources } : {}),
}));
