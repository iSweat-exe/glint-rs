import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "top-ram",
  name: "Top RAM",
  category: "system",
  icon: "📊",
  description: "The three apps holding the most memory, added up as Task Manager does.",
  keywords: ["processes", "task manager", "memory", "usage"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["processes"],
  panel: "system",
};
