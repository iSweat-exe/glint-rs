import { osuSettings } from "../../components/widget-kit/osu/Osu";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "osu-best",
  name: "osu! Top Plays",
  category: "analytics",
  icon: "⭐",
  description: "Your best osu! plays by pp.",
  keywords: ["osu", "osu!", "rhythm", "game", "scores", "top", "best", "pp"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: osuSettings,
  panel: "osu",
};
