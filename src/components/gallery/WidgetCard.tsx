import { useDraggable } from "@dnd-kit/core";
import { AnimatePresence, motion } from "motion/react";
import { memo, useEffect, useState } from "react";
import { dock, motion as m, widthForUnits } from "../../styles/tokens";
import type { RegisteredWidget } from "../../widgets/types";
import { WidgetHost } from "../dock/WidgetHost";
import { PlaceholderPreview } from "./PlaceholderPreview";
import s from "./Gallery.module.css";
import { fmt, messages } from "../../i18n";
import { widgetName } from "../../widgets/i18n";
import { announce } from "../../lib/a11y";

export const NEW_PREFIX = "new:";

/** A widget rendered at bar size, zoomed for the gallery. */
export function WidgetPreview({ widget }: { widget: RegisteredWidget }) {
  const man = widget.manifest;
  const size = man.sizes[man.defaultSize]!;
  const w = widthForUnits(size.w);
  return (
    <div className={s.preview} style={{ width: w, height: dock.unit, zoom: dock.galleryZoom }}>
      {widget.implemented ? (
        <WidgetHost instanceId={`preview-${man.id}`} widgetId={man.id} size={man.defaultSize} settings={{}} preview />
      ) : (
        <PlaceholderPreview manifest={man} />
      )}
    </div>
  );
}

interface Props {
  widget: RegisteredWidget;
  onAdd: (id: string) => void;
}

export const WidgetCard = memo(function WidgetCard({ widget, onAdd }: Props) {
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
    <div className={`${s.card} ${implemented ? s.cardLive : s.cardSoon}`}>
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
