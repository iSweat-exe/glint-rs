import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "todos",
  name: "Todos",
  category: "productivity",
  icon: "✅",
  description: "Your next open task with a progress ring; tick it off from the dock.",
  keywords: ["tasks", "to-do", "checklist", "list", "reminders"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [{ type: "text", key: "items", label: "To-dos, one per line", default: "Ship the 0.1.11 update", placeholder: "Buy milk\nCall Sam", rows: 7 }],
};
