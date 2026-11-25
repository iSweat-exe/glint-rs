import { describe, expect, it } from "vitest";
import { LOCALES, localeOfPath, pagePath, SITE_TEXT } from "./index";
import { pagesSeo, headTags } from "../seo";

/** Every leaf as "a.b.0.c" -> value (arrays by index, so lengths must match too). */
function leaves(o: unknown, prefix = "", out = new Map<string, unknown>()): Map<string, unknown> {
  if (o !== null && typeof o === "object") for (const [k, v] of Object.entries(o)) leaves(v, prefix ? `${prefix}.${k}` : k, out);
  else out.set(prefix, o);
  return out;
}

const placeholders = (s: unknown) => (typeof s === "string" ? [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join() : "");

describe("site dictionaries", () => {
  const en = leaves(SITE_TEXT.en);
  for (const locale of LOCALES.filter((l) => l !== "en")) {
    it(`${locale} has exactly the English keys, lists and placeholders`, () => {
      const other = leaves(SITE_TEXT[locale]);
      const missing = [...en.keys()].filter((k) => !other.has(k));
      const extra = [...other.keys()].filter((k) => !en.has(k));
      const wrong = [...en].filter(([k, v]) => other.has(k) && (typeof v !== typeof other.get(k) || placeholders(v) !== placeholders(other.get(k)))).map(([k]) => k);
      // Pro markers ("*") must stay on the same widget-directory items.
      const pro = [...en].filter(([k, v]) => k.startsWith("widgets.groups") && typeof v === "string" && v.startsWith("*") !== String(other.get(k)).startsWith("*")).map(([k]) => k);
      expect({ missing, extra, wrong, pro }).toEqual({ missing: [], extra: [], wrong: [], pro: [] });
    });

    it(`${locale} legal page carries the review notice`, () => {
      expect(SITE_TEXT[locale].legal.reviewNotice.length).toBeGreaterThan(20);
    });
  }
});

describe("site addresses", () => {
  it("gives every page one address per language", () => {
    expect(pagePath("index", "en")).toBe("/");
    expect(pagePath("legal", "fr")).toBe("/fr/legal.html");
    expect(localeOfPath("/de/legal.html")).toBe("de");
    expect(localeOfPath("/legal.html")).toBe("en");
    expect(localeOfPath("/xx/")).toBe("en");
  });

  it("links each page to its other languages (hreflang)", () => {
    const head = headTags(pagesSeo("https://glint.example", "es")["index.html"]!, "https://glint.example");
    for (const l of LOCALES) expect(head).toContain(`hreflang="${l}" href="https://glint.example${pagePath("index", l)}"`);
    expect(head).toContain('hreflang="x-default" href="https://glint.example/"');
    expect(head).toContain('<link rel="canonical" href="https://glint.example/es/" />');
    expect(head).toContain('content="es_ES"');
  });
});
