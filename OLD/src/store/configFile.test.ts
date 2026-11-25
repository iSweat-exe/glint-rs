import { describe, expect, it } from "vitest";
import { allWidgets, getWidget } from "../widgets/registry";
import type { WidgetManifest } from "../widgets/types";
import {
  applyImported,
  buildConfig,
  CONFIG_FORMAT,
  CONFIG_VERSION,
  keyRequests,
  MAX_CONFIG_BYTES,
  missingKeys,
  parseBackup,
  parseConfig,
  serializeConfig,
  stripWidgetSettings,
  type WidgetLookup,
} from "./configFile";
import { APPS_WIDGET, DEFAULT_SETTINGS, defaultLayout, LAYOUT_VERSION, type DockItem, type DockSettings, type LayoutData } from "./layoutModel";

const man = (m: Partial<WidgetManifest> & { id: string }): WidgetManifest => ({
  name: m.id,
  category: "system",
  sizes: { small: { w: 1, h: 1 }, large: { w: 4, h: 1 } },
  defaultSize: "small",
  ...m,
});

const MANIFESTS: Record<string, WidgetManifest> = {
  [APPS_WIDGET]: man({ id: APPS_WIDGET, name: "Apps", sizes: { large: { w: 4, h: 1 } }, defaultSize: "large" }),
  clock: man({ id: "clock", name: "Clock", settingsSchema: [{ type: "boolean", key: "seconds", label: "Seconds", default: false }] }),
  github: man({
    id: "github",
    name: "GitHub",
    settingsSchema: [
      { type: "string", key: "user", shared: "github.user", label: "User", default: "" },
      { type: "secret", key: "token", label: "Personal access token", default: "", secret: "github.token" },
    ],
  }),
  calendar: man({
    id: "calendar",
    name: "Calendar",
    settingsSchema: [{ type: "string", key: "urls", shared: "calendar.urls", local: true, label: "iCal links", default: "" }],
  }),
  claude: man({ id: "claude", name: "Claude Usage", dataSources: ["ai-usage"] }),
  stripe: man({ id: "stripe", name: "Stripe", dataSources: ["stripe"] }),
};

const lookup: WidgetLookup = {
  manifest: (id) => MANIFESTS[id],
  available: (id) => id in MANIFESTS,
  sourceSecret: (src) => (src === "stripe" ? "stripe.key" : undefined),
  allIds: () => Object.keys(MANIFESTS),
};

const app = (name: string): DockItem => ({ kind: "app", instanceId: `app-${name}`, app: { name, path: `C:\\Apps\\${name}.exe` } });

/** A dock with something of everything, including things that must never be exported. */
function sampleLayout(): LayoutData {
  return {
    seeded: true,
    items: [
      { kind: "widget", instanceId: "w-clock", widgetId: "clock", size: "small", settings: { seconds: true } },
      { kind: "widget", instanceId: "w-apps", widgetId: APPS_WIDGET, size: "large", settings: {} },
      app("Code"),
      { kind: "folder", instanceId: "f-1", name: "Games", apps: [{ name: "osu!", path: "C:\\Games\\osu!.exe" }] },
      { kind: "separator", instanceId: "sep-1" },
      // A token saved in the layout by mistake, under the secret field, a suspicious name and a known shape.
      { kind: "widget", instanceId: "w-gh", widgetId: "github", size: "large", settings: { user: "octocat", token: "hunter2", apiKey: "abc", note: "ghp_0123456789abcdef" } },
      { kind: "widget", instanceId: "w-cal", widgetId: "calendar", size: "large", settings: { urls: "https://calendar.example/private-abc/basic.ics" } },
      { kind: "widget", instanceId: "w-claude", widgetId: "claude", size: "small", settings: {} },
    ],
    settings: {
      ...DEFAULT_SETTINGS,
      theme: "dark",
      dockStyle: "clear",
      accent: "green",
      barSize: "small",
      position: "top",
      magnification: { enabled: true, size: 1.6 },
      glass: { frost: 2, tint: 0.4 },
      weatherLocation: { name: "Lyon", lat: 45.76, lon: 4.84 },
      worldClocks: ["Asia/Tokyo"],
      claudeLive: true,
      claudeConsent: 1,
      onboarded: true,
      shared: { "github.user": "octocat", "calendar.urls": "https://calendar.example/private-abc/basic.ics", "x.token": "secret-shared" },
    },
  };
}

const exportText = (data = sampleLayout()) => serializeConfig(buildConfig(data, lookup, { app: "1.2.3", now: new Date("2026-11-21T10:00:00Z") }));

const fileWith = (over: Record<string, unknown>) =>
  JSON.stringify({ format: CONFIG_FORMAT, version: CONFIG_VERSION, exportedAt: "2026-11-21T10:00:00Z", app: "1.2.3", layoutVersion: LAYOUT_VERSION, layout: { items: [], settings: {} }, ...over });

describe("export", () => {
  it("writes a versioned, tagged document", () => {
    const file = JSON.parse(exportText()) as Record<string, unknown>;
    expect(file).toMatchObject({ format: CONFIG_FORMAT, version: CONFIG_VERSION, app: "1.2.3", layoutVersion: LAYOUT_VERSION, exportedAt: "2026-11-21T10:00:00.000Z" });
  });

  it("never contains keys, tokens, private links or this PC's connections", () => {
    const text = exportText();
    for (const leak of ["hunter2", "apiKey", "ghp_0123456789abcdef", "private-abc", "secret-shared", "x.token", "claudeLive", "claudeConsent", "onboarded"]) {
      expect(text).not.toContain(leak);
    }
    const file = JSON.parse(text) as { layout: { items: DockItem[]; settings: DockSettings } };
    const gh = file.layout.items.find((i) => i.instanceId === "w-gh");
    expect(gh?.kind === "widget" && gh.settings).toEqual({ user: "octocat" });
    expect(file.layout.settings.shared).toEqual({ "github.user": "octocat" });
  });

  it("keeps the layout, the widgets' settings, the look and the preferences", () => {
    const file = JSON.parse(exportText()) as { layout: { items: DockItem[]; settings: DockSettings } };
    expect(file.layout.items.map((i) => i.instanceId)).toEqual(sampleLayout().items.map((i) => i.instanceId));
    expect(file.layout.settings).toMatchObject({ theme: "dark", dockStyle: "clear", accent: "green", barSize: "small", position: "top", glass: { frost: 2, tint: 0.4 } });
  });

  it("strips every secret field the real widgets declare, and the calendar links", () => {
    for (const w of allWidgets) {
      for (const f of w.manifest.settingsSchema ?? []) {
        if (f.type !== "secret" && !("local" in f && f.local)) continue;
        expect(stripWidgetSettings({ [f.key]: "value" }, w.manifest.settingsSchema), `${w.manifest.id}.${f.key}`).toEqual({});
      }
    }
    const cal = getWidget("calendar")?.manifest.settingsSchema?.find((f) => f.key === "urls");
    expect(cal && "local" in cal && cal.local).toBe(true);
  });
});

describe("import", () => {
  it("restores the same dock on a fresh configuration", () => {
    const before = sampleLayout();
    const parsed = parseConfig(exportText(before), lookup);
    if (!parsed.ok) throw new Error(parsed.error);
    const after = applyImported(defaultLayout(), parsed.layout, lookup);

    const strippedGh = { ...before.items[5]!, settings: { user: "octocat" } };
    const strippedCal = { ...before.items[6]!, settings: {} };
    expect(after.items).toEqual([...before.items.slice(0, 5), strippedGh, strippedCal, before.items[7]]);
    expect(after.seeded).toBe(true);
    const { claudeLive, claudeConsent, onboarded, shared, ...look } = before.settings;
    void claudeLive, void claudeConsent, void onboarded, void shared;
    expect(after.settings).toEqual({ ...look, shared: { "github.user": "octocat" } });
  });

  it("summarizes what will change and which keys to enter again", async () => {
    const parsed = parseConfig(exportText(), lookup);
    if (!parsed.ok) throw new Error(parsed.error);
    expect(parsed.summary).toMatchObject({ widgets: 4, apps: 2, folders: 1, separators: 1, unavailable: [], skipped: 0, usesClaude: true, app: "1.2.3" });
    expect(parsed.summary.keys).toEqual([
      { widget: "GitHub", label: "Personal access token", secret: "github.token" },
      { widget: "Calendar", label: "iCal links", shared: "calendar.urls" },
    ]);
    const missing = await missingKeys(parsed.summary.keys, { shared: {} }, async (k) => k === "github.token");
    expect(missing.map((k) => k.widget)).toEqual(["Calendar"]);
  });

  it("keeps this PC's Claude connection and private links", () => {
    const parsed = parseConfig(exportText(), lookup);
    if (!parsed.ok) throw new Error(parsed.error);
    const here = { ...DEFAULT_SETTINGS, claudeLive: false, claudeConsent: 1, onboarded: true, shared: { "calendar.urls": "https://mine/basic.ics", "github.user": "someone" } };
    const after = applyImported({ settings: here }, parsed.layout, lookup);
    expect(after.settings).toMatchObject({ claudeLive: false, claudeConsent: 1, onboarded: true });
    expect(after.settings.shared).toEqual({ "github.user": "octocat", "calendar.urls": "https://mine/basic.ics" });
  });

  it("strips secrets from a hand-made file too", () => {
    const text = fileWith({
      layout: {
        items: [{ kind: "widget", instanceId: "g", widgetId: "github", size: "large", settings: { token: "t0k3n", user: "me", password: "pw" } }],
        settings: { claudeLive: true, claudeConsent: 99, shared: { "calendar.urls": "https://x/private", "github.user": "me" } },
      },
    });
    const parsed = parseConfig(text, lookup);
    if (!parsed.ok) throw new Error(parsed.error);
    expect(parsed.layout.items[0]).toMatchObject({ settings: { user: "me" } });
    expect(JSON.stringify(parsed.layout)).not.toMatch(/t0k3n|pw|private|claude/);
  });

  it("accepts a byte order mark", () => {
    expect(parseConfig("\uFEFF" + exportText(), lookup).ok).toBe(true);
  });
});

describe("validation", () => {
  const error = (text: string) => {
    const r = parseConfig(text, lookup);
    return r.ok ? null : r.error;
  };

  it("refuses files that aren't Glint configurations", () => {
    expect(error("not json")).toMatch(/valid JSON/);
    expect(error("[]")).toMatch(/isn't a Glint configuration/);
    expect(error(JSON.stringify({ format: "something-else", version: 1 }))).toMatch(/isn't a Glint configuration/);
    expect(error(fileWith({ version: "1" }))).toMatch(/version is missing/);
    expect(error(fileWith({ layoutVersion: undefined }))).toMatch(/layout version/);
    expect(error(fileWith({ layout: { settings: {} } }))).toMatch(/layout is missing/);
  });

  it("refuses files from a newer Glint", () => {
    expect(error(fileWith({ version: CONFIG_VERSION + 1 }))).toMatch(/newer version/);
    expect(error(fileWith({ layoutVersion: LAYOUT_VERSION + 1 }))).toMatch(/newer version/);
  });

  it("refuses files over the size limit", () => {
    const big = fileWith({ padding: "x".repeat(MAX_CONFIG_BYTES) });
    expect(error(big)).toMatch(/larger than 1 MB/);
  });

  it("refuses absurdly large docks", () => {
    const items = Array.from({ length: 301 }, (_, i) => ({ kind: "separator", instanceId: `s${i}` }));
    expect(error(fileWith({ layout: { items, settings: {} } }))).toMatch(/more than 300/);
    const apps = Array.from({ length: 201 }, (_, i) => ({ name: `a${i}`, path: `C:\\a${i}.exe` }));
    expect(error(fileWith({ layout: { items: [{ kind: "folder", instanceId: "f", name: "F", apps }], settings: {} } }))).toMatch(/more than 200/);
  });

  it("leaves out damaged items and widgets this version doesn't have", () => {
    const parsed = parseConfig(
      fileWith({
        layout: {
          items: [
            { kind: "widget", instanceId: "a", widgetId: "clock", size: "xlarge", settings: {} },
            { kind: "widget", instanceId: "b", widgetId: "from-the-future", size: "small", settings: {} },
            { kind: "app", instanceId: "c" },
            { nonsense: true },
            { kind: "separator", instanceId: "d" },
          ],
          settings: {},
        },
      }),
      lookup,
    );
    if (!parsed.ok) throw new Error(parsed.error);
    expect(parsed.layout.items.map((i) => i.instanceId)).toEqual(["a", "d"]);
    // A size the widget doesn't offer falls back to its default.
    expect(parsed.layout.items[0]).toMatchObject({ size: "small" });
    expect(parsed.summary.unavailable).toEqual(["from-the-future"]);
    expect(parsed.summary.skipped).toBe(2);
  });

  it("drops settings of the wrong type and keeps the rest", () => {
    const parsed = parseConfig(
      fileWith({
        layout: {
          items: [],
          settings: { theme: "neon", position: "top", wiggle: "yes", followScreen: false, worldClocks: ["Europe/Paris", 3], magnification: { enabled: true, size: "big" }, glassFps: 60, future: { a: 1 } },
        },
      }),
      lookup,
    );
    if (!parsed.ok) throw new Error(parsed.error);
    expect(parsed.layout.settings).toEqual({ position: "top", followScreen: false, glassFps: 60, future: { a: 1 } });
  });
});

describe("keys and backup", () => {
  it("asks once for a key several widgets share, including data-source keys", () => {
    const items: DockItem[] = [
      { kind: "widget", instanceId: "1", widgetId: "github", size: "large", settings: {} },
      { kind: "widget", instanceId: "2", widgetId: "github", size: "large", settings: {} },
      { kind: "widget", instanceId: "3", widgetId: "stripe", size: "small", settings: {} },
    ];
    expect(keyRequests(items, lookup).map((k) => k.secret)).toEqual(["github.token", "stripe.key"]);
  });

  it("reads back a saved backup and ignores a damaged one", () => {
    const layout = sampleLayout();
    const backup = parseBackup(JSON.stringify({ savedAt: "2026-11-21T10:00:00Z", layout }));
    expect(backup?.layout.items).toEqual(layout.items);
    expect(backup?.layout.settings.claudeLive).toBe(true);
    expect(parseBackup("{")).toBeNull();
    expect(parseBackup(null)).toBeNull();
    expect(parseBackup(JSON.stringify({ layout }))).toBeNull();
  });
});
