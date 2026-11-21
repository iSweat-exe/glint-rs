import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "ai-limits",
  name: "AI Limits",
  category: "ai",
  icon: "📊",
  description: "Claude and ChatGPT/Codex plan limits side by side.",
  keywords: ["claude", "chatgpt", "codex", "limits", "quota", "usage"],
  sizes: { xlarge: { w: 5, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["ai-usage"],
  refreshInterval: 60_000,
  panel: "ai",
};
