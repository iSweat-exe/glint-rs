/**
 * Design tokens — the single source of truth for colours, radii, shadows,
 * spacing, dock metrics and motion. `applyTokens()` turns them into CSS custom
 * properties (light + dark); TS code imports the same object for springs and
 * geometry so CSS and JS never drift apart.
 */

/**
 * Apple system colors, as published in the HIG (values updated June 2025 for
 * Liquid Glass). Reference values only: Apple asks apps to use the semantic
 * names, which is what the CSS variables below are.
 * https://developer.apple.com/design/human-interface-guidelines/color
 */
export const system = {
  red: { light: "#FF383C", dark: "#FF4245" },
  orange: { light: "#FF8D28", dark: "#FF9230" },
  yellow: { light: "#FFCC00", dark: "#FFD600" },
  green: { light: "#34C759", dark: "#30D158" },
  mint: { light: "#00C8B3", dark: "#00DAC3" },
  teal: { light: "#00C3D0", dark: "#00D2E0" },
  cyan: { light: "#00C0E8", dark: "#3CD3FE" },
  blue: { light: "#0088FF", dark: "#0091FF" },
  indigo: { light: "#6155F5", dark: "#6D7CFF" },
  purple: { light: "#CB30E0", dark: "#DB34F2" },
  pink: { light: "#FF2D55", dark: "#FF375F" },
  brown: { light: "#AC7F5E", dark: "#B78A66" },
  gray: { light: "#8E8E93", dark: "#8E8E93" },
} as const;

/** Increased-contrast variants (HIG), used under `prefers-contrast: more`. */
export const systemHighContrast = {
  red: { light: "#E9152D", dark: "#FF6165" },
  orange: { light: "#C55300", dark: "#FFA056" },
  yellow: { light: "#A16A00", dark: "#FEDF43" },
  green: { light: "#008932", dark: "#4AD968" },
  mint: { light: "#008575", dark: "#54DFCB" },
  teal: { light: "#008198", dark: "#3BDDEC" },
  cyan: { light: "#007EAE", dark: "#6DD9FF" },
  blue: { light: "#1E6EF4", dark: "#5CB8FF" },
  indigo: { light: "#564ADE", dark: "#A7AAFF" },
  purple: { light: "#B02FC2", dark: "#EA8DFF" },
  pink: { light: "#E7124D", dark: "#FF8AC4" },
  brown: { light: "#956D51", dark: "#DBA679" },
  gray: { light: "#6C6C70", dark: "#AEAEB2" },
} as const;

type Theme = "light" | "dark";

/**
 * Accent colors, the eight choices of macOS System Settings > Appearance
 * (NSColor.controlAccentColor). Indigo and teal are kept so older layouts
 * that picked them still resolve; the picker shows `ACCENT_ORDER` only.
 */
export const accents = {
  blue: { light: "#007AFF", dark: "#0A84FF" },
  purple: { light: "#953D96", dark: "#A550A7" },
  pink: { light: "#E3407F", dark: "#F74F9E" },
  red: { light: "#E0383E", dark: "#FF5257" },
  orange: { light: "#F7821B", dark: "#F7821B" },
  yellow: { light: "#FCB827", dark: "#FFC600" },
  green: { light: "#62BA46", dark: "#62BA46" },
  graphite: { light: "#8C8C8C", dark: "#8C8C8C" },
  indigo: { light: "#5856D6", dark: "#5E5CE6" },
  teal: { light: "#0E9AA7", dark: "#2EC4CF" },
} as const;

/** Order of the macOS accent picker (left to right). */
export const ACCENT_ORDER = ["blue", "purple", "pink", "red", "orange", "yellow", "green", "graphite"] as const;

export type AccentId = keyof typeof accents;

/**
 * Dock looks. The fixed ones (Black, White, Midnight) are opaque and force
 * their theme; Liquid and iOS are refractive glass and follow the theme.
 */
export const dockStyles = {
  black: { label: "Black", material: "solid", theme: "dark" },
  white: { label: "White", material: "solid", theme: "light" },
  liquid: { label: "Liquid", material: "liquid", theme: null },
  ios: { label: "iOS", material: "liquid", theme: null },
  midnight: { label: "Midnight", material: "solid", theme: "dark" },
} as const;

export type DockStyleId = keyof typeof dockStyles;

/** Per-style colour overrides, applied on top of the theme (and solid) tokens. */
const styleColors: Record<string, Record<string, string>> = {
  black: {
    "dock-tint": "rgba(14, 14, 16, 0.97)",
    "dock-stroke": "rgba(255, 255, 255, 0.10)",
    "dock-hairline": "rgba(0, 0, 0, 0.6)",
    "panel": "rgba(20, 20, 22, 0.985)",
    "popover": "rgba(30, 30, 32, 0.98)",
    "surface": "rgba(255, 255, 255, 0.06)",
  },
  midnight: {
    "dock-tint": "rgba(16, 21, 40, 0.96)",
    "dock-stroke": "rgba(150, 170, 255, 0.16)",
    "dock-hairline": "rgba(0, 0, 10, 0.55)",
    "panel": "rgba(19, 24, 44, 0.98)",
    "popover": "rgba(27, 33, 56, 0.98)",
    "panel-stroke": "rgba(150, 170, 255, 0.14)",
    "surface": "rgba(140, 160, 255, 0.08)",
    "card": "rgba(140, 160, 255, 0.07)",
    "fill": "rgba(120, 132, 175, 0.30)",
    "fill-strong": "rgba(120, 132, 175, 0.42)",
    "field": "rgba(120, 132, 175, 0.24)",
  },
};

/** iOS: the clear glass variant, barely tinted (CSS fallback when WebGL is off). */
const iosColors: Record<Theme, Record<string, string>> = {
  light: { "dock-tint": "rgba(255, 255, 255, 0.34)", "dock-stroke": "rgba(255, 255, 255, 0.9)" },
  dark: { "dock-tint": "rgba(22, 22, 26, 0.3)", "dock-stroke": "rgba(255, 255, 255, 0.22)" },
};

/** Semantic colours. Glass tints sit on top of the real DWM blur. */
const colors: Record<string, Record<Theme, string>> = {
  "text": { light: "rgba(0, 0, 0, 0.85)", dark: "rgba(255, 255, 255, 0.85)" },
  /** Opaque label (Dock name bubble, badges): no vibrancy needed. */
  "text-solid": { light: "#1d1d1f", dark: "#f5f5f7" },
  "text-secondary": { light: "rgba(0, 0, 0, 0.5)", dark: "rgba(255, 255, 255, 0.55)" },
  "text-tertiary": { light: "rgba(0, 0, 0, 0.26)", dark: "rgba(255, 255, 255, 0.25)" },
  "text-quaternary": { light: "rgba(0, 0, 0, 0.1)", dark: "rgba(255, 255, 255, 0.1)" },

  "dock-tint": { light: "rgba(250, 250, 252, 0.72)", dark: "rgba(28, 28, 32, 0.58)" },
  "dock-stroke": { light: "rgba(255, 255, 255, 0.85)", dark: "rgba(255, 255, 255, 0.16)" },
  "dock-hairline": { light: "rgba(0, 0, 0, 0.10)", dark: "rgba(0, 0, 0, 0.45)" },

  "surface": { light: "rgba(255, 255, 255, 0.78)", dark: "rgba(255, 255, 255, 0.075)" },
  "surface-stroke": { light: "rgba(0, 0, 0, 0.06)", dark: "rgba(255, 255, 255, 0.07)" },
  "surface-highlight": { light: "rgba(255, 255, 255, 0.9)", dark: "rgba(255, 255, 255, 0.05)" },

  "fill": { light: "rgba(0, 0, 0, 0.1)", dark: "rgba(255, 255, 255, 0.1)" },
  "fill-strong": { light: "rgba(0, 0, 0, 0.16)", dark: "rgba(255, 255, 255, 0.16)" },
  "fill-secondary": { light: "rgba(0, 0, 0, 0.08)", dark: "rgba(255, 255, 255, 0.08)" },
  "fill-tertiary": { light: "rgba(0, 0, 0, 0.05)", dark: "rgba(255, 255, 255, 0.05)" },
  "dot-off": { light: "rgba(60, 60, 67, 0.16)", dark: "rgba(235, 235, 245, 0.18)" },
  "dot-on": { light: "rgba(0, 0, 0, 0.72)", dark: "rgba(255, 255, 255, 0.78)" },

  "panel": { light: "rgba(246, 246, 248, 0.86)", dark: "rgba(34, 34, 38, 0.84)" },
  "panel-glass": { light: "rgba(246, 246, 248, 0.22)", dark: "rgba(30, 30, 34, 0.26)" },
  "popover": { light: "rgba(250, 250, 252, 0.98)", dark: "rgba(44, 44, 48, 0.98)" },
  "panel-stroke": { light: "rgba(255, 255, 255, 0.9)", dark: "rgba(255, 255, 255, 0.12)" },
  "sidebar": { light: "rgba(255, 255, 255, 0.0)", dark: "rgba(255, 255, 255, 0.0)" },
  "divider": { light: "rgba(0, 0, 0, 0.1)", dark: "rgba(255, 255, 255, 0.1)" },
  "card": { light: "rgba(232, 232, 236, 0.75)", dark: "rgba(255, 255, 255, 0.07)" },
  "card-stroke": { light: "rgba(0, 0, 0, 0.045)", dark: "rgba(255, 255, 255, 0.06)" },
  "field": { light: "rgba(118, 118, 128, 0.12)", dark: "rgba(118, 118, 128, 0.24)" },

  "clock-black": { light: "#0b0b0c", dark: "#000000" },
  "badge-remove": { light: "#FF383C", dark: "#FF4245" },
  "badge-neutral": { light: "rgba(60, 60, 67, 0.72)", dark: "rgba(120, 120, 128, 0.9)" },
  "separator": { light: "rgba(60, 60, 67, 0.24)", dark: "rgba(235, 235, 245, 0.22)" },

  "tip": { light: "rgba(246, 246, 248, 0.97)", dark: "rgba(44, 44, 46, 0.97)" },
  "tip-text": { light: "#1d1d1f", dark: "#f5f5f7" },
  "tip-stroke": { light: "rgba(0, 0, 0, 0.1)", dark: "rgba(255, 255, 255, 0.16)" },
};

/** "White, Apple style" material: opaque surfaces instead of Liquid Glass. */
const solidColors: Record<string, Record<Theme, string>> = {
  "dock-tint": { light: "rgba(255, 255, 255, 0.97)", dark: "rgba(38, 38, 42, 0.97)" },
  "dock-stroke": { light: "rgba(255, 255, 255, 1)", dark: "rgba(255, 255, 255, 0.12)" },
  "dock-hairline": { light: "rgba(0, 0, 0, 0.12)", dark: "rgba(0, 0, 0, 0.5)" },
  "panel": { light: "rgba(250, 250, 252, 0.99)", dark: "rgba(34, 34, 38, 0.99)" },
  "surface": { light: "rgba(242, 242, 245, 1)", dark: "rgba(255, 255, 255, 0.07)" },
};

export const radii = {
  xs: 6,
  sm: 10,
  md: 14,
  item: 18,
  card: 20,
  dock: 26,
  panel: 34,
  pill: 999,
} as const;

export const space = { 1: 2, 2: 4, 3: 6, 4: 8, 5: 10, 6: 12, 7: 16, 8: 20, 9: 24, 10: 32 } as const;

/** Dock geometry, in CSS px. A widget of N grid units is N*unit + (N-1)*gap wide. */
export const dock = {
  unit: 64,
  gap: 8,
  padding: 8,
  radius: radii.dock,
  appSlot: 52,
  appIcon: 46,
  bottomMargin: 8,
  /** Room kept above the dock inside the window strip (shadow). */
  topGap: 8,
  /** Gallery cards render widgets at this zoom. */
  galleryZoom: 1.34,
  galleryWidth: 1340,
  galleryHeight: 772,
} as const;

export const dockHeight = dock.unit + dock.padding * 2;
/** Height of the window strip. */
export const reserveHeight = dock.bottomMargin + dockHeight + dock.topGap;

export const widthForUnits = (w: number) => w * dock.unit + (w - 1) * dock.gap;

export type BarSize = "small" | "normal" | "full";

/**
 * Geometry of the bar for each layout:
 * - normal: floating pill (the reference look);
 * - small: the same pill at 75 % (content is zoomed, so widgets keep proportions);
 * - full: edge-to-edge bar flush with the bottom of the screen, square corners.
 */
export function barMetrics(size: BarSize) {
  const scale = size === "small" ? 0.75 : 1;
  const height = Math.round(dockHeight * scale);
  const full = size === "full";
  const bottom = full ? 0 : dock.bottomMargin;
  return {
    size,
    scale,
    height,
    bottom,
    full,
    radius: full ? 0 : Math.round(radii.dock * scale),
    /** Window strip height. */
    reserve: bottom + height + (full ? 0 : dock.topGap),
  };
}

export type BarMetrics = ReturnType<typeof barMetrics>;

export const shadows = {
  card: "0 1px 2px rgba(0,0,0,0.06), 0 4px 14px rgba(0,0,0,0.06)",
  panel: "0 30px 80px rgba(0,0,0,0.28), 0 8px 24px rgba(0,0,0,0.14)",
  badge: "0 1px 3px rgba(0,0,0,0.3)",
  knob: "0 1px 4px rgba(0,0,0,0.25)",
};

/**
 * Motion. Springs are SwiftUI's presets expressed for Motion: a spring of
 * perceptual `duration` and `bounce` has stiffness (2π/duration)² and damping
 * 4π(1 − bounce)/duration (mass 1). `.smooth` has no bounce, `.snappy` a little,
 * `.bouncy` more. Durations follow the HIG: quick, never in the way.
 */
const swiftSpring = (duration: number, bounce: number) => ({
  type: "spring" as const,
  stiffness: Math.round((2 * Math.PI / duration) ** 2),
  damping: Math.round((4 * Math.PI * (1 - bounce)) / duration * 10) / 10,
  mass: 1,
});

export const motion = {
  /** SwiftUI `.snappy` (0.4 s, bounce 0.15): taps, toggles, badges. */
  spring: swiftSpring(0.4, 0.15),
  /** SwiftUI `.smooth` (0.5 s, no bounce): panels, sheets, the dock sliding. */
  springGentle: swiftSpring(0.5, 0),
  /** SwiftUI `.bouncy` (0.5 s, bounce 0.3): things appearing (edit badges). */
  springBouncy: swiftSpring(0.45, 0.3),
  duration: { fast: 0.15, base: 0.25, slow: 0.4 },
  /** iOS sheet curve. */
  ease: [0.32, 0.72, 0, 1] as [number, number, number, number],
  easeCss: "cubic-bezier(0.32, 0.72, 0, 1)",
} as const;

/**
 * Liquid Glass material (CSS px; the renderer scales by devicePixelRatio).
 * Values follow Apple's "regular" glass as re-created by the open WebGL
 * studies: squircle rim, ior 1.5, light from the top-left.
 */
export const glass = {
  /** Width of the curved rim. */
  bezel: 22,
  /** Height of the slab: more = stronger lensing on the rim. */
  thickness: 36,
  ior: 1.5,
  /** ior spread across the five wavelengths (rim only). */
  chroma: 0.08,
  /** How far beyond the edge the rim pulls content in. */
  reach: 9,
  /** Frost as a mip LOD: 0 = crystal clear. */
  frost: 1.4,
  saturation: 1.5,
  brightness: 1.05,
  tint: {
    light: [1, 1, 1, 0.28] as [number, number, number, number],
    dark: [0.06, 0.06, 0.08, 0.36] as [number, number, number, number],
  },
  /** Tint strengthens when the content behind fights the theme. */
  adapt: 0.6,
  /** Light comes from the top-left (screen space, y down). */
  lightAngleDeg: -125,
  specular: { light: 0.7, dark: 0.55 },
} as const;

/** Reading surfaces (gallery, folder and tray grids): more frost and tint than the dock. */
export const readingGlass = {
  frost: glass.frost + 1.6,
  tint: {
    light: [0.97, 0.97, 0.98, 0.62] as [number, number, number, number],
    dark: [0.12, 0.12, 0.14, 0.66] as [number, number, number, number],
  },
};

/** iOS dock style: Apple's "clear" glass, little frost and almost no tint. */
export const clearGlass = {
  frost: 0.35,
  tint: {
    light: [1, 1, 1, 0.08] as [number, number, number, number],
    dark: [0.04, 0.04, 0.06, 0.16] as [number, number, number, number],
  },
};

/**
 * Type. SF Pro can't be shipped (its license allows mock-ups only), so the
 * stack asks for the system font: San Francisco on Apple platforms, or an SF
 * Pro the user installed on Windows. Bundled Inter (with its optical-size axis,
 * close to SF's Text/Display switch at 20 pt) is the fallback.
 */
export const font = {
  family: `-apple-system, BlinkMacSystemFont, "SF Pro", "SF Pro Text", "Inter Variable", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`,
  display: `-apple-system, BlinkMacSystemFont, "SF Pro", "SF Pro Display", "Inter Variable", "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif`,
  rounded: `ui-rounded, "SF Pro Rounded", "Inter Variable", system-ui, sans-serif`,
  features: `"cv11", "ss03"`,
  tabular: `"tnum", "cv11", "ss03"`,
};

/**
 * SF Pro tracking from the HIG (1/1000 em, macOS table), so every size gets
 * the letter-spacing San Francisco applies on its own.
 * https://developer.apple.com/design/human-interface-guidelines/typography
 */
const TRACKING: [number, number][] = [
  [6, 41], [7, 34], [8, 26], [9, 19], [10, 12], [11, 6], [12, 0], [13, -6], [14, -11], [15, -16],
  [16, -20], [17, -26], [18, -25], [19, -24], [20, -23], [21, -18], [22, -12], [23, -4], [24, 3],
  [25, 6], [26, 8], [27, 11], [28, 14], [30, 14], [32, 13], [34, 12], [36, 10], [40, 10], [44, 8],
  [48, 8], [56, 6], [64, 4], [72, 2], [80, 0],
];

/** Letter-spacing (em) SF Pro uses at `size` px. */
export function tracking(size: number): number {
  let prev = TRACKING[0]!;
  for (const row of TRACKING) {
    if (row[0] === size) return row[1] / 1000;
    if (row[0] > size) {
      const t = (size - prev[0]) / (row[0] - prev[0] || 1);
      return Math.round(prev[1] + (row[1] - prev[1]) * t) / 1000;
    }
    prev = row;
  }
  return 0;
}

/** macOS built-in text styles (HIG): weight, size and line height in pt. */
export const textStyles = {
  largeTitle: { weight: 400, size: 26, line: 32, emphasized: 700 },
  title1: { weight: 400, size: 22, line: 26, emphasized: 700 },
  title2: { weight: 400, size: 17, line: 22, emphasized: 700 },
  title3: { weight: 400, size: 15, line: 20, emphasized: 600 },
  headline: { weight: 700, size: 13, line: 16, emphasized: 800 },
  body: { weight: 400, size: 13, line: 16, emphasized: 600 },
  callout: { weight: 400, size: 12, line: 15, emphasized: 600 },
  subheadline: { weight: 400, size: 11, line: 14, emphasized: 600 },
  footnote: { weight: 400, size: 10, line: 13, emphasized: 600 },
  caption1: { weight: 400, size: 10, line: 13, emphasized: 500 },
  caption2: { weight: 500, size: 10, line: 13, emphasized: 600 },
} as const;

function block(theme: Theme): string {
  const lines: string[] = [];
  for (const [name, v] of Object.entries(colors)) lines.push(`--c-${name}: ${v[theme]};`);
  for (const [name, v] of Object.entries(system)) lines.push(`--sys-${name}: ${v[theme]};`);
  for (const [name, v] of Object.entries(accents)) lines.push(`--accent-${name}: ${v[theme]};`);
  lines.push(`color-scheme: ${theme};`);
  return lines.join("\n");
}

function solidBlock(theme: Theme): string {
  return Object.entries(solidColors)
    .map(([name, v]) => `--c-${name}: ${v[theme]};`)
    .join("\n");
}

const vars = (o: Record<string, string>) =>
  Object.entries(o)
    .map(([name, v]) => `--c-${name}: ${v};`)
    .join(" ");

/** Accent and dock-style selectors (after the theme blocks, so they win ties). */
function looks(): string {
  const out: string[] = [];
  for (const name of Object.keys(accents)) out.push(`:root[data-accent="${name}"] { --c-accent: var(--accent-${name}); }`);
  // The fixed styles always force a theme, so [data-theme] beats the solid blocks.
  for (const [name, o] of Object.entries(styleColors)) out.push(`:root[data-dock-style="${name}"][data-theme] { ${vars(o)} }`);
  out.push(
    `:root[data-dock-style="ios"] { ${vars(iosColors.light)} }`,
    `@media (prefers-color-scheme: dark) { :root[data-dock-style="ios"]:not([data-theme="light"]) { ${vars(iosColors.dark)} } }`,
    `:root[data-dock-style="ios"][data-theme="dark"] { ${vars(iosColors.dark)} }`,
  );
  return out.join("\n");
}

/**
 * Increase Contrast and Reduce Transparency (the HIG asks every material to
 * honour both): stronger strokes and labels, and opaque surfaces.
 */
function accessibility(): string {
  const hc = (theme: Theme) =>
    [
      ...Object.entries(systemHighContrast).map(([n, v]) => `--sys-${n}: ${v[theme]};`),
      theme === "light"
        ? "--c-text: #000; --c-text-secondary: rgba(0, 0, 0, 0.7); --c-dock-stroke: rgba(0, 0, 0, 0.35); --c-panel-stroke: rgba(0, 0, 0, 0.35); --c-divider: rgba(0, 0, 0, 0.3); --c-separator: rgba(0, 0, 0, 0.5);"
        : "--c-text: #fff; --c-text-secondary: rgba(255, 255, 255, 0.75); --c-dock-stroke: rgba(255, 255, 255, 0.45); --c-panel-stroke: rgba(255, 255, 255, 0.45); --c-divider: rgba(255, 255, 255, 0.3); --c-separator: rgba(255, 255, 255, 0.55);",
    ].join(" ");
  const opaque = (theme: Theme) =>
    theme === "light"
      ? "--c-dock-tint: rgb(236, 236, 238); --c-panel: rgb(246, 246, 248); --c-panel-glass: rgb(246, 246, 248); --c-popover: rgb(250, 250, 252); --c-tip: rgb(246, 246, 248);"
      : "--c-dock-tint: rgb(40, 40, 42); --c-panel: rgb(34, 34, 36); --c-panel-glass: rgb(34, 34, 36); --c-popover: rgb(44, 44, 46); --c-tip: rgb(44, 44, 46);";
  return [
    `@media (prefers-contrast: more) { :root { ${hc("light")} } }`,
    `@media (prefers-contrast: more) and (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { ${hc("dark")} } }`,
    `@media (prefers-contrast: more) { :root[data-theme="dark"] { ${hc("dark")} } }`,
    `@media (prefers-reduced-transparency: reduce) { :root { ${opaque("light")} } }`,
    `@media (prefers-reduced-transparency: reduce) and (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { ${opaque("dark")} } }`,
    `@media (prefers-reduced-transparency: reduce) { :root[data-theme="dark"] { ${opaque("dark")} } }`,
  ].join("\n");
}

function shared(): string {
  const lines: string[] = [];
  for (const [k, v] of Object.entries(radii)) lines.push(`--r-${k}: ${v}px;`);
  for (const [k, v] of Object.entries(space)) lines.push(`--s-${k}: ${v}px;`);
  for (const [k, v] of Object.entries(shadows)) lines.push(`--shadow-${k}: ${v};`);
  lines.push(
    `--dock-unit: ${dock.unit}px;`,
    `--dock-gap: ${dock.gap}px;`,
    `--dock-padding: ${dock.padding}px;`,
    `--dock-height: ${dockHeight}px;`,
    `--dock-bottom: ${dock.bottomMargin}px;`,
    `--app-slot: ${dock.appSlot}px;`,
    `--app-icon: ${dock.appIcon}px;`,
    `--ease: ${motion.easeCss};`,
    `--dur-fast: ${motion.duration.fast}s;`,
    `--dur-base: ${motion.duration.base}s;`,
    `--font: ${font.family};`,
    `--font-display: ${font.display};`,
    `--font-rounded: ${font.rounded};`,
    ...Object.entries(textStyles).flatMap(([k, t]) => {
      const fam = t.size >= 20 ? "var(--font-display)" : "var(--font)";
      return [`--type-${k}: ${t.weight} ${t.size}px/${t.line}px ${fam};`, `--track-${k}: ${tracking(t.size)}em;`, `--weight-${k}-em: ${t.emphasized};`];
    }),
    `--font-features: ${font.features};`,
    `--font-tabular: ${font.tabular};`,
    `--c-accent: var(--accent-blue);`,
  );
  return lines.join("\n");
}

/** Injects the tokens as CSS variables. Theme follows the OS unless forced with data-theme. */
export function applyTokens(doc: Document = document): void {
  const css = `
:root { ${shared()} ${block("light")} }
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { ${block("dark")} } }
:root[data-theme="dark"] { ${block("dark")} }
:root[data-theme="light"] { ${block("light")} }
:root[data-material="solid"]:not([data-theme="dark"]) { ${solidBlock("light")} }
@media (prefers-color-scheme: dark) { :root[data-material="solid"]:not([data-theme="light"]) { ${solidBlock("dark")} } }
:root[data-material="solid"][data-theme="dark"] { ${solidBlock("dark")} }
${looks()}
${accessibility()}
`;
  let el = doc.getElementById("design-tokens");
  if (!el) {
    el = doc.createElement("style");
    el.id = "design-tokens";
    doc.head.prepend(el);
  }
  el.textContent = css;
}
