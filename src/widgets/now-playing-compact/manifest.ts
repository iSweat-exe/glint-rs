import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "now-playing-compact",
  name: "Now Playing Compact",
  category: "media-audio",
  icon: "🎶",
  description: "Cover, title and a play/pause button.",
  keywords: ["music", "media", "spotify", "youtube", "player", "song"],
  sizes: { large: { w: 3, h: 1 },xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["media"],
  refreshInterval: 5000,
  panel: "media",
};
