import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "show-desktop",
  name: "Show Desktop",
  category: "system",
  icon: "🖥️",
  description: "Hide every window, and bring them back.",
  keywords: ["desktop", "minimize", "peek", "windows"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
};
