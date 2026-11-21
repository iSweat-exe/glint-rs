import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "claude-usage",
  name: "Claude Usage",
  category: "ai",
  icon: "✳️",
  description: "Claude Code tokens: current 5-hour session, last 7 days, most used model. Read from local logs.",
  keywords: ["claude", "anthropic", "tokens", "session", "plan", "code"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["ai-usage"],
  refreshInterval: 60_000,
  panel: "ai",
};
