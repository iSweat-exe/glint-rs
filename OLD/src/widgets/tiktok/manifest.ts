import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "tiktok",
  name: "TikTok",
  category: "social",
  icon: "🎬",
  description: "Followers on your TikTok profile.",
  keywords: ["followers", "social", "video"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "secret", key: "token", label: "Access token", default: "", secret: "tiktok.token", help: "A user access token with the user.info.stats scope (TikTok for Developers)." },
  ],
};
