import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "commands",
  name: "Commands",
  category: "apps-files",
  icon: "⌘",
  description: "Type a word to launch an app or an action.",
  keywords: ["launcher", "run", "command", "terminal", "spotlight"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
};
