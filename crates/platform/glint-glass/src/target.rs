// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Where the glass is on screen, and what it has to capture.

use glint_platform::{RECT, monitor_at};
use parking_lot::Mutex;

use crate::pacing::poke;
use crate::windows_pair::{DOCK, PANES, pane};

/// Where the glass goes, from the dock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// The dock window's client area (= the glass window's), screen px.
    pub client: RECT,
    /// Its monitor, screen px.
    pub monitor: RECT,
    /// Its scale (1.0 = 96 dpi).
    pub scale: f64,
}

static TARGET: [Mutex<Option<Target>>; PANES] = [Mutex::new(None), Mutex::new(None)];

/// The dock moved or showed (`Some`), or is hidden (`None`: nothing captured).
pub fn set_target(t: Option<Target>) {
    set_target_of(DOCK, t);
}

pub(crate) fn set_target_of(pane: usize, t: Option<Target>) {
    let mut cur = TARGET[pane].lock();
    if *cur != t {
        *cur = t;
        drop(cur);
        poke();
    }
}

pub(crate) fn target() -> Option<Target> {
    *TARGET[pane()].lock()
}

/// Extra pixels captured around the surfaces (logical px), for refraction and blur.
const MARGIN: f64 = 18.0;

/// What the glass needs under it: the surfaces at rest plus the margin (down
/// to the window's bottom for those that slide away), on the monitor. The
/// dock window covers the screen; only this part is captured.
pub(crate) fn capture_rect(
    t: &Target,
    surfaces: (f32, f32, f32, f32),
    slides: bool,
    dpr: f32,
) -> RECT {
    let (l, top, r, b) = surfaces;
    let k = dpr as f64;
    let m = (MARGIN * k).round() as i32;
    let px = |v: f32| (v as f64 * k).round() as i32;
    let top = t.client.top + px(top);
    // What slides goes out by the edge it is the closest to.
    let up = slides && top - t.client.top < t.client.bottom - t.client.top - px(b);
    let bottom = if slides && !up {
        t.client.bottom
    } else {
        t.client.top + px(b)
    };
    RECT {
        left: (t.client.left + px(l) - m).max(t.monitor.left),
        top: (if up { t.client.top } else { top } - m).max(t.monitor.top),
        right: (t.client.left + px(r) + m).min(t.monitor.right),
        bottom: (bottom + m).min(t.monitor.bottom),
    }
}

pub(crate) fn target_monitor(t: &Target) -> isize {
    let (x, y) = (
        (t.client.left + t.client.right) / 2,
        (t.client.top + t.client.bottom) / 2,
    );
    monitor_at(x, y).map(|m| m.handle).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_covers_the_surfaces_and_margin_within_the_monitor() {
        let t = Target {
            client: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            },
            monitor: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
            scale: 1.5,
        };
        // A popover 100..300 x 400..600 (logical), at 1.5: 150..450 x 600..900, +27.
        let r = capture_rect(&t, (100.0, 400.0, 300.0, 600.0), false, 1.5);
        assert_eq!((r.left, r.top, r.right, r.bottom), (123, 573, 477, 927));
        // A sliding pill: down to the window's bottom (+ margin, within the monitor).
        let r = capture_rect(&t, (100.0, 600.0, 300.0, 650.0), true, 1.5);
        assert_eq!(r.bottom, 1067);
    }
}
