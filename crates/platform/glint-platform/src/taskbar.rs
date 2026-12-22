// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Hiding Windows' taskbar, and putting it back whatever happens.
//!
//! Hiding it takes auto-hide, which frees its space; but apps then leave 1 or
//! 2 px free at the bottom of a maximized window, for a taskbar that will not
//! come. So the hidden taskbars are also taken off the shell's list of
//! auto-hide bars.
//!
//! A marker file holds the original state before anything is touched. Quit,
//! Ctrl+C, panics and the end of the session restore it; if the process is
//! killed, the next start finds the marker and restores first.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, TryLockError};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows::Win32::System::Console::SetConsoleCtrlHandler;
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAREX, ABM_GETSTATE,
    ABM_SETAUTOHIDEBAREX, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowExW, GetMessageW, GetShellWindow,
    GetWindowThreadProcessId, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST, IsWindowVisible, MSG,
    RegisterClassW, SW_HIDE, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetTimer,
    SetWindowPos, ShowWindow, WM_ENDSESSION, WM_TIMER, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{BOOL, PCWSTR, w};

/// Explorer shows its taskbar again on some events: checked this often, ms.
const CHECK: u32 = 500;
/// And it may list itself as an auto-hide bar again (the screens changed):
/// looked at once in this many checks.
const EDGES_EVERY: u32 = 10;

/// Held while Explorer is spoken to directly.
static DIRECT: Mutex<()> = Mutex::new(());

/// Glint's own `Shell_TrayWnd` windows (the tray listener).
fn own_trays() -> Vec<HWND> {
    let own = std::process::id();
    let mut out = Vec::new();
    let mut last = None;
    while let Ok(next) = unsafe { FindWindowExW(None, last, w!("Shell_TrayWnd"), None) } {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(next, Some(&mut pid)) };
        if pid == own {
            out.push(next);
        }
        last = Some(next);
    }
    out
}

fn place(window: HWND, after: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(window, Some(after), 0, 0, 0, 0, flags) };
}

/// Runs a `SHAppBarMessage` call with Explorer's taskbar found first. Through
/// the tray listener's forwarding, Explorer answers that it did reserve a bar's
/// space, and does not.
pub fn explorer_first<T>(call: impl FnOnce() -> T) -> T {
    let _held = DIRECT.lock().unwrap_or_else(|e| e.into_inner());
    let own = own_trays();
    for &w in &own {
        place(w, HWND_NOTOPMOST);
        place(w, HWND_BOTTOM);
    }
    let out = call();
    for &w in &own {
        place(w, HWND_TOPMOST);
    }
    out
}

/// For the tray listener to stay in front: not while this is held elsewhere.
pub fn may_go_first() -> Option<MutexGuard<'static, ()>> {
    DIRECT.try_lock().ok()
}

/// Windows' taskbar is being kept hidden.
pub fn is_hidden() -> bool {
    HIDDEN.load(Ordering::SeqCst)
}

static HIDDEN: AtomicBool = AtomicBool::new(false);

/// What hiding needs from Windows; tests use a fake.
trait Tray {
    /// The taskbars, the main one first. Empty while Explorer restarts.
    fn windows(&self) -> Vec<HWND>;
    fn state(&self, main: HWND) -> u32;
    fn set_state(&self, main: HWND, state: u32);
    fn conceal(&self, tray: HWND, hidden: bool);
    fn is_visible(&self, tray: HWND) -> bool;
    /// Takes the taskbars off the shell's auto-hide bars.
    fn free_edges(&self, trays: &[HWND]);
}

struct Explorer;

fn appbar(tray: HWND, state: u32) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        lParam: LPARAM(state as isize),
        ..Default::default()
    }
}

/// Explorer's windows of a class. Other apps have some too (a tray listener
/// is a `Shell_TrayWnd`).
/// Explorer's own taskbar: other programs have windows of its class (Glint's
/// tray listener, another dock's).
pub fn explorer_tray() -> Option<HWND> {
    explorer_windows(w!("Shell_TrayWnd")).first().copied()
}

fn explorer_windows(class: PCWSTR) -> Vec<HWND> {
    let process = |w| {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(w, Some(&mut pid)) };
        pid
    };
    let shell = unsafe { GetShellWindow() };
    if shell.0.is_null() {
        return Vec::new();
    }
    let explorer = process(shell);
    let mut out = Vec::new();
    let mut last = None;
    while let Ok(next) = unsafe { FindWindowExW(None, last, class, None) } {
        if process(next) == explorer {
            out.push(next);
        }
        last = Some(next);
    }
    out
}

impl Tray for Explorer {
    fn windows(&self) -> Vec<HWND> {
        let mut out = explorer_windows(w!("Shell_TrayWnd"));
        if !out.is_empty() {
            out.extend(explorer_windows(w!("Shell_SecondaryTrayWnd")));
        }
        out
    }

    fn state(&self, main: HWND) -> u32 {
        unsafe { SHAppBarMessage(ABM_GETSTATE, &mut appbar(main, 0)) as u32 }
    }

    fn set_state(&self, main: HWND, state: u32) {
        unsafe { SHAppBarMessage(ABM_SETSTATE, &mut appbar(main, state)) };
    }

    fn conceal(&self, tray: HWND, hidden: bool) {
        unsafe {
            // With an empty region, the reveal of auto-hide draws nothing.
            let region = hidden.then(|| CreateRectRgn(0, 0, 0, 0));
            SetWindowRgn(tray, region, true);
            let _ = ShowWindow(tray, if hidden { SW_HIDE } else { SW_SHOWNA });
        }
    }

    fn is_visible(&self, tray: HWND) -> bool {
        unsafe { IsWindowVisible(tray) }.as_bool()
    }

    fn free_edges(&self, trays: &[HWND]) {
        explorer_first(|| {
            for monitor in crate::monitor::monitors() {
                for edge in [ABE_LEFT, ABE_TOP, ABE_RIGHT, ABE_BOTTOM] {
                    let mut d = APPBARDATA {
                        cbSize: size_of::<APPBARDATA>() as u32,
                        uEdge: edge,
                        rc: monitor.rect,
                        ..Default::default()
                    };
                    let found = unsafe { SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut d) };
                    let bar = HWND(found as *mut _);
                    // Another program's auto-hide bar stays.
                    if !trays.contains(&bar) {
                        continue;
                    }
                    d.hWnd = bar;
                    d.lParam = LPARAM(0);
                    if unsafe { SHAppBarMessage(ABM_SETAUTOHIDEBAREX, &mut d) } == 0 {
                        log::warn!("taskbar: still listed as an auto-hide bar (edge {edge})");
                    } else {
                        log::info!("taskbar: taken off the auto-hide bars (edge {edge})");
                    }
                }
            }
        });
    }
}

/// Auto-hide releases the space the taskbar reserves; then it is hidden, and
/// taken off the auto-hide bars (`edges`: looked at even if nothing changed).
fn hide_with(t: &impl Tray, marker: &Path, edges: bool) {
    let trays = t.windows();
    let Some(&main) = trays.first() else {
        return;
    };
    if !marker.exists() {
        let written = marker
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(marker, t.state(main).to_string()));
        // Without it, restoring could not be guaranteed: nothing is touched.
        if written.is_err() {
            return;
        }
        t.set_state(main, ABS_AUTOHIDE);
    }
    let mut concealed = false;
    for &w in &trays {
        if t.is_visible(w) {
            t.conceal(w, true);
            concealed = true;
        }
    }
    if concealed || edges {
        t.free_edges(&trays);
    }
}

/// Puts the taskbar back if a marker says it was hidden.
fn restore_with(t: &impl Tray, marker: &Path) {
    let Ok(text) = std::fs::read_to_string(marker) else {
        return;
    };
    let trays = t.windows();
    // Explorer is restarting: it keeps auto-hide itself, the marker must stay.
    let Some(&main) = trays.first() else {
        return;
    };
    // Unreadable: Windows' default, always shown.
    let state = text.trim().parse().unwrap_or(0);
    // Explorer lists itself again as an auto-hide bar only when auto-hide
    // comes on.
    if state & ABS_AUTOHIDE != 0 {
        t.set_state(main, state & !ABS_AUTOHIDE);
    }
    t.set_state(main, state);
    for w in trays {
        t.conceal(w, false);
    }
    let _ = std::fs::remove_file(marker);
}

struct Wanted {
    marker: PathBuf,
    hidden: bool,
}

static WANTED: Mutex<Option<Wanted>> = Mutex::new(None);
/// The process is ending: nothing hides the taskbar any more.
static ENDING: AtomicBool = AtomicBool::new(false);

/// Hides the taskbar and keeps it hidden, or puts it back. `marker`: the file
/// that remembers its state. Returns at once: Explorer is never waited for.
pub fn set_hidden(hidden: bool, marker: PathBuf) {
    HIDDEN.store(hidden, Ordering::SeqCst);
    {
        let mut wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner());
        *wanted = Some(Wanted { marker, hidden });
    }
    static KEEPER: OnceLock<()> = OnceLock::new();
    KEEPER.get_or_init(|| {
        guard_exits();
        let _ = std::thread::Builder::new()
            .name("taskbar".into())
            .spawn(|| unsafe { keep() });
    });
}

/// Puts the taskbar back: the process is ending.
pub fn restore() {
    ENDING.store(true, Ordering::SeqCst);
    let wanted = match WANTED.try_lock() {
        Ok(w) => w,
        Err(TryLockError::Poisoned(e)) => e.into_inner(),
        // Being hidden right now: wait for it to finish.
        Err(TryLockError::WouldBlock) => WANTED.lock().unwrap_or_else(|e| e.into_inner()),
    };
    if let Some(w) = wanted.as_ref() {
        restore_with(&Explorer, &w.marker);
    }
}

/// Puts the taskbar back from a marker an earlier run left (the
/// uninstaller's `--restore-taskbar`): nothing else of the module runs.
pub fn restore_marker(marker: &Path) {
    restore_with(&Explorer, marker);
}

/// What is wanted, done; the first time, after a restore (a previous run may
/// have been killed).
fn check(first: bool) {
    let wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner());
    if ENDING.load(Ordering::SeqCst) {
        return;
    }
    let Some(w) = wanted.as_ref() else { return };
    if first || !w.hidden {
        restore_with(&Explorer, &w.marker);
    }
    if w.hidden {
        static CHECKS: AtomicU32 = AtomicU32::new(0);
        let edges = first
            || CHECKS
                .fetch_add(1, Ordering::Relaxed)
                .is_multiple_of(EDGES_EVERY);
        hide_with(&Explorer, &w.marker, edges);
    }
}

fn guard_exits() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        previous(info);
    }));
    unsafe extern "system" fn on_ctrl(_: u32) -> BOOL {
        restore();
        false.into()
    }
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(on_ctrl), true);
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => check(false),
        WM_ENDSESSION if w.0 != 0 => restore(),
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    LRESULT(0)
}

/// The thread that keeps the taskbar hidden. Its window, never shown, is told
/// of the end of the session (message-only windows are not).
unsafe fn keep() {
    unsafe {
        check(true);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: w!("GlintTaskbarKeeper"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.lpszClassName,
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        ) else {
            return;
        };
        SetTimer(Some(hwnd), 1, CHECK, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        state: RefCell<u32>,
        hidden: RefCell<Vec<bool>>,
        states: RefCell<Vec<u32>>,
        freed: RefCell<u32>,
    }

    impl Fake {
        fn new(bars: usize, state: u32) -> Self {
            Fake {
                state: RefCell::new(state),
                hidden: RefCell::new(vec![false; bars]),
                states: RefCell::default(),
                freed: RefCell::new(0),
            }
        }
    }

    impl Tray for Fake {
        fn windows(&self) -> Vec<HWND> {
            (1..=self.hidden.borrow().len())
                .map(|i| HWND(i as _))
                .collect()
        }
        fn state(&self, _: HWND) -> u32 {
            *self.state.borrow()
        }
        fn set_state(&self, _: HWND, s: u32) {
            *self.state.borrow_mut() = s;
            self.states.borrow_mut().push(s);
        }
        fn conceal(&self, w: HWND, hidden: bool) {
            self.hidden.borrow_mut()[w.0 as usize - 1] = hidden;
        }
        fn is_visible(&self, w: HWND) -> bool {
            !self.hidden.borrow()[w.0 as usize - 1]
        }
        fn free_edges(&self, _: &[HWND]) {
            *self.freed.borrow_mut() += 1;
        }
    }

    const ON_TOP: u32 = 2;

    fn marker(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glint-taskbar-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("taskbar.txt")
    }

    #[test]
    fn hidden_then_put_back() {
        let (m, t) = (marker("cycle"), Fake::new(2, ON_TOP));
        // Twice: auto-hide is never taken for the original state.
        hide_with(&t, &m, false);
        hide_with(&t, &m, false);
        assert_eq!(*t.state.borrow(), ABS_AUTOHIDE);
        assert_eq!(*t.hidden.borrow(), [true, true]);
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ON_TOP);
        assert_eq!(*t.hidden.borrow(), [false, false]);
        assert!(!m.exists());
    }

    #[test]
    fn a_bar_explorer_showed_is_hidden_again() {
        let (m, t) = (marker("again"), Fake::new(2, 0));
        hide_with(&t, &m, false);
        t.hidden.borrow_mut()[1] = false;
        hide_with(&t, &m, false);
        assert_eq!(*t.hidden.borrow(), [true, true]);
        restore_with(&t, &m);
    }

    #[test]
    fn without_a_marker_the_user_s_setting_stays() {
        let t = Fake::new(1, ABS_AUTOHIDE);
        restore_with(&t, &marker("none"));
        assert_eq!(*t.state.borrow(), ABS_AUTOHIDE);
    }

    #[test]
    fn explorer_restarting_keeps_the_marker() {
        let (m, t) = (marker("explorer"), Fake::new(1, ON_TOP));
        hide_with(&t, &m, false);
        restore_with(&Fake::new(0, 0), &m);
        assert!(m.exists());
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), ON_TOP);
    }

    #[test]
    fn an_unreadable_marker_shows_the_taskbar() {
        let (m, t) = (marker("garbage"), Fake::new(1, ON_TOP));
        hide_with(&t, &m, false);
        std::fs::write(&m, "garbage").unwrap();
        restore_with(&t, &m);
        assert_eq!(*t.state.borrow(), 0);
        assert!(!t.hidden.borrow()[0]);
    }

    #[test]
    fn a_hidden_taskbar_leaves_the_auto_hide_bars() {
        let (m, t) = (marker("edges"), Fake::new(1, ON_TOP));
        hide_with(&t, &m, false);
        assert_eq!(*t.freed.borrow(), 1);
        // Nothing changed: not asked again, unless it is time to look.
        hide_with(&t, &m, false);
        assert_eq!(*t.freed.borrow(), 1);
        hide_with(&t, &m, true);
        assert_eq!(*t.freed.borrow(), 2);
        restore_with(&t, &m);
    }

    #[test]
    fn a_taskbar_that_hid_itself_lists_itself_again() {
        let (m, t) = (marker("relist"), Fake::new(1, ABS_AUTOHIDE));
        hide_with(&t, &m, false);
        t.states.borrow_mut().clear();
        restore_with(&t, &m);
        // Off, then on again.
        assert_eq!(*t.states.borrow(), [0, ABS_AUTOHIDE]);
    }
}
