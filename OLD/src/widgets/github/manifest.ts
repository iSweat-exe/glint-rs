import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "github",
  name: "GitHub",
  category: "analytics",
  icon: "🐙",
  description: "Unread GitHub notifications.",
  keywords: ["notifications", "git", "code", "inbox"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "user", shared: "github.user", label: "User name", default: "", placeholder: "yourname" },
    { type: "secret", key: "token", label: "Personal access token", default: "", secret: "github.token", help: "github.com > Settings > Developer settings > Tokens, with the notifications scope." },
  ],
};
