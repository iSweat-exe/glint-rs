import { osuSettings } from "../../components/widget-kit/osu/Osu";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "osu-rank",
  name: "osu! Rank",
  category: "analytics",
  icon: "🏆",
  description: "Your osu! global rank and how it moved over the last 30 days.",
  keywords: ["osu", "osu!", "rhythm", "game", "rank", "leaderboard"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "medium",
  settingsSchema: osuSettings,
  panel: "osu",
};
