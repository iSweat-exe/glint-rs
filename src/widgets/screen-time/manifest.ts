import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "screen-time",
  name: "Screen Time",
  category: "productivity",
  icon: "⌚",
  description: "Today's time in front of the PC, hour by hour, and every app's, by day and by week.",
  keywords: ["usage", "time", "focus", "apps", "activity", "wellbeing"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["screen-time"],
  refreshInterval: 30_000,
  panel: "screen-time",
};
