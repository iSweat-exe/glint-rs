import { afterEach, describe, expect, it, vi } from "vitest";
import { ACCENT_CONTRAST, accentFor, contrast, fromOklch, luminance, MIN_CHROMA, parseHex, surfaces, toHex, toOklch, wallpaperAccents, type Rgb } from "./accentColor";
import { applyAccent } from "./wallpaperAccent";
import { accents } from "../styles/tokens";

/** Hue distance in degrees, around the circle. */
const hueGap = (a: number, b: number) => {
  const d = Math.abs(a - b) % 360;
  return Math.min(d, 360 - d);
};

/** Wallpaper colours of every kind: vivid, pastel, dusty, very dark, very light, each hue. */
const SAMPLES: Rgb[] = [];
for (let h = 0; h < 360; h += 15) {
  for (const [l, c] of [[0.2, 0.08], [0.45, 0.15], [0.65, 0.2], [0.8, 0.12], [0.93, 0.06], [0.55, 0.04]] as const) {
    SAMPLES.push(fromOklch({ l, c, h }));
  }
}

describe("colour maths", () => {
  it("reads and writes hex", () => {
    expect(parseHex("#0a84ff")).toEqual([10, 132, 255]);
    expect(parseHex("0A84FF")).toEqual([10, 132, 255]);
    expect(parseHex("#fff")).toBeNull();
    expect(parseHex("nope")).toBeNull();
    expect(toHex([10, 132, 255])).toBe("#0a84ff");
    expect(toHex([300, -4, 127.6])).toBe("#ff0080");
  });

  it("matches WCAG luminance and contrast", () => {
    expect(luminance([0, 0, 0])).toBe(0);
    expect(luminance([255, 255, 255])).toBeCloseTo(1);
    expect(contrast([0, 0, 0], [255, 255, 255])).toBeCloseTo(21);
    expect(contrast([255, 255, 255], [0, 0, 0])).toBeCloseTo(21);
    // macOS blue on white, a known value.
    expect(contrast(parseHex(accents.blue.light)!, [255, 255, 255])).toBeCloseTo(4.02, 1);
  });

  it("round-trips through OKLCH", () => {
    for (const c of [[255, 0, 0], [12, 200, 90], [30, 60, 240], [128, 128, 128]] as Rgb[]) {
      const back = fromOklch(toOklch(c)).map(Math.round);
      back.forEach((v, i) => expect(Math.abs(v - c[i]!)).toBeLessThanOrEqual(1));
    }
  });

  it("brings out-of-gamut colours back by dropping chroma, not hue", () => {
    const o = { l: 0.7, c: 0.4, h: 150 };
    const rgb = fromOklch(o);
    rgb.forEach((v) => expect(v).toBeGreaterThanOrEqual(0));
    rgb.forEach((v) => expect(v).toBeLessThanOrEqual(255));
    const back = toOklch(rgb);
    expect(back.l).toBeCloseTo(0.7, 2);
    expect(hueGap(back.h, 150)).toBeLessThan(2);
  });
});

describe("accent contrast", () => {
  it("is readable on light surfaces (White, Clear light) and carries white glyphs", () => {
    for (const c of SAMPLES) {
      const a = parseHex(toHex(accentFor(c, "light")))!;
      const ratio = contrast(a, surfaces.light);
      expect(ratio, toHex(c)).toBeGreaterThanOrEqual(ACCENT_CONTRAST.light.min);
      expect(ratio, toHex(c)).toBeLessThanOrEqual(ACCENT_CONTRAST.light.max);
    }
  });

  it("is readable on dark surfaces (Clear dark, Dark) and still carries white glyphs", () => {
    for (const c of SAMPLES) {
      const a = parseHex(toHex(accentFor(c, "dark")))!;
      expect(contrast(a, surfaces.dark), toHex(c)).toBeGreaterThanOrEqual(ACCENT_CONTRAST.dark.min);
      expect(contrast(a, [255, 255, 255]), toHex(c)).toBeGreaterThanOrEqual(ACCENT_CONTRAST.dark.onWhite);
      expect(contrast(a, [0x14, 0x14, 0x16]), toHex(c)).toBeGreaterThan(ACCENT_CONTRAST.dark.min);
    }
  });

  it("keeps the hue a person sees", () => {
    for (const c of SAMPLES) {
      const before = toOklch(c);
      if (before.c < 0.03) continue; // near grey: hue is noise
      for (const theme of ["light", "dark"] as const) {
        expect(hueGap(toOklch(accentFor(c, theme)).h, before.h), `${toHex(c)} ${theme}`).toBeLessThan(4);
      }
    }
  });

  it("makes a dusty colour vivid", () => {
    const dusty: Rgb = [128, 120, 140];
    expect(toOklch(dusty).c).toBeLessThan(MIN_CHROMA);
    for (const theme of ["light", "dark"] as const) expect(toOklch(accentFor(dusty, theme)).c).toBeGreaterThan(MIN_CHROMA - 0.01);
  });

  it("leaves a colour alone when it already fits", () => {
    // macOS blue is a good accent in both themes: nothing to fix.
    expect(toHex(accentFor(parseHex(accents.blue.light)!, "light"))).toBe(accents.blue.light.toLowerCase());
    expect(toHex(accentFor(parseHex(accents.blue.dark)!, "dark"))).toBe(accents.blue.dark.toLowerCase());
  });

  it("darkens a pale colour for light, lightens a deep one for dark", () => {
    const sand: Rgb = [240, 214, 150];
    const navy: Rgb = [20, 30, 90];
    expect(luminance(accentFor(sand, "light"))).toBeLessThan(luminance(sand));
    expect(luminance(accentFor(navy, "dark"))).toBeGreaterThan(luminance(navy));
  });

  it("gives both variants for a wallpaper colour", () => {
    const pair = wallpaperAccents("#f0c040")!;
    expect(pair.light).toMatch(/^#[0-9a-f]{6}$/);
    expect(pair.dark).toMatch(/^#[0-9a-f]{6}$/);
    expect(pair.light).not.toBe(pair.dark);
    expect(wallpaperAccents("not a colour")).toBeNull();
  });
});

describe("applying the accent", () => {
  afterEach(() => vi.useRealTimers());

  it("uses the wallpaper colour, falls back to the picked accent, and fades changes", () => {
    vi.useFakeTimers();
    const root = document.createElement("div");
    applyAccent("purple", null, root);
    expect(root.dataset.accent).toBe("purple");
    expect(root.dataset.accentFade).toBeUndefined();

    applyAccent("purple", "#20a060", root);
    expect(root.dataset.accent).toBe("wallpaper");
    expect(root.style.getPropertyValue("--accent-wallpaper-light")).toMatch(/^#[0-9a-f]{6}$/);
    expect(root.style.getPropertyValue("--accent-wallpaper-dark")).toMatch(/^#[0-9a-f]{6}$/);
    expect(root.dataset.accentFade).toBe("");
    vi.advanceTimersByTime(1000);
    expect(root.dataset.accentFade).toBeUndefined();

    // Option off (or a picture without colour): back to the picked accent.
    applyAccent("purple", null, root);
    expect(root.dataset.accent).toBe("purple");
    expect(root.style.getPropertyValue("--accent-wallpaper-light")).toBe("");
  });

  it("snaps instead of fading under Reduce Motion", () => {
    const mm = window.matchMedia;
    window.matchMedia = ((q: string) => ({ matches: q.includes("reduce"), media: q }) as MediaQueryList) as typeof window.matchMedia;
    try {
      const root = document.createElement("div");
      applyAccent("blue", null, root);
      applyAccent("blue", "#c03050", root);
      expect(root.dataset.accent).toBe("wallpaper");
      expect(root.dataset.accentFade).toBeUndefined();
    } finally {
      window.matchMedia = mm;
    }
  });
});
