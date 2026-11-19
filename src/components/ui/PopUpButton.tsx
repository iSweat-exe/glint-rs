import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent as ReactPointerEvent, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { glass } from "../../styles/tokens";
import { GlassLayer } from "../dock/GlassLayer";
import { usePopupLayer } from "./popupLayer";
import s from "./PopUpButton.module.css";

export interface MenuOption {
  value: string;
  label: string;
  disabled?: boolean;
}

/** A labelled group of options (a section title in the menu). */
export interface MenuSection {
  title?: string;
  options: MenuOption[];
}

type Items = MenuOption[] | MenuSection[];

const RADIUS = 12;
const INSET = 5;
const ROW = 24;
const TITLE_ROW = 22;
const SEPARATOR = 11;
const EDGE = 8;
/** Leading column for the checkmark, so labels line up with the button's. */
const CHECK_COL = 22;
/** Mouse-down, drag to an item, release: selects it (macOS). Quicker = a click that leaves the menu open. */
const DRAG_SELECT_MS = 220;

const MENU_LOOK = {
  frost: glass.frost + 2.2,
  tint: {
    light: [0.98, 0.98, 0.99, 0.84] as [number, number, number, number],
    dark: [0.14, 0.14, 0.16, 0.84] as [number, number, number, number],
  },
};

const sectionsOf = (items: Items): MenuSection[] => (items.length && "options" in items[0]! ? (items as MenuSection[]) : [{ options: items as MenuOption[] }]);

const Check = () => (
  <svg viewBox="0 0 12 12" width="10" height="10" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M2.2 6.4 4.8 9 9.8 3" />
  </svg>
);

/** SF Symbols' chevron.up.chevron.down: the mark of a pop-up button. */
const UpDown = () => (
  <svg viewBox="0 0 10 14" width="8" height="12" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M2 5 5 2l3 3M2 9l3 3 3-3" />
  </svg>
);

/** chevron.down: the mark of a pull-down button (an action menu). */
const Down = () => (
  <svg viewBox="0 0 12 8" width="9" height="6" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M1.5 1.8 6 6.2l4.5-4.4" />
  </svg>
);

interface MenuProps {
  anchor: HTMLElement;
  sections: MenuSection[];
  /** Pop-up: the current value gets a checkmark and sits over the button. */
  selected?: string;
  /** Pull-down: opens below the button, no checkmarks. */
  pullDown?: boolean;
  openedAt: number;
  onPick: (value: string) => void;
  onClose: () => void;
}

/**
 * The menu itself, on the same material as the dock's right-click menu
 * (macOS 26 metrics: 5 px inset, 12 px corners, 24 px rows, 13 pt text,
 * a reserved checkmark column, rounded accent highlight). A pop-up menu
 * opens with the chosen item right over the button, as on the Mac; it
 * appears at once and fades out, and the picked item blinks before it closes.
 */
function Menu({ anchor, sections, selected, pullDown, openedAt, onPick, onClose }: MenuProps) {
  const ref = useRef<HTMLDivElement | null>(null);
  const reduce = useReducedMotion();
  const setLayer = usePopupLayer((l) => l.set);
  const flat = sections.flatMap((sec) => sec.options);
  const enabled = flat.filter((o) => !o.disabled);
  const [active, setActive] = useState<string | null>(selected ?? null);
  const [blink, setBlink] = useState<string | null>(null);
  const [pos, setPos] = useState<{ left: number; top: number; width: number; maxHeight: number } | null>(null);
  const typed = useRef({ text: "", at: 0 });
  const picking = useRef(false);

  // Where the menu goes: over the button with the chosen item aligned on it
  // (pop-up), or under it (pull-down); kept on screen, scrolling if too tall.
  const place = useCallback(() => {
    const b = anchor.getBoundingClientRect();
    const el = ref.current;
    const natural = el ? el.scrollHeight : 300;
    const maxHeight = window.innerHeight - EDGE * 2;
    const height = Math.min(natural, maxHeight);
    let top: number;
    let left: number;
    if (pullDown) {
      left = b.left;
      top = b.bottom + 4;
      if (top + height > window.innerHeight - EDGE) top = Math.max(EDGE, b.top - 4 - height);
    } else {
      // Offset of the selected row inside the menu.
      let y = INSET;
      for (const [i, sec] of sections.entries()) {
        if (i > 0) y += SEPARATOR;
        if (sec.title) y += TITLE_ROW;
        const at = sec.options.findIndex((o) => o.value === selected);
        if (at >= 0) {
          y += at * ROW;
          break;
        }
        y += sec.options.length * ROW;
      }
      if (!flat.some((o) => o.value === selected)) y = INSET;
      top = b.top + b.height / 2 - ROW / 2 - y;
      left = b.left - INSET - CHECK_COL + 10;
    }
    top = Math.min(Math.max(EDGE, top), window.innerHeight - EDGE - height);
    const width = Math.max(pullDown ? 180 : b.width + INSET + CHECK_COL - 10 + 8, el?.scrollWidth ?? 0);
    left = Math.min(Math.max(EDGE, left), window.innerWidth - EDGE - width);
    const next = { left: Math.round(left), top: Math.round(top), width: Math.ceil(width), maxHeight };
    setPos((p) => (p && p.left === next.left && p.top === next.top && p.width === next.width && p.maxHeight === next.maxHeight ? p : next));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [anchor]);

  // Placed before the first paint, then followed for a moment: the panel
  // holding the button may still be settling from its own entrance.
  useLayoutEffect(() => {
    place();
    let frames = 0;
    let raf = requestAnimationFrame(function follow() {
      place();
      if (++frames < 24) raf = requestAnimationFrame(follow);
    });
    window.addEventListener("resize", place);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", place);
    };
  }, [place]);

  // Tall menus: start scrolled to the chosen item.
  useEffect(() => {
    if (!pos || !ref.current || selected === undefined) return;
    ref.current.querySelector<HTMLElement>(`[data-value="${CSS.escape(selected)}"]`)?.scrollIntoView({ block: "nearest" });
  }, [pos, selected]);

  useEffect(() => {
    setLayer(ref.current);
    ref.current?.focus({ preventScroll: true });
    return () => setLayer(null);
  }, [setLayer]);

  const pick = useCallback(
    (value: string) => {
      if (picking.current) return;
      picking.current = true;
      if (reduce) {
        onPick(value);
        return;
      }
      // The Mac's confirmation blink: highlight off, on, then close.
      setBlink(value);
      setTimeout(() => setBlink(null), 70);
      setTimeout(() => onPick(value), 140);
    },
    [onPick, reduce],
  );

  // Click elsewhere, the window losing focus, or a scroll behind: close.
  useEffect(() => {
    const down = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!ref.current?.contains(t) && !anchor.contains(t)) onClose();
    };
    // Mouse-down on the button, drag onto an item, release: that item.
    const up = (e: PointerEvent) => {
      if (Date.now() - openedAt < DRAG_SELECT_MS) return;
      const item = (e.target as HTMLElement).closest<HTMLElement>("[data-value]");
      if (item && ref.current?.contains(item) && item.dataset.disabled !== "true") pick(item.dataset.value!);
    };
    const blur = () => onClose();
    document.addEventListener("pointerdown", down, true);
    document.addEventListener("pointerup", up, true);
    window.addEventListener("blur", blur);
    return () => {
      document.removeEventListener("pointerdown", down, true);
      document.removeEventListener("pointerup", up, true);
      window.removeEventListener("blur", blur);
    };
  }, [anchor, onClose, openedAt, pick]);

  const move = (d: 1 | -1 | "first" | "last") => {
    if (!enabled.length) return;
    const i = enabled.findIndex((o) => o.value === active);
    const next = d === "first" ? 0 : d === "last" ? enabled.length - 1 : i < 0 ? (d > 0 ? 0 : enabled.length - 1) : Math.min(enabled.length - 1, Math.max(0, i + d));
    const v = enabled[next]!.value;
    setActive(v);
    ref.current?.querySelector<HTMLElement>(`[data-value="${CSS.escape(v)}"]`)?.scrollIntoView({ block: "nearest" });
  };

  const onKey = (e: KeyboardEvent) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      move(e.key === "ArrowDown" ? 1 : -1);
    } else if (e.key === "Home" || e.key === "End") {
      e.preventDefault();
      move(e.key === "Home" ? "first" : "last");
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (active && enabled.some((o) => o.value === active)) pick(active);
    } else if (e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
    } else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
      // Type-to-select, like any Mac menu.
      const now = Date.now();
      typed.current = { text: (now - typed.current.at > 700 ? "" : typed.current.text) + e.key.toLowerCase(), at: now };
      const hit = enabled.find((o) => o.label.toLowerCase().startsWith(typed.current.text));
      if (hit) {
        setActive(hit.value);
        ref.current?.querySelector<HTMLElement>(`[data-value="${CSS.escape(hit.value)}"]`)?.scrollIntoView({ block: "nearest" });
      }
    }
  };

  return createPortal(
    <motion.div
      ref={ref}
      className={s.menu}
      role="listbox"
      tabIndex={-1}
      data-shape-radius={RADIUS}
      data-shape-bbox=""
      style={{ left: pos?.left ?? -9999, top: pos?.top ?? 0, minWidth: pos?.width, maxHeight: pos?.maxHeight }}
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0, transition: { duration: 0.2 } }}
      transition={{ duration: 0.06 }}
      onKeyDown={onKey}
      onContextMenu={(e) => e.preventDefault()}
    >
      <GlassLayer radius={RADIUS} look={MENU_LOOK} />
      {sections.map((sec, i) => (
        <div key={i} role="group" aria-label={sec.title}>
          {i > 0 && <div className={s.separator} role="separator" />}
          {sec.title && <div className={s.title}>{sec.title}</div>}
          {sec.options.map((o) => {
            const lit = blink ? false : active === o.value;
            return (
              <div
                key={o.value}
                role="option"
                aria-selected={selected === o.value}
                aria-disabled={o.disabled || undefined}
                data-value={o.value}
                data-disabled={o.disabled ? "true" : undefined}
                className={`${s.item} ${lit && !o.disabled ? s.active : ""} ${o.disabled ? s.disabled : ""}`}
                onPointerEnter={() => !o.disabled && !picking.current && setActive(o.value)}
                onPointerLeave={() => !picking.current && setActive(null)}
                onClick={() => !o.disabled && pick(o.value)}
              >
                <span className={s.check}>{!pullDown && selected === o.value ? <Check /> : null}</span>
                <span className={s.label}>{o.label}</span>
              </div>
            );
          })}
        </div>
      ))}
    </motion.div>,
    document.body,
  );
}

function useMenu() {
  const [open, setOpen] = useState<number | null>(null);
  const btn = useRef<HTMLButtonElement | null>(null);
  const close = useCallback(() => {
    setOpen(null);
    btn.current?.focus({ preventScroll: true });
  }, []);
  const triggerProps = {
    ref: btn,
    "aria-haspopup": "listbox" as const,
    "aria-expanded": open !== null,
    // Menus open on mouse-down on the Mac, so press-drag-release works.
    onPointerDown: (e: ReactPointerEvent) => {
      if (e.button !== 0) return;
      e.preventDefault();
      setOpen((o) => (o === null ? Date.now() : null));
    },
    onKeyDown: (e: KeyboardEvent) => {
      if (["Enter", " ", "ArrowDown", "ArrowUp"].includes(e.key)) {
        e.preventDefault();
        setOpen(Date.now() - DRAG_SELECT_MS);
      }
    },
  };
  return { open, close, btn, triggerProps };
}

/**
 * macOS pop-up button: shows the current choice with chevron.up.chevron.down;
 * the menu opens over it with that choice checked. Use it to pick one value
 * from a list (a setting), in place of a native <select>.
 */
export function PopUpButton({
  value,
  options,
  onChange,
  placeholder = "Choose…",
  label,
  className = "",
  disabled,
}: {
  value: string;
  options: Items;
  onChange: (value: string) => void;
  placeholder?: string;
  /** Accessible name when no visible label points at the button. */
  label?: string;
  className?: string;
  disabled?: boolean;
}) {
  const sections = sectionsOf(options);
  const current = sections.flatMap((x) => x.options).find((o) => o.value === value);
  const { open, close, btn, triggerProps } = useMenu();
  const id = useId();
  return (
    <>
      <button type="button" id={id} className={`${s.popup} ${className}`} aria-label={label} disabled={disabled} {...triggerProps}>
        <span className={current ? s.value : s.placeholder}>{current?.label ?? placeholder}</span>
        <span className={s.mark}>
          <UpDown />
        </span>
      </button>
      <AnimatePresence>
      {open !== null && btn.current && (
        <Menu
          key="menu"
          anchor={btn.current}
          sections={sections}
          selected={value}
          openedAt={open}
          onClose={close}
          onPick={(v) => {
            close();
            if (v !== value) onChange(v);
          }}
        />
      )}
      </AnimatePresence>
    </>
  );
}

/**
 * macOS pull-down button: a command ("Add City") whose menu lists the
 * things it can act on. Opens below the button; no checkmarks.
 */
export function PullDownButton({
  children,
  options,
  onPick,
  label,
  className = "",
  plain = false,
}: {
  children: ReactNode;
  options: Items;
  onPick: (value: string) => void;
  label?: string;
  className?: string;
  /** Borderless, accent-coloured text (a toolbar or section-header action). */
  plain?: boolean;
}) {
  const { open, close, btn, triggerProps } = useMenu();
  return (
    <>
      <button type="button" className={`${plain ? s.pullPlain : s.pull} ${className}`} aria-label={label} {...triggerProps}>
        <span>{children}</span>
        <Down />
      </button>
      <AnimatePresence>
      {open !== null && btn.current && (
        <Menu
          key="menu"
          anchor={btn.current}
          sections={sectionsOf(options)}
          pullDown
          openedAt={open}
          onClose={close}
          onPick={(v) => {
            close();
            onPick(v);
          }}
        />
      )}
      </AnimatePresence>
    </>
  );
}
