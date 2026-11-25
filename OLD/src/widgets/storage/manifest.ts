import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "storage",
  name: "Storage",
  category: "apps-files",
  icon: "💽",
  description: "Free space on your drive, with a usage bar.",
  keywords: ["disk", "drive", "space", "ssd", "free"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
  dataSources: ["system"],
  refreshInterval: 30_000,
  panel: "system",
};
