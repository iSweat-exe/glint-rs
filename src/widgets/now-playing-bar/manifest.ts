import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "now-playing-bar",
  name: "Now Playing Bar",
  category: "media-audio",
  icon: "🎚️",
  description: "Cover, title and progress with pause and next.",
  keywords: ["music", "media", "spotify", "youtube", "player", "song"],
  sizes: { xlarge: { w: 5, h: 1 },large: { w: 3, h: 1 } },
  defaultSize: "xlarge",
  dataSources: ["media"],
  refreshInterval: 1000,
  panel: "media",
};
