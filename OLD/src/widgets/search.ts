import { CATEGORIES, categoryById, categoryName } from "./categories";
import type { CategoryId, RegisteredWidget } from "./types";
import { localizeManifest } from "./i18n";

const norm = (s: string) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "");

/** Every query word must match the name, a keyword, the category or the id. */
export function matches(w: RegisteredWidget, query: string): boolean {
  const words = norm(query).split(/\s+/).filter(Boolean);
  if (!words.length) return true;
  const m = w.manifest;
  // English and the language in use both match: people type either.
  const local = localizeManifest(m);
  const hay = norm([m.name, m.id, categoryById[m.category].name, ...(m.keywords ?? []), local.name, categoryName(m.category), ...(local.keywords ?? [])].join(" "));
  return words.every((word) => hay.includes(word));
}

export interface WidgetGroup {
  category: CategoryId;
  widgets: RegisteredWidget[];
}

/** Filters and groups widgets in sidebar order; implemented widgets first within a group. */
export function groupWidgets(all: RegisteredWidget[], query: string, category: CategoryId | "all"): WidgetGroup[] {
  return CATEGORIES.filter((c) => category === "all" || c.id === category)
    .map((c) => ({
      category: c.id,
      widgets: all
        .filter((w) => w.manifest.category === c.id && matches(w, query))
        .sort((a, b) => Number(b.implemented) - Number(a.implemented)),
    }))
    .filter((g) => g.widgets.length > 0);
}
