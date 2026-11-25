import { create } from "zustand";
import type { CategoryId, PanelKind } from "../widgets/types";
import type { AppRef } from "./layoutModel";

export interface Popover {
  kind: "folder" | "tray" | "settings" | PanelKind;
  /** Dock item the popover points at. */
  anchorId: string;
  /** The widget whose panel this is, when not the anchor's own (a widget stack's current page). */
  widgetId?: string;
}

export interface Tip {
  label: string;
  anchorId: string;
  /** Set for a running app: resting on it opens its window previews. */
  app?: AppRef;
}

/** Transient UI state (never persisted). */
interface UiState {
  editMode: boolean;
  galleryOpen: boolean;
  /** Gallery exit animation still running: keep the window expanded. */
  galleryClosing: boolean;
  /** Gallery page: a widget category, every widget, or the "Apps & Dock" page. */
  category: CategoryId | "all" | "dock";
  query: string;
  /** Dock slid away because the active window overlaps it (or is full screen). */
  dockHidden: boolean;
  /** A drag is in progress or just ended (suppresses clicks). */
  dragging: boolean;
  /** Grid opened above a dock item (folder contents, system tray). */
  popover: Popover | null;
  /** Name bubble shown while hovering an app. */
  tip: Tip | null;
  /** Right-click menu on the dock, opened at this x (CSS px). */
  menu: { x: number; /** Edit mode: where "Insert Separator" puts it (index in the layout). */ insertAt?: number } | null;
  /** Settings panel (from the right-click menu). */
  settingsOpen: boolean;
  /** A widget's text field has the caret (Search, Commands): the dock takes keyboard focus. */
  typing: boolean;
  /** Dock item whose window previews are showing (the name bubble steps aside). */
  previewFor: string | null;
  /** Alt+Space launcher open. */
  launcherOpen: boolean;
  /** Keyboard focus is on the dock (global shortcut, see lib/dockFocus.ts): the window takes focus. */
  dockFocus: boolean;
  /**
   * A native dialog of ours (Open / Save) is up. It takes focus from the
   * dock, which must not count as "clicked elsewhere": that closed Settings
   * and the import summary never appeared.
   */
  nativeDialog: number;

  enterEdit: (withGallery?: boolean) => void;
  exitEdit: () => void;
  openGallery: () => void;
  closeGallery: () => void;
  set: (patch: Partial<UiState>) => void;
}

export const useUi = create<UiState>()((set) => ({
  editMode: false,
  galleryOpen: false,
  galleryClosing: false,
  category: "all",
  query: "",
  dockHidden: false,
  dragging: false,
  popover: null,
  tip: null,
  menu: null,
  settingsOpen: false,
  typing: false,
  previewFor: null,
  launcherOpen: false,
  dockFocus: false,
  nativeDialog: 0,

  enterEdit: (withGallery = false) => set((s) => ({ editMode: true, galleryOpen: withGallery || s.galleryOpen, popover: null, tip: null, menu: null, settingsOpen: false })),
  exitEdit: () => set((s) => ({ editMode: false, galleryOpen: false, galleryClosing: s.galleryOpen || s.galleryClosing })),
  openGallery: () => set({ galleryOpen: true, editMode: true, popover: null, tip: null, menu: null, settingsOpen: false }),
  closeGallery: () => set((s) => ({ galleryOpen: false, galleryClosing: s.galleryOpen })),
  set: (patch) => set(patch),
}));
