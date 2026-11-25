/**
 * Widget registry: the only place that knows which widgets exist.
 * Implemented widgets are discovered from `./<id>/index.ts`; the catalog adds
 * planned ones. Nothing else in the app imports widget folders directly.
 */
import { CATALOG } from "./catalog";
import { CATEGORY_IDS, type RegisteredWidget, type WidgetManifest, type WidgetModule } from "./types";
import { log } from "../lib/log";

export interface RegistryProblem {
  id: string;
  message: string;
}

export function validateManifest(m: WidgetManifest): string[] {
  const errors: string[] = [];
  if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(m.id)) errors.push(`id "${m.id}" must be kebab-case`);
  if (!m.name.trim()) errors.push("name is empty");
  if (!(CATEGORY_IDS as readonly string[]).includes(m.category)) errors.push(`unknown category "${m.category}"`);
  if (!m.sizes[m.defaultSize]) errors.push(`defaultSize "${m.defaultSize}" is not in sizes`);
  for (const [k, s] of Object.entries(m.sizes)) {
    if (!s || s.w < 1 || s.h < 1 || !Number.isInteger(s.w) || !Number.isInteger(s.h)) errors.push(`size "${k}" is invalid`);
  }
  if (m.refreshInterval !== undefined && m.refreshInterval < 250) errors.push("refreshInterval must be >= 250 ms");
  return errors;
}

/**
 * Merges discovered modules over the catalog. Pure, so it can be unit-tested.
 * Invalid modules are skipped and reported instead of crashing the dock.
 */
export function buildRegistry(
  modules: Record<string, { default: WidgetModule }>,
  catalog: WidgetManifest[],
): { widgets: Map<string, RegisteredWidget>; problems: RegistryProblem[] } {
  const widgets = new Map<string, RegisteredWidget>();
  const problems: RegistryProblem[] = [];

  for (const m of catalog) {
    if (widgets.has(m.id)) problems.push({ id: m.id, message: "duplicate catalog id" });
    widgets.set(m.id, { manifest: m, implemented: false });
  }

  for (const [path, mod] of Object.entries(modules)) {
    const def = mod.default;
    const folder = path.split("/").at(-2) ?? path;
    if (!def?.manifest || !def.Widget || !def.Preview) {
      problems.push({ id: folder, message: "index.ts must default-export defineWidget({ manifest, Widget, Preview })" });
      continue;
    }
    const errors = validateManifest(def.manifest);
    if (def.manifest.id !== folder) errors.push(`manifest id "${def.manifest.id}" must match folder "${folder}"`);
    if (errors.length) {
      problems.push(...errors.map((message) => ({ id: folder, message })));
      continue;
    }
    if (widgets.get(def.manifest.id)?.implemented) {
      problems.push({ id: folder, message: "duplicate widget id" });
      continue;
    }
    widgets.set(def.manifest.id, { manifest: def.manifest, implemented: true, Widget: def.Widget, Preview: def.Preview });
  }

  return { widgets, problems };
}

const discovered = import.meta.glob<{ default: WidgetModule }>("./*/index.ts", { eager: true });
const built = buildRegistry(discovered, CATALOG);

if (import.meta.env.DEV) {
  for (const p of built.problems) log.warn(`widgets: ${p.id}: ${p.message}`);
}

export const registry: ReadonlyMap<string, RegisteredWidget> = built.widgets;
export const allWidgets: RegisteredWidget[] = [...built.widgets.values()];
export const getWidget = (id: string) => built.widgets.get(id);
