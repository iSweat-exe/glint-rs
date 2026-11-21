import { describe, expect, it } from "vitest";
import { magnifyExtra, magnifyFitMax, magnifyLift, magnifyMax, magnifyScale, MAGNIFY_SPAN } from "./magnify";

describe("magnification", () => {
  it("peaks under the cursor and falls to 1 at the span", () => {
    expect(magnifyScale(0, 1.6)).toBeCloseTo(1.6);
    expect(magnifyScale(MAGNIFY_SPAN, 1.6)).toBe(1);
    expect(magnifyScale(-MAGNIFY_SPAN * 2, 1.6)).toBe(1);
    expect(magnifyScale(Infinity, 1.6)).toBe(1);
  });

  it("is symmetric and decreasing with distance", () => {
    const a = magnifyScale(30, 2);
    expect(magnifyScale(-30, 2)).toBeCloseTo(a);
    expect(magnifyScale(60, 2)).toBeLessThan(a);
    expect(a).toBeLessThan(2);
  });

  it("does nothing when off", () => {
    expect(magnifyMax({})).toBe(1);
    expect(magnifyMax({ magnification: { enabled: false, size: 2 } })).toBe(1);
    expect(magnifyScale(0, 1)).toBe(1);
    expect(magnifyExtra(1)).toBe(0);
  });

  it("clamps the size and sizes the room it needs", () => {
    expect(magnifyMax({ magnification: { enabled: true, size: 5 } })).toBe(2);
    expect(magnifyMax({ magnification: { enabled: true, size: 1 } })).toBe(1.2);
    expect(magnifyLift(2)).toBe(46);
    expect(magnifyExtra(2)).toBeGreaterThan(magnifyExtra(1.4));
  });
});

describe("magnification on a full dock", () => {
  it("keeps the setting when there is room", () => {
    expect(magnifyFitMax(1.6, 1000)).toBe(1.6);
  });

  it("is lowered to what fits instead of switching off", () => {
    const fit = magnifyFitMax(1.6, 60);
    expect(fit).toBeGreaterThan(1);
    expect(fit).toBeLessThan(1.6);
    // The wider bar then fits in the room left.
    expect(magnifyExtra(fit)).toBeLessThanOrEqual(61);
  });

  it("stays off with no room at all", () => {
    expect(magnifyFitMax(1.6, -20)).toBe(1);
  });
});
