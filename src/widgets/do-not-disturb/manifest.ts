import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "do-not-disturb",
  name: "Do Not Disturb",
  category: "system",
  icon: "🌙",
  description: "Silence Windows notifications in one click.",
  keywords: ["focus", "quiet", "notifications", "silent", "dnd"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["controls"],
};
