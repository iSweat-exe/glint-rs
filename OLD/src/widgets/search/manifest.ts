import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "search",
  name: "Search",
  category: "apps-files",
  icon: "🔍",
  description: "Search the web, or type a folder path to open it.",
  keywords: ["web", "google", "find", "folder", "path"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    {
      type: "select",
      key: "engine",
      label: "Search with",
      default: "google",
      options: [
        { value: "google", label: "Google" },
        { value: "bing", label: "Bing" },
        { value: "duckduckgo", label: "DuckDuckGo" },
        { value: "brave", label: "Brave Search" },
      ],
    },
  ],
};
