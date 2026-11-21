import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "github-activity",
  name: "GitHub Activity",
  category: "analytics",
  icon: "🟩",
  description: "Your contribution grid and streak.",
  keywords: ["github", "contributions", "commits", "streak", "git"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [{ type: "string", key: "user", shared: "github.user", label: "GitHub user", default: "", placeholder: "octocat" }],
};
