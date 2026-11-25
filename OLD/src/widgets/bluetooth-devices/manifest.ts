import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "bluetooth-devices",
  name: "Bluetooth Devices",
  category: "system",
  icon: "🎧",
  description: "Battery of your connected headphones, mouse, keyboard and controllers.",
  keywords: ["bluetooth", "battery", "headphones", "headset", "earbuds", "mouse", "keyboard", "controller", "gamepad", "wireless"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
};
