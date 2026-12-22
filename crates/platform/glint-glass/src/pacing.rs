// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! When the render thread works: at most once per frame, and only when
//! something is new.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

/// Captures per second at most (0 = one per refresh, `VSYNC`).
static FPS: AtomicU32 = AtomicU32::new(VSYNC);
const VSYNC: u32 = 0;

/// Frames a second at most while something moves (0 = one per refresh).
static MOTION_FPS: AtomicU32 = AtomicU32::new(VSYNC);

/// Bumped to cut the wait between two grabs short.
pub(crate) static WAKE: AtomicU64 = AtomicU64::new(0);
static WAKE_LOCK: Mutex<()> = Mutex::new(());
static WAKE_CV: parking_lot::Condvar = parking_lot::Condvar::new();
/// Longest sleep with nothing new (a window that appeared under the dock
/// has no capture session to wake us yet).
pub(crate) const IDLE_CHECK: Duration = Duration::from_millis(500);

/// Something changed (a captured frame, the scene, the target): work now.
pub(crate) fn poke() {
    WAKE.fetch_add(1, Ordering::SeqCst);
    let _guard = WAKE_LOCK.lock();
    WAKE_CV.notify_all();
}

pub(crate) fn wait_for_poke(woke: u64, longest: Duration) {
    let deadline = Instant::now() + longest;
    let mut guard = WAKE_LOCK.lock();
    while WAKE.load(Ordering::SeqCst) == woke {
        if WAKE_CV.wait_until(&mut guard, deadline).timed_out() {
            break;
        }
    }
}

/// Waits before the next capture: at least one frame time at the chosen
/// rate, then until something is new.
pub(crate) fn pace(start: Instant, woke: u64) {
    let fps = FPS.load(Ordering::Relaxed);
    let frame = if fps == VSYNC {
        glint_platform::frame_clock::refresh_period()
    } else {
        Duration::from_secs_f64(1.0 / fps.clamp(1, 1000) as f64)
    };
    if let Some(rest) = frame.checked_sub(start.elapsed()) {
        std::thread::sleep(rest);
    }
    wait_for_poke(woke, IDLE_CHECK);
}

pub fn set_motion_fps(fps: u32) {
    MOTION_FPS.store(fps, Ordering::Relaxed);
    poke();
}

/// Holds a moving scene to its limit: `due`, the beat of its frames, carried
/// from one to the next. Returns at once without a limit, `Present` already
/// waiting for the screen.
pub(crate) fn pace_motion(due: &mut Instant) {
    let fps = MOTION_FPS.load(Ordering::Relaxed);
    if fps == VSYNC {
        return;
    }
    let frame = Duration::from_secs_f64(1.0 / f64::from(fps.clamp(1, 1000)));
    let now = Instant::now();
    // After a pause, the beat starts anew.
    *due = if now.saturating_duration_since(*due) > frame {
        now + frame
    } else {
        *due + frame
    };
    // Half a refresh early: `Present` then waits for the screen's frame.
    let early = glint_platform::frame_clock::refresh_period() / 2;
    if let Some(rest) = due.checked_duration_since(now + early) {
        std::thread::sleep(rest);
    }
}

pub fn set_fps(fps: u32) {
    FPS.store(
        if fps == VSYNC {
            VSYNC
        } else {
            fps.clamp(1, 1000)
        },
        Ordering::Relaxed,
    );
    poke();
}
