import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "audio-output",
  name: "Audio Output",
  category: "media-audio",
  icon: "🔊",
  description: "Volume for your current speakers or headphones. Click it for the volume of each app.",
  keywords: ["volume", "sound", "speakers", "headphones"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["controls"],
  panel: "audio",
};
