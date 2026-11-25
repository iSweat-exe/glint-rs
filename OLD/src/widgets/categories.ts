import type { CategoryId } from "./types";
import { messages } from "../i18n";

export interface CategoryInfo {
  id: CategoryId;
  name: string;
  /** Accent used by the sidebar glyph and placeholder previews. */
  tint: string;
}

/** Order matches the gallery sidebar. */
export const CATEGORIES: CategoryInfo[] = [
  { id: "clocks", name: "Clocks", tint: "#8E8E93" },
  { id: "productivity", name: "Productivity", tint: "#007AFF" },
  { id: "system", name: "System", tint: "#5856D6" },
  { id: "apps-files", name: "Apps & Files", tint: "#0A84FF" },
  { id: "media-audio", name: "Media & Audio", tint: "#5AC8FA" },
  { id: "ai", name: "AI", tint: "#64D2FF" },
  { id: "analytics", name: "Analytics", tint: "#3A82F7" },
  { id: "social", name: "Social", tint: "#FF9F0A" },
  { id: "stocks", name: "Stocks", tint: "#34C759" },
  { id: "finance", name: "Finance", tint: "#30B0C7" },
  { id: "weather", name: "Weather", tint: "#FFCC00" },
  { id: "online-mail", name: "Online & Mail", tint: "#2F7CF6" },
];

export const categoryById = Object.fromEntries(CATEGORIES.map((c) => [c.id, c])) as Record<CategoryId, CategoryInfo>;

/** A category's name in the language in use. */
export const categoryName = (id: CategoryId): string => messages().gallery.categories[id];
