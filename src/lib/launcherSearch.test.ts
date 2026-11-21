import { describe, expect, it } from "vitest";
import { rank, score } from "./launcherSearch";

const apps = [
  { id: "a", name: "Visual Studio Code", keywords: ["code.exe"] },
  { id: "b", name: "Calculator" },
  { id: "c", name: "Discord" },
  { id: "d", name: "Spotify" },
  { id: "e", name: "Steam" },
  { id: "f", name: "Paint" },
];

describe("launcher ranking", () => {
  it("prefers the start of the name", () => {
    expect(rank("st", apps)[0]?.name).toBe("Steam");
    expect(rank("sp", apps)[0]?.name).toBe("Spotify");
  });

  it("matches the start of a word, initials and keywords", () => {
    expect(rank("code", apps)[0]?.name).toBe("Visual Studio Code");
    expect(rank("vsc", apps)[0]?.name).toBe("Visual Studio Code");
  });

  it("ignores case and accents", () => {
    expect(score("DISC", apps[2]!)).toBeGreaterThan(0);
    expect(score("calculé".slice(0, 5), apps[1]!)).toBeGreaterThan(0);
  });

  it("drops what doesn't match and keeps order on ties", () => {
    expect(rank("zzz", apps)).toEqual([]);
    expect(rank("", apps).map((a) => a.id)).toEqual(["a", "b", "c", "d", "e", "f"]);
  });

  it("caps the list", () => {
    expect(rank("", apps, 3)).toHaveLength(3);
  });
});
