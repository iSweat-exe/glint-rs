import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "now-playing",
  name: "Now Playing",
  category: "media-audio",
  icon: "🎵",
  description: "Cover, title, artist, progress and playback controls.",
  keywords: ["music", "media", "spotify", "youtube", "player", "song"],
  sizes: { xlarge: { w: 5, h: 1 },large: { w: 3, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["media"],
  refreshInterval: 5000,
  panel: "media",
};
