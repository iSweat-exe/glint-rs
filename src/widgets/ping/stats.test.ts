import { describe, expect, it } from "vitest";
import { average, jitter, loss, ms, pct, quality, type Sample } from "./stats";

const run = (...rtts: (number | null)[]): Sample[] => rtts.map((rtt, i) => ({ at: i * 1000, rtt }));

describe("jitter", () => {
  it("is the mean change between consecutive replies", () => {
    // |22-20| + |19-22| + |25-19| = 2 + 3 + 6 = 11, over 3 steps
    expect(jitter(run(20, 22, 19, 25))).toBeCloseTo(11 / 3);
  });

  it("is zero for a perfectly steady line", () => {
    expect(jitter(run(30, 30, 30, 30))).toBe(0);
  });

  it("skips lost echoes instead of counting them as a jump", () => {
    expect(jitter(run(20, null, 24, null, null, 22))).toBeCloseTo((4 + 2) / 2);
  });

  it("needs two replies", () => {
    expect(jitter(run())).toBeNull();
    expect(jitter(run(20))).toBeNull();
    expect(jitter(run(null, 20, null))).toBeNull();
  });
});

describe("loss", () => {
  it("is the share of echoes without an answer", () => {
    expect(loss(run(20, null, 21, 22))).toBe(25);
    expect(loss(run(20, 21, 22))).toBe(0);
    expect(loss(run(null, null))).toBe(100);
  });

  it("is unknown before the first echo", () => {
    expect(loss([])).toBeNull();
  });
});

describe("average", () => {
  it("ignores lost echoes", () => {
    expect(average(run(10, null, 30))).toBe(20);
    expect(average(run(null))).toBeNull();
  });
});

describe("quality", () => {
  it("grades by the worst of latency, jitter and loss", () => {
    expect(quality(25, 3, 0)).toBe("good");
    expect(quality(25, 3, 2)).toBe("fair");
    expect(quality(25, 20, 0)).toBe("fair");
    expect(quality(90, 3, 0)).toBe("fair");
    expect(quality(25, 3, 10)).toBe("poor");
    expect(quality(200, 3, 0)).toBe("poor");
  });

  it("is down when nothing answers", () => {
    expect(quality(null, null, 100)).toBe("down");
  });
});

describe("format", () => {
  it("shows sub-millisecond replies and rounds the rest", () => {
    expect(ms(0)).toBe("<1 ms");
    expect(ms(23.6)).toBe("24 ms");
    expect(ms(null)).toBe("—");
  });

  it("keeps a decimal only for small loss", () => {
    expect(pct(0)).toBe("0 %");
    expect(pct(1.666)).toBe("1.7 %");
    expect(pct(12.4)).toBe("12 %");
  });
});
