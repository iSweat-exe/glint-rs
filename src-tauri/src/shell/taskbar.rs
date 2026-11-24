//! Hiding the native Windows taskbar, with guaranteed restoration.
//!
//! Before touching anything we write a marker file holding the original state.
//! Normal exit, Ctrl+C, panics and logoff restore it; if the process is killed,
//! the next start finds the marker and restores before doing anything else.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, IsWindowVisible, SW_HIDE, SW_SHOWNA, ShowWindow,
};
use windows::core::w;

#[derive(Serialize, Deserialize)]
struct Marker {
    /// ABM_GETSTATE value before we changed it.
    state: u32,
}

fn tray_windows() -> Vec<HWND> {
    let mut out = Vec::new();
    unsafe {
        // Not FindWindow: Glint's own tray listener is a Shell_TrayWnd too (tray_spy.rs).
        if let Some(main) = crate::tray_spy::real_tray() {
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

/// What hide/restore need from Windows; the real one is `Win32`, tests use a fake.
pub trait Tray {
    /// Taskbar windows, the main one first. Empty while Explorer restarts.
    fn windows(&self) -> Vec<HWND>;
    fn get_state(&self, main: HWND) -> u32;
    fn set_state(&self, main: HWND, state: u32);
    /// Hidden and clipped (`true`), or shown and unclipped.
    fn conceal(&self, tray: HWND, hidden: bool);
    fn is_visible(&self, tray: HWND) -> bool;
}

pub struct Win32;

impl Tray for Win32 {
    fn windows(&self) -> Vec<HWND> {
        tray_windows()
    }
    fn get_state(&self, main: HWND) -> u32 {
        get_state(main)
    }
    fn set_state(&self, main: HWND, state: u32) {
        set_state(main, state)
    }
    fn conceal(&self, tray: HWND, hidden: bool) {
        clip(tray, hidden);
        unsafe {
            let _ = ShowWindow(tray, if hidden { SW_HIDE } else { SW_SHOWNA });
        }
    }
    fn is_visible(&self, tray: HWND) -> bool {
        unsafe { IsWindowVisible(tray).as_bool() }
    }
}

/// Hides the taskbar. Auto-hide is switched on so its reserved space is released.
pub fn hide(marker: &Path) {
    hide_with(&Win32, marker)
}

pub fn hide_with(t: &impl Tray, marker: &Path) {
    let trays = t.windows();
    let Some(&main) = trays.first() else {
        log::warn!("taskbar: no Shell_TrayWnd found, not hiding");
        return;
    };
    if !marker.exists() {
        let m = Marker {
            state: t.get_state(main),
        };
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(marker, serde_json::to_vec(&m).unwrap_or_default()) {
            // Without a marker we could not guarantee restoration: do nothing.
            log::error!(
                "taskbar: could not write {}: {e}; leaving the taskbar alone",
                marker.display()
            );
            return;
        }
        log::info!(
            "taskbar: hiding {} bar(s), original state {}",
            trays.len(),
            m.state
        );
    }
    t.set_state(main, ABS_AUTOHIDE);
    for w in trays {
        t.conceal(w, true);
    }
}

/// Explorer re-shows the taskbar on some events; called periodically while hidden.
pub fn keep_hidden() {
    keep_hidden_with(&Win32)
}

pub fn keep_hidden_with(t: &impl Tray) {
    for w in t.windows() {
        if t.is_visible(w) {
            // Explorer re-showed it (it may also have reset the region).
            t.conceal(w, true);
        }
    }
}

/// The state to put back from a marker's bytes. An unreadable marker still
/// restores, to the Windows default (0, always shown): never stays hidden.
pub fn marker_state(bytes: &[u8]) -> u32 {
    serde_json::from_slice::<Marker>(bytes)
        .map(|m| m.state)
        .unwrap_or(0)
}

/// Restores the taskbar if a marker exists. Safe to call any number of times.
pub fn restore(marker: &Path) {
    restore_with(&Win32, marker)
}

pub fn restore_with(t: &impl Tray, marker: &Path) {
    let Ok(bytes) = std::fs::read(marker) else {
        return;
    };
    let state = marker_state(&bytes);
    let trays = t.windows();
    let Some(&main) = trays.first() else {
        // Explorer is restarting (sign-in, crash). It saves auto-hide itself,
        // so deleting the marker now would leave auto-hide on for good: keep
        // it, the next start or toggle restores.
        log::warn!(
            "taskbar: no Shell_TrayWnd to restore, keeping {}",
            marker.display()
        );
        return;
    };
    t.set_state(main, state);
    for w in trays {
        t.conceal(w, false);
    }
    let _ = std::fs::remove_file(marker);
    log::info!("taskbar: restored (state {state})");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Explorer's taskbars, in memory.
    struct Fake {
        bars: usize,
        state: RefCell<u32>,
        hidden: RefCell<Vec<bool>>,
    }

    impl Fake {
        fn new(bars: usize, state: u32) -> Self {
            Fake {
                bars,
                state: RefCell::new(state),
                hidden: RefCell::new(vec![false; bars]),
            }
        }
    }

    impl Tray for Fake {
        fn windows(&self) -> Vec<HWND> {
            (0..self.bars).map(|i| HWND((i + 1) as _)).collect()
        }
        fn get_state(&self, _: HWND) -> u32 {
            *self.state.borrow()
        }
        fn set_state(&self, _: HWND, s: u32) {
            *self.state.borrow_mut() = s;
        }
        fn conceal(&self, w: HWND, hidden: bool) {
            self.hidden.borrow_mut()[w.0 as usize - 1] = hidden;
        }
        fn is_visible(&self, w: HWND) -> bool {
            !self.hidden.borrow()[w.0 as usize - 1]
        }
    }

    fn temp_marker(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glint-taskbar-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        marker_path(&dir)
    }

    const ALWAYS_ON_TOP: u32 = 2;

    #[test]
    fn hide_then_restore_puts_everything_back() {
        let m = temp_marker("cycle");
        let t = Fake::new(2, ALWAYS_ON_TOP);
        hide_with(&t, &m);
        assert!(m.exists(), "marker written before touching the taskbar");
        assert_eq!(*t.state.borrow(), ABS_AUTOHIDE);
        assert_eq!(
            *t.hidden.borrow(),
            vec![true, true],
            "every screen's bar is hidden"
        );
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ALWAYS_ON_TOP);
        assert_eq!(*t.hidden.borrow(), vec![false, false]);
        assert!(!m.exists());
    }

    #[test]
    fn crash_recovery_restores_from_the_marker_left_behind() {
        let m = temp_marker("crash");
        let t = Fake::new(1, ALWAYS_ON_TOP);
        hide_with(&t, &m);
        // The process dies here without restoring. The next start runs
        // `restore` first and finds the marker.
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ALWAYS_ON_TOP);
        assert!(!t.hidden.borrow()[0]);
        assert!(!m.exists());
    }

    #[test]
    fn hiding_twice_keeps_the_original_state() {
        let m = temp_marker("twice");
        let t = Fake::new(1, ALWAYS_ON_TOP);
        hide_with(&t, &m);
        hide_with(&t, &m);
        restore_with(&t, &m);
        assert_eq!(
            *t.state.borrow(),
            ALWAYS_ON_TOP,
            "auto-hide must never be saved as the original"
        );
    }

    #[test]
    fn restore_without_marker_leaves_the_user_setting_alone() {
        let m = temp_marker("none");
        let t = Fake::new(1, ABS_AUTOHIDE);
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ABS_AUTOHIDE);
    }

    #[test]
    fn explorer_restarting_keeps_the_marker_for_later() {
        let m = temp_marker("explorer");
        let t = Fake::new(1, ALWAYS_ON_TOP);
        hide_with(&t, &m);
        restore_with(&Fake::new(0, 0), &m);
        assert!(m.exists(), "no taskbar to restore: the marker must survive");
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ALWAYS_ON_TOP);
        assert!(!m.exists());
    }

    #[test]
    fn no_taskbar_means_no_hide_and_no_marker() {
        let m = temp_marker("nobar");
        hide_with(&Fake::new(0, 0), &m);
        assert!(!m.exists());
    }

    #[test]
    fn unreadable_marker_restores_to_shown() {
        assert_eq!(marker_state(br#"{"state":2}"#), 2);
        assert_eq!(marker_state(b"garbage"), 0);
        assert_eq!(marker_state(b""), 0);
    }

    #[test]
    fn keep_hidden_rehides_a_bar_explorer_showed() {
        let t = Fake::new(2, ABS_AUTOHIDE);
        *t.hidden.borrow_mut() = vec![true, false];
        keep_hidden_with(&t);
        assert_eq!(*t.hidden.borrow(), vec![true, true]);
    }
}
