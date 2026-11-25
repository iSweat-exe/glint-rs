import { osuSettings } from "../../components/widget-kit/osu/Osu";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "osu-profile",
  name: "osu! Profile",
  category: "analytics",
  icon: "🎯",
  description: "Your osu! avatar, global rank, pp, accuracy and level.",
  keywords: ["osu", "osu!", "rhythm", "game", "rank", "pp", "profile"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 } },
  defaultSize: "large",
  settingsSchema: osuSettings,
  panel: "osu",
};
