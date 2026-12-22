// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock as the desktop's shell: hiding the Windows taskbar, reserving
//! space as an official app bar.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Once, mpsc};

use glint_platform::{RECT, hwnd, taskbar, work_area};
use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, PostMessageW,
    RegisterClassW, RegisterWindowMessageW, TranslateMessage, WM_APP, WNDCLASSW, WS_EX_TOOLWINDOW,
    WS_POPUP,
};
use windows::core::w;

/// Hides Windows' taskbar (and keeps it hidden), or puts it back.
pub fn set_hide_taskbar(on: bool) {
    // Hidden, the work area is Glint's to set: the app bars step aside.
    HIDDEN.store(on, Ordering::SeqCst);
    for (index, strip) in STRIPS.lock().into_iter().enumerate() {
        app_bar(index, strip.filter(|_| !on));
    }
    if let Some(dir) = glint_core::paths::config_dir() {
        taskbar::set_hidden(on, dir.join("taskbar-state.txt"));
    }
}

/// Puts the desktop back as it was: Glint is ending.
pub fn restore() {
    reserve(None);
    reserve_top(None);
    taskbar::restore();
}

/// The uninstaller's `--restore-taskbar`: puts the taskbar back from the
/// marker, without starting the dock.
pub fn restore_taskbar_from_marker() {
    if let Some(dir) = glint_core::paths::config_dir() {
        taskbar::restore_marker(&dir.join("taskbar-state.txt"));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
}

/// A strip along an edge of a monitor (screen px).
pub type Strip = (Edge, RECT);

/// One app bar of Glint: what is wanted, what was last given to the shell
/// (every change makes Windows compute the work area again and tell every
/// window), and the hidden window that is the bar for the shell.
struct AppBar {
    wanted: Mutex<Option<Strip>>,
    given: Mutex<Option<Strip>>,
    window: AtomicIsize,
    started: Once,
}

impl AppBar {
    const fn new() -> Self {
        Self {
            wanted: Mutex::new(None),
            given: Mutex::new(None),
            window: AtomicIsize::new(0),
            started: Once::new(),
        }
    }
}

/// The dock's, and the top bar's.
static BARS: [AppBar; 2] = [AppBar::new(), AppBar::new()];
const DOCK: usize = 0;
const TOP: usize = 1;

const NOTICE: u32 = WM_APP + 0x47;
const APPLY: u32 = WM_APP + 0x48;

/// Reserves a strip of the screen for the dock (maximized windows stop
/// there), or none.
pub fn reserve(strip: Option<Strip>) {
    set(DOCK, strip);
}

/// The same for the bar at the top of the screen.
pub fn reserve_top(strip: Option<Strip>) {
    set(TOP, strip);
}

/// Glint's strips, and whether Windows' taskbar is hidden.
static STRIPS: Mutex<[Option<Strip>; 2]> = Mutex::new([None; 2]);
static HIDDEN: AtomicBool = AtomicBool::new(false);

fn set(index: usize, strip: Option<Strip>) {
    STRIPS.lock()[index] = strip;
    work_area::keep_free(index, strip.map(|(edge, r)| (edge == Edge::Top, r)));
    app_bar(index, strip.filter(|_| !HIDDEN.load(Ordering::SeqCst)));
}

fn app_bar(index: usize, strip: Option<Strip>) {
    let bar = &BARS[index];
    {
        let mut wanted = bar.wanted.lock();
        if *wanted == strip {
            return;
        }
        *wanted = strip;
    }
    if strip.is_some() {
        start(index);
    }
    let window = bar.window.load(Ordering::SeqCst);
    if window != 0 {
        unsafe {
            // Waited for: Glint may be ending.
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(hwnd(window), APPLY, None, None);
        }
    }
}

/// The strip along `edge` of `monitor` for a dock at `dock`: from the screen's
/// edge to the far side of the pill.
pub fn strip(edge: Edge, monitor: RECT, dock: RECT) -> Strip {
    let rect = match edge {
        Edge::Bottom => RECT {
            top: dock.top.clamp(monitor.top, monitor.bottom),
            ..monitor
        },
        Edge::Top => RECT {
            bottom: dock.bottom.clamp(monitor.top, monitor.bottom),
            ..monitor
        },
    };
    (edge, rect)
}

fn start(index: usize) {
    BARS[index].started.call_once(|| {
        let (ready, started) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("app-bar".into())
            .spawn(move || run(index, &ready));
        if thread.is_ok() {
            let _ = started.recv();
        }
    });
}

fn run(index: usize, ready: &mpsc::Sender<()>) {
    unsafe {
        let class = WNDCLASSW {
            lpszClassName: w!("GlintAppBar"),
            lpfnWndProc: Some(proc),
            ..Default::default()
        };
        // The second bar finds it registered.
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("GlintAppBar"),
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
        );
        match window {
            Ok(h) => BARS[index].window.store(h.0 as isize, Ordering::SeqCst),
            Err(e) => {
                log::warn!("app bar: {e}");
                let _ = ready.send(());
                return;
            }
        }
        let _ = ready.send(());
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// The bar a hidden window stands for.
fn bar_of(h: HWND) -> Option<&'static AppBar> {
    BARS.iter()
        .find(|b| b.window.load(Ordering::SeqCst) == h.0 as isize)
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            APPLY => {
                apply(h);
                LRESULT(0)
            }
            // Another bar moved, or the taskbar changed: ask for our place again.
            NOTICE => {
                const POSITION_CHANGED: usize = 1;
                if wparam.0 == POSITION_CHANGED {
                    let _ = PostMessageW(Some(h), APPLY, WPARAM(1), LPARAM(0));
                }
                LRESULT(0)
            }
            // Explorer forgets the app bars when it restarts.
            m if m == taskbar_created() => {
                if let Some(bar) = bar_of(h) {
                    *bar.given.lock() = None;
                }
                apply(h);
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wparam, lparam),
        }
    }
}

fn taskbar_created() -> u32 {
    use std::sync::OnceLock;
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

fn apply(h: HWND) {
    let Some(bar) = bar_of(h) else {
        return;
    };
    let wanted = *bar.wanted.lock();
    let mut given = bar.given.lock();
    if *given == wanted {
        return;
    }
    let mut d = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: h,
        uCallbackMessage: NOTICE,
        ..Default::default()
    };
    unsafe {
        let Some((edge, rect)) = wanted else {
            SHAppBarMessage(ABM_REMOVE, &mut d);
            log::info!("app bar: space released");
            *given = None;
            return;
        };
        if given.is_none() && SHAppBarMessage(ABM_NEW, &mut d) == 0 {
            // Refused when already registered, too: the position is set anyway.
            log::debug!("app bar: not registered anew");
        }
        d.uEdge = match edge {
            Edge::Bottom => ABE_BOTTOM,
            Edge::Top => ABE_TOP,
        };
        d.rc = rect;
        let thickness = rect.bottom - rect.top;
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        // The edge may be another bar's: the thickness is kept from there.
        match edge {
            Edge::Bottom => d.rc.top = d.rc.bottom - thickness,
            Edge::Top => d.rc.bottom = d.rc.top + thickness,
        }
        SHAppBarMessage(ABM_SETPOS, &mut d);
        log::info!("app bar: {thickness} px reserved");
    }
    *given = wanted;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_goes_from_the_edge_to_the_pill_and_stays_on_its_monitor() {
        let monitor = RECT {
            left: 1920,
            top: 200,
            right: 4480,
            bottom: 1640,
        };
        let dock = RECT {
            left: 2900,
            top: 1560,
            right: 3500,
            bottom: 1630,
        };
        let (_, r) = strip(Edge::Bottom, monitor, dock);
        assert_eq!((r.left, r.top, r.right, r.bottom), (1920, 1560, 4480, 1640));
        let (_, r) = strip(Edge::Top, monitor, dock);
        assert_eq!((r.top, r.bottom), (200, 1630));
        let off = RECT { top: -50, ..dock };
        assert_eq!(strip(Edge::Bottom, monitor, off).1.top, 200);
    }
}
