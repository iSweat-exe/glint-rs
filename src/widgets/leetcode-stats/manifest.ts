import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "leetcode-stats",
  name: "LeetCode Stats",
  category: "analytics",
  icon: "🧠",
  description: "Problems solved and your streak.",
  keywords: ["leetcode", "algorithms", "coding", "streak", "interview"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "user", shared: "leetcode.user", label: "LeetCode user name", default: "", placeholder: "yourname" },
  ],
};
