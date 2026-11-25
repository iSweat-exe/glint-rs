import { motion } from "motion/react";
import { useDeferredValue, useEffect, useMemo, useState } from "react";
import { apps, isTauri, type PinnedApp } from "../../lib/tauri";
import type { AppItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { motion as m } from "../../styles/tokens";
import { AppImage } from "../dock/AppIcon";
import s from "./Gallery.module.css";
import { log } from "../../lib/log";
import { fmt, messages } from "../../i18n";

const BROWSER_APPS: PinnedApp[] = [
  "Calculator", "Discord", "File Explorer", "Firefox", "Notepad", "Paint", "Photos", "Settings", "Spotify", "Steam", "Telegram", "Terminal",
].map((name) => ({ name, path: `C:\\Apps\\${name}.exe` }));

let cache: Promise<PinnedApp[]> | null = null;
// A failed listing is not cached: the next opening of the page tries again.
const loadApps = () =>
  (cache ??= isTauri
    ? apps.installed().catch((e) => {
        log.warn("installed apps", e);
        cache = null;
        return [];
      })
    : Promise.resolve(BROWSER_APPS));

/** "Apps & Dock" page of the gallery: pin any installed app, add folders and separators. */
export function AppsPanel() {
  const query = useUi((u) => u.query);
  const deferred = useDeferredValue(query.trim().toLowerCase());
  const items = useLayout((l) => l.items);
  const addApp = useLayout((l) => l.addApp);
  const addFolder = useLayout((l) => l.addFolder);
  const addSeparator = useLayout((l) => l.addSeparator);
  const [list, setList] = useState<PinnedApp[] | null>(null);

  useEffect(() => {
    let alive = true;
    void loadApps().then((v) => alive && setList(v));
    return () => {
      alive = false;
    };
  }, []);

  const pinned = useMemo(() => {
    const set = new Set<string>();
    for (const i of items) {
      if (i.kind === "app") set.add((i as AppItem).app.path.toLowerCase());
      if (i.kind === "folder") i.apps.forEach((a) => set.add(a.path.toLowerCase()));
    }
    return set;
  }, [items]);

  const shown = useMemo(() => (list ?? []).filter((a) => !deferred || a.name.toLowerCase().includes(deferred)), [list, deferred]);

  return (
    <div className={s.group}>
      <div className={s.dockTools}>
        <ToolCard
          title={messages().dock.folder}
          text={messages().gallery.folderText}
          onAdd={() => addFolder()}
          glyph={
            <svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
              <path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" />
            </svg>
          }
        />
        <ToolCard
          title={messages().dock.separator}
          text={messages().gallery.separatorText}
          onAdd={() => addSeparator()}
          glyph={<span className={s.sepGlyph} />}
        />
      </div>

      <h2 className={s.groupTitle}>
        {messages().gallery.applications}
        <span className={`${s.count} tnum`}>{list ? shown.length : ""}</span>
      </h2>
      {list === null ? (
        <p className={s.emptyState}>{messages().gallery.lookingApps}</p>
      ) : shown.length === 0 ? (
        <p className={s.emptyState}>No app matches “{query}”.</p>
      ) : (
        <div className={s.appGrid}>
          {shown.map((a) => {
            const inDock = pinned.has(a.path.toLowerCase());
            return (
              <div key={a.path} className={s.appRow}>
                <AppImage path={a.path} name={a.name} className={s.appRowIcon} />
                <span className={s.appRowName} title={a.name}>
                  {a.name}
                </span>
                <motion.button
                  className={`${s.addPill} ${inDock ? s.addPillDone : ""}`}
                  whileTap={{ scale: 0.92 }}
                  transition={m.spring}
                  onClick={() => addApp({ name: a.name, path: a.path, ...(a.match?.length ? { match: a.match } : {}) })}
                  aria-label={fmt(messages().gallery.addToDock, { name: a.name })}
                >
                  {inDock ? messages().gallery.inDock : messages().gallery.addShort}
                </motion.button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

function ToolCard({ title, text, glyph, onAdd }: { title: string; text: string; glyph: React.ReactNode; onAdd: () => void }) {
  return (
    <div className={s.toolCard}>
      <div className={s.toolGlyph}>{glyph}</div>
      <div className={s.toolText}>
        <strong>{title}</strong>
        <span>{text}</span>
      </div>
      <motion.button className={s.addPill} whileTap={{ scale: 0.92 }} transition={m.spring} onClick={onAdd}>
        {messages().gallery.addShort}
      </motion.button>
    </div>
  );
}
