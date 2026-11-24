//! Intelligent hiding, like the macOS Dock set to hide automatically:
//! nothing is reserved at the bottom of the screen, so maximized and
//! full-screen windows use all of it. The dock slides away while the active
//! window overlaps it, and comes back when that window moves away, when the
//! desktop gets focus, or when the cursor is pushed against the bottom edge
//! under the dock ("peek"). A peeked dock stays while the cursor is on it.
//! While the focused window is full screen (a game, a video, F11), the dock
//! never peeks: pushing the cursor against the edge must not pop it over the game.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GWL_STYLE, GetAncestor, GetClassNameW, GetCursorPos, GetForegroundWindow,
    GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindowVisible, WS_CAPTION,
};

use super::{DockGeometry, Edge, dock, events, set_hidden, state};

/// Without the event hooks (they failed to start): ask this often, as before.
const POLL: Duration = Duration::from_millis(100);
/// With the hooks: a slow safety tick, for anything no event reports.
const SAFETY: Duration = Duration::from_millis(1000);
/// While a peeked dock is up: how often to check the cursor is still on it.
const PEEK_CHECK: Duration = Duration::from_millis(50);
/// "Covered" must hold this long before acting, so a window dragged across
/// the dock's edge, or a maximize animation, does not make it flicker.
const SETTLE: Duration = Duration::from_millis(80);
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
        let mut changed_at = Instant::now();
        let mut peeking = false;
        let mut away_since: Option<Instant> = None;
        // First event since the dock last matched what is on screen: how long
        // it took to react is measured from here.
        let mut trigger: Option<Instant> = None;
        let mut timeout = POLL;
        loop {
            let woke = events::DODGE.wait(timeout);
            if trigger.is_none() {
                trigger = woke;
            }
            let base = if events::running() { SAFETY } else { POLL };
            timeout = base;
            // Hides or shows, recording the reaction time when an event caused it.
            let act = |hide: bool, trigger: &mut Option<Instant>| {
                if let Some(t) = trigger.take() {
                    crate::stats::record_reaction(t.elapsed());
                }
                set_hidden(hide);
            };

            let (geometry, hold, hidden, reserve) = {
                let s = state().lock();
                let expanded = s.shape.as_ref().is_some_and(|x| x.expanded);
                (
                    s.geometry,
                    expanded || s.interactive || s.moving || !s.shown,
                    s.hidden,
                    s.reserve,
                )
            };
            let Some(g) = geometry else { continue };
            // Gallery, edit mode, screen switch: the dock must stay put.
            if hold {
                if hidden {
                    set_hidden(false);
                }
                peeking = false;
                away_since = None;
                trigger = None;
                continue;
            }

            // Space reserved: windows stop above the dock, so it stays shown,
            // except under a full-screen app (a game, a video, F11).
            if reserve {
                let fullscreen = foreground_fullscreen(g.monitor);
                if fullscreen != hidden {
                    act(fullscreen, &mut trigger);
                } else {
                    trigger = None;
                }
                peeking = false;
                away_since = None;
                continue;
            }

            let covered = covered(g.dock);
            let fullscreen = covered && foreground_fullscreen(g.monitor);
            let now = Instant::now();
            if covered != last {
                last = covered;
                changed_at = now;
            }
            let steady = now.duration_since(changed_at);
            let settled = steady >= SETTLE;
            if !settled {
                // No event will come when it settles: look again then.
                timeout = timeout.min(SETTLE - steady);
            }

            let mut pt = POINT::default();
            let cursor = unsafe { GetCursorPos(&mut pt) }.is_ok().then_some(pt);
            let margin = (MARGIN * g.scale).round() as i32;

            if hidden {
                away_since = None;
                if !fullscreen && cursor.is_some_and(|p| at_edge(p, &g, margin)) {
                    peeking = covered;
                    act(false, &mut trigger);
                } else if settled && !covered {
                    peeking = false;
                    act(false, &mut trigger);
                } else if settled {
                    trigger = None; // hidden and covered: nothing to do
                }
                continue;
            }

            if !covered || !settled {
                if !covered {
                    peeking = false;
                    away_since = None;
                    if settled {
                        trigger = None; // shown and uncovered: nothing to do
                    }
                }
                continue;
            }
            // Covered and visible: just covered, or peeked by the user.
            if !fullscreen && cursor.is_some_and(|p| near_dock(p, &g, margin)) {
                away_since = None;
                if peeking {
                    timeout = timeout.min(PEEK_CHECK);
                }
                continue;
            }
            let linger = if peeking && !fullscreen {
                PEEK_LINGER
            } else {
                Duration::ZERO
            };
            let since = *away_since.get_or_insert(now);
            let away = now.duration_since(since);
            if away >= linger {
                peeking = false;
                away_since = None;
                if linger > Duration::ZERO {
                    trigger = None; // the user's own linger, not a reaction delay
                }
                act(true, &mut trigger);
            } else {
                timeout = timeout.min(linger - away);
            }
        }
    });
}

/// Cursor pushed against the dock's screen edge (bottom or top), under the dock.
fn at_edge(p: POINT, g: &DockGeometry, margin: i32) -> bool {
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
fn near_dock(p: POINT, g: &DockGeometry, margin: i32) -> bool {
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

/// Is the focused window full screen on the dock's monitor? It covers the whole
/// monitor and has no title bar (games, video players, F11 in a browser). A
/// maximized window keeps its title bar, so it is not full screen: peeking works.
fn foreground_fullscreen(monitor: RECT) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == dock() {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return false;
        }
        let covers = covers_monitor(&r, &monitor);
        let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
        covers && style & WS_CAPTION.0 != WS_CAPTION.0 && overlaps(fg, monitor)
    }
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
        if DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok()
            && cloaked != 0
        {
            return false;
        }
        // The visible frame, without the invisible resize borders of GetWindowRect.
        let mut r = RECT::default();
        let size = std::mem::size_of::<RECT>() as u32;
        if DwmGetWindowAttribute(
            w,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size,
        )
        .is_err()
            && GetWindowRect(w, &mut r).is_err()
        {
            return false;
        }
        rects_overlap(&r, &d)
    }
}

/// Strict overlap: rectangles that only touch along an edge do not overlap
/// (a window snapped right above the dock leaves it shown).
pub(crate) fn rects_overlap(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

/// A window rect covering a whole monitor (with or without spill-over).
pub(crate) fn covers_monitor(r: &RECT, monitor: &RECT) -> bool {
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

    /// A dock centred at the bottom of `monitor`.
    fn geometry(monitor: RECT, edge: Edge) -> DockGeometry {
        let cx = (monitor.left + monitor.right) / 2;
        let dock = match edge {
            Edge::Bottom => rect(cx - 300, monitor.bottom - 80, cx + 300, monitor.bottom - 10),
            Edge::Top => rect(cx - 300, monitor.top + 10, cx + 300, monitor.top + 80),
        };
        DockGeometry {
            dock,
            bounds: dock,
            edge,
            origin: (monitor.left, monitor.top),
            monitor,
            scale: 1.0,
        }
    }

    const PRIMARY: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    /// A second screen to the right, taller and lower (mixed layouts are common).
    const RIGHT: RECT = RECT {
        left: 1920,
        top: 200,
        right: 4480,
        bottom: 1640,
    };

    #[test]
    fn edge_peek_only_under_the_dock_on_its_screen() {
        let g = geometry(PRIMARY, Edge::Bottom);
        assert!(at_edge(POINT { x: 960, y: 1079 }, &g, 0));
        assert!(!at_edge(POINT { x: 960, y: 1000 }, &g, 0), "above the edge");
        assert!(
            !at_edge(POINT { x: 50, y: 1079 }, &g, 0),
            "edge but far from the dock"
        );
        assert!(
            !at_edge(POINT { x: 2500, y: 1639 }, &g, 0),
            "another screen's edge"
        );
    }

    #[test]
    fn edge_peek_on_a_secondary_screen_with_offsets() {
        let g = geometry(RIGHT, Edge::Bottom);
        assert!(at_edge(POINT { x: 3200, y: 1639 }, &g, 0));
        assert!(
            !at_edge(POINT { x: 960, y: 1079 }, &g, 0),
            "the primary's edge does not count"
        );
    }

    #[test]
    fn edge_peek_when_the_dock_is_on_top() {
        let g = geometry(RIGHT, Edge::Top);
        assert!(at_edge(POINT { x: 3200, y: 200 }, &g, 0));
        assert!(!at_edge(POINT { x: 3200, y: 1639 }, &g, 0));
    }

    #[test]
    fn near_dock_includes_the_gap_to_the_edge() {
        let g = geometry(PRIMARY, Edge::Bottom);
        assert!(
            near_dock(POINT { x: 960, y: 1075 }, &g, 0),
            "between the dock and the edge"
        );
        assert!(near_dock(POINT { x: 960, y: 1000 }, &g, 0), "on the dock");
        assert!(!near_dock(POINT { x: 960, y: 900 }, &g, 0));
        assert!(
            near_dock(POINT { x: 960, y: 990 }, &g, 12),
            "the margin widens it"
        );
    }

    #[test]
    fn touching_is_not_overlapping() {
        let dock = rect(660, 1000, 1260, 1070);
        assert!(rects_overlap(&rect(0, 0, 1920, 1001), &dock));
        assert!(
            !rects_overlap(&rect(0, 0, 1920, 1000), &dock),
            "snapped right above"
        );
        assert!(
            !rects_overlap(&rect(1920, 0, 3840, 1080), &dock),
            "on the next screen"
        );
    }

    #[test]
    fn fullscreen_means_the_whole_monitor() {
        assert!(covers_monitor(&rect(0, 0, 1920, 1080), &PRIMARY));
        assert!(
            covers_monitor(&rect(-8, -8, 1928, 1088), &PRIMARY),
            "maximized spill-over"
        );
        assert!(
            !covers_monitor(&rect(0, 0, 1920, 1040), &PRIMARY),
            "work area only"
        );
        assert!(covers_monitor(&RIGHT, &RIGHT));
        assert!(!covers_monitor(&PRIMARY, &RIGHT));
    }
}
