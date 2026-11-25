import type { WidgetManifest } from "../types";

/**
 * In the dock this widget is drawn by `AppsCluster` (its width follows the
 * number of apps); the sizes below only size its gallery card.
 */
export const manifest: WidgetManifest = {
  id: "apps",
  name: "Apps",
  category: "apps-files",
  icon: "🧩",
  description: "Start, your pinned apps and every open window.",
  keywords: ["start", "pinned", "open", "windows", "taskbar", "running", "launcher"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["apps"],
};
