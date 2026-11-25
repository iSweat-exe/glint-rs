import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "battery-dots",
  name: "Battery Dots",
  category: "system",
  icon: "⚫",
  description: "A dot-matrix battery: the number and the charge in dots.",
  keywords: ["power", "charge", "matrix", "pixels"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 15_000,
  panel: "system",
};
