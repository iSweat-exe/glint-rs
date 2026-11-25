import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "network",
  name: "Network",
  category: "system",
  icon: "📶",
  description: "Download and upload speed with a live chart.",
  keywords: ["internet", "bandwidth", "speed", "download", "upload", "wifi", "ethernet"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["system"],
  refreshInterval: 1000,
  panel: "system",
};
