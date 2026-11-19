import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "brightness",
  name: "Brightness",
  category: "system",
  icon: "🔆",
  description: "A slider for the display's brightness.",
  keywords: ["display", "screen", "backlight", "dim"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["controls"],
};
