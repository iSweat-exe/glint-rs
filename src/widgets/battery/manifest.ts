import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "battery",
  name: "Battery",
  category: "system",
  icon: "🔋",
  description: "Charge level with a liquid fill, from the system provider.",
  keywords: ["power", "charge", "charging"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 15_000,
  panel: "system",
};
