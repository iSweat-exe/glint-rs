// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What is over the dock (OLD/src-tauri/src/shell/dodge.rs): the window in
//! front, and whether it is full screen.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GWL_STYLE, GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW,
    GetWindowRect, IsIconic, IsWindowVisible, WS_CAPTION,
};

use crate::process;
use crate::text::from_wide;

/// Shell surfaces that may be in front without being over the dock.
const IGNORED: &[&str] = &[
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "NotifyIconOverflowWindow",
    "ForegroundStaging",
    "MultitaskingViewFrame",
];

/// The window in front (or the one that owns it, for dialogs) is over `dock`.
pub fn covered(dock: RECT) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.0.is_null() || is_own(front) {
        return false;
    }
    let owner = unsafe { GetAncestor(front, GA_ROOTOWNER) };
    over(front, dock) || (!owner.0.is_null() && owner != front && over(owner, dock))
}

/// The window in front covers all of `monitor` without a title bar: a game, a
/// video, F11. (A maximized window keeps its title bar.)
pub fn full_screen(monitor: RECT) -> bool {
    unsafe {
        let front = GetForegroundWindow();
        let mut r = RECT::default();
        if front.0.is_null() || is_own(front) || GetWindowRect(front, &mut r).is_err() {
            return false;
        }
        let style = GetWindowLongPtrW(front, GWL_STYLE) as u32;
        covers(&r, &monitor) && style & WS_CAPTION.0 != WS_CAPTION.0 && over(front, monitor)
    }
}

/// A window of this process.
pub fn is_own(window: HWND) -> bool {
    process::of_window(window) == std::process::id()
}

fn over(w: HWND, place: RECT) -> bool {
    unsafe {
        if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() {
            return false;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(w, &mut class) as usize;
        if IGNORED.contains(&from_wide(&class[..n]).as_str()) {
            return false;
        }
        // Cloaked: a suspended Store app, a window of another desktop.
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok()
            && cloaked != 0
        {
            return false;
        }
        // Without the invisible borders of GetWindowRect.
        let mut r = RECT::default();
        if DwmGetWindowAttribute(
            w,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        )
        .is_err()
            && GetWindowRect(w, &mut r).is_err()
        {
            return false;
        }
        overlap(&r, &place)
    }
}

/// Windows that only touch do not overlap (one snapped right above the dock).
fn overlap(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

fn covers(r: &RECT, monitor: &RECT) -> bool {
    r.left <= monitor.left
        && r.top <= monitor.top
        && r.right >= monitor.right
        && r.bottom >= monitor.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn touching_is_not_overlapping() {
        let dock = rect(600, 1000, 1300, 1080);
        assert!(!overlap(&rect(0, 0, 1920, 1000), &dock));
        assert!(overlap(&rect(0, 0, 1920, 1001), &dock));
        assert!(!overlap(&rect(1300, 900, 1920, 1080), &dock));
    }

    #[test]
    fn full_screen_windows_cover_their_monitor() {
        let m = rect(1920, 0, 3840, 1080);
        assert!(covers(&m, &m));
        assert!(covers(&rect(1912, -8, 3848, 1088), &m));
        assert!(!covers(&rect(1920, 0, 3840, 1040), &m));
    }
}
