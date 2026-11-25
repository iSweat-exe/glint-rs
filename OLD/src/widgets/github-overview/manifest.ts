import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "github-overview",
  name: "GitHub Overview",
  category: "analytics",
  icon: "🐙",
  description: "Notifications, open pull requests and stars.",
  keywords: ["notifications", "pull requests", "stars", "git"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "user", shared: "github.user", label: "User name", default: "", placeholder: "yourname" },
    { type: "secret", key: "token", label: "Personal access token", default: "", secret: "github.token", help: "Needed for notifications and pull requests; stars are public." },
  ],
};
