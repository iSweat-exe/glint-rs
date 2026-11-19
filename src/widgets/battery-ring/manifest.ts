import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "battery-ring",
  name: "Battery Ring",
  category: "system",
  icon: "⭕",
  description: "The charge as a ring round the number; a spark runs round it while plugged in.",
  keywords: ["power", "charge", "charging", "ring"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 15_000,
  panel: "system",
};
