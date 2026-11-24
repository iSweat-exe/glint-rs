import { useDraggable } from "@dnd-kit/core";
import { AnimatePresence, motion } from "motion/react";
import { createContext, memo, useContext, useEffect, useRef, useState, type RefObject } from "react";
import { dock, motion as m, widthForUnits } from "../../styles/tokens";
import type { RegisteredWidget } from "../../widgets/types";
import { WidgetHost } from "../dock/WidgetHost";
import { PlaceholderPreview } from "./PlaceholderPreview";
import s from "./Gallery.module.css";
import { fmt, messages } from "../../i18n";
import { widgetName } from "../../widgets/i18n";
import { announce } from "../../lib/a11y";
import { requestPreview } from "./previewQueue";

export const NEW_PREFIX = "new:";

const NO_SETTINGS = {};

/**
 * The gallery's scroll box: cards inside it mount their preview only once it
 * comes near view, through the preview queue. Outside it (the drag overlay)
 * a preview renders at once.
 */
export const PreviewScrollRoot = createContext<RefObject<HTMLElement | null> | undefined>(undefined);

/** One IntersectionObserver per scroll box, shared by all its cards. */
const observers = new WeakMap<HTMLElement, { io: IntersectionObserver; seen: Map<Element, () => void> }>();

function observe(root: HTMLElement, el: Element, onNear: () => void): () => void {
  let o = observers.get(root);
  if (!o) {
    const seen = new Map<Element, () => void>();
    const io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          if (!e.isIntersecting) continue;
          seen.get(e.target)?.();
          seen.delete(e.target);
          io.unobserve(e.target);
        }
      },
      // A screen's worth ahead, so scrolling finds them ready.
      { root, rootMargin: "100% 0px" },
    );
    o = { io, seen };
    observers.set(root, o);
  }
  const { io, seen } = o;
  seen.set(el, onNear);
  io.observe(el);
  return () => {
    seen.delete(el);
    io.unobserve(el);
  };
}

/** A widget rendered at bar size, zoomed for the gallery. */
export function WidgetPreview({ widget }: { widget: RegisteredWidget }) {
  const man = widget.manifest;
  const size = man.sizes[man.defaultSize]!;
  const w = widthForUnits(size.w);
  return (
    <div className={s.preview} style={{ width: w, height: dock.unit, zoom: dock.galleryZoom }}>
      {widget.implemented ? (
        <WidgetHost instanceId={`preview-${man.id}`} widgetId={man.id} size={man.defaultSize} settings={NO_SETTINGS} preview />
      ) : (
        <PlaceholderPreview manifest={man} />
      )}
    </div>
  );
}

/**
 * A gallery card, mounted when it comes near view. Until then a bare shape
 * of the same size holds its place: the real card (drag source, springs and
 * the live preview) costs about a millisecond each, and 116 of them in the
 * open frame blocked the open animation.
 */
export const LazyWidgetCard = memo(function LazyWidgetCard(props: Props) {
  const root = useContext(PreviewScrollRoot);
  const [ready, setReady] = useState(root === undefined);
  const el = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // Effects run once refs are set: the scroll box is there by now.
    const box = root?.current;
    if (ready || !box || !el.current) return;
    let cancel = () => {};
    const stop = observe(box, el.current, () => {
      cancel = requestPreview(() => setReady(true));
    });
    return () => {
      stop();
      cancel();
    };
  }, [ready, root]);
  if (ready) return <WidgetCard {...props} fadeIn={root !== undefined} />;
  const man = props.widget.manifest;
  return (
    <div ref={el} className={s.card} aria-hidden>
      <div className={s.cardShell} style={{ width: widthForUnits(man.sizes[man.defaultSize]!.w), height: dock.unit, zoom: dock.galleryZoom }} />
      <span className={s.label}>{widgetName(man.id)}</span>
    </div>
  );
});

interface Props {
  widget: RegisteredWidget;
  onAdd: (id: string) => void;
  /** Mounted late (LazyWidgetCard): fades in over its placeholder. */
  fadeIn?: boolean;
}

export const WidgetCard = memo(function WidgetCard({ widget, onAdd, fadeIn }: Props) {
  const { implemented, manifest } = widget;
  const name = widgetName(manifest.id);
  const [added, setAdded] = useState(0);
  const { setNodeRef, attributes, listeners, isDragging } = useDraggable({
    id: `${NEW_PREFIX}${manifest.id}`,
    disabled: !implemented,
    data: { widgetId: manifest.id },
  });

  // The check mark leaves 1.2 s after the last add (cleared if the card goes away).
  useEffect(() => {
    if (!added) return;
    const t = setTimeout(() => setAdded(0), 1200);
    return () => clearTimeout(t);
  }, [added]);

  const add = () => {
    if (!implemented) return;
    onAdd(manifest.id);
    setAdded((n) => n + 1);
    announce(fmt(messages().gallery.added, { name: widgetName(manifest.id) }));
  };

  return (
    <div className={`${s.card} ${implemented ? s.cardLive : s.cardSoon} ${fadeIn ? s.cardIn : ""}`}>
      <motion.button
        ref={setNodeRef}
        className={s.cardHit}
        style={{ opacity: isDragging ? 0.35 : 1 }}
        whileHover={implemented ? { y: -2, scale: 1.015 } : undefined}
        whileTap={implemented ? { scale: 0.97 } : undefined}
        transition={m.spring}
        onClick={add}
        title={implemented ? messages().gallery.clickOrDrag : messages().gallery.comingSoon}
        {...attributes}
        {...listeners}
        // After dnd-kit's attributes: a plain button for Narrator (its "draggable"
        // role and drag instructions describe a keyboard drag that isn't wired).
        // "Coming soon" stays focusable so it is read, but does nothing.
        aria-roledescription={undefined}
        aria-describedby={undefined}
        aria-disabled={!implemented || undefined}
        aria-label={fmt(implemented ? messages().gallery.add : messages().gallery.comingSoonName, { name })}
      >
        <WidgetPreview widget={widget} />
        <AnimatePresence>
          {added > 0 && (
            <motion.span
              key={added}
              className={s.added}
              initial={{ scale: 0.4, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.6, opacity: 0 }}
              transition={m.springBouncy}
            >
              <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="#fff" strokeWidth="3.2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M5 12.5l4.5 4.5L19 7.5" />
              </svg>
            </motion.span>
          )}
        </AnimatePresence>
      </motion.button>
      <span className={s.label}>{name}</span>
    </div>
  );
});
