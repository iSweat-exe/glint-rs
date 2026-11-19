import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "theme-toggle",
  name: "Theme Toggle",
  category: "system",
  icon: "🌓",
  description: "Switch Windows between light and dark mode.",
  keywords: ["dark mode", "light mode", "appearance", "night"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["controls"],
};
