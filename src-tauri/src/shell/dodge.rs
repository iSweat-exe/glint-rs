//! Intelligent hiding, like the macOS Dock set to hide automatically:
//! nothing is reserved at the bottom of the screen, so maximized and
//! full-screen windows use all of it. The dock slides away while the active
//! window overlaps it, and comes back when that window moves away, when the
//! desktop gets focus, or when the cursor is pushed against the bottom edge
//! under the dock ("peek"). A peeked dock stays while the cursor is on it.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowRect, IsIconic, IsWindowVisible,
    GA_ROOTOWNER,
};

use super::{dock, set_hidden, state, Edge, GlassTarget};

const POLL: Duration = Duration::from_millis(100);
/// Consecutive identical readings before acting, so a window dragged across
/// the dock's edge does not make it flicker.
const SETTLE: u32 = 2;
/// Distance from the bottom edge (physical px) that counts as "pushing" it.
const EDGE: i32 = 2;
/// Extra room around the dock (CSS px) the cursor may use without dismissing it.
const MARGIN: f64 = 18.0;
/// How long a peeked dock waits after the cursor left before sliding away again.
const PEEK_LINGER: Duration = Duration::from_millis(450);

/// Shell surfaces that may be foreground without being "a window over the dock".
const IGNORED_CLASSES: &[&str] = &[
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

pub fn spawn() {
    std::thread::spawn(|| {
        let mut last = false;
        let mut streak = 0u32;
        let mut peeking = false;
        let mut away_since: Option<Instant> = None;
        loop {
            std::thread::sleep(POLL);
            let (glass, hold, hidden) = {
                let s = state().lock();
                let expanded = s.shape.as_ref().is_some_and(|x| x.expanded);
                (s.glass, expanded || s.interactive || s.moving || !s.shown, s.hidden)
            };
            let Some(g) = glass else { continue };
            // Gallery, edit mode, screen switch: the dock must stay put.
            if hold {
                if hidden {
                    set_hidden(false);
                }
                streak = 0;
                peeking = false;
                away_since = None;
                continue;
            }

            let covered = covered(g.dock);
            if covered == last {
                streak = streak.saturating_add(1);
            } else {
                last = covered;
                streak = 1;
            }
            let settled = streak >= SETTLE;

            let mut pt = POINT::default();
            let cursor = unsafe { GetCursorPos(&mut pt) }.is_ok().then_some(pt);
            let margin = (MARGIN * g.scale).round() as i32;

            if hidden {
                away_since = None;
                if cursor.is_some_and(|p| at_edge(p, &g, margin)) {
                    peeking = covered;
                    set_hidden(false);
                } else if settled && !covered {
                    peeking = false;
                    set_hidden(false);
                }
                continue;
            }

            if !covered || !settled {
                if !covered {
                    peeking = false;
                    away_since = None;
                }
                continue;
            }
            // Covered and visible: just covered, or peeked by the user.
            if cursor.is_some_and(|p| near_dock(p, &g, margin)) {
                away_since = None;
                continue;
            }
            let linger = if peeking { PEEK_LINGER } else { Duration::ZERO };
            let since = *away_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= linger {
                peeking = false;
                away_since = None;
                set_hidden(true);
            }
        }
    });
}

/// Cursor pushed against the dock's screen edge (bottom or top), under the dock.
fn at_edge(p: POINT, g: &GlassTarget, margin: i32) -> bool {
    let m = g.monitor;
    let on_screen = p.x >= m.left && p.x < m.right && p.y >= m.top && p.y < m.bottom;
    let in_span = p.x >= g.dock.left - margin && p.x < g.dock.right + margin;
    let pushing = match g.edge {
        Edge::Bottom => p.y >= m.bottom.min(g.dock.bottom + margin) - 1 - EDGE,
        Edge::Top => p.y <= m.top.max(g.dock.top - margin) + EDGE,
    };
    on_screen && in_span && pushing
}

/// Cursor on the dock (or close to it, up to the screen edge it sits on).
fn near_dock(p: POINT, g: &GlassTarget, margin: i32) -> bool {
    let in_span = p.x >= g.dock.left - margin && p.x < g.dock.right + margin;
    in_span
        && match g.edge {
            Edge::Bottom => p.y >= g.dock.top - margin && p.y < g.monitor.bottom,
            Edge::Top => p.y >= g.monitor.top && p.y < g.dock.bottom + margin,
        }
}

/// Does the active window (or the window that owns it, for dialogs) overlap the dock?
fn covered(dock_rect: RECT) -> bool {
    let fg = unsafe { GetForegroundWindow() };
    if fg.0.is_null() || fg == dock() {
        return false;
    }
    let owner = unsafe { GetAncestor(fg, GA_ROOTOWNER) };
    overlaps(fg, dock_rect) || (!owner.0.is_null() && owner != fg && overlaps(owner, dock_rect))
}

fn overlaps(w: HWND, d: RECT) -> bool {
    unsafe {
        if w == dock() || !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() {
            return false;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(w, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if IGNORED_CLASSES.contains(&class.as_str()) {
            return false;
        }
        // Cloaked: suspended UWP apps, windows on another virtual desktop.
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok() && cloaked != 0 {
            return false;
        }
        // The visible frame, without the invisible resize borders of GetWindowRect.
        let mut r = RECT::default();
        let size = std::mem::size_of::<RECT>() as u32;
        if DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut _, size).is_err()
            && GetWindowRect(w, &mut r).is_err()
        {
            return false;
        }
        r.left < d.right && r.right > d.left && r.top < d.bottom && r.bottom > d.top
    }
}
