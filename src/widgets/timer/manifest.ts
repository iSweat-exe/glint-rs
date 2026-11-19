import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "timer",
  name: "Timer",
  category: "productivity",
  icon: "⏲️",
  description: "A countdown that starts in one click.",
  keywords: ["countdown", "minutes", "alarm", "kitchen"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [{ type: "number", key: "minutes", label: "Minutes", default: 1, min: 1, max: 240 }],
};
