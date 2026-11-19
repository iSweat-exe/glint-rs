import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "weather-status",
  name: "Weather Status",
  category: "weather",
  icon: "☁️",
  description: "Condition icon and temperature.",
  keywords: ["temperature", "condition"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["weather"],
  refreshInterval: 15 * 60_000,
  panel: "weather",
};
