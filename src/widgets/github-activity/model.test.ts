import { describe, expect, it } from "vitest";
import { summarize } from "./model";

const day = (date: string, count: number) => ({ date, count, level: count ? 2 : 0 });

describe("github summary", () => {
  it("counts today, the last 7 days and the current streak", () => {
    const days = [day("2025-11-10", 0), day("2025-11-11", 2), day("2025-11-12", 1), day("2025-11-13", 3), day("2025-11-14", 0), day("2025-11-15", 4), day("2025-11-16", 1), day("2025-11-17", 2), day("2025-11-18", 6)];
    const a = summarize(days, "2025-11-18");
    expect(a.today).toBe(6);
    expect(a.week).toBe(1 + 3 + 0 + 4 + 1 + 2 + 6);
    expect(a.streak).toBe(4);
    expect(a.levels).toHaveLength(42);
  });

  it("keeps the streak when today has no contribution yet", () => {
    const a = summarize([day("2025-11-16", 1), day("2025-11-17", 1), day("2025-11-18", 0)], "2025-11-18");
    expect(a.streak).toBe(2);
  });
});
