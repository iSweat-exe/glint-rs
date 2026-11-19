import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "recycle-bin",
  name: "Recycle Bin",
  category: "apps-files",
  icon: "🗑️",
  description: "What the bin holds, and a click to empty it.",
  keywords: ["trash", "bin", "delete", "empty"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["controls"],
};
