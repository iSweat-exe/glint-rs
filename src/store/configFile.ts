/**
 * Glint configuration files (`.glint`): the dock layout, its widgets and their
 * settings, the look and the preferences, in one versioned JSON document, to
 * share a setup or move it to another PC.
 *
 * Pure: no React, no Tauri, no storage. The widget registry comes in through
 * `WidgetLookup` so tests can use their own widgets.
 *
 * Never in a file:
 * - API keys and tokens. They live in the Windows Credential Manager
 *   (src-tauri/src/secrets.rs) and the layout never holds them; settings that
 *   look like one are dropped anyway, on export and again on import.
 * - Fields marked `local` (a private calendar link works like a password).
 * - What belongs to this PC: the Claude connection and its consent, and
 *   whether the welcome was seen (`MACHINE_SETTINGS`).
 */
import type { DataSourceId } from "../data/types";
import type { SettingField, WidgetManifest, WidgetSettings } from "../widgets/types";
import { sharedKey } from "../widgets/types";
import {
  APPS_WIDGET,
  DEFAULT_SETTINGS,
  LAYOUT_VERSION,
  migrateLayout,
  type DockItem,
  type DockSettings,
  type LayoutData,
  type WidgetItem,
} from "./layoutModel";

/** Marks the JSON as ours, so a random file is refused with a clear message. */
export const CONFIG_FORMAT = "glint-config";
/** Bump when the file's shape changes; older files stay importable. */
export const CONFIG_VERSION = 1;
/** A real dock is a few kilobytes: anything bigger is not a Glint file. Rust enforces the same cap. */
export const MAX_CONFIG_BYTES = 1024 * 1024;
export const CONFIG_EXTENSION = "glint";
/** Far more than fits on a screen; stops a crafted file from building a huge dock. */
const MAX_ITEMS = 300;
const MAX_FOLDER_APPS = 200;

/** Dock settings that describe this PC, not the setup: never exported, kept on import. */
export const MACHINE_SETTINGS = ["claudeLive", "claudeConsent", "onboarded"] as const satisfies readonly (keyof DockSettings)[];

/**
 * Setting names that only ever hold a credential. A second net under the
 * schema: a widget that one day saves a token in its settings by mistake
 * still doesn't leak it into a file someone shares.
 */
const SECRET_NAME = /token|secret|passw(or)?d|api[-_]?key|bearer|credential|cookie|session/i;
/** Values shaped like well-known credentials (GitHub, Stripe, OpenAI/Anthropic, Slack, JWT, "Bearer …"). */
const SECRET_VALUE = /^(gh[pousr]_|github_pat_|sk-|sk_(live|test)_|rk_(live|test)_|xox[abprs]-|eyJ[\w-]{10,}\.|bearer\s)/i;

export interface ConfigFile {
  format: typeof CONFIG_FORMAT;
  version: number;
  /** ISO date, shown in the import summary. */
  exportedAt: string;
  /** Glint version that wrote the file (informative). */
  app: string;
  /** Schema of `layout`, migrated forward on import (see layoutModel). */
  layoutVersion: number;
  layout: { items: DockItem[]; settings: Partial<DockSettings> };
}

/** What the config code needs from the widget registry. */
export interface WidgetLookup {
  manifest: (widgetId: string) => WidgetManifest | undefined;
  /** The widget exists and can be added (unknown ids come from newer or other builds). */
  available: (widgetId: string) => boolean;
  /** Credential Manager key a data source reads, if it needs one. */
  sourceSecret?: (source: DataSourceId) => string | undefined;
  /**
   * Every widget id the registry has. Private shared values (calendar links)
   * are found through it even when no widget in the dock or the file uses them.
   */
  allIds?: () => Iterable<string>;
}

// ---- secrets ------------------------------------------------------------------

const isPrivateField = (f: SettingField) => f.type === "secret" || ("local" in f && f.local === true);

export const looksSecret = (key: string, value: unknown) => SECRET_NAME.test(key) || (typeof value === "string" && SECRET_VALUE.test(value.trim()));

/** A widget's settings without its secret and local fields, nor anything that looks like a credential. */
export function stripWidgetSettings(settings: WidgetSettings | undefined, schema: readonly SettingField[] = []): WidgetSettings {
  const banned = new Set(schema.filter(isPrivateField).map((f) => f.key));
  const out: WidgetSettings = {};
  for (const [k, v] of Object.entries(settings ?? {})) {
    if (!banned.has(k) && !looksSecret(k, v)) out[k] = v;
  }
  return out;
}

/** Shared account names (`SettingField.shared`) that must stay on this PC: those of `widgetIds` and of every registered widget. */
export function localSharedNames(widgetIds: Iterable<string>, lookup: WidgetLookup): Set<string> {
  const out = new Set<string>();
  for (const id of new Set([...widgetIds, ...(lookup.allIds?.() ?? [])])) {
    for (const f of lookup.manifest(id)?.settingsSchema ?? []) {
      const name = sharedKey(f);
      if (name && isPrivateField(f)) out.add(name);
    }
  }
  return out;
}

function stripShared(shared: Record<string, unknown> | undefined, local: Set<string>): Record<string, unknown> | undefined {
  if (!shared) return undefined;
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(shared)) if (!local.has(k) && !looksSecret(k, v)) out[k] = v;
  return Object.keys(out).length ? out : undefined;
}

/** Dock settings as they go in a file: no machine settings, no private shared values. */
export function shareableSettings(settings: Partial<DockSettings>, local: Set<string>): Partial<DockSettings> {
  const out: Partial<DockSettings> = { ...settings };
  for (const k of MACHINE_SETTINGS) delete out[k];
  const shared = stripShared(settings.shared, local);
  if (shared) out.shared = shared;
  else delete out.shared;
  return out;
}

function stripItems(items: DockItem[], lookup: WidgetLookup): DockItem[] {
  return items.map((it) => (it.kind === "widget" ? { ...it, settings: stripWidgetSettings(it.settings, lookup.manifest(it.widgetId)?.settingsSchema) } : it));
}

/** The widget ids a dock uses. */
const widgetIdsOf = (items: DockItem[]) => items.filter((i): i is WidgetItem => i.kind === "widget").map((i) => i.widgetId);

// ---- export -------------------------------------------------------------------

export function buildConfig(data: Pick<LayoutData, "items" | "settings">, lookup: WidgetLookup, meta: { app: string; now?: Date }): ConfigFile {
  const local = localSharedNames(widgetIdsOf(data.items), lookup);
  return {
    format: CONFIG_FORMAT,
    version: CONFIG_VERSION,
    exportedAt: (meta.now ?? new Date()).toISOString(),
    app: meta.app,
    layoutVersion: LAYOUT_VERSION,
    layout: { items: stripItems(data.items, lookup), settings: shareableSettings(data.settings, local) },
  };
}

export const serializeConfig = (file: ConfigFile) => JSON.stringify(file, null, 2) + "\n";

/** A file name like "Glint setup 2026-11-21.glint". */
export const suggestedFileName = (now = new Date()) => `Glint setup ${now.toISOString().slice(0, 10)}.${CONFIG_EXTENSION}`;

// ---- import -------------------------------------------------------------------

export interface KeyRequest {
  /** Widget name, for the summary. */
  widget: string;
  /** Field label ("Personal access token", "iCal links"). */
  label: string;
  /** Credential Manager key (check it with `secrets.has`), or the shared setting for a local field. */
  secret?: string;
  shared?: string;
}

export interface ImportSummary {
  exportedAt?: string;
  app?: string;
  widgets: number;
  apps: number;
  folders: number;
  separators: number;
  /** Widgets this version of Glint doesn't have: left out. */
  unavailable: string[];
  /** Entries that weren't valid dock items: left out. */
  skipped: number;
  /** Keys and private links the imported widgets need, before checking what this PC already has. */
  keys: KeyRequest[];
  /** The dock shows Claude usage: live usage needs Connect on this PC. */
  usesClaude: boolean;
}

/** A validated file's dock, settings not yet merged with this PC's. */
export interface ImportedLayout {
  items: DockItem[];
  settings: Partial<DockSettings>;
}

export type ParseResult = { ok: true; layout: ImportedLayout; summary: ImportSummary } | { ok: false; error: string };

const fail = (error: string): ParseResult => ({ ok: false, error });
const isObject = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);

/** UTF-8 size of a string: what Rust reads from disk. */
export const byteLength = (text: string) => new TextEncoder().encode(text).length;

const ENUMS: Partial<Record<keyof DockSettings, readonly unknown[]>> = {
  theme: ["system", "light", "dark"],
  barSize: ["small", "normal", "full"],
  position: ["bottom", "top"],
  material: ["liquid", "solid"],
  dockStyle: ["black", "white", "clear"],
  accent: ["blue", "purple", "pink", "red", "orange", "yellow", "green", "graphite", "indigo", "teal"],
};
const BOOLEANS: (keyof DockSettings)[] = ["hideNativeTaskbar", "wiggle", "followScreen", "reserveSpace"];
const STRING_LISTS: (keyof DockSettings)[] = ["mediaSources", "worldClocks"];
const OBJECTS: (keyof DockSettings)[] = ["shared", "glass"];

/**
 * Keeps the settings a file may set, each with the right type; anything wrong
 * is dropped and falls back to its default. Unknown keys (from a newer Glint)
 * are kept: they're plain JSON and the app ignores what it doesn't read.
 */
export function sanitizeSettings(raw: unknown): Partial<DockSettings> {
  if (!isObject(raw)) return {};
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(raw)) {
    const key = k as keyof DockSettings;
    if ((MACHINE_SETTINGS as readonly string[]).includes(k)) continue;
    if (ENUMS[key]) {
      if (ENUMS[key].includes(v)) out[k] = v;
    } else if (BOOLEANS.includes(key)) {
      if (typeof v === "boolean") out[k] = v;
    } else if (STRING_LISTS.includes(key)) {
      if (Array.isArray(v) && v.every((x) => typeof x === "string")) out[k] = v;
    } else if (OBJECTS.includes(key)) {
      if (isObject(v)) out[k] = v;
    } else if (key === "glassFps") {
      if (typeof v === "number" && Number.isFinite(v)) out[k] = v;
    } else if (key === "magnification") {
      if (isObject(v) && typeof v.enabled === "boolean" && typeof v.size === "number" && Number.isFinite(v.size)) out[k] = { enabled: v.enabled, size: v.size };
    } else if (key === "weatherLocation") {
      if (v === null || (isObject(v) && typeof v.lat === "number" && typeof v.lon === "number" && typeof v.name === "string")) out[k] = v;
    } else {
      out[k] = v;
    }
  }
  return out as Partial<DockSettings>;
}

/** Credentials and private links the dock's widgets read. One entry per key, even when several widgets share it. */
export function keyRequests(items: DockItem[], lookup: WidgetLookup): KeyRequest[] {
  const out = new Map<string, KeyRequest>();
  for (const w of items) {
    if (w.kind !== "widget") continue;
    const man = lookup.manifest(w.widgetId);
    if (!man) continue;
    for (const f of man.settingsSchema ?? []) {
      if (f.type === "secret") out.set(`s:${f.secret}`, out.get(`s:${f.secret}`) ?? { widget: man.name, label: f.label, secret: f.secret });
      else if (isPrivateField(f)) {
        const shared = sharedKey(f);
        const id = shared ? `l:${shared}` : `l:${w.instanceId}:${f.key}`;
        out.set(id, out.get(id) ?? { widget: man.name, label: f.label, shared });
      }
    }
    for (const src of man.dataSources ?? []) {
      const secret = lookup.sourceSecret?.(src);
      if (secret && !out.has(`s:${secret}`)) out.set(`s:${secret}`, { widget: man.name, label: "API key", secret });
    }
  }
  return [...out.values()];
}

/**
 * Validates a file's text and turns it into a layout ready to apply: format,
 * version, size, schema (through the layout migrations), widgets this build
 * has, and secrets stripped once more. Never throws.
 */
export function parseConfig(text: string, lookup: WidgetLookup): ParseResult {
  if (byteLength(text) > MAX_CONFIG_BYTES) return fail("This file is larger than 1 MB, so it isn't a Glint configuration.");
  let raw: unknown;
  try {
    raw = JSON.parse(text.replace(/^﻿/, ""));
  } catch {
    return fail("This file isn't a Glint configuration (it isn't valid JSON).");
  }
  if (!isObject(raw) || raw.format !== CONFIG_FORMAT) return fail("This file isn't a Glint configuration.");
  const version = raw.version;
  if (typeof version !== "number" || !Number.isInteger(version) || version < 1) return fail("This configuration is damaged: its version is missing.");
  if (version > CONFIG_VERSION) return fail("This configuration comes from a newer version of Glint. Update Glint, then import it again.");
  const layoutVersion = raw.layoutVersion;
  if (typeof layoutVersion !== "number" || !Number.isInteger(layoutVersion) || layoutVersion < 1) return fail("This configuration is damaged: its layout version is missing.");
  if (layoutVersion > LAYOUT_VERSION) return fail("This configuration comes from a newer version of Glint. Update Glint, then import it again.");
  const layout = raw.layout;
  if (!isObject(layout) || !Array.isArray(layout.items)) return fail("This configuration is damaged: its dock layout is missing.");
  if (layout.items.length > MAX_ITEMS) return fail(`This configuration has more than ${MAX_ITEMS} dock items.`);
  if (layout.items.some((i) => isObject(i) && Array.isArray(i.apps) && i.apps.length > MAX_FOLDER_APPS)) return fail(`A folder in this configuration has more than ${MAX_FOLDER_APPS} apps.`);

  // The layout migrations validate every item and bring old files up to date.
  const migrated = migrateLayout({ items: layout.items, seeded: true, settings: {} }, layoutVersion);
  const unavailable = new Set<string>();
  const items = migrated.items.flatMap((it): DockItem[] => {
    if (it.kind !== "widget") return [it];
    if (!lookup.available(it.widgetId)) return unavailable.add(it.widgetId), [];
    const man = lookup.manifest(it.widgetId);
    const size = man && !(it.size in man.sizes) ? man.defaultSize : it.size;
    return [{ ...it, size, settings: stripWidgetSettings(isObject(it.settings) ? it.settings : {}, man?.settingsSchema) }];
  });
  const local = localSharedNames(widgetIdsOf(items), lookup);
  const settings = shareableSettings(sanitizeSettings(layout.settings), local);

  const count = (k: DockItem["kind"]) => items.filter((i) => i.kind === k).length;
  return {
    ok: true,
    layout: { items, settings },
    summary: {
      exportedAt: typeof raw.exportedAt === "string" ? raw.exportedAt : undefined,
      app: typeof raw.app === "string" ? raw.app : undefined,
      widgets: items.filter((i) => i.kind === "widget" && i.widgetId !== APPS_WIDGET).length,
      apps: count("app") + items.reduce((n, i) => n + (i.kind === "folder" ? i.apps.length : 0), 0),
      folders: count("folder"),
      separators: count("separator"),
      unavailable: [...unavailable],
      skipped: Math.max(0, layout.items.length - migrated.items.length),
      keys: keyRequests(items, lookup),
      usesClaude: items.some((i) => i.kind === "widget" && (lookup.manifest(i.widgetId)?.dataSources ?? []).includes("ai-usage")),
    },
  };
}

/**
 * The layout after importing: the file's dock and settings, with what belongs
 * to this PC kept (Claude connection, welcome seen, private shared values like
 * calendar links). First-run seeding is marked done so it doesn't add apps.
 */
export function applyImported(current: Pick<LayoutData, "settings">, imported: ImportedLayout, lookup: WidgetLookup): LayoutData {
  const machine: Partial<DockSettings> = {};
  for (const k of MACHINE_SETTINGS) if (current.settings[k] !== undefined) Object.assign(machine, { [k]: current.settings[k] });
  const local = localSharedNames(widgetIdsOf(imported.items), lookup);
  const keptShared = Object.fromEntries(Object.entries(current.settings.shared ?? {}).filter(([k]) => local.has(k)));
  const shared = { ...imported.settings.shared, ...keptShared };
  const settings: DockSettings = { ...DEFAULT_SETTINGS, ...imported.settings, ...machine };
  if (Object.keys(shared).length) settings.shared = shared;
  else delete settings.shared;
  return { items: imported.items, seeded: true, settings };
}

/** The keys still missing on this PC: `has` checks the Credential Manager. */
export async function missingKeys(keys: KeyRequest[], settings: Pick<DockSettings, "shared">, has: (secret: string) => Promise<boolean>): Promise<KeyRequest[]> {
  const checks = await Promise.all(
    keys.map(async (k) => {
      if (k.secret) return (await has(k.secret).catch(() => false)) ? null : k;
      const v = k.shared ? settings.shared?.[k.shared] : undefined;
      return typeof v === "string" && v.trim() ? null : k;
    }),
  );
  return checks.filter((k): k is KeyRequest => k !== null);
}

// ---- backup -------------------------------------------------------------------

/** The configuration an import replaced, kept so it can be put back. */
export interface ConfigBackup {
  savedAt: string;
  layout: LayoutData;
}

export function parseBackup(raw: string | null): ConfigBackup | null {
  if (!raw) return null;
  try {
    const v = JSON.parse(raw) as unknown;
    if (!isObject(v) || typeof v.savedAt !== "string" || !isObject(v.layout)) return null;
    return { savedAt: v.savedAt, layout: migrateLayout(v.layout, LAYOUT_VERSION) };
  } catch {
    return null;
  }
}
