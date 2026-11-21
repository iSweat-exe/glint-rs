/**
 * The real Glint components, running on the landing page.
 *
 * Everything here is imported from the app's own source (../../../src): the
 * Dock, the widgets, the Clear Glass and the design tokens. Outside Tauri the
 * app already falls back to browser data (src/data/store.ts), so nothing is
 * redrawn or faked on the site side; this file only gives them a stage.
 *
 * It is loaded lazily (see lazy.tsx), so the page's text paints first.
 */
import { DndContext, useSensors } from "@dnd-kit/core";
import { useEffect, useRef, type CSSProperties, type ReactNode } from "react";
import { browserIcons } from "../../../src/components/dock/AppIcon";
import { Dock } from "../../../src/components/dock/Dock";
import { browserApps, Launcher } from "../../../src/components/dock/Launcher";
import { useUi } from "../../../src/store/ui";
import { useInView } from "motion/react";
import { GlassLayer } from "../../../src/components/dock/GlassLayer";
import { WidgetHost } from "../../../src/components/dock/WidgetHost";
import { useLayout } from "../../../src/store/layout";
import { defaultLayout } from "../../../src/store/layoutModel";
import { applyTokens, dock, dockStyles, widthForUnits } from "../../../src/styles/tokens";
import { getWidget } from "../../../src/widgets/registry";
import type { SizeKey } from "../../../src/widgets/types";
import { lookOf, useLook, useLookStore } from "../look";

/* ───────── Tokens, scoped to .gk ───────── */

let tokensInstalled = false;
function installTokens(): void {
  if (tokensInstalled || document.getElementById("glint-tokens")) return;
  tokensInstalled = true;
  // applyTokens writes :root rules; build them in a scratch document and
  // re-scope them so the app's variables only exist inside `.gk`.
  const scratch = document.implementation.createHTMLDocument("");
  applyTokens(scratch);
  const css = scratch.getElementById("design-tokens")?.textContent ?? "";
  const el = document.createElement("style");
  el.id = "glint-tokens";
  el.textContent = css.replaceAll(":root", ".gk");
  document.head.prepend(el);
}

/* ───────── Store setup ───────── */

/** Same pins the app uses in a plain browser (App.tsx BROWSER_PINS). */
const BROWSER_PINS = [
  { name: "Start", path: "shell:start" },
  { name: "File Explorer", path: "C:\\Windows\\explorer.exe" },
  { name: "Visual Studio Code", path: "C:\\Code.exe" },
  { name: "Terminal", path: "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", match: ["windowsterminal.exe"] },
];

/**
 * Real icons for those apps, extracted from Windows at 256 px (site/public/app-icons).
 * Keyed by the paths the dock uses: the pins above, and the open apps the
 * browser fallback reports (src/data/store.ts).
 */
const ICONS: Record<string, string> = {
  "C:\\Windows\\explorer.exe": "/app-icons/explorer.png",
  "C:\\Code.exe": "/app-icons/vscode.png",
  "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App": "/app-icons/terminal.png",
  "C:\\Discord\\Discord.exe": "/app-icons/discord.png",
  "C:\\Spotify\\Spotify.exe": "/app-icons/spotify.png",
};
for (const [path, url] of Object.entries(ICONS)) browserIcons.set(path, url);

/** What the launcher lists as installed (Start › All apps in the app), with real icons too. */
const INSTALLED: { name: string; path: string; icon: string }[] = [
  { name: "Calculator", path: "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", icon: "calculator" },
  { name: "Camera", path: "shell:AppsFolder\\Microsoft.WindowsCamera_8wekyb3d8bbwe!App", icon: "camera" },
  { name: "Clock", path: "shell:AppsFolder\\Microsoft.WindowsAlarms_8wekyb3d8bbwe!App", icon: "clock" },
  { name: "Microsoft Edge", path: "C:\\Edge\\msedge.exe", icon: "edge" },
  { name: "Notepad", path: "shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", icon: "notepad" },
  { name: "Photos", path: "shell:AppsFolder\\Microsoft.Windows.Photos_8wekyb3d8bbwe!App", icon: "photos" },
  { name: "Snipping Tool", path: "shell:AppsFolder\\Microsoft.ScreenSketch_8wekyb3d8bbwe!App", icon: "snipping" },
  { name: "Task Manager", path: "C:\\Windows\\System32\\Taskmgr.exe", icon: "taskmgr" },
  { name: "Discord", path: "C:\\Discord\\Discord.exe", icon: "discord" },
  { name: "Spotify", path: "C:\\Spotify\\Spotify.exe", icon: "spotify" },
];
for (const a of INSTALLED) {
  browserIcons.set(a.path, `/app-icons/${a.icon}.png`);
  browserApps.push({ name: a.name, path: a.path });
}

let seeded = false;
/** Every visit starts on the app's first-run dock, in Clear (Clear Glass), light. */
function seedStore(): void {
  if (seeded) return;
  seeded = true;
  // The site's dock is a demo: never write its layout to the visitor's storage.
  useLayout.persist.setOptions({ storage: { getItem: () => null, setItem: () => {}, removeItem: () => {} } });
  const base = defaultLayout();
  useLayout.setState({ ...base, settings: { ...base.settings, ...settingsFor(useLookStore.getState()) } });
  useLayout.getState().seed(BROWSER_PINS);
  // The app's components read the look from its own store: keep it in step with the site's.
  useLookStore.subscribe((l) => useLayout.getState().setSettings(settingsFor(l)));
}

function settingsFor(l: Parameters<typeof lookOf>[0]) {
  const look = lookOf(l);
  return { dockStyle: look.style, theme: look.theme, accent: look.accent };
}

// Runs once, when this chunk loads.
installTokens();
seedStore();

/* ───────── Look (style, theme, accent): see ../look.ts ───────── */

/** A region where the app's tokens apply, following the current look. */
export function Scope({ children, className = "", style }: { children: ReactNode; className?: string; style?: CSSProperties }) {
  const look = useLook();
  const ref = useRef<HTMLDivElement>(null);
  const first = useRef(true);
  useEffect(() => {
    // Some widgets read the theme from <html> (lib/useIsDark.ts).
    document.documentElement.dataset.theme = look.theme;
    if (first.current) {
      first.current = false;
      return;
    }
    const el = ref.current;
    if (!el) return;
    el.classList.add("theme-fade");
    const t = setTimeout(() => el.classList.remove("theme-fade"), 360);
    return () => clearTimeout(t);
  }, [look.theme, look.style]);
  return (
    <div
      ref={ref}
      className={"gk " + className}
      data-theme={look.theme}
      data-material={dockStyles[look.style].material}
      data-dock-style={look.style}
      data-accent={look.accent}
      style={style}
    >
      {children}
    </div>
  );
}

/* ───────── Hero: the real dock ───────── */

export function HeroDock() {
  // The Dock is sortable in the app; no sensors here: the site shows it, visitors don't rearrange it.
  const sensors = useSensors();
  return (
    <DndContext sensors={sensors}>
      <Scope className="gk-hero">
        <div className="gk-hero-scale">
          <Dock sorting={false} />
        </div>
      </Scope>
    </DndContext>
  );
}

/* ───────── The real launcher ───────── */

/**
 * The app's Alt + Space launcher on a wallpaper. It opens once the visitor
 * reaches it; launching an app or pressing Escape closes it, as in the app,
 * and it comes back a moment later so they can try again.
 */
export function RealLauncher() {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { amount: 0.6 });
  const open = useUi((u) => u.launcherOpen);
  useEffect(() => {
    if (!inView) {
      useUi.getState().set({ launcherOpen: false });
      return;
    }
    if (open) return;
    const t = setTimeout(() => useUi.getState().set({ launcherOpen: true }), open === false ? 700 : 0);
    return () => clearTimeout(t);
  }, [inView, open]);
  return (
    <div ref={ref} style={{ flex: 1, display: "flex" }}>
      <Scope className="gk-wall gk-wall-warm gk-launch">
        <Launcher />
      </Scope>
    </div>
  );
}

/* ───────── Widget strips ───────── */

export interface StripItem {
  id: string;
  size?: SizeKey;
}

function unitsOf(id: string, size?: SizeKey): { size: SizeKey; w: number } {
  const m = getWidget(id)?.manifest;
  const key = size ?? m?.defaultSize ?? "small";
  return { size: key, w: m?.sizes[key]?.w ?? 1 };
}

/** Width of a strip in CSS px, before any zoom. */
export function stripWidth(items: StripItem[]): number {
  const units = items.map((i) => widthForUnits(unitsOf(i.id, i.size).w));
  return units.reduce((a, b) => a + b, 0) + dock.gap * (items.length - 1) + dock.padding * 2;
}

/**
 * Widgets on a bar drawn exactly like the dock: the app's glass, padding,
 * gap and radius. `live` runs the real widget; otherwise its gallery preview.
 */
export function WidgetStrip({ items, live = false, zoom = 1, prefix, bare = false }: { items: StripItem[]; live?: boolean; zoom?: number; prefix: string; bare?: boolean }) {
  // `bare`: the widgets alone, as in the app's gallery, without the dock's glass bar.
  return (
    <div className={bare ? "gk-strip gk-strip-bare" : "gk-strip"} style={{ zoom }}>
      {!bare && <GlassLayer radius={dock.radius} />}
      {items.map((it, i) => {
        const u = unitsOf(it.id, it.size);
        return (
          <div className="gk-slot" key={it.id + i} style={{ width: widthForUnits(u.w) }}>
            <WidgetHost instanceId={`${prefix}-${it.id}-${i}`} widgetId={it.id} size={u.size} settings={{}} preview={!live} />
          </div>
        );
      })}
    </div>
  );
}
