import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "dub",
  name: "Dub",
  category: "analytics",
  icon: "🔗",
  description: "Clicks on your Dub links this week.",
  keywords: ["links", "clicks", "short links", "analytics"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "secret", key: "key", label: "API key", default: "", secret: "dub.key", help: "Dub > Settings > API keys (read access to analytics)." },
  ],
};
