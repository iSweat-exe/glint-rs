import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "now-playing-mini",
  name: "Now Playing Mini",
  category: "media-audio",
  icon: "💿",
  description: "Round cover with a progress ring; click to play or pause.",
  keywords: ["music", "media", "spotify", "youtube", "player", "song"],
  sizes: { small: { w: 1, h: 1 },medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["media"],
  refreshInterval: 5000,
  panel: "media",
};
