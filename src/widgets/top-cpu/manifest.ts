import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "top-cpu",
  name: "Top CPU",
  category: "system",
  icon: "📊",
  description: "The three apps using the most CPU right now; a click opens Task Manager.",
  keywords: ["processes", "task manager", "load", "usage"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["processes"],
  panel: "system",
};
