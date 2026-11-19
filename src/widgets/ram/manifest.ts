import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "ram",
  name: "RAM",
  category: "system",
  icon: "🧮",
  description: "Physical memory in use, from the system provider.",
  keywords: ["memory", "usage"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 2000,
  panel: "system",
};
