import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "smart-stack",
  name: "Widget Stack",
  category: "productivity",
  icon: "🗂️",
  description: "Your own stack of widgets in one slot: pick them in its settings, scroll to flip, click to open the page's panel. Shows Now Playing on its own when music starts.",
  keywords: ["stack", "smart", "rotate", "widgets", "carousel"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["media"],
  refreshInterval: 5000,
  settingsSchema: [
    { type: "widgets", key: "pages", label: "Widgets in the stack", default: ["today", "now-playing", "weather", "screen-time"] },
    { type: "boolean", key: "smart", label: "Show Now Playing when music starts", default: true },
  ],
};
