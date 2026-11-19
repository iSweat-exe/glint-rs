import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "weather-hourly",
  name: "Weather Hourly",
  category: "weather",
  icon: "🕐",
  description: "The next hours: temperature, sky and rain chance.",
  keywords: ["hourly", "hours", "rain"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
