import type { ComponentType } from "react";
import type { DataSourceId } from "../data/types";

export const CATEGORY_IDS = [
  "clocks",
  "productivity",
  "system",
  "apps-files",
  "media-audio",
  "ai",
  "analytics",
  "social",
  "stocks",
  "finance",
  "weather",
  "online-mail",
] as const;

export type CategoryId = (typeof CATEGORY_IDS)[number];

export type SizeKey = "small" | "medium" | "large" | "xlarge";

/** Dimensions in dock grid units (height is 1 in the bar today). */
export interface GridSize {
  w: number;
  h: number;
}

/**
 * `shared`: the field describes an account, not this one widget (an osu! user,
 * a GitHub user, a Plausible site). Its value is kept once under that name in
 * the dock settings, so every widget of the service shows the same account
 * and a new one starts already set up.
 */
interface Shareable {
  shared?: string;
  /**
   * The value works like a password (a private calendar link): it stays on
   * this PC and is left out of exported configurations (store/configFile.ts).
   */
  local?: boolean;
}

export type SettingField =
  | { type: "boolean"; key: string; label: string; default: boolean }
  | { type: "number"; key: string; label: string; default: number; min?: number; max?: number; step?: number }
  | ({ type: "string"; key: string; label: string; default: string; placeholder?: string } & Shareable)
  /** Several lines of text (a note, a list with one item per line). */
  | ({ type: "text"; key: string; label: string; default: string; placeholder?: string; rows?: number } & Shareable)
  /**
   * An API key or token, kept in the Windows Credential Manager under
   * `secret` (shared by every widget that names it), never in the layout.
   * `link` points to the service's own page where the key is created.
   */
  | { type: "secret"; key: string; label: string; default: ""; secret: string; placeholder?: string; help?: string; link?: { label: string; url: string } }
  | ({ type: "select"; key: string; label: string; default: string; options: { value: string; label: string }[] } & Shareable)
  /** An ordered list of widget ids (the pages of a widget stack). */
  | { type: "widgets"; key: string; label: string; default: string[] };

export interface WidgetVariant {
  id: string;
  name: string;
}

export interface WidgetManifest {
  /** Unique, kebab-case; equals the folder name for implemented widgets. */
  id: string;
  name: string;
  category: CategoryId;
  /** Short glyph used by placeholders and search results. */
  icon?: string;
  description?: string;
  keywords?: string[];
  sizes: Partial<Record<SizeKey, GridSize>>;
  defaultSize: SizeKey;
  variants?: WidgetVariant[];
  settingsSchema?: SettingField[];
  /** Providers this widget reads, through `useWidgetData`. */
  dataSources?: DataSourceId[];
  /** Desired refresh interval in ms for its data sources. */
  refreshInterval?: number;
  /** Clicking the widget in the dock opens this panel above it. */
  panel?: PanelKind;
}

/** Detail panels a widget can open above the dock when clicked. */
export const PANEL_KINDS = ["calendar", "screen-time", "media", "clock", "weather", "system", "osu", "ai", "wallpaper", "audio", "clipboard", "home", "posthog"] as const;
export type PanelKind = (typeof PANEL_KINDS)[number];

export type WidgetSettings = Record<string, unknown>;

export interface WidgetProps {
  instanceId: string;
  size: SizeKey;
  variant?: string;
  settings: WidgetSettings;
}

/** What a widget folder's `index.ts` default-exports. */
export interface WidgetModule {
  manifest: WidgetManifest;
  Widget: ComponentType<WidgetProps>;
  /** Static rendering with sample data, used by the gallery (no polling). */
  Preview: ComponentType<WidgetProps>;
}

export interface RegisteredWidget {
  manifest: WidgetManifest;
  implemented: boolean;
  Widget?: ComponentType<WidgetProps>;
  Preview?: ComponentType<WidgetProps>;
}

/** Identity helper giving type inference in widget folders. */
export function defineWidget(mod: WidgetModule): WidgetModule {
  return mod;
}

/** The shared name of a field, if it has one. */
export const sharedKey = (f: SettingField): string | undefined => ("shared" in f ? f.shared : undefined);

/**
 * Resolves a settings object against the schema's defaults, then the values
 * shared by the service's widgets (`shared`, from the dock settings).
 */
export function resolveSettings(manifest: WidgetManifest, settings: WidgetSettings | undefined, shared?: Record<string, unknown>): WidgetSettings {
  const out: WidgetSettings = {};
  for (const f of manifest.settingsSchema ?? []) out[f.key] = f.default;
  Object.assign(out, settings);
  for (const f of manifest.settingsSchema ?? []) {
    const name = sharedKey(f);
    if (name && shared?.[name] !== undefined) out[f.key] = shared[name];
  }
  return out;
}
