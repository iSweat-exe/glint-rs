import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "audio-output",
  name: "Audio Output",
  category: "media-audio",
  icon: "🔊",
  description: "Volume for your current speakers or headphones.",
  keywords: ["volume", "sound", "speakers", "headphones"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["controls"],
};
