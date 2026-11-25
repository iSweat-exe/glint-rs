// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The two windows of the dock: the interface and the glass under it.

use std::sync::atomic::{AtomicIsize, Ordering};

use glint_platform::{self as win, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

pub(crate) static UI: AtomicIsize = AtomicIsize::new(0);
pub(crate) static GLASS: AtomicIsize = AtomicIsize::new(0);

/// The dock (GPUI) window: the composite capture starts below it.
pub(crate) fn ui_window() -> HWND {
    win::hwnd(UI.load(Ordering::SeqCst))
}

/// Monitor capture and GDI see the whole screen: both our windows must be
/// left out of it, or the glass would refract itself.
pub(crate) fn exclude_ours_from_capture(on: bool) -> windows::core::Result<()> {
    for raw in [UI.load(Ordering::SeqCst), GLASS.load(Ordering::SeqCst)] {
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
