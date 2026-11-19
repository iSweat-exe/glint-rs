import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "language",
  name: "Language",
  category: "system",
  icon: "🔤",
  description: "The current keyboard layout; click to switch.",
  keywords: ["keyboard", "layout", "input", "ime"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["controls"],
};
