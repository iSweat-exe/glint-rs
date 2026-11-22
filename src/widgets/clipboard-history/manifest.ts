import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "clipboard-history",
  name: "Clipboard History",
  category: "productivity",
  icon: "📋",
  description: "What you copied lately, from the Windows clipboard history. Click it to copy an item again, pin or delete it.",
  keywords: ["clipboard", "copy", "paste", "history", "win+v", "snippets"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "medium",
  dataSources: ["clipboard"],
  panel: "clipboard",
};
