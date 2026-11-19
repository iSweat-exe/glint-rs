//! Hiding the native Windows taskbar, with guaranteed restoration.
//!
//! Before touching anything we write a marker file holding the original state.
//! Normal exit, Ctrl+C, panics and logoff restore it; if the process is killed,
//! the next start finds the marker and restores before doing anything else.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOWNA,
};

#[derive(Serialize, Deserialize)]
struct Marker {
    /// ABM_GETSTATE value before we changed it.
    state: u32,
}

fn tray_windows() -> Vec<HWND> {
    let mut out = Vec::new();
    unsafe {
        if let Ok(main) = FindWindowW(w!("Shell_TrayWnd"), None) {
            out.push(main);
        }
        let mut prev: Option<HWND> = None;
        while let Ok(next) = FindWindowExW(None, prev, w!("Shell_SecondaryTrayWnd"), None) {
            out.push(next);
            prev = Some(next);
        }
    }
    out
}

fn abd(hwnd: HWND, state: u32) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: 0,
        uEdge: 0,
        rc: RECT::default(),
        lParam: LPARAM(state as isize),
    }
}

fn get_state(tray: HWND) -> u32 {
    let mut d = abd(tray, 0);
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) as u32 }
}

fn set_state(tray: HWND, state: u32) {
    let mut d = abd(tray, state);
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
}

pub fn marker_path(dir: &Path) -> PathBuf {
    dir.join("taskbar-restore.json")
}

/// Clips a taskbar to nothing (or back to normal with `None`). With an empty
/// window region, Windows' auto-hide "reveal" (cursor on the bottom edge) has
/// nothing to draw, so the taskbar can't flash over the dock. Same technique
/// as RoundedTB; Explorer keeps the region until it restarts.
fn clip(tray: HWND, empty: bool) {
    unsafe {
        let region = empty.then(|| CreateRectRgn(0, 0, 0, 0));
        SetWindowRgn(tray, region, true);
    }
}

/// Hides the taskbar. Auto-hide is switched on so its reserved space is released.
pub fn hide(marker: &Path) {
    let trays = tray_windows();
    let Some(&main) = trays.first() else { return };
    if !marker.exists() {
        let m = Marker { state: get_state(main) };
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if std::fs::write(marker, serde_json::to_vec(&m).unwrap_or_default()).is_err() {
            // Without a marker we could not guarantee restoration: do nothing.
            return;
        }
    }
    set_state(main, ABS_AUTOHIDE);
    for t in trays {
        clip(t, true);
        unsafe { let _ = ShowWindow(t, SW_HIDE); }
    }
}

/// Explorer re-shows the taskbar on some events; called periodically while hidden.
pub fn keep_hidden() {
    for t in tray_windows() {
        unsafe {
            if IsWindowVisible(t).as_bool() {
                // Explorer re-showed it (it may also have reset the region).
                clip(t, true);
                let _ = ShowWindow(t, SW_HIDE);
            }
        }
    }
}

/// Restores the taskbar if a marker exists. Safe to call any number of times.
pub fn restore(marker: &Path) {
    let Ok(bytes) = std::fs::read(marker) else { return };
    let state = serde_json::from_slice::<Marker>(&bytes).map(|m| m.state).unwrap_or(0);
    let trays = tray_windows();
    if let Some(&main) = trays.first() {
        set_state(main, state);
    }
    for t in trays {
        clip(t, false);
        unsafe { let _ = ShowWindow(t, SW_SHOWNA); }
    }
    let _ = std::fs::remove_file(marker);
}
