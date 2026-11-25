import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "ping",
  name: "Ping",
  category: "system",
  icon: "📡",
  description: "Latency, jitter and packet loss to your router, 1.1.1.1 or a game server, with a live chart.",
  keywords: ["latency", "lag", "jitter", "packet loss", "gaming", "ms", "internet", "router", "connection"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  // Download/upload speed shown next to the ping on the widest size.
  dataSources: ["system"],
  refreshInterval: 1000,
  settingsSchema: [
    {
      type: "select",
      key: "target",
      label: "Ping",
      default: "gateway",
      options: [
        { value: "gateway", label: "Router (local network)" },
        { value: "cloudflare", label: "1.1.1.1 (internet)" },
        { value: "custom", label: "Custom host" },
      ],
    },
    { type: "string", key: "host", label: "Custom host", default: "", placeholder: "eu.game-server.net or 203.0.113.7" },
  ],
  panel: "system",
};
