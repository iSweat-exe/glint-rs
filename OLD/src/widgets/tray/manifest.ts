import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "tray",
  name: "Tray",
  category: "system",
  icon: "⌃",
  description: "The system tray: icons of apps running in the background, in a grid above the dock.",
  keywords: ["system tray", "notification area", "background apps", "hidden icons"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
};
