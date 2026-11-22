import { useEffect } from "react";
import { useUi } from "../store/ui";
import { announce, focusDockItem, markKeyboard } from "./a11y";
import { invoke, isTauri, listen } from "./tauri";

/*
 * Keyboard access to the dock. A global shortcut (Win+Shift+D, see
 * src-tauri/src/launcher.rs) emits `dock://focus`: the dock window takes
 * focus and its current item gets the keyboard. Escape, or the shortcut
 * again, gives focus back to the window that had it.
 */

/** The dock's toolbar (Dock.tsx). */
const toolbar = () => document.querySelector<HTMLElement>("[data-dock-toolbar]");

/** Focuses the dock's current item (its roving tab stop), else the first one. */
export function focusDock(): boolean {
  const bar = toolbar();
  if (!bar) return false;
  const items = Array.from(bar.querySelectorAll<HTMLElement>("[data-dock-key]"));
  const current = items.find((el) => el.getAttribute("tabindex") === "0") ?? items[0];
  return focusDockItem(current);
}

/** Leaves keyboard mode: focus goes back to the previous window. */
export function releaseDockFocus(): void {
  if (!useUi.getState().dockFocus) return;
  useUi.getState().set({ dockFocus: false, tip: null });
  (document.activeElement as HTMLElement | null)?.blur?.();
  if (isTauri) void invoke<void>("dock_focus_release").catch(() => {});
}

/** How long the page keeps trying to focus the dock while the window comes to the front. */
const FOCUS_WAIT_MS = 600;

export function useDockFocusHotkey(): void {
  useEffect(() => {
    const off = listen<null>("dock://focus", () => {
      const ui = useUi.getState();
      if (ui.dockFocus) return releaseDockFocus();
      markKeyboard();
      ui.set({ dockFocus: true, menu: null, tip: null, launcherOpen: false });
    });
    return () => void off.then((f) => f());
  }, []);

  // The window becomes focusable asynchronously (App's interactive effect):
  // retry each frame until the dock item really holds focus.
  const dockFocus = useUi((u) => u.dockFocus);
  useEffect(() => {
    if (!dockFocus) return;
    const until = performance.now() + FOCUS_WAIT_MS;
    let raf = 0;
    const tryFocus = () => {
      const bar = toolbar();
      if (bar?.contains(document.activeElement) && document.hasFocus()) return;
      if (document.hasFocus() && focusDock()) {
        announce("Dock. Use the arrow keys to move, Enter to open, Escape to leave.");
        return;
      }
      if (performance.now() < until) raf = requestAnimationFrame(tryFocus);
    };
    raf = requestAnimationFrame(tryFocus);
    return () => cancelAnimationFrame(raf);
  }, [dockFocus]);
}
