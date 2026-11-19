import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "instagram",
  name: "Instagram",
  category: "social",
  icon: "📷",
  description: "Followers on your Instagram account, with an official token.",
  keywords: ["followers", "social", "photos"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "secret", key: "token", label: "Access token", default: "", secret: "instagram.token", help: "An Instagram API (Graph) user token for a professional account." },
  ],
};
