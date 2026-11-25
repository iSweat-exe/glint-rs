import { osuSettings } from "../../components/widget-kit/osu/Osu";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "osu-recent",
  name: "osu! Recent Plays",
  category: "analytics",
  icon: "🕹️",
  description: "Your latest osu! plays: grade, map, pp and accuracy.",
  keywords: ["osu", "osu!", "rhythm", "game", "scores", "plays", "recent"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: osuSettings,
  panel: "osu",
};
