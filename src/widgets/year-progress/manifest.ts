import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "year-progress",
  name: "Year Progress",
  category: "system",
  icon: "📈",
  description: "The year as a grid of dots, filling up.",
  keywords: ["year", "weeks", "dots", "calendar"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
};
