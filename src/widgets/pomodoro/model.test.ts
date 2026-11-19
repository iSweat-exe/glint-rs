import { describe, expect, it } from "vitest";
import { fresh, next, remaining } from "./model";

const d = { focus: 25, short: 5, long: 15, rounds: 2 };

describe("pomodoro cycle", () => {
  it("alternates focus and breaks, with a long break after the last round", () => {
    let t = fresh(d);
    const seen: string[] = [];
    for (let i = 0; i < 5; i++) {
      seen.push(`${t.phase}${t.phase === "focus" ? t.round : ""}`);
      t = next(t, d);
    }
    expect(seen).toEqual(["focus1", "short", "focus2", "long", "focus1"]);
  });

  it("counts down from endsAt while running, holds while paused", () => {
    expect(remaining({ phase: "focus", round: 1, endsAt: 10_000, left: 0 }, 4_000)).toBe(6_000);
    expect(remaining({ phase: "focus", round: 1, endsAt: null, left: 42 }, 4_000)).toBe(42);
  });
});
