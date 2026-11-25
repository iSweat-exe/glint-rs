import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "x-profile",
  name: "X Profile",
  category: "social",
  icon: "𝕏",
  description: "Followers on your X account.",
  keywords: ["twitter", "followers", "social"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "user", shared: "x.user", label: "User name", default: "", placeholder: "yourname" },
    { type: "secret", key: "token", label: "API bearer token", default: "", secret: "x.token", help: "From the X developer portal (an app with read access)." },
  ],
};
