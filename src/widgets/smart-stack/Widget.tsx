import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useContext, useEffect, useMemo, useRef, useState, type WheelEvent } from "react";
import { useWidgetData, WidgetRuntimeContext } from "../../data/useWidgetData";
import { useLayout } from "../../store/layout";
import { useStacks } from "../../store/stacks";
import { motion as m } from "../../styles/tokens";
import { getWidget } from "../registry";
import { resolveSettings, type WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

/** Pages of a stack set up before they could be chosen. */
const DEFAULT_PAGES = ["today", "now-playing", "weather", "screen-time"];
const MEDIA = ["now-playing", "now-playing-compact", "now-playing-mini", "now-playing-bar"];
/** One flip per wheel gesture, not one per wheel tick. */
const FLIP_GAP_MS = 380;

export function StackView({ instanceId, size, settings, preview = false }: WidgetProps & { preview?: boolean }) {
  const parent = useContext(WidgetRuntimeContext);
  const reduce = useReducedMotion();
  const chosen = Array.isArray(settings.pages) && settings.pages.length ? (settings.pages as string[]) : DEFAULT_PAGES;
  const key = chosen.join("|");
  const pages = useMemo(
    () => chosen.map((id) => getWidget(id)).filter((w) => w?.implemented && w.manifest.sizes[size] && w.manifest.id !== "smart-stack" && (preview ? w.Preview : w.Widget)),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [key, size, preview],
  );
  const shared = useLayout((l) => l.settings.shared);
  const setPage = useStacks((st) => st.setPage);
  const [index, setIndex] = useState(0);
  const [dir, setDir] = useState(1);
  const last = useRef(0);

  // Smart rotation: music starting brings Now Playing to the front.
  const { data } = useWidgetData("media", { enabled: !preview });
  const playing = !!data?.session?.playing;
  const smart = settings.smart !== false;
  useEffect(() => {
    if (!smart || !playing) return;
    const at = pages.findIndex((p) => MEDIA.includes(p!.manifest.id));
    if (at >= 0) {
      setDir(at > index ? 1 : -1);
      setIndex(at);
    }
    // Only when playback starts, so the user can still flip away.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [playing, smart, pages]);

  const flip = (d: 1 | -1) => {
    const now = Date.now();
    if (now - last.current < FLIP_GAP_MS || pages.length < 2) return;
    last.current = now;
    setDir(d);
    setIndex((i) => (i + d + pages.length) % pages.length);
  };
  const onWheel = (e: WheelEvent) => {
    if (preview || Math.abs(e.deltaY) < 4) return;
    e.stopPropagation();
    flip(e.deltaY > 0 ? 1 : -1);
  };

  const page = pages[Math.min(index, pages.length - 1)];
  // A click on the stack opens the panel of the page it shows.
  const pageId = page?.manifest.id;
  useEffect(() => {
    if (pageId && !preview) setPage(instanceId, pageId);
  }, [pageId, instanceId, preview, setPage]);
  if (!page) return <div className={`surface ${s.root}`} />;
  const Child = (preview ? page.Preview : page.Widget)!;
  const runtime = { active: parent.active && !preview, refreshInterval: page.manifest.refreshInterval };
  const y = reduce ? 0 : 64;

  return (
    <div className={s.root} onWheel={onWheel} title={pages.length > 1 ? messages().widgets.stackHint : undefined}>
      <AnimatePresence initial={false} custom={dir} mode="popLayout">
        <motion.div
          key={page.manifest.id}
          className={s.page}
          initial={{ y: dir * y, opacity: reduce ? 0 : 1 }}
          animate={{ y: 0, opacity: 1 }}
          exit={{ y: -dir * y, opacity: reduce ? 0 : 1 }}
          transition={reduce ? { duration: 0.15 } : m.springGentle}
        >
          <WidgetRuntimeContext.Provider value={runtime}>
            <Child instanceId={`${instanceId}:${page.manifest.id}`} size={size} settings={resolveSettings(page.manifest, {}, shared)} />
          </WidgetRuntimeContext.Provider>
        </motion.div>
      </AnimatePresence>
      {pages.length > 1 && (
        <span className={s.dots} aria-hidden>
          {pages.map((p, i) => (
            <i key={p!.manifest.id} className={i === index ? s.on : undefined} />
          ))}
        </span>
      )}
    </div>
  );
}

export default function Widget(props: WidgetProps) {
  return <StackView {...props} />;
}
