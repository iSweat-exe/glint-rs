import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "datafast-chart",
  name: "DataFast Chart",
  category: "analytics",
  icon: "📉",
  description: "Your site's daily visitors over 14 days, with the week's total and its change.",
  keywords: ["analytics", "visitors", "chart", "traffic"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
};
