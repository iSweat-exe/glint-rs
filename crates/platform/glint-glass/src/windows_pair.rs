// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The two windows of the dock: the interface and the glass under it.

use std::sync::atomic::{AtomicIsize, Ordering};

use glint_platform::{self as win, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

/// Each pane of glass has its windows, its scene and its thread: the dock's,
/// and the top bar's.
pub(crate) const PANES: usize = 2;
pub(crate) const DOCK: usize = 0;
pub(crate) const BAR: usize = 1;

thread_local! {
    static PANE: std::cell::Cell<usize> = const { std::cell::Cell::new(DOCK) };
}

/// The pane this render thread draws.
pub(crate) fn pane() -> usize {
    PANE.get()
}

pub(crate) fn set_pane(pane: usize) {
    PANE.set(pane);
}

pub(crate) static UI: [AtomicIsize; PANES] = [AtomicIsize::new(0), AtomicIsize::new(0)];
pub(crate) static GLASS: [AtomicIsize; PANES] = [AtomicIsize::new(0), AtomicIsize::new(0)];

/// The pane's interface (GPUI) window: the composite capture starts below it.
pub(crate) fn ui_window() -> HWND {
    win::hwnd(UI[pane()].load(Ordering::SeqCst))
}

/// Monitor capture and GDI see the whole screen: both our windows must be
/// left out of it, or the glass would refract itself.
pub(crate) fn exclude_ours_from_capture(on: bool) -> windows::core::Result<()> {
    for raw in UI.iter().chain(&GLASS).map(|w| w.load(Ordering::SeqCst)) {
        if raw != 0 {
            unsafe {
                SetWindowDisplayAffinity(
                    win::hwnd(raw),
                    if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE },
                )?
            };
        }
    }
    Ok(())
}
