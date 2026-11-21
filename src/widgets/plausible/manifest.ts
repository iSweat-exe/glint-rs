import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "plausible",
  name: "Plausible",
  category: "analytics",
  icon: "📈",
  description: "Visitors this week from Plausible, with the trend.",
  keywords: ["analytics", "visitors", "traffic", "web"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "string", key: "site", shared: "plausible.site", label: "Site", default: "", placeholder: "example.com" },
    { type: "secret", key: "key", label: "Stats API key", default: "", secret: "plausible.key", help: "Plausible > Account settings > API keys." },
  ],
};
