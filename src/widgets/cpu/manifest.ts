import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "cpu",
  name: "CPU",
  category: "system",
  icon: "🔲",
  description: "Processor load from the system provider.",
  keywords: ["processor", "load", "usage"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 2000,
  panel: "system",
};
