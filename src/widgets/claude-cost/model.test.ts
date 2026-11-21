import { describe, expect, it } from "vitest";
import { totals, usd } from "./model";

const h = (d: Date) => Math.floor(d.getTime() / 3_600_000);

describe("claude cost totals", () => {
  it("groups hours by local day, week from Monday, month and all time", () => {
    const now = new Date(2026, 10, 19, 15); // Thursday 19 Nov 2026
    const t = totals(
      {
        hours: [
          [h(new Date(2026, 10, 19, 9)), 2], // today
          [h(new Date(2026, 10, 16, 10)), 3], // Monday
          [h(new Date(2026, 10, 15, 10)), 4], // the Sunday before: last week
          [h(new Date(2026, 9, 31, 10)), 5], // October
        ],
        byModel: [],
      },
      now,
    );
    expect(t.today).toBe(2);
    expect(t.week).toBe(5);
    expect(t.month).toBe(9);
    expect(t.all).toBe(14);
    expect(t.days[29]).toBe(2);
  });

  it("formats dollars", () => {
    expect(usd(0.4)).toBe("$0.40");
    expect(usd(1234.4)).toBe("$1,234");
    expect(usd(128.4)).toBe("$128");
    expect(usd(12_400)).toBe("$12.4K");
    expect(usd(31.87, true)).toBe("$32");
    expect(usd(1874.25, true)).toBe("$1.9K");
    expect(usd(6.42, true)).toBe("$6.42");
  });
});
