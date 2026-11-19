import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "temperature",
  name: "Temperature",
  category: "system",
  icon: "🌡️",
  description: "CPU temperature as a gauge, with CPU and memory load beside it.",
  keywords: ["cpu", "heat", "thermal", "degrees", "ram", "load"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["system"],
  refreshInterval: 2000,
  panel: "system",
};
