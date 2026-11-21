import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "wallpaper-gallery",
  name: "Wallpaper Gallery",
  category: "apps-files",
  icon: "🖼️",
  description: "Bing's picture of the day on your desktop; click to pick from the last eight days.",
  keywords: ["background", "desktop", "bing", "picture", "photo"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  panel: "wallpaper",
};
