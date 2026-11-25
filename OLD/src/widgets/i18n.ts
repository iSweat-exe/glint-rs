/**
 * Widget translations. Each widget folder may hold an `i18n.ts` with:
 *
 * - `manifestText`: its name, description, keywords and settings labels in
 *   every language but English (English stays in `manifest.ts`, the reference);
 * - `ui`: the strings its views show, built with `localStrings`, English first.
 *
 * Found here by file name, like the widgets themselves (registry.ts), so a new
 * widget adds its own file and never edits a shared one. Planned widgets
 * without a folder take their names from catalog.i18n.ts. i18n.test.ts fails
 * when a widget misses a language.
 */
import { DICTIONARIES, getLocale, useLocale, type Locale, type Translated } from "../i18n";
import { CATALOG_NAMES } from "./catalog.i18n";
import { getWidget } from "./registry";
import { sharedKey, type SettingField, type WidgetManifest } from "./types";

export interface ManifestText {
  name: string;
  description?: string;
  keywords?: string[];
  /** Setting labels, by field key. */
  settings?: Record<string, string>;
  /** Select option labels: field key, then option value. */
  options?: Record<string, Record<string, string>>;
  /** Input placeholders, by field key. */
  placeholders?: Record<string, string>;
  /** Help under a field, by field key. */
  help?: Record<string, string>;
  /** Variant names, by variant id. */
  variants?: Record<string, string>;
  /** Labels of the "get a key" links under secret fields, by field key. */
  links?: Record<string, string>;
}

export type ManifestTexts = Record<Translated, ManifestText>;

interface WidgetI18nModule {
  manifestText?: ManifestTexts;
}

const modules = import.meta.glob<WidgetI18nModule>("./*/i18n.ts", { eager: true });

/** Widget id -> its translated manifest texts. */
export const MANIFEST_TEXTS: ReadonlyMap<string, ManifestTexts> = new Map(
  Object.entries(modules).flatMap(([path, mod]) => (mod.manifestText ? [[path.split("/").at(-2) ?? path, mod.manifestText] as const] : [])),
);

function textFor(id: string, locale: Translated): ManifestText | undefined {
  const t = MANIFEST_TEXTS.get(id)?.[locale];
  if (t) return t;
  const name = CATALOG_NAMES[locale][id];
  return name ? { name } : undefined;
}

/** Labels of fields shared by a service's widgets (osu!, PostHog...), from the main dictionary. */
function sharedField(f: SettingField, locale: Locale, suffix = ""): string | undefined {
  const name = sharedKey(f) ?? (f.type === "secret" ? f.secret : undefined);
  const fields: Record<string, string | undefined> = DICTIONARIES[locale].fields;
  return name ? fields[name + suffix] : undefined;
}

function localizeField(f: SettingField, t: ManifestText, locale: Locale): SettingField {
  const label = t.settings?.[f.key] ?? sharedField(f, locale) ?? f.label;
  const out = { ...f, label } as SettingField;
  if ("placeholder" in out && t.placeholders?.[f.key]) out.placeholder = t.placeholders[f.key];
  if (out.type === "secret") {
    const help = t.help?.[f.key] ?? sharedField(f, locale, ".help");
    if (help) out.help = help;
    const link = t.links?.[f.key];
    if (out.link && link) out.link = { ...out.link, label: link };
  }
  if (out.type === "select") {
    const names = t.options?.[f.key];
    out.options = out.options.map((o) => ({ ...o, label: names?.[o.value] ?? sharedField(f, locale, `.${o.value}`) ?? o.label }));
  }
  return out;
}

const cache = new Map<Locale, WeakMap<WidgetManifest, WidgetManifest>>();

/** The manifest with its visible texts in `locale` (English: unchanged). */
export function localizeManifest(m: WidgetManifest, locale: Locale = getLocale()): WidgetManifest {
  if (locale === "en") return m;
  let byManifest = cache.get(locale);
  if (!byManifest) cache.set(locale, (byManifest = new WeakMap()));
  const hit = byManifest.get(m);
  if (hit) return hit;
  const t = textFor(m.id, locale);
  const out: WidgetManifest = !t
    ? m
    : {
        ...m,
        name: t.name,
        ...(t.description ? { description: t.description } : {}),
        ...(t.keywords ? { keywords: t.keywords } : {}),
        ...(m.settingsSchema ? { settingsSchema: m.settingsSchema.map((f) => localizeField(f, t, locale)) } : {}),
        ...(m.variants ? { variants: m.variants.map((v) => ({ ...v, name: t.variants?.[v.id] ?? v.name })) } : {}),
      };
  byManifest.set(m, out);
  return out;
}

/** Same, re-rendering when the language changes. */
export function useLocalizedManifest<M extends WidgetManifest | undefined>(m: M): M {
  const locale = useLocale();
  return (m ? localizeManifest(m, locale) : m) as M;
}

/** A widget's name in the language in use (its id if unknown). */
export function widgetName(id: string): string {
  const m = getWidget(id)?.manifest;
  return m ? localizeManifest(m).name : id;
}
