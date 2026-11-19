import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "keyboard",
  name: "Keyboard",
  category: "system",
  icon: "⌨️",
  description: "The on-screen keyboard, one click away.",
  keywords: ["osk", "on-screen keyboard", "touch", "typing"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
};
