// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The animations' frame rate: the screen's (VSync), or the limit chosen in
//! Settings.
//!
//! GPUI's own limit for windows that are not active (30 a second) is off for
//! Glint's windows, which are never active: this one stands in for it. Views
//! that move ask for their next frame here, not with
//! `Window::request_animation_frame`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use gpui::{EntityId, Window};

/// Frames a second at most; 0: the screen's.
static CAP: AtomicU32 = AtomicU32::new(0);
/// A frame this early is on time: the screen's frames do not come to the µs.
const SLACK: Duration = Duration::from_millis(1);

/// A view's frames under the limit.
struct Beat {
    due: Instant,
    /// A frame is on its way.
    pending: bool,
}

thread_local! {
    static BEATS: RefCell<HashMap<EntityId, Beat>> = RefCell::default();
}

/// Frames a second at most; 0 for the screen's (VSync).
pub fn set_cap(fps: u32) {
    CAP.store(fps, Ordering::Relaxed);
}

fn interval() -> Option<Duration> {
    let fps = CAP.load(Ordering::Relaxed);
    (fps > 0).then(|| Duration::from_secs(1) / fps)
}

/// The next frame of the view being drawn.
pub fn next_frame(window: &Window) {
    next_frame_of(window, window.current_view());
}

/// The next frame of `view`: the screen's next, or later under the limit.
pub fn next_frame_of(window: &Window, view: EntityId) {
    if interval().is_none() {
        window.on_next_frame(move |_, cx| cx.notify(view));
        return;
    }
    let asked = BEATS.with_borrow_mut(|beats| {
        let beat = beats.entry(view).or_insert_with(|| Beat {
            due: Instant::now(),
            pending: false,
        });
        std::mem::replace(&mut beat.pending, true)
    });
    if !asked {
        wait(window, view);
    }
}

fn wait(window: &Window, view: EntityId) {
    window.on_next_frame(move |window, cx| {
        let now = Instant::now();
        let ready = BEATS.with_borrow_mut(|beats| {
            let Some(beat) = beats.get_mut(&view) else {
                return true;
            };
            let next = interval().map_or(Some(now), |i| grant(beat.due, now, i));
            if let Some(next) = next {
                *beat = Beat {
                    due: next,
                    pending: false,
                };
            }
            next.is_some()
        });
        if ready {
            cx.notify(view);
        } else {
            wait(window, view);
        }
    });
}

/// Whether a frame is due at `now`, and then when the next one is: on a fixed
/// beat, so that a limit that does not divide the screen's rate (120 on 144 Hz)
/// is still reached.
fn grant(due: Instant, now: Instant, interval: Duration) -> Option<Instant> {
    if now + SLACK < due {
        return None;
    }
    // After a pause, the beat starts anew.
    Some(if now.saturating_duration_since(due) > interval {
        now + interval
    } else {
        due + interval
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames granted in a second on a screen at `hz`, limited to `fps`.
    fn granted(hz: u32, fps: u32) -> u32 {
        let t0 = Instant::now();
        let interval = Duration::from_secs(1) / fps;
        let mut due = t0;
        let mut n = 0;
        for i in 0..hz {
            if let Some(next) = grant(due, t0 + Duration::from_secs(1) / hz * i, interval) {
                due = next;
                n += 1;
            }
        }
        n
    }

    #[test]
    fn the_limit_is_reached_and_not_passed() {
        for (hz, fps) in [(144, 60), (144, 120), (240, 60), (240, 200), (60, 60)] {
            let n = granted(hz, fps);
            assert!(n.abs_diff(fps) <= 2, "{fps} on {hz} Hz: {n}");
        }
    }

    #[test]
    fn a_screen_slower_than_the_limit_draws_every_frame() {
        assert_eq!(granted(60, 144), 60);
    }
}
