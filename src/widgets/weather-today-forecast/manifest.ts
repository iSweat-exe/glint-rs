import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "weather-today-forecast",
  name: "Weather Today & Forecast",
  category: "weather",
  icon: "🌦️",
  description: "Today on the left, the next days on the right.",
  keywords: ["forecast", "week", "days"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
