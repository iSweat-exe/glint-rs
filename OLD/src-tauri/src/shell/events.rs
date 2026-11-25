//! Windows tells the shell what changed, instead of being asked every 40 or
//! 100 ms.
//!
//! One thread owns:
//! - out-of-context WinEvent hooks (`SetWinEventHook`, no DLL injected
//!   anywhere): foreground changes, windows moved, resized, minimized, shown,
//!   hidden or cloaked (virtual desktops). They wake the dodge logic.
//! - raw mouse input on a message-only window (`RIDEV_INPUTSINK`): only
//!   cursor arrivals at, and departures from, a screen's top or bottom edge
//!   wake the dock (peek, screen following). Plain moves cost one
//!   `GetCursorPos` and a rectangle test.
//! - the taskbar watchdog: Explorer re-showing `Shell_TrayWnd` is caught by
//!   `EVENT_OBJECT_SHOW` and hidden again at once, instead of up to 120 ms later.
//!
//! Consumers wait on a `Signal` with a timeout, so their own timers (peek
//! linger, dwell) still run, and a slow safety tick covers anything missed.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::{RAWINPUTDEVICE, RIDEV_INPUTSINK, RegisterRawInputDevices};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART,
    EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART, GA_ROOT, GA_ROOTOWNER, GetAncestor,
    GetClassNameW, GetCursorPos, GetForegroundWindow, GetMessageW, HWND_MESSAGE, MSG, OBJID_WINDOW,
    RegisterClassW, TranslateMessage, WINDOW_EX_STYLE, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS, WM_INPUT, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::w;

/// A wake-up for one consumer thread. `notify` is cheap and coalesces: a
/// burst of events wakes the consumer once, carrying the earliest time.
pub struct Signal {
    pending: Mutex<Option<Instant>>,
    cv: Condvar,
}

impl Signal {
    pub const fn new() -> Self {
        Signal {
            pending: Mutex::new(None),
            cv: Condvar::new(),
        }
    }

    pub fn notify(&self) {
        let mut p = self.pending.lock();
        if p.is_none() {
            *p = Some(Instant::now());
        }
        self.cv.notify_one();
    }

    /// Waits for a notification or the timeout. Returns when the first
    /// pending event happened (for latency), `None` on timeout.
    pub fn wait(&self, timeout: Duration) -> Option<Instant> {
        let mut p = self.pending.lock();
        if p.is_none() {
            let _ = self.cv.wait_for(&mut p, timeout);
        }
        p.take()
    }
}

/// Window, focus and dock state changes, and the cursor at an edge: wakes `dodge`.
pub static DODGE: Signal = Signal::new();
/// Cursor reached or left a screen edge: wakes the screen follower.
pub static EDGE_FOLLOW: Signal = Signal::new();

/// The hooks are running: consumers may use long safety timeouts.
static RUNNING: AtomicBool = AtomicBool::new(false);

pub fn running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

/// How close to a screen's top or bottom edge (physical px) counts as "at the edge".
pub const EDGE_ZONE: i32 = 3;

/// Which edge of a monitor spanning `top..bottom` the cursor row `y` is at.
/// 1 = bottom, -1 = top, 0 = neither.
pub fn edge_of(y: i32, top: i32, bottom: i32) -> i32 {
    if y >= bottom - 1 - EDGE_ZONE {
        1
    } else if y <= top + EDGE_ZONE {
        -1
    } else {
        0
    }
}

// Cursor bookkeeping for the raw input handler (its thread only, atomics
// because the window procedure is a free function).
static LAST_EDGE: AtomicI32 = AtomicI32::new(0);
static MON_TOP: AtomicI32 = AtomicI32::new(0);
static MON_BOTTOM: AtomicI32 = AtomicI32::new(0);
static MON_LEFT: AtomicI32 = AtomicI32::new(i32::MAX);
static MON_RIGHT: AtomicI32 = AtomicI32::new(i32::MIN);
/// Throttle for moves along an edge (the dwell only needs a few readings).
static LAST_EDGE_NOTIFY: Mutex<Option<Instant>> = Mutex::new(None);

/// Monitors changed (from the dock's WM_DISPLAYCHANGE): forget the cached one.
pub fn invalidate_monitors() {
    MON_LEFT.store(i32::MAX, Ordering::Relaxed);
    MON_RIGHT.store(i32::MIN, Ordering::Relaxed);
}

fn monitor_rows(p: POINT) -> (i32, i32) {
    let (l, r) = (
        MON_LEFT.load(Ordering::Relaxed),
        MON_RIGHT.load(Ordering::Relaxed),
    );
    let (t, b) = (
        MON_TOP.load(Ordering::Relaxed),
        MON_BOTTOM.load(Ordering::Relaxed),
    );
    if p.x >= l && p.x < r && p.y >= t && p.y < b {
        return (t, b);
    }
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let rc: RECT = unsafe {
        let h = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(h, &mut mi).as_bool() {
            mi.rcMonitor
        } else {
            RECT::default()
        }
    };
    MON_LEFT.store(rc.left, Ordering::Relaxed);
    MON_RIGHT.store(rc.right, Ordering::Relaxed);
    MON_TOP.store(rc.top, Ordering::Relaxed);
    MON_BOTTOM.store(rc.bottom, Ordering::Relaxed);
    (rc.top, rc.bottom)
}

fn on_mouse_move() {
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) }.is_err() {
        return;
    }
    let (top, bottom) = monitor_rows(p);
    let edge = edge_of(p.y, top, bottom);
    let was = LAST_EDGE.swap(edge, Ordering::Relaxed);
    let now = Instant::now();
    let send = if edge != was {
        true
    } else if edge != 0 {
        let last = LAST_EDGE_NOTIFY.lock();
        last.is_none_or(|t| now.duration_since(t) >= Duration::from_millis(30))
    } else {
        false
    };
    if send {
        *LAST_EDGE_NOTIFY.lock() = Some(now);
        DODGE.notify();
        EDGE_FOLLOW.notify();
    }
}

unsafe extern "system" fn input_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if msg == WM_INPUT {
            on_mouse_move();
            // Raw input must still reach DefWindowProc so the system frees it.
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

fn is_tray(hwnd: HWND) -> bool {
    let mut class = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
    matches!(
        String::from_utf16_lossy(&class[..n]).as_str(),
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}

unsafe extern "system" fn win_event(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _: u32,
    _: u32,
) {
    unsafe {
        if id_object != OBJID_WINDOW.0 || id_child != 0 || hwnd.0.is_null() {
            return;
        }
        // Only top-level windows matter (not their buttons, carets, tooltips' parts).
        if GetAncestor(hwnd, GA_ROOT) != hwnd {
            return;
        }
        match event {
            EVENT_OBJECT_SHOW if is_tray(hwnd) => {
                super::taskbar_reshown();
                return;
            }
            // Location changes fire for every window that moves: only the active
            // window (or the window owning the active dialog) can cover the dock.
            EVENT_OBJECT_LOCATIONCHANGE => {
                let fg = GetForegroundWindow();
                if hwnd != fg && hwnd != GetAncestor(fg, GA_ROOTOWNER) {
                    return;
                }
            }
            _ => {}
        }
        DODGE.notify();
    }
}

/// Starts the events thread. If anything fails, `running()` stays false and
/// the consumers keep their old short polling intervals.
pub fn spawn() {
    std::thread::Builder::new()
        .name("shell-events".into())
        .spawn(|| unsafe {
            let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
            let ranges = [
                (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
                (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND),
                (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
                (EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE),
                (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
                (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
            ];
            let mut hooks = 0;
            for (min, max) in ranges {
                if !SetWinEventHook(min, max, None, Some(win_event), 0, 0, flags).is_invalid() {
                    hooks += 1;
                }
            }

            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class = w!("GlintShellEvents");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(input_proc),
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let sink = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!(""),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance.into()),
                None,
            );
            let mut mouse = false;
            if let Ok(sink) = sink {
                let dev = RAWINPUTDEVICE {
                    usUsagePage: 0x01,
                    usUsage: 0x02,
                    dwFlags: RIDEV_INPUTSINK,
                    hwndTarget: sink,
                };
                mouse =
                    RegisterRawInputDevices(&[dev], std::mem::size_of::<RAWINPUTDEVICE>() as u32)
                        .is_ok();
            }

            if hooks == ranges.len() && mouse {
                RUNNING.store(true, Ordering::Relaxed);
                log::info!("shell events: {hooks} window hooks and raw mouse input running");
            } else {
                log::warn!(
                    "shell events: {hooks}/{} hooks, mouse input {mouse}; falling back to polling",
                    ranges.len()
                );
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_of_a_1080p_screen() {
        assert_eq!(edge_of(1079, 0, 1080), 1);
        assert_eq!(edge_of(1076, 0, 1080), 1);
        assert_eq!(edge_of(1075, 0, 1080), 0);
        assert_eq!(edge_of(540, 0, 1080), 0);
        assert_eq!(edge_of(0, 0, 1080), -1);
        assert_eq!(edge_of(3, 0, 1080), -1);
        assert_eq!(edge_of(4, 0, 1080), 0);
    }

    #[test]
    fn edges_of_a_screen_above_the_primary() {
        assert_eq!(edge_of(-1, -1440, 0), 1);
        assert_eq!(edge_of(-1440, -1440, 0), -1);
    }

    #[test]
    fn signal_coalesces_and_keeps_the_earliest_time() {
        let s = Signal::new();
        s.notify();
        let first = *s.pending.lock();
        std::thread::sleep(Duration::from_millis(5));
        s.notify();
        assert_eq!(
            *s.pending.lock(),
            first,
            "a burst wakes once, timed from its first event"
        );
        assert_eq!(s.wait(Duration::from_millis(1)), first);
        assert_eq!(s.wait(Duration::from_millis(1)), None, "consumed");
    }

    #[test]
    fn signal_wakes_a_waiting_thread_quickly() {
        static S: Signal = Signal::new();
        let t = std::thread::spawn(|| {
            let start = Instant::now();
            let got = S.wait(Duration::from_secs(5));
            (got.is_some(), start.elapsed())
        });
        std::thread::sleep(Duration::from_millis(20));
        S.notify();
        let (woke, took) = t.join().unwrap();
        assert!(woke);
        assert!(
            took < Duration::from_secs(1),
            "woken by the event, not the timeout"
        );
    }
}
