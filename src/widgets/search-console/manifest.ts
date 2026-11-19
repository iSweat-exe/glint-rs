import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "search-console",
  name: "Search Console",
  category: "analytics",
  icon: "🔎",
  description: "Clicks from Google Search over the last 28 days and how they changed, from your own sign-in.",
  keywords: ["google", "seo", "search", "clicks"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
};
