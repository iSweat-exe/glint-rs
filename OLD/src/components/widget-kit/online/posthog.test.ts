import { describe, expect, it } from "vitest";
import { caption, queryOf, shape } from "./posthog";

describe("PostHog answers", () => {
  it("keeps the old default: $pageview visitors over 7 days, 14 points", () => {
    const q = queryOf({ project: "1" });
    expect(q).toMatchObject({ event: "$pageview", metric: "users", period: "7d", insight: "" });
    const s = shape({ mode: "event", unit: "day", buckets: 14, series: [[0, 5], [13, 2], [20, 99]], totals: [40, 20, 0] }, "users")!;
    expect(s.curve).toHaveLength(14);
    expect(s.curve[13]).toBe(5);
    expect(s.curve[0]).toBe(2);
    expect(s.value).toBe(40);
    expect(s.delta).toBe(100);
    expect(caption(q, s)).toMatch(/7/);
  });

  it("adds up a cumulative curve from the users seen before it", () => {
    const s = shape({ mode: "event", unit: "day", buckets: 3, series: [[2, 1], [0, 2]], totals: [13, 10, 10] }, "cumulative")!;
    expect(s.curve).toEqual([11, 11, 13]);
    expect(s.gained).toBe(3);
    expect(s.cumulative).toBe(true);
  });

  it("starts all time at the first week with events", () => {
    const s = shape({ mode: "event", unit: "week", buckets: 6, series: [[2, 4], [0, 1]], totals: [5, 4, 0] }, "events")!;
    expect(s.curve).toEqual([4, 0, 1]);
  });

  it("reads a cumulative insight and a breakdown", () => {
    const line = shape({ mode: "insight", name: "Total Users", display: "ActionsLineGraphCumulative", series: [{ label: "x", breakdown: null, data: [4, 27, 443], days: ["2026-06-01", "2026-07-01", "2026-11-24"], count: 474, aggregated: null }] })!;
    expect(line.value).toBe(443);
    expect(line.insight).toBe("Total Users");
    expect(line.curve).toEqual([4, 27, 443]);
    const pie = shape({
      mode: "insight",
      name: "",
      display: "ActionsPie",
      series: [
        { label: "Windows", breakdown: "Windows", data: [], days: [], count: null, aggregated: 63 },
        { label: "Linux", breakdown: "Linux", data: [], days: [], count: null, aggregated: 390 },
      ],
    })!;
    expect(pie.value).toBe(453);
    expect(pie.slices[0]).toEqual({ label: "Linux", value: 390 });
    expect(pie.curve).toEqual([]);
  });
});
