/**
 * Message templates: `{name}` is replaced by a value, and
 * `{n, plural, one {# file} other {# files}}` picks the plural form the
 * language uses for n (Intl.PluralRules), with `#` standing for n formatted.
 * That is the small part of ICU MessageFormat the interface needs, so every
 * translation stays a plain string.
 */
import type { Locale } from "./locales";

export type Vars = Record<string, string | number>;

const rules = new Map<string, Intl.PluralRules>();
const plural = (locale: Locale, n: number) => {
  let r = rules.get(locale);
  if (!r) rules.set(locale, (r = new Intl.PluralRules(locale)));
  return r.select(n);
};

/** Index of the brace closing the one at `open`. */
function closing(s: string, open: number): number {
  let depth = 0;
  for (let i = open; i < s.length; i++) {
    if (s[i] === "{") depth++;
    else if (s[i] === "}" && --depth === 0) return i;
  }
  return -1;
}

/** `one {# file} other {# files}` -> { one: "# file", other: "# files" }. */
function branches(body: string): Record<string, string> {
  const out: Record<string, string> = {};
  let i = 0;
  while (i < body.length) {
    const m = /^\s*(=?\w+)\s*\{/.exec(body.slice(i));
    if (!m) break;
    const open = i + m[0].length - 1;
    const close = closing(body, open);
    if (close < 0) break;
    out[m[1]!] = body.slice(open + 1, close);
    i = close + 1;
  }
  return out;
}

export function format(locale: Locale, template: string, vars?: Vars): string {
  if (!vars || !template.includes("{")) return template;
  let out = "";
  let i = 0;
  while (i < template.length) {
    const open = template.indexOf("{", i);
    if (open < 0) break;
    const close = closing(template, open);
    if (close < 0) break;
    out += template.slice(i, open);
    const inner = template.slice(open + 1, close);
    const comma = inner.indexOf(",");
    const name = (comma < 0 ? inner : inner.slice(0, comma)).trim();
    const value = vars[name];
    if (comma < 0) {
      out += value === undefined ? template.slice(open, close + 1) : typeof value === "number" ? value.toLocaleString(locale) : value;
    } else {
      const rest = inner.slice(comma + 1);
      const kind = rest.slice(0, rest.indexOf(",")).trim();
      const n = Number(value ?? 0);
      if (kind === "plural") {
        const b = branches(rest.slice(rest.indexOf(",") + 1));
        const text = b[`=${n}`] ?? b[plural(locale, n)] ?? b.other ?? "";
        out += format(locale, text, vars).replace(/#/g, n.toLocaleString(locale));
      } else out += template.slice(open, close + 1);
    }
    i = close + 1;
  }
  return out + template.slice(i);
}

/**
 * A message with elements inside it ("Saved in {path}." with a <code> for
 * path): the text around the placeholders, and the given nodes in their
 * place, ready to render as React children.
 */
export function rich<N>(template: string, nodes: Record<string, N>): (string | N)[] {
  const out: (string | N)[] = [];
  const re = /\{(\w+)\}/g;
  let last = 0;
  for (let m = re.exec(template); m; m = re.exec(template)) {
    const node = nodes[m[1]!];
    if (node === undefined) continue;
    if (m.index > last) out.push(template.slice(last, m.index));
    out.push(node);
    last = m.index + m[0].length;
  }
  if (last < template.length) out.push(template.slice(last));
  return out;
}
