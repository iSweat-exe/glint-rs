import { AnimatePresence, motion } from "motion/react";
import { forwardRef, useEffect, useMemo, useRef, useState } from "react";
import { rank, type Entry } from "../../lib/launcherSearch";
import { apps, isTauri, listen, type PinnedApp } from "../../lib/tauri";
import { useLayout } from "../../store/layout";
import type { AppRef } from "../../store/layoutModel";
import { useUi } from "../../store/ui";
import { motion as m, radii } from "../../styles/tokens";
import { AppImage } from "./AppIcon";
import { GlassLayer } from "./GlassLayer";
import s from "./Launcher.module.css";
import { log, logged } from "../../lib/log";
import { fmt, messages } from "../../i18n";

interface Item extends Entry {
  kind: "app" | "command";
  app?: AppRef;
  run?: () => void;
  hint?: string;
}

/** Start › All apps, fetched once and refreshed in the background on each open. */
let installed: PinnedApp[] | null = null;
/**
 * Installed apps to list outside the shell (the landing page fills it: a plain
 * browser cannot read Start). Empty in the app.
 */
export const browserApps: PinnedApp[] = [];
function loadInstalled(): Promise<PinnedApp[]> {
  if (!isTauri) return Promise.resolve(browserApps);
  return apps
    .installed()
    .then((list) => (installed = list))
    .catch((e) => (log.warn("installed apps", e), installed ?? []));
}

const fileKey = (p: string) => (p.split(/[\\/]/).pop() ?? p).toLowerCase();

/** Glint's own commands, named in the language in use (English words still find them). */
function commands(): Item[] {
  const t = messages().launcher;
  const words = (s: string) => s.split(",").map((w) => w.trim());
  return [
    { id: "cmd:settings", kind: "command", name: t.settings, keywords: [...words(t.settingsKeywords), "settings", "preferences", "options"], hint: t.command, run: () => useUi.getState().set({ settingsOpen: true }) },
    { id: "cmd:edit", kind: "command", name: t.edit, keywords: [...words(t.editKeywords), "edit", "widgets", "gallery", "customize"], hint: t.command, run: () => useUi.getState().openGallery() },
  ];
}

/** Alt+Space anywhere toggles it (see src-tauri/src/launcher.rs). */
export function useLauncherHotkey() {
  useEffect(() => {
    const off = listen<null>("launcher://toggle", () => {
      const ui = useUi.getState();
      ui.set({ launcherOpen: !ui.launcherOpen, popover: null, menu: null, tip: null });
    });
    return () => void off.then((f) => f());
  }, []);
}

/**
 * Spotlight-style launcher in the dock's glass: type, arrows, Enter. Finds
 * every installed app (Start › All apps) plus a few Glint commands; with
 * nothing typed it lists the apps pinned to the dock.
 */
export const Launcher = forwardRef<HTMLDivElement>(function Launcher(_, ref) {
  const open = useUi((u) => u.launcherOpen);
  return <AnimatePresence>{open && <LauncherPanel key="launcher" ref={ref} />}</AnimatePresence>;
});

const LauncherPanel = forwardRef<HTMLDivElement>(function LauncherPanel(_, ref) {
  const items = useLayout((l) => l.items);
  const [query, setQuery] = useState("");
  const [list, setList] = useState<PinnedApp[]>(installed ?? []);
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    void loadInstalled().then(setList);
    // The window takes focus asynchronously: focus the field once it has it.
    const t = setTimeout(() => input.current?.focus(), 30);
    input.current?.focus();
    return () => clearTimeout(t);
  }, []);

  const entries = useMemo<Item[]>(() => {
    const pinned: Item[] = items.flatMap((i) =>
      i.kind === "app" && i.app.path !== "shell:start" ? [{ id: i.app.path, kind: "app" as const, name: i.app.name, app: i.app, keywords: [fileKey(i.app.path)] }] : [],
    );
    const seen = new Set(pinned.map((p) => p.name.toLowerCase()));
    const rest: Item[] = list
      .filter((a) => !seen.has(a.name.toLowerCase()))
      .map((a) => ({ id: a.path, kind: "app" as const, name: a.name, app: a, keywords: (a.match ?? []).map(fileKey) }));
    return [...pinned, ...rest, ...commands()];
  }, [items, list]);

  const results = useMemo(() => (query.trim() ? rank(query, entries) : entries.filter((e) => e.kind === "app").slice(0, 8)), [query, entries]);
  useEffect(() => setActive(0), [query]);

  const close = () => useUi.getState().set({ launcherOpen: false });
  const run = (item: Item | undefined) => {
    if (!item) return;
    close();
    if (item.run) item.run();
    else if (item.app) void apps.activate(item.app).catch(logged(`launch ${item.app.name}`));
  };

  return (
    <motion.div
      ref={ref}
      className={s.panel}
      data-shape-radius={radii.panel}
      data-shape-live
      style={{ borderRadius: radii.panel }}
      role="dialog"
      aria-label={messages().launcher.label}
      initial={{ opacity: 0, scale: 0.96, y: -8 }}
      animate={{ opacity: 1, scale: 1, y: 0, transition: { ...m.springPanel, opacity: { duration: m.duration.fast } } }}
      exit={{ opacity: 0, scale: 0.97, transition: { duration: m.duration.fast, ease: m.ease } }}
    >
      <GlassLayer radius={radii.panel} />
      <div className={s.field}>
        <svg viewBox="0 0 20 20" width="18" height="18" aria-hidden className={s.glass}>
          <circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" strokeWidth="1.8" />
          <path d="m13 13 4 4" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
        </svg>
        <input
          ref={input}
          className={s.input}
          value={query}
          placeholder={messages().launcher.search}
          spellCheck={false}
          autoComplete="off"
          aria-label={messages().launcher.search}
          aria-activedescendant={results[active] ? `launch-${active}` : undefined}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") {
              e.preventDefault();
              setActive((a) => Math.min(results.length - 1, a + 1));
            } else if (e.key === "ArrowUp") {
              e.preventDefault();
              setActive((a) => Math.max(0, a - 1));
            } else if (e.key === "Enter") {
              e.preventDefault();
              run(results[active]);
            } else if (e.key === "Escape") {
              e.preventDefault();
              e.stopPropagation();
              if (query) setQuery("");
              else close();
            }
          }}
        />
      </div>
      {results.length > 0 ? (
        <ul className={s.results} role="listbox" aria-label={messages().launcher.results}>
          {!query.trim() && <li className={s.section}>{messages().launcher.inDock}</li>}
          {results.map((r, i) => (
            <li
              key={r.id}
              id={`launch-${i}`}
              role="option"
              aria-selected={i === active}
              className={`${s.result} ${i === active ? s.active : ""}`}
              onPointerMove={() => setActive(i)}
              onClick={() => run(r)}
            >
              {i === active && <motion.span layoutId="launcher-active" className={s.highlight} transition={m.spring} />}
              {r.app ? <AppImage path={r.app.path} name={r.name} className={s.icon} /> : <CommandIcon />}
              <span className={s.name}>{r.name}</span>
              {r.hint && <span className={s.hint}>{r.hint}</span>}
            </li>
          ))}
        </ul>
      ) : (
        <p className={s.empty}>{fmt(messages().launcher.none, { query: query.trim() })}</p>
      )}
    </motion.div>
  );
});

function CommandIcon() {
  return (
    <span className={s.cmdIcon} aria-hidden>
      <svg viewBox="0 0 20 20" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round">
        <path d="M4 6h12M4 10h12M4 14h8" />
      </svg>
    </span>
  );
}
