import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "youtube",
  name: "YouTube",
  category: "social",
  icon: "▶️",
  description: "Subscribers on your YouTube channel, via your own API key.",
  keywords: ["subscribers", "channel", "video", "social"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "channel", shared: "youtube.channel", label: "Channel handle", default: "", placeholder: "@yourchannel" },
    { type: "secret", key: "key", label: "YouTube Data API key", default: "", secret: "youtube.key", help: "Google Cloud console > APIs > YouTube Data API v3 > Credentials." },
  ],
};
