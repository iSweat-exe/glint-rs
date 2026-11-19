import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "gmail",
  name: "Gmail",
  category: "online-mail",
  icon: "✉️",
  description: "Unread mail in your inbox.",
  keywords: ["mail", "email", "inbox", "unread", "google"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
};
