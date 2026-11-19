import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "stopwatch",
  name: "Stopwatch",
  category: "productivity",
  icon: "⏱️",
  description: "Start, pause and lap from the bar; the card keeps every lap.",
  keywords: ["lap", "chrono", "chronometer", "time", "split"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
};
