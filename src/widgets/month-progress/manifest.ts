import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "month-progress",
  name: "Month Progress",
  category: "system",
  icon: "🗓️",
  description: "How much of the month is behind you.",
  keywords: ["month", "days", "dots", "calendar"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
};
