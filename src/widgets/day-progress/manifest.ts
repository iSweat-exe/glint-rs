import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "day-progress",
  name: "Day Progress",
  category: "system",
  icon: "⏳",
  description: "24 dots, one per hour, filling up as the day goes by.",
  keywords: ["time", "hours", "dots"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
};
