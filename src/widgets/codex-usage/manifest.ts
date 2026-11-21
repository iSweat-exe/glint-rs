import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "codex-usage",
  name: "Codex Usage",
  category: "ai",
  icon: "🌀",
  description: "Codex plan limits (used %, reset) from its local session logs.",
  keywords: ["codex", "openai", "limits", "plan", "rate"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["ai-usage"],
  refreshInterval: 60_000,
  panel: "ai",
};
