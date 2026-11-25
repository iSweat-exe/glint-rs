import { describe, expect, it } from "vitest";
import { applyPreset, DOCK_PRESETS, makeApp, makeFolder, makeSeparator, makeWidget, matchingPreset, type DockItem } from "./layoutModel";

const preset = (id: string) => DOCK_PRESETS.find((p) => p.id === id)!;

function sample(): DockItem[] {
  const gh = makeWidget("github-activity", "xlarge", { settings: { user: "octocat" } });
  return [
    makeWidget("day-progress", "medium"),
    makeApp({ name: "A", path: "a.exe" }),
    makeSeparator(),
    makeFolder("Tools", [{ name: "B", path: "b.exe" }]),
    makeApp({ name: "C", path: "c.exe" }),
    gh,
  ];
}

describe("applyPreset", () => {
  it("keeps apps and folders in order and rebuilds the widgets around them", () => {
    const out = applyPreset(sample(), preset("developer"));
    expect(out.map((i) => (i.kind === "widget" ? i.widgetId : i.kind))).toEqual([
      "github-activity",
      "apps",
      "app",
      "folder",
      "app",
      "separator",
      "ai-limits",
      "cpu",
      "ram",
    ]);
  });

  it("reuses a widget the dock already has, with its settings, at the preset's size", () => {
    const items = sample();
    const before = items.find((i) => i.kind === "widget" && i.widgetId === "github-activity")!;
    const gh = applyPreset(items, preset("developer"))[0]!;
    expect(gh.instanceId).toBe(before.instanceId);
    expect(gh.kind === "widget" && gh.settings).toEqual({ user: "octocat" });
    expect(gh.kind === "widget" && gh.size).toBe("large");
  });

  it("Classic leaves only the Apps block, with no dangling separator", () => {
    const out = applyPreset(sample(), preset("classic"));
    expect(out.every((i) => i.kind === "app" || i.kind === "folder" || (i.kind === "widget" && i.widgetId === "apps"))).toBe(true);
    expect(out).toHaveLength(4);
  });

  it("skips widgets that are not available, and adds no separator without apps", () => {
    const out = applyPreset([], preset("monitor"), (id) => id !== "temperature");
    expect(out.map((i) => (i.kind === "widget" ? i.widgetId : i.kind))).toEqual(["cpu", "ram", "network", "storage"]);
  });

  it("every preset uses unique ids and a name", () => {
    expect(new Set(DOCK_PRESETS.map((p) => p.id)).size).toBe(DOCK_PRESETS.length);
    for (const p of DOCK_PRESETS) expect(p.name.length).toBeGreaterThan(0);
  });
});

describe("matchingPreset", () => {
  it("recognises a dock built from a preset", () => {
    expect(matchingPreset(applyPreset(sample(), preset("focus")))).toBe("focus");
    expect(matchingPreset(sample())).toBeNull();
  });
});
