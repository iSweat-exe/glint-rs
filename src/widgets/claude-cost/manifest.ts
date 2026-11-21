import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "claude-cost",
  name: "Claude API Cost",
  category: "ai",
  icon: "💵",
  description: "What your Claude Code use would cost at API prices: today, this week, this month and since the start.",
  keywords: ["claude", "cost", "api", "tokens", "price", "spend", "usage", "dollars"],
  sizes: { small: { w: 1, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["ai-usage"],
  refreshInterval: 60_000,
  panel: "ai",
};
