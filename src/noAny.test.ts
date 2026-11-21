import { describe, expect, it } from "vitest";

/**
 * Everything is typed: no explicit `any` anywhere in src. `strict` already
 * rules out implicit ones; this catches the written kind (the project has no
 * linter). Data from outside (APIs, JSON) gets an interface with optional
 * fields, or `unknown` narrowed before use.
 */
const sources = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/noAny.test.ts"], { query: "?raw", import: "default", eager: true });

/** Comments and string literals removed, so prose like "any app" doesn't count. */
function code(src: string): string {
  return src
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/\/\/.*$/gm, "")
    .replace(/`(?:\\[\s\S]|[^`\\])*`/g, "``")
    .replace(/"(?:\\.|[^"\\\n])*"/g, '""')
    .replace(/'(?:\\.|[^'\\\n])*'/g, "''");
}

/** `any` where a type goes: annotations, assertions, generics, unions, arrays, aliases. */
const ANY_TYPE = /(:\s*any\b|\bas\s+any\b|<\s*any\b|\bany\s*[>,|&[\])]|[|&,]\s*any\b|=\s*any\s*;|\bany\[\])/;

describe("typing", () => {
  it("has no explicit any in src", () => {
    const hits: string[] = [];
    for (const [path, src] of Object.entries(sources)) {
      code(src)
        .split("\n")
        .forEach((line, i) => {
          if (ANY_TYPE.test(line)) hits.push(`${path}:${i + 1}  ${line.trim()}`);
        });
    }
    expect(hits).toEqual([]);
  });

  it("scans the project", () => {
    expect(Object.keys(sources).length).toBeGreaterThan(100);
  });
});
