import { describe, expect, it } from "vitest";
import { CATALOG } from "./catalog";
import { allWidgets, buildRegistry, validateManifest } from "./registry";
import { groupWidgets, matches } from "./search";
import { CATEGORY_IDS, type WidgetManifest, type WidgetModule } from "./types";

const Dummy = () => null;

const manifest = (over: Partial<WidgetManifest> = {}): WidgetManifest => ({
  id: "demo",
  name: "Demo",
  category: "system",
  sizes: { small: { w: 1, h: 1 } },
  defaultSize: "small",
  ...over,
});

const mod = (m: WidgetManifest): { default: WidgetModule } => ({ default: { manifest: m, Widget: Dummy, Preview: Dummy } });

describe("validateManifest", () => {
  it("accepts a valid manifest", () => {
    expect(validateManifest(manifest())).toEqual([]);
  });

  it("rejects bad ids, categories, sizes and intervals", () => {
    expect(validateManifest(manifest({ id: "Bad Id" }))).toHaveLength(1);
    expect(validateManifest(manifest({ category: "nope" as never }))).toHaveLength(1);
    expect(validateManifest(manifest({ defaultSize: "large" }))).toHaveLength(1);
    expect(validateManifest(manifest({ sizes: { small: { w: 0, h: 1 } } }))).toHaveLength(1);
    expect(validateManifest(manifest({ refreshInterval: 10 }))).toHaveLength(1);
  });
});

describe("buildRegistry", () => {
  it("lets an implemented folder replace its catalog placeholder", () => {
    const { widgets, problems } = buildRegistry({ "./demo/index.ts": mod(manifest()) }, [manifest({ name: "Placeholder" })]);
    expect(problems).toEqual([]);
    expect(widgets.size).toBe(1);
    expect(widgets.get("demo")).toMatchObject({ implemented: true, manifest: { name: "Demo" } });
  });

  it("adds widgets that have no catalog entry", () => {
    const { widgets } = buildRegistry({ "./fresh/index.ts": mod(manifest({ id: "fresh" })) }, CATALOG);
    expect(widgets.size).toBe(CATALOG.length + 1);
  });

  it("skips invalid modules and reports why", () => {
    const { widgets, problems } = buildRegistry(
      {
        "./wrong/index.ts": mod(manifest({ id: "other" })),
        "./empty/index.ts": { default: {} as WidgetModule },
      },
      [],
    );
    expect(widgets.size).toBe(0);
    expect(problems.map((p) => p.id).sort()).toEqual(["empty", "wrong"]);
  });
});

describe("catalog + discovered widgets", () => {
  it("registers the full list with unique, valid manifests", () => {
    expect(CATALOG).toHaveLength(102);
    expect(new Set(CATALOG.map((m) => m.id)).size).toBe(CATALOG.length);
    for (const m of CATALOG) expect(validateManifest(m)).toEqual([]);
  });

  it("discovers the demo widgets as implemented, replacing their placeholders", () => {
    const live = allWidgets.filter((w) => w.implemented).map((w) => w.manifest.id).sort();
    expect(live).toEqual([
      "ai-limits",
      "apps",
      "audio-output",
      "battery",
      "battery-core",
      "battery-dots",
      "battery-gauge",
      "battery-ring",
      "bluetooth-devices",
      "brightness",
      "calendar",
      "claude-cost",
      "claude-usage",
      "clock-weather",
      "codex-usage",
      "commands",
      "cpu",
      "crypto",
      "datafast-chart",
      "day-progress",
      "day-timeline",
      "do-not-disturb",
      "dub",
      "github",
      "github-activity",
      "github-overview",
      "gmail",
      "instagram",
      "keyboard",
      "language",
      "leetcode-stats",
      "microphone",
      "month-progress",
      "network",
      "notes",
      "notifications",
      "now-playing",
      "now-playing-bar",
      "now-playing-compact",
      "now-playing-mini",
      "osu-best",
      "osu-profile",
      "osu-rank",
      "osu-recent",
      "ping",
      "plausible",
      "pomodoro",
      "posthog",
      "posthog-chart",
      "quick-toggles",
      "ram",
      "recycle-bin",
      "screen-time",
      "screenshot-capture",
      "search",
      "search-console",
      "show-desktop",
      "smart-home",
      "smart-stack",
      "stopwatch",
      "storage",
      "sunrise-sunset",
      "temperature",
      "theme-toggle",
      "tiktok",
      "timer",
      "today",
      "todos",
      "top-cpu",
      "top-ram",
      "tray",
      "wallpaper-gallery",
      "weather",
      "weather-details",
      "weather-hourly",
      "weather-status",
      "weather-today-forecast",
      "x-profile",
      "year-progress",
      "youtube",
    ]);
    // 102 catalog entries + AI Limits, the four osu! widgets, Widget Stack, Claude API Cost, Ping and Smart Home, which have no placeholder.
    // 102 catalog entries + AI Limits, the four osu! widgets, Widget Stack, Claude API Cost, Ping and Bluetooth Devices, which have no placeholder.
    expect(allWidgets).toHaveLength(113);
  });

  it("gives every implemented widget at least two sizes", () => {
    for (const w of allWidgets.filter((x) => x.implemented)) {
      expect(Object.keys(w.manifest.sizes).length).toBeGreaterThanOrEqual(2);
    }
  });

  it("uses every gallery category", () => {
    expect(new Set(allWidgets.map((w) => w.manifest.category))).toEqual(new Set(CATEGORY_IDS));
  });
});

describe("search", () => {
  const cpu = allWidgets.find((w) => w.manifest.id === "cpu")!;

  it("matches name, keywords and category, accent- and case-insensitive", () => {
    expect(matches(cpu, "CPU")).toBe(true);
    expect(matches(cpu, "processor")).toBe(true);
    expect(matches(cpu, "systém")).toBe(true);
    expect(matches(cpu, "weather")).toBe(false);
  });

  it("groups in sidebar order and puts implemented widgets first", () => {
    const groups = groupWidgets(allWidgets, "", "system");
    expect(groups).toHaveLength(1);
    expect(groups[0]!.widgets[0]!.implemented).toBe(true);
    expect(groupWidgets(allWidgets, "", "all").map((g) => g.category)).toEqual([...CATEGORY_IDS]);
    expect(groupWidgets(allWidgets, "zzzz", "all")).toEqual([]);
  });
});
