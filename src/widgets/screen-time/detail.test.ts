import { describe, expect, it } from "vitest";
import type { ScreenTimeDay } from "../../data/types";
import { activeSpan, change, dailyAverage, dayLabel, hourLabel, peak, stackBars, sumApps } from "./detail";

const day = (date: string, apps: [string, number][]): ScreenTimeDay => ({
  date,
  seconds: apps.reduce((n, [, s]) => n + s, 0),
  hours: Array(24).fill(0),
  apps: apps.map(([key, seconds]) => ({ key, seconds })),
  hourApps: Array.from({ length: 24 }, () => []),
});

describe("screen time detail", () => {
  it("sums apps across days, biggest first", () => {
    const totals = sumApps([day("2026-11-18", [["code", 100], ["chrome", 50]]), day("2026-11-19", [["chrome", 80]])]);
    expect(totals).toEqual([
      { key: "chrome", seconds: 130 },
      { key: "code", seconds: 100 },
    ]);
  });

  it("averages only days with use", () => {
    expect(dailyAverage([day("a", [["x", 100]]), day("b", []), day("c", [["x", 300]])])).toBe(200);
    expect(dailyAverage([day("a", [])])).toBe(0);
  });

  it("finds the active span and the peak", () => {
    const h = Array(24).fill(0);
    h[9] = 10;
    h[14] = 50;
    h[20] = 5;
    expect(activeSpan(h)).toEqual({ first: 9, last: 20 });
    expect(activeSpan(Array(24).fill(0))).toBeNull();
    expect(peak(h)).toBe(14);
    expect(peak([0, 0])).toBeNull();
  });

  it("stacks the top apps and groups the rest", () => {
    const [bar] = stackBars([[{ key: "a", seconds: 30 }, { key: "b", seconds: 20 }, { key: "c", seconds: 10 }]], ["b", "a"]);
    expect(bar!.total).toBe(60);
    expect(bar!.segments.map((x) => [x.key, x.seconds])).toEqual([["b", 20], ["a", 30], ["__other", 10]]);
    const [only] = stackBars([[{ key: "a", seconds: 30 }, { key: "c", seconds: 10 }]], ["a"], "c");
    expect(only).toEqual({ total: 10, segments: [{ key: "c", seconds: 10 }] });
  });

  it("labels days and hours", () => {
    expect(dayLabel("2026-11-19", "2026-11-19")).toBe("Today");
    expect(dayLabel("2026-11-18", "2026-11-19")).toBe("Yesterday");
    expect(dayLabel("2026-11-16", "2026-11-19")).toBe("Monday 16");
    expect(hourLabel(0)).toBe("12 AM");
    expect(hourLabel(13)).toBe("1 PM");
    expect(change(120, 100)).toBeCloseTo(20);
    expect(change(5, 0)).toBeNull();
  });
});
