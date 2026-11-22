import { describe, expect, it } from "vitest";
import { DICTIONARIES, LOCALES } from "./index";
import { format, rich } from "./format";
import { matchLocale } from "./locales";
import { allWidgets } from "../widgets/registry";
import { MANIFEST_TEXTS } from "../widgets/i18n";
import { CATALOG_NAMES } from "../widgets/catalog.i18n";
import { sharedKey } from "../widgets/types";

/** Every leaf of a dictionary as "a.b.c" -> value. */
function leaves(o: unknown, prefix = "", out = new Map<string, string>()): Map<string, string> {
  if (typeof o === "string") out.set(prefix, o);
  else if (o && typeof o === "object") for (const [k, v] of Object.entries(o)) leaves(v, prefix ? `${prefix}.${k}` : k, out);
  return out;
}

/** The `{name}` placeholders of a message, plural branches left out. */
const placeholders = (s: string) => [...s.matchAll(/\{(\w+)(?:,|\})/g)].map((m) => m[1]).sort();

const TRANSLATED = LOCALES.filter((l) => l !== "en");

describe("dictionaries", () => {
  const en = leaves(DICTIONARIES.en);

  for (const locale of TRANSLATED) {
    it(`${locale} has exactly the English keys`, () => {
      const other = leaves(DICTIONARIES[locale]);
      const missing = [...en.keys()].filter((k) => !other.has(k));
      const extra = [...other.keys()].filter((k) => !en.has(k));
      expect({ missing, extra }).toEqual({ missing: [], extra: [] });
    });

    it(`${locale} keeps every placeholder and has no empty message`, () => {
      const other = leaves(DICTIONARIES[locale]);
      const wrong = [...en].filter(([k, v]) => {
        const t = other.get(k) ?? "";
        return !t.trim() || placeholders(t).join() !== placeholders(v).join();
      });
      expect(wrong.map(([k]) => k)).toEqual([]);
    });
  }
});

/**
 * Widgets: a new widget must bring its translations (its folder's i18n.ts,
 * see widgets/i18n.ts). This fails, naming the widget, until it does.
 */
describe("widget translations", () => {
  for (const w of allWidgets) {
    const m = w.manifest;
    it(`${m.id} is translated`, () => {
      const problems: string[] = [];
      for (const locale of TRANSLATED) {
        if (!w.implemented) {
          if (!CATALOG_NAMES[locale][m.id]) problems.push(`${locale}: name (catalog.i18n.ts)`);
          continue;
        }
        const t = MANIFEST_TEXTS.get(m.id)?.[locale];
        if (!t) {
          problems.push(`${locale}: no manifestText in ${m.id}/i18n.ts`);
          continue;
        }
        if (!t.name.trim()) problems.push(`${locale}: name`);
        if (m.description && !t.description) problems.push(`${locale}: description`);
        if (m.keywords?.length && !t.keywords?.length) problems.push(`${locale}: keywords`);
        const fields = leaves(DICTIONARIES[locale].fields);
        for (const f of m.settingsSchema ?? []) {
          const shared = sharedKey(f) ?? (f.type === "secret" ? f.secret : undefined);
          if (shared && fields.has(shared)) continue;
          if (!t.settings?.[f.key]) problems.push(`${locale}: settings.${f.key}`);
          if (f.type === "secret" && f.help && !t.help?.[f.key]) problems.push(`${locale}: help.${f.key}`);
          if (f.type === "secret" && f.link && !t.links?.[f.key]) problems.push(`${locale}: links.${f.key}`);
        }
        for (const v of m.variants ?? []) if (!t.variants?.[v.id]) problems.push(`${locale}: variants.${v.id}`);
      }
      expect(problems).toEqual([]);
    });
  }
});

/** Strings a widget keeps in its own folder (`ui` in <id>/i18n.ts): same keys in every language. */
const widgetUi = import.meta.glob<{ ui?: Record<string, Record<string, string>> }>("../widgets/*/i18n.ts", { eager: true });
describe("widget view strings", () => {
  for (const [path, mod] of Object.entries(widgetUi)) {
    if (!mod.ui) continue;
    const ui = mod.ui;
    it(`${path} has every string in every language`, () => {
      const keys = Object.keys(ui.en ?? {}).sort().join();
      for (const locale of LOCALES) {
        expect(Object.keys(ui[locale] ?? {}).sort().join(), locale).toBe(keys);
        for (const k of Object.keys(ui.en ?? {})) expect(placeholders(ui[locale]?.[k] ?? "").join(), `${locale}.${k}`).toBe(placeholders(ui.en![k]!).join());
      }
    });
  }
});

describe("format", () => {
  it("fills values and picks plural forms per language", () => {
    expect(format("en", "Hi {name}", { name: "Sam" })).toBe("Hi Sam");
    expect(format("en", "{n, plural, one {# app} other {# apps}}", { n: 1 })).toBe("1 app");
    expect(format("en", "{n, plural, one {# app} other {# apps}}", { n: 1200 })).toBe("1,200 apps");
    expect(format("fr", "{n, plural, one {# jour} other {# jours}}", { n: 0 })).toBe("0 jour");
    expect(format("de", "{n, plural, one {# Tag} other {# Tage}}", { n: 2 })).toBe("2 Tage");
    expect(format("en", "{n, plural, =0 {none} other {#}}", { n: 0 })).toBe("none");
    expect(format("en", "Keep {missing}", {})).toBe("Keep {missing}");
  });

  it("puts nodes inside a message", () => {
    expect(rich("Saved in {path}.", { path: 42 })).toEqual(["Saved in ", 42, "."]);
  });

  it("matches Windows language tags", () => {
    expect(matchLocale(["fr-CA", "en-US"])).toBe("fr");
    expect(matchLocale(["pt-BR", "de-AT"])).toBe("de");
    expect(matchLocale(["ja-JP"])).toBe("en");
  });
});
