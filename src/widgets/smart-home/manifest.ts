import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "smart-home",
  name: "Smart Home",
  category: "system",
  icon: "💡",
  description: "Lights, plugs and sensors from Home Assistant or Philips Hue, on your local network.",
  keywords: ["home assistant", "hue", "philips", "lights", "lamp", "plug", "sensor", "smart home", "domotique", "iot"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  // Devices are chosen in the panel (they come from the connected services).
  panel: "home",
};
