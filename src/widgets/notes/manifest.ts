import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "notes",
  name: "Notes",
  category: "productivity",
  icon: "📝",
  description: "Your latest note, one click from editing.",
  keywords: ["memo", "text", "jot", "scratchpad"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    {
      type: "text",
      key: "note",
      label: "Note (the first line is its title)",
      default: "",
      placeholder: "Meeting notes\nDiscuss launch timeline and assign owners.",
      rows: 8,
    },
  ],
};
