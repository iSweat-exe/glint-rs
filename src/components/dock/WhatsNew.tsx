import { AnimatePresence, motion } from "motion/react";
import { forwardRef, useEffect, useState, type ReactNode } from "react";
import { markWhatsNewShown, pendingWhatsNew, type WhatsNew as Notes } from "../../lib/updates";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { motion as m, radii } from "../../styles/tokens";
import { GlassLayer } from "./GlassLayer";
import s from "./WhatsNew.module.css";
import { fmt, messages } from "../../i18n";

/** Wait for the dock to settle after a restart before saying hello. */
const DELAY_MS = 1200;

/**
 * Release notes for the version that just installed, once, over the dock.
 * Lines starting with "-" or "*" become a list; "## " lines become headings.
 */
export const WhatsNew = forwardRef<HTMLDivElement>(function WhatsNew(_, ref) {
  const [notes, setNotes] = useState<Notes | null>(null);
  const busy = useUi((u) => u.galleryOpen || u.editMode || u.settingsOpen || u.launcherOpen);
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();

  useEffect(() => {
    let live = true;
    const t = setTimeout(() => void pendingWhatsNew().then((n) => live && setNotes(n)), DELAY_MS);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, []);

  const dismiss = () => {
    markWhatsNewShown();
    setNotes(null);
  };
  const offset = bar.bottom + bar.height + 14;

  return (
    <AnimatePresence>
      {notes && !busy && (
        <motion.div
          key="whats-new"
          ref={ref}
          className={s.card}
          data-shape-radius={radii.panel}
          data-shape-live
          role="dialog"
          aria-label={fmt(messages().whatsNew.label, { version: notes.version })}
          style={{ borderRadius: radii.panel, ...(top ? { top: offset } : { bottom: offset }), transformOrigin: top ? "50% 0%" : "50% 100%" }}
          initial={{ opacity: 0, scale: 0.9, y: top ? -12 : 12 }}
          animate={{ opacity: 1, scale: 1, y: 0, transition: { ...m.springPanel, opacity: { duration: m.duration.base } } }}
          exit={{ opacity: 0, scale: 0.95, transition: { duration: m.duration.fast, ease: m.ease } }}
        >
          <GlassLayer radius={radii.panel} />
          <div className={s.body}>
            <p className={s.eyebrow}>{messages().whatsNew.eyebrow}</p>
            <h2 className={s.title}>{fmt(messages().whatsNew.label, { version: notes.version })}</h2>
            <NotesBody text={notes.notes} />
            <button className={s.button} onClick={dismiss} autoFocus>
              {messages().whatsNew.continue}
            </button>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
});

function NotesBody({ text }: { text: string | null }) {
  const lines = (text ?? "").split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
  if (!lines.length) return <p className={s.para}>{messages().whatsNew.fallback}</p>;
  const out: ReactNode[] = [];
  let list: string[] = [];
  const flush = () => {
    if (list.length) out.push(<ul key={`l${out.length}`} className={s.list}>{list.map((l, i) => <li key={i}>{l}</li>)}</ul>);
    list = [];
  };
  for (const l of lines) {
    const item = l.match(/^[-*•]\s+(.*)$/);
    if (item) {
      list.push(item[1]!);
      continue;
    }
    flush();
    const h = l.match(/^#{1,4}\s+(.*)$/);
    out.push(h ? <h3 key={out.length} className={s.heading}>{h[1]}</h3> : <p key={out.length} className={s.para}>{l}</p>);
  }
  flush();
  return <div className={s.notes}>{out}</div>;
}
