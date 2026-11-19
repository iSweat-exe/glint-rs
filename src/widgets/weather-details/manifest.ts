import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "weather-details",
  name: "Weather Details",
  category: "weather",
  icon: "🌤️",
  description: "Feels like, humidity, wind and UV index.",
  keywords: ["humidity", "wind", "uv", "feels like"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
