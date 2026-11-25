import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "sunrise-sunset",
  name: "Sunrise & Sunset",
  category: "weather",
  icon: "🌅",
  description: "Sun times and where the sun is in its arc.",
  keywords: ["sun", "daylight", "dawn", "dusk"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
