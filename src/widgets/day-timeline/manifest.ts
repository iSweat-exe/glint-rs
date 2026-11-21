import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "day-timeline",
  name: "Day Timeline",
  category: "productivity",
  icon: "📏",
  description: "Your whole day on one line: hours by kind of app, focus rounds, meetings, sunrise and sunset.",
  keywords: ["app usage", "focus timer", "calendar", "meetings", "sunset", "day"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["screen-time", "weather"],
  refreshInterval: 60_000,
};
