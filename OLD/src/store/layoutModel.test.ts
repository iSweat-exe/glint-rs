import { describe, expect, it } from "vitest";
import { ensureAppsMarker,
  addItem,
  defaultLayout,
  LAYOUT_VERSION,
  makeApp,
  makeFolder,
  makeSeparator,
  moveIntoFolder,
  takeFromFolder,
  type FolderItem,
  makeWidget,
  migrateLayout,
  moveById,
  moveItem,
  removeItem,
  seedApps,
  updateWidget,
  type DockItem,
} from "./layoutModel";

const ids = (items: DockItem[]) => items.map((i) => i.instanceId);

function sample(): DockItem[] {
  return [
    { kind: "widget", instanceId: "a", widgetId: "cpu", size: "small", settings: {} },
    { kind: "app", instanceId: "b", app: { name: "Explorer", path: "C:\\Windows\\explorer.exe" } },
    { kind: "widget", instanceId: "c", widgetId: "ram", size: "small", settings: {} },
  ];
}

describe("layout operations", () => {
  it("adds at the end by default and at a clamped index otherwise", () => {
    const w = makeWidget("battery", "small");
    expect(ids(addItem(sample(), w)).at(-1)).toBe(w.instanceId);
    expect(ids(addItem(sample(), w, 1))).toEqual(["a", w.instanceId, "b", "c"]);
    expect(ids(addItem(sample(), w, 99)).at(-1)).toBe(w.instanceId);
    expect(ids(addItem(sample(), w, -4))[0]).toBe(w.instanceId);
  });

  it("does not mutate the input", () => {
    const items = sample();
    addItem(items, makeWidget("cpu", "small"));
    removeItem(items, "a");
    moveItem(items, 0, 2);
    expect(ids(items)).toEqual(["a", "b", "c"]);
  });

  it("removes by instance id and ignores unknown ids", () => {
    expect(ids(removeItem(sample(), "b"))).toEqual(["a", "c"]);
    expect(ids(removeItem(sample(), "zzz"))).toEqual(["a", "b", "c"]);
  });

  it("reorders forward, backward and by id", () => {
    expect(ids(moveItem(sample(), 0, 2))).toEqual(["b", "c", "a"]);
    expect(ids(moveItem(sample(), 2, 0))).toEqual(["c", "a", "b"]);
    expect(ids(moveById(sample(), "c", "a"))).toEqual(["c", "a", "b"]);
    expect(ids(moveItem(sample(), 5, 0))).toEqual(["a", "b", "c"]);
  });

  it("keeps several instances of the same widget apart", () => {
    const one = makeWidget("cpu", "small");
    const two = makeWidget("cpu", "medium");
    const items = updateWidget(addItem(addItem([], one), two), two.instanceId, { size: "small" });
    expect(one.instanceId).not.toBe(two.instanceId);
    expect(items.map((i) => (i.kind === "widget" ? i.size : null))).toEqual(["small", "small"]);
  });

  it("updates widgets only, never apps", () => {
    const items = updateWidget(sample(), "b", { size: "large" });
    expect(items[1]).toEqual(sample()[1]);
  });

  it("seeds first-run apps once, after the first widget, without duplicates", () => {
    const base = { ...defaultLayout(), items: sample() };
    const seeded = seedApps(base, [
      { name: "Explorer", path: "c:\\windows\\EXPLORER.exe" },
      { name: "Code", path: "C:\\Code.exe" },
    ]);
    expect(seeded.seeded).toBe(true);
    // The Apps block is added where the first app is, so the pins show.
    expect(seeded.items.map((i) => (i.kind === "app" ? i.app.name : i.kind === "widget" && i.widgetId === "apps" ? "[apps]" : i.instanceId))).toEqual(["a", "[apps]", "Code", "Explorer", "c"]);
    expect(seedApps(seeded, [{ name: "X", path: "x.exe" }])).toBe(seeded);
  });
});

describe("schema migration", () => {
  it("migrates v1 to the current schema", () => {
    const v1 = {
      items: [
        { type: "widget", id: "w1", widget: "cpu", size: 2 },
        { type: "app", id: "a1", path: "C:\\app.exe", name: "App" },
        { type: "mystery", id: "zz" },
      ],
    };
    const out = migrateLayout(v1, 1);
    expect(out.items).toEqual([
      { kind: "widget", instanceId: "w1", widgetId: "cpu", size: "medium", settings: {} },
      expect.objectContaining({ kind: "widget", widgetId: "apps" }),
      { kind: "app", instanceId: "a1", app: { path: "C:\\app.exe", name: "App" } },
    ]);
    expect(out.seeded).toBe(true);
    expect(out.settings.theme).toBe("system");
  });

  it("keeps a valid current-version layout as is", () => {
    const data = { items: sample(), seeded: true, settings: { theme: "dark", hideNativeTaskbar: true, wiggle: false, followScreen: false, weatherLocation: { name: "Lyon", lat: 45.76, lon: 4.84 }, barSize: "full", position: "top", material: "solid" } };
    expect(migrateLayout(data, LAYOUT_VERSION)).toEqual(data);
  });

  it("drops malformed and duplicated items", () => {
    const out = migrateLayout(
      { items: [...sample(), sample()[0], { kind: "widget", instanceId: "x" }, null, 42], seeded: true },
      LAYOUT_VERSION,
    );
    expect(ids(out.items)).toEqual(["a", "b", "c"]);
  });

  it("falls back to defaults for corrupt or future data", () => {
    expect(migrateLayout(null, 1).items.length).toBeGreaterThan(0);
    expect(migrateLayout("garbage", 2).seeded).toBe(false);
    expect(migrateLayout({ items: [] }, LAYOUT_VERSION + 1)).toEqual(expect.objectContaining({ seeded: false }));
  });

  it("fills in settings added later", () => {
    const out = migrateLayout({ items: [], seeded: true, settings: { theme: "light" } }, LAYOUT_VERSION);
    expect(out.settings).toEqual({ theme: "light", hideNativeTaskbar: true, wiggle: true, followScreen: true, weatherLocation: null, barSize: "normal", position: "bottom", material: "solid" });
  });

  it("v2 -> v3 turns on taskbar replacement, keeping other settings", () => {
    const v2 = { items: sample(), seeded: true, settings: { theme: "dark", hideNativeTaskbar: false, wiggle: false } };
    expect(migrateLayout(v2, 2).settings).toEqual({ theme: "dark", hideNativeTaskbar: true, wiggle: false, followScreen: true, weatherLocation: null, barSize: "normal", position: "bottom", material: "solid", dockStyle: "black" });
    expect(ids(migrateLayout(v2, 2).items).filter((id) => !id.startsWith("apps-"))).toEqual(["a", "b", "c"]);
  });

  it("v3 -> v4 groups the apps in an Apps block placed where the first app was", () => {
    const out = migrateLayout({ items: sample(), seeded: true, settings: {} }, 3).items;
    expect(out.map((i) => (i.kind === "widget" ? i.widgetId : i.kind))).toEqual(["cpu", "apps", "app", "ram"]);
    // Already there: not added twice.
    expect(ensureAppsMarker(out)).toBe(out);
  });

  it("v4 -> v5 keeps only the Dark and White styles", () => {
    const style = (settings: Record<string, unknown>) => migrateLayout({ items: [], seeded: true, settings }, 4).settings.dockStyle;
    expect(style({ dockStyle: "white" })).toBe("white");
    expect(style({ dockStyle: "midnight" })).toBe("black");
    expect(style({ dockStyle: "liquid", theme: "dark" })).toBe("black");
    expect(style({ dockStyle: "ios", theme: "light" })).toBe("white");
  });

  it("never stores secrets: the persisted shape has only items, seeded, settings", () => {
    const keys = Object.keys(migrateLayout({ items: [], seeded: true, token: "sk_live_x" }, LAYOUT_VERSION));
    expect(keys.sort()).toEqual(["items", "seeded", "settings"]);
  });

  it("starts with a usable default layout", () => {
    const d = defaultLayout();
    expect(d.items.every((i) => i.kind === "widget")).toBe(true);
    expect(new Set(ids(d.items)).size).toBe(d.items.length);
    expect(makeApp({ name: "n", path: "p" }).kind).toBe("app");
  });
});

describe("folders and separators", () => {
  it("moves an app into a folder and back out after it", () => {
    const app = makeApp({ name: "Code", path: "C:\\code.exe" });
    const folder = makeFolder("Dev");
    const sep = makeSeparator();
    let items: DockItem[] = [app, sep, folder];
    items = moveIntoFolder(items, app.instanceId, folder.instanceId);
    expect(items.map((i) => i.kind)).toEqual(["separator", "folder"]);
    expect((items[1] as FolderItem).apps.map((a) => a.name)).toEqual(["Code"]);
    items = takeFromFolder(items, folder.instanceId, 0);
    expect(items.map((i) => i.kind)).toEqual(["separator", "folder", "app"]);
    expect((items[1] as FolderItem).apps).toEqual([]);
  });

  it("keeps folders and separators through migration", () => {
    const data = { items: [makeSeparator(), makeFolder("X", [{ name: "a", path: "a.exe" }])], seeded: true, settings: {} };
    expect(migrateLayout(data, LAYOUT_VERSION).items.map((i) => i.kind)).toEqual(["separator", "folder"]);
  });
});

describe("insert separator at the cursor", async () => {
  const { insertIndexAt } = await import("./layoutModel");
  it("goes before the first item right of the cursor", () => {
    expect(insertIndexAt(150, [100, 200, 300])).toBe(1);
    expect(insertIndexAt(50, [100, 200, 300])).toBe(0);
    expect(insertIndexAt(350, [100, 200, 300])).toBe(3);
  });
  it("keeps layout indices when some items draw nothing", () => {
    expect(insertIndexAt(150, [undefined, 100, undefined, 200])).toBe(3);
    expect(insertIndexAt(250, [100, 200, undefined])).toBe(2);
  });
});
