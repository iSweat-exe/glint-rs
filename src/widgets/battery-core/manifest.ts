import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "battery-core",
  name: "Battery Core",
  category: "system",
  icon: "🔋",
  description: "An energy core with twelve cells lit to the charge.",
  keywords: ["power", "charge", "cells", "core"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 15_000,
  panel: "system",
};
