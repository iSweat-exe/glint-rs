import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "notifications",
  name: "Notifications",
  category: "system",
  icon: "🔔",
  description: "Open the Notification Center from the dock.",
  keywords: ["alerts", "notification center", "toasts"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
};
