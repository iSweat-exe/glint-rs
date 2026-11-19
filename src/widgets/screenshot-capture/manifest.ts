import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "screenshot-capture",
  name: "Screenshot Capture",
  category: "apps-files",
  icon: "📸",
  description: "Capture the screen, a window or a region.",
  keywords: ["snip", "screenshot", "capture", "snipping tool"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
};
