import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "weather",
  name: "Weather",
  category: "weather",
  icon: "⛅",
  description: "City, temperature, condition and today's range.",
  keywords: ["temperature", "forecast", "city"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
