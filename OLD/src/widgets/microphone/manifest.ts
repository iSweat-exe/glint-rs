import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "microphone",
  name: "Microphone",
  category: "media-audio",
  icon: "🎙️",
  description: "A call's two buttons for every app at once: mute your microphone, and mute the sound.",
  keywords: ["mute", "mic", "call", "headphones", "sound"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "medium",
  dataSources: ["controls"],
};
