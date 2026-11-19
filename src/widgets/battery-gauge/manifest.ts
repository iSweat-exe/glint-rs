import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "battery-gauge",
  name: "Battery Gauge",
  category: "system",
  icon: "🎚️",
  description: "A car's fuel gauge, E to F, for your battery.",
  keywords: ["power", "charge", "fuel", "gauge"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 15_000,
  panel: "system",
};
