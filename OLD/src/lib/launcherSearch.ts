/**
 * Ranking for the Alt+Space launcher: what you type matches the start of the
 * name best, then the start of a word in it ("code" → "Visual Studio Code"),
 * then initials ("vsc"), then any substring, then the letters in order.
 */
export interface Entry {
  /** Stable id (an app path, or "cmd:…" for a command). */
  id: string;
  name: string;
  /** Extra words that should match (exe name, keywords). */
  keywords?: string[];
}

const norm = (s: string) =>
  s
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase();

/** Higher is better; 0 = no match. */
export function score(query: string, entry: Entry): number {
  const q = norm(query.trim());
  if (!q) return 1;
  let best = 0;
  for (const text of [entry.name, ...(entry.keywords ?? [])]) {
    const t = norm(text);
    const words = t.split(/[\s\-_.]+/).filter(Boolean);
    let s = 0;
    if (t === q) s = 1000;
    else if (t.startsWith(q)) s = 800 - Math.min(100, t.length - q.length);
    else if (words.some((w) => w.startsWith(q))) s = 600 - Math.min(100, t.length - q.length);
    else if (words.map((w) => w[0]).join("").startsWith(q)) s = 450;
    else if (t.includes(q)) s = 300 - t.indexOf(q);
    else if (subsequence(q, t)) s = 100 - Math.min(90, t.length - q.length);
    // Keywords count a little less than the visible name.
    if (text !== entry.name) s *= 0.9;
    best = Math.max(best, s);
  }
  return best;
}

function subsequence(q: string, t: string): boolean {
  let i = 0;
  for (const c of t) if (c === q[i]) i++;
  return i === q.length;
}

/** Best matches first; ties keep the input order (dock apps come first). */
export function rank<T extends Entry>(query: string, entries: T[], limit = 8): T[] {
  return entries
    .map((e, i) => ({ e, i, s: score(query, e) }))
    .filter((x) => x.s > 0)
    .sort((a, b) => b.s - a.s || a.i - b.i)
    .slice(0, limit)
    .map((x) => x.e);
}
