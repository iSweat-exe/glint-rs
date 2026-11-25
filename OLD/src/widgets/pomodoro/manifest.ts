import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "pomodoro",
  name: "Focus Timer",
  category: "productivity",
  icon: "🍅",
  description: "Focus rounds and breaks you start and skip from the bar.",
  keywords: ["focus", "timer", "tomato", "break", "work"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    { type: "number", key: "focus", label: "Focus (min)", default: 25, min: 1, max: 120 },
    { type: "number", key: "short", label: "Short break (min)", default: 5, min: 1, max: 60 },
    { type: "number", key: "long", label: "Long break (min)", default: 15, min: 1, max: 60 },
    { type: "number", key: "rounds", label: "Rounds", default: 4, min: 1, max: 12 },
  ],
};
