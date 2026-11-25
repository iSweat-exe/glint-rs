import { useEffect, useLayoutEffect, useRef, type KeyboardEvent, type RefObject } from "react";

/*
 * Accessibility helpers shared by the dock, its panels and Settings:
 * - announce(): one polite live region, so Narrator hears what changed
 *   without every widget shouting on its own;
 * - useDialogFocus(): a panel takes focus when it opens and gives it back
 *   to the dock item that opened it when it closes (Escape included);
 * - rovingKeys(): arrow keys between the items of a toolbar or group;
 * - trackInputModality(): `data-input` on <html> says whether the last input
 *   was the keyboard, so focus rings show for keys and never for clicks.
 */

// ---------------------------------------------------------------- announce

let region: HTMLElement | null = null;
let lastText = "";
let lastAt = 0;
let clearTimer: ReturnType<typeof setTimeout> | null = null;

function liveRegion(): HTMLElement {
  if (region?.isConnected) return region;
  region = document.createElement("div");
  region.setAttribute("aria-live", "polite");
  region.setAttribute("aria-atomic", "true");
  region.className = "sr-only";
  region.dataset.a11yLive = "";
  document.body.appendChild(region);
  return region;
}

/** Same text again this soon is dropped: polling widgets must not repeat themselves. */
const REPEAT_MS = 1500;

/**
 * Says `text` through the screen reader, politely (after what it is reading).
 * For things that changed out of sight: an item moved or removed, a panel's
 * action done. Never for live values that tick (clocks, meters).
 */
export function announce(text: string): void {
  if (typeof document === "undefined" || !text) return;
  const now = Date.now();
  if (text === lastText && now - lastAt < REPEAT_MS) return;
  lastText = text;
  lastAt = now;
  const el = liveRegion();
  // Clearing first makes the same sentence count as new for the reader.
  el.textContent = "";
  requestAnimationFrame(() => {
    el.textContent = text;
  });
  if (clearTimer) clearTimeout(clearTimer);
  clearTimer = setTimeout(() => (el.textContent = ""), 5000);
}

// ---------------------------------------------------------------- focus

const FOCUSABLE = [
  "button:not([disabled])",
  "a[href]",
  "input:not([disabled]):not([type=hidden])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  "[tabindex]:not([tabindex='-1'])",
  "[role=button]:not([aria-disabled=true])",
].join(",");

/** Focusable elements inside `root`, in document order, skipping hidden ones. */
export function focusables(root: HTMLElement): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>(FOCUSABLE)).filter((el) => !el.closest("[aria-hidden=true], [inert]") && el.getClientRects().length > 0);
}

/** The dock element that represents `anchorId` (the item a panel belongs to). */
export function dockItemFor(anchorId: string): HTMLElement | null {
  const esc = CSS.escape(anchorId);
  return document.querySelector<HTMLElement>(`[data-dock-key="${esc}"]`) ?? document.querySelector<HTMLElement>(`[data-item-id="${esc}"]`);
}

/** Focuses `el` as the one tab stop of its toolbar (see rovingKeys). */
export function focusDockItem(el: HTMLElement | null | undefined): boolean {
  if (!el) return false;
  const bar = el.closest<HTMLElement>("[role=toolbar]");
  bar?.querySelectorAll<HTMLElement>("[data-dock-key]").forEach((n) => n.setAttribute("tabindex", "-1"));
  el.setAttribute("tabindex", "0");
  el.focus({ preventScroll: false });
  return document.activeElement === el;
}

/**
 * A panel (dialog) that opened from the dock: on open, focus moves into it
 * (its first control when it was opened from the keyboard, the panel itself
 * after a click, so no ring appears under the pointer); once `open` turns
 * false (its exit animation may still run) or it unmounts, focus goes back
 * to `returnTo()` (the dock item that opened it) or to whatever had it
 * before, but only if focus was still inside the panel: a click elsewhere
 * keeps its own focus. Tab is not trapped: it leaves the panel for the dock
 * and comes back, so nothing holds the keyboard; Escape (App.tsx) closes it.
 */
export function useDialogFocus(ref: RefObject<HTMLElement | null>, opts: { open?: boolean; returnTo?: () => HTMLElement | null } = {}) {
  const { open = true } = opts;
  const returnTo = useRef(opts.returnTo);
  returnTo.current = opts.returnTo;
  const before = useRef<HTMLElement | null>(null);
  const restored = useRef(false);

  const restore = () => {
    const panel = ref.current;
    if (restored.current) return;
    restored.current = true;
    const active = document.activeElement;
    const hadFocus = !active || active === document.body || (!!panel && panel.contains(active));
    if (!hadFocus) return;
    const target = returnTo.current?.() ?? (before.current?.isConnected ? before.current : null);
    if (!target?.isConnected) return;
    if (target.hasAttribute("data-dock-key")) focusDockItem(target);
    else target.focus({ preventScroll: true });
  };

  useLayoutEffect(() => {
    const panel = ref.current;
    if (!panel) return;
    // Reset on every mount: StrictMode's trial unmount must not count as the close.
    restored.current = false;
    before.current = document.activeElement as HTMLElement | null;
    // Content may still be loading: wait a frame so the first control exists.
    const raf = requestAnimationFrame(() => {
      if (!panel.isConnected || panel.contains(document.activeElement)) return;
      const first = document.documentElement.dataset.input === "keyboard" ? focusables(panel)[0] : undefined;
      (first ?? panel).focus({ preventScroll: true });
    });
    return () => {
      cancelAnimationFrame(raf);
      restore();
    };
    // Mount and unmount only: the panel's identity is the dialog's lifetime.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!open) restore();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
}

// ---------------------------------------------------------------- roving

/** Next index for an arrow key in a list of `count` items (wraps), or null if the key doesn't move. */
export function arrowTarget(key: string, index: number, count: number, orientation: "horizontal" | "vertical" | "both" = "horizontal"): number | null {
  if (count <= 0) return null;
  const prev = orientation === "vertical" ? ["ArrowUp"] : orientation === "horizontal" ? ["ArrowLeft"] : ["ArrowLeft", "ArrowUp"];
  const next = orientation === "vertical" ? ["ArrowDown"] : orientation === "horizontal" ? ["ArrowRight"] : ["ArrowRight", "ArrowDown"];
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (prev.includes(key)) return index <= 0 ? count - 1 : index - 1;
  if (next.includes(key)) return index < 0 || index >= count - 1 ? 0 : index + 1;
  return null;
}

/**
 * Arrow keys, Home and End between the `[data-dock-key]` items of a toolbar:
 * one tab stop for the whole bar (roving tabindex), as the ARIA toolbar
 * pattern asks. Returns the newly focused element, if any.
 */
export function rovingKeys(e: KeyboardEvent, root: HTMLElement): HTMLElement | null {
  if (e.altKey || e.ctrlKey || e.metaKey) return null;
  const items = Array.from(root.querySelectorAll<HTMLElement>("[data-dock-key]")).filter((el) => el.getClientRects().length > 0);
  const current = items.findIndex((el) => el === document.activeElement || el.contains(document.activeElement));
  // Keys typed inside a widget's own field stay with the field.
  const tag = (e.target as HTMLElement).tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return null;
  const to = arrowTarget(e.key, current, items.length, "horizontal");
  if (to === null) return null;
  e.preventDefault();
  const el = items[to]!;
  focusDockItem(el);
  return el;
}

/**
 * Arrow keys inside a radio group or segmented control (`role=radiogroup`
 * with `role=radio` buttons): move to the neighbour and select it, as native
 * radio buttons do. Attach as the group's onKeyDown.
 */
export function radioGroupKeys(e: KeyboardEvent<HTMLElement>): void {
  const radios = Array.from(e.currentTarget.querySelectorAll<HTMLElement>("[role=radio]:not([disabled])"));
  const current = radios.findIndex((r) => r === document.activeElement);
  if (current < 0) return;
  const to = arrowTarget(e.key, current, radios.length, "both");
  if (to === null || to === current) return;
  e.preventDefault();
  radios[to]!.focus();
  radios[to]!.click();
}

// ---------------------------------------------------------------- modality

/** `data-input="keyboard" | "pointer"` on <html>, kept up to date. Returns a cleanup. */
export function trackInputModality(): () => void {
  const root = document.documentElement;
  const onKey = (e: globalThis.KeyboardEvent) => {
    if (e.key === "Tab" || e.key.startsWith("Arrow") || e.key === "Enter" || e.key === " " || e.key === "Escape" || e.key === "Home" || e.key === "End") root.dataset.input = "keyboard";
  };
  const onPointer = () => (root.dataset.input = "pointer");
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("pointerdown", onPointer, true);
  return () => {
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("pointerdown", onPointer, true);
  };
}

/** Marks the next focus as keyboard focus (the global shortcut has no key event in the page). */
export function markKeyboard(): void {
  document.documentElement.dataset.input = "keyboard";
}

export function useInputModality(): void {
  useEffect(() => trackInputModality(), []);
}
