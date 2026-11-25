import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "quick-toggles",
  name: "Quick Toggles",
  category: "system",
  icon: "🎛️",
  description: "Wi-Fi, Bluetooth, mobile hotspot and airplane mode.",
  keywords: ["wifi", "wi-fi", "bluetooth", "airplane", "hotspot", "tethering", "network", "radio"],
  sizes: { medium: { w: 3, h: 1 }, large: { w: 4, h: 1 } },
  defaultSize: "large",
};
