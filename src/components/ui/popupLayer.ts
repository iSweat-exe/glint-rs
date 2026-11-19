import { create } from "zustand";

/**
 * The open pop-up menu's element, if any. The dock window is clipped to the
 * shapes it is told about (useShapeSync): App adds this one while a menu is
 * open so the menu is visible and clickable even where it overhangs a panel.
 */
export const usePopupLayer = create<{ el: HTMLElement | null; set: (el: HTMLElement | null) => void }>((set) => ({
  el: null,
  set: (el) => set({ el }),
}));
