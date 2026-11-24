/**
 * Export / import of the Glint configuration, wired to the app: the layout
 * store, the widget registry, the Credential Manager and the native file
 * dialogs (src-tauri/src/config_file.rs). The file format and its checks are
 * in store/configFile.ts.
 *
 * Nothing here goes online: the file is written where the user saves it.
 */
import { getVersion } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SOURCES } from "../data/sources";
import {
  applyImported,
  buildConfig,
  MAX_CONFIG_BYTES,
  missingKeys,
  parseBackup,
  parseConfig,
  serializeConfig,
  suggestedFileName,
  type ConfigBackup,
  type KeyRequest,
  type ParseResult,
  type WidgetLookup,
} from "../store/configFile";
import { useLayout } from "../store/layout";
import { useUi } from "../store/ui";
import { claudeLiveAllowed, type LayoutData } from "../store/layoutModel";
import { layoutStorage } from "../store/storage";
import { allWidgets, getWidget } from "../widgets/registry";
import { invoke, isTauri, secrets } from "./tauri";
import { log } from "./log";
import { messages } from "../i18n";
import { localizeManifest } from "../widgets/i18n";

export const registryLookup: WidgetLookup = {
  // Localized: these names and labels end up in the import summary.
  manifest: (id) => {
    const m = getWidget(id)?.manifest;
    return m && localizeManifest(m);
  },
  available: (id) => !!getWidget(id)?.implemented,
  sourceSecret: (src) => {
    const def = SOURCES[src];
    return def?.kind === "remote" ? def.secretKey : undefined;
  },
  allIds: () => allWidgets.map((w) => w.manifest.id),
};

/** Where the configuration an import replaced is kept (next to the layout, in layout.json). */
const BACKUP_KEY = "config-backup";

const current = (): LayoutData => {
  const { items, seeded, settings } = useLayout.getState();
  return { items, seeded, settings };
};

/**
 * Runs a command that shows a native Open / Save dialog. While it is up the
 * dock keeps its panels (it loses focus to the dialog, which otherwise
 * closes Settings and drops the result), and takes focus back afterwards,
 * so a click elsewhere closes them as usual.
 */
async function withNativeDialog<T>(run: () => Promise<T>): Promise<T> {
  const ui = useUi.getState();
  ui.set({ nativeDialog: ui.nativeDialog + 1 });
  try {
    return await run();
  } finally {
    useUi.getState().set({ nativeDialog: Math.max(0, useUi.getState().nativeDialog - 1) });
    if (isTauri) await getCurrentWindow().setFocus().catch(() => {});
  }
}

/** Asks where to save, then writes the file. Resolves to the saved path ("" in a browser), or null if cancelled. */
export async function exportConfig(): Promise<string | null> {
  const app = isTauri ? await getVersion().catch(() => "unknown") : "preview";
  const text = serializeConfig(buildConfig(current(), registryLookup, { app }));
  const name = suggestedFileName();
  if (isTauri) return withNativeDialog(() => invoke<string | null>("config_export", { contents: text, name }));
  // Plain browser (vite dev): a download stands in for the Save dialog.
  const url = URL.createObjectURL(new Blob([text], { type: "application/json" }));
  const a = Object.assign(document.createElement("a"), { href: url, download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return "";
}

/** Browser stand-in for the Open dialog. */
function pickInBrowser(): Promise<string | null> {
  return new Promise((resolve, reject) => {
    const input = Object.assign(document.createElement("input"), { type: "file", accept: ".glint,.json,application/json" });
    input.onchange = () => {
      const file = input.files?.[0];
      if (!file) return resolve(null);
      if (file.size > MAX_CONFIG_BYTES) return reject(new Error(messages().config.tooLarge));
      void file.text().then(resolve, reject);
    };
    input.oncancel = () => resolve(null);
    input.click();
  });
}

export interface ImportPlan {
  result: Extract<ParseResult, { ok: true }>;
  /** Keys and private links this PC doesn't have yet for the imported widgets. */
  missing: KeyRequest[];
  /** The Claude widgets will need Connect (live usage stays per PC). */
  claudeNeedsConnect: boolean;
}

/** Asks for a file and checks it. Resolves to null if cancelled; throws with a readable message if the file is refused. */
export async function readConfig(): Promise<ImportPlan | null> {
  const text = isTauri ? await withNativeDialog(() => invoke<string | null>("config_import")) : await pickInBrowser();
  if (text === null) return null;
  const result = parseConfig(text, registryLookup);
  if (!result.ok) throw new Error(result.error);
  const { settings } = current();
  const has = (key: string) => (isTauri ? secrets.has(key) : Promise.resolve(false));
  return {
    result,
    missing: await missingKeys(result.summary.keys, settings, has),
    claudeNeedsConnect: result.summary.usesClaude && !claudeLiveAllowed(settings),
  };
}

/** Replaces the configuration with the imported one, after saving the current one for Undo. */
export async function applyConfig(plan: ImportPlan): Promise<void> {
  const before = current();
  const backup: ConfigBackup = { savedAt: new Date().toISOString(), layout: before };
  await layoutStorage.setItem(BACKUP_KEY, JSON.stringify(backup));
  useLayout.setState(applyImported(before, plan.result.layout, registryLookup));
  log.info(`configuration imported (${plan.result.summary.widgets} widgets, ${plan.result.summary.apps} apps)`);
}

export async function loadBackup(): Promise<ConfigBackup | null> {
  try {
    return parseBackup(await layoutStorage.getItem(BACKUP_KEY));
  } catch {
    return null;
  }
}

/** Puts back the configuration the last import replaced, then forgets the backup. */
export async function restoreBackup(): Promise<boolean> {
  const backup = await loadBackup();
  if (!backup) return false;
  useLayout.setState(backup.layout);
  await layoutStorage.removeItem(BACKUP_KEY);
  log.info("configuration restored from before the import");
  return true;
}
