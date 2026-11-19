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

export type SettingField =
  | { type: "boolean"; key: string; label: string; default: boolean }
  | { type: "number"; key: string; label: string; default: number; min?: number; max?: number; step?: number }
  | { type: "string"; key: string; label: string; default: string; placeholder?: string }
  | { type: "select"; key: string; label: string; default: string; options: { value: string; label: string }[] };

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
  panel?: "calendar";
}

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

/** Resolves a settings object against the schema's defaults. */
export function resolveSettings(manifest: WidgetManifest, settings: WidgetSettings | undefined): WidgetSettings {
  const out: WidgetSettings = {};
  for (const f of manifest.settingsSchema ?? []) out[f.key] = f.default;
  return { ...out, ...settings };
}
