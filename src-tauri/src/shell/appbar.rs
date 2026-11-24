//! Glint as an official Windows app bar (`SHAppBarMessage`), the way the
//! taskbar and other docks declare themselves to the shell.
//!
//! Registered, the dock window receives the shell's notifications on
//! `CALLBACK`:
//! - `ABN_FULLSCREENAPP`: a full-screen app opened or closed. Wakes the
//!   dodge logic at once (which still checks the dock's own monitor).
//! - `ABN_POSCHANGED`: another app bar moved or resized: re-place the dock.
//! - `ABN_STATECHANGE`: the taskbar's auto-hide / on-top state changed.
//!
//! With "Reserve space" on, it also reserves a strip along its edge
//! (`ABM_QUERYPOS` / `ABM_SETPOS`), so maximized windows stop above the dock,
//! like the Windows taskbar, and the dock stays shown (except over a
//! full-screen app). Off (the default), nothing is reserved: the bar's
//! rectangle is empty and the dock slides away over maximized windows.
//!
//! Explorer forgets app bars when it restarts: `TaskbarCreated` re-registers.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_TOP, ABM_ACTIVATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
    ABM_WINDOWPOSCHANGED, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{RegisterWindowMessageW, WM_APP};

use super::Edge;

/// The shell's notifications arrive as this message on the dock window.
pub const CALLBACK: u32 = WM_APP + 0x47;
const ABN_STATECHANGE: usize = 0;
const ABN_POSCHANGED: usize = 1;
const ABN_FULLSCREENAPP: usize = 2;

static REGISTERED: AtomicBool = AtomicBool::new(false);
/// "TaskbarCreated", broadcast when Explorer (re)starts.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Last strip given to `ABM_SETPOS`: only call it again when it changes,
/// since every change makes Windows recompute the work area and broadcast it.
static RESERVED: Mutex<Option<(u32, RECT)>> = Mutex::new(None);

fn data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: CALLBACK,
        ..Default::default()
    }
}

/// Registers the dock (UI thread, from `shell::init`, and again after Explorer restarts).
pub fn register(hwnd: HWND) {
    if TASKBAR_CREATED.load(Ordering::Relaxed) == 0 {
        let id = unsafe { RegisterWindowMessageW(windows::core::w!("TaskbarCreated")) };
        TASKBAR_CREATED.store(id, Ordering::Relaxed);
    }
    let mut d = data(hwnd);
    let ok = unsafe { SHAppBarMessage(ABM_NEW, &mut d) } != 0;
    REGISTERED.store(ok, Ordering::Relaxed);
    *RESERVED.lock() = None;
    if ok {
        log::info!("appbar: registered with the shell");
    } else {
        log::warn!("appbar: the shell refused the registration");
    }
}

/// Unregisters (cleanup). Releases any reserved space. Safe from any thread.
pub fn remove(hwnd: HWND) {
    if REGISTERED.swap(false, Ordering::Relaxed) {
        let mut d = data(hwnd);
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut d) };
        *RESERVED.lock() = None;
    }
}

pub fn is_taskbar_created(msg: u32) -> bool {
    let id = TASKBAR_CREATED.load(Ordering::Relaxed);
    id != 0 && msg == id
}

/// The window was activated or moved: the shell asks app bars to say so.
pub fn on_activate(hwnd: HWND) {
    if REGISTERED.load(Ordering::Relaxed) {
        let mut d = data(hwnd);
        unsafe { SHAppBarMessage(ABM_ACTIVATE, &mut d) };
    }
}

pub fn on_window_pos_changed(hwnd: HWND) {
    if REGISTERED.load(Ordering::Relaxed) {
        let mut d = data(hwnd);
        unsafe { SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut d) };
    }
}

/// What a notification asks the shell module to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Notice {
    /// Re-place the dock (another bar moved, or the taskbar changed state).
    Reapply,
    /// A full-screen app opened (`true`) or closed.
    FullScreen(bool),
    Ignore,
}

pub fn notice(wparam: usize, lparam: isize) -> Notice {
    match wparam {
        ABN_POSCHANGED | ABN_STATECHANGE => Notice::Reapply,
        ABN_FULLSCREENAPP => Notice::FullScreen(lparam != 0),
        _ => Notice::Ignore,
    }
}

/// The strip to reserve along `edge` of `monitor` for a dock at `dock`
/// (physical px): from the screen edge to the far side of the pill.
pub fn reserve_rect(edge: Edge, monitor: RECT, dock: RECT) -> RECT {
    match edge {
        Edge::Bottom => RECT {
            top: dock.top.clamp(monitor.top, monitor.bottom),
            ..monitor
        },
        Edge::Top => RECT {
            bottom: dock.bottom.clamp(monitor.top, monitor.bottom),
            ..monitor
        },
    }
}

/// Rows the dock window spans. The window covers the work area, except on
/// its own edge while space is reserved: the work area then stops at the
/// reserved strip, and the window must still reach the screen edge.
pub fn window_span(edge: Edge, reserving: bool, monitor: RECT, work: RECT) -> (i32, i32) {
    match (reserving, edge) {
        (true, Edge::Bottom) => (work.top, monitor.bottom),
        (true, Edge::Top) => (monitor.top, work.bottom),
        (false, _) => (work.top, work.bottom),
    }
}

/// Reserves `strip` (or releases the space with `None`). The shell may move
/// the strip off other bars (a visible taskbar on the same edge).
pub fn reserve(hwnd: HWND, edge: Edge, strip: Option<RECT>) {
    if !REGISTERED.load(Ordering::Relaxed) {
        return;
    }
    let ab_edge = match edge {
        Edge::Bottom => ABE_BOTTOM,
        Edge::Top => ABE_TOP,
    };
    // Releasing: an empty rectangle on the edge.
    let want = strip.unwrap_or_default();
    {
        let last = RESERVED.lock();
        if last
            .as_ref()
            .is_some_and(|(e, r)| *e == ab_edge && *r == want)
            || (strip.is_none() && last.is_none())
        {
            return;
        }
    }
    let mut d = data(hwnd);
    d.uEdge = ab_edge;
    d.rc = want;
    if strip.is_some() {
        let thickness = want.bottom - want.top;
        unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut d) };
        // QUERYPOS may move the edge we sit on: keep the thickness from there.
        match edge {
            Edge::Bottom => d.rc.top = d.rc.bottom - thickness,
            Edge::Top => d.rc.bottom = d.rc.top + thickness,
        }
    }
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut d) };
    log::info!(
        "appbar: {} ({} px)",
        if strip.is_some() {
            "reserving space"
        } else {
            "released space"
        },
        d.rc.bottom - d.rc.top
    );
    *RESERVED.lock() = strip.map(|_| (ab_edge, want));
}

#[cfg(test)]
mod tests {
    use super::*;

    const MON: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn notices_map_to_actions() {
        assert_eq!(notice(ABN_FULLSCREENAPP, 1), Notice::FullScreen(true));
        assert_eq!(notice(ABN_FULLSCREENAPP, 0), Notice::FullScreen(false));
        assert_eq!(notice(ABN_POSCHANGED, 0), Notice::Reapply);
        assert_eq!(notice(ABN_STATECHANGE, 0), Notice::Reapply);
        assert_eq!(notice(3, 0), Notice::Ignore, "window arrange");
    }

    #[test]
    fn reserved_strip_reaches_from_the_edge_to_the_pill() {
        let dock = RECT {
            left: 660,
            top: 1000,
            right: 1260,
            bottom: 1070,
        };
        assert_eq!(
            reserve_rect(Edge::Bottom, MON, dock),
            RECT {
                left: 0,
                top: 1000,
                right: 1920,
                bottom: 1080
            }
        );
        let top_dock = RECT {
            left: 660,
            top: 10,
            right: 1260,
            bottom: 80,
        };
        assert_eq!(
            reserve_rect(Edge::Top, MON, top_dock),
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 80
            }
        );
    }

    #[test]
    fn reserved_strip_stays_on_its_monitor() {
        let second = RECT {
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
        let r = reserve_rect(Edge::Bottom, second, dock);
        assert_eq!((r.left, r.right, r.bottom), (1920, 4480, 1640));
        assert_eq!(r.top, 1560);
        // A dock rect off the monitor (stale geometry) never reserves outside it.
        let off = RECT { top: -50, ..dock };
        assert_eq!(reserve_rect(Edge::Bottom, second, off).top, 200);
    }

    #[test]
    fn window_still_reaches_the_edge_while_reserving() {
        // Work area after reserving 80 px at the bottom.
        let work = RECT {
            bottom: 1000,
            ..MON
        };
        assert_eq!(window_span(Edge::Bottom, true, MON, work), (0, 1080));
        assert_eq!(
            window_span(Edge::Bottom, false, MON, work),
            (0, 1000),
            "a visible taskbar is not covered"
        );
        let work_top = RECT { top: 80, ..MON };
        assert_eq!(window_span(Edge::Top, true, MON, work_top), (0, 1080));
    }
}
