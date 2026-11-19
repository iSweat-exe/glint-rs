//! Liquid Glass backdrop: live pixels of what is behind the dock.
//!
//! Backends:
//! - `composite::CompositeCapture` (default): the desktop window plus each
//!   window under the dock, captured one by one and stacked. Live windows are
//!   refracted, the dock is never in the picture (no glow), and nothing is
//!   excluded from capture, so OBS, Discord and screenshots still see the dock.
//! - `wgc::DesktopCapture` on the desktop window (`OPENDOCK_GLASS=desktop`, or
//!   fallback): wallpaper + icons only.
//! - `wgc::DesktopCapture` on the dock's monitor (`OPENDOCK_GLASS=monitor`):
//!   the whole screen with the dock excluded (`WDA_EXCLUDEFROMCAPTURE`), which
//!   also hides it from every recording app. Recreated when the dock moves.
//! - `gdi::ScreenCapture` (`OPENDOCK_GLASS=gdi`): BitBlt of the screen. Kept
//!   as an option only: for WebView2's composited window the capture exclusion
//!   is not honoured there, so the glass would see itself and glow.
//!
//! A worker thread crops the rectangle under the pill (plus a margin for
//! refraction and blur) and sends it to the UI over a binary channel only when
//! the pixels changed. Frame layout (little-endian): u32 width, u32 height,
//! i32 x, i32 y (capture origin relative to the window client area), then
//! width*height BGRA pixels, top-down.

mod composite;
mod gdi;
mod wgc;

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tauri::ipc::{Channel, InvokeResponseBody};
use windows::Win32::Foundation::RECT;

use crate::shell;

pub trait Backend {
    fn name(&self) -> &'static str;
    /// Monitor this backend captures, if it is tied to one.
    fn monitor(&self) -> Option<isize> {
        None
    }
    /// Copies the BGRA pixels of screen rectangle `r` into `out`.
    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool;
}

/// Bumped on every start/stop: a worker exits as soon as its generation is stale.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Capture rate (Settings › Dock › Liquid Glass), read by the worker on every
/// tick so it changes live, without reopening the capture sessions.
/// `VSYNC` (0): one grab per DWM composition, i.e. the screen's refresh rate.
static FPS: AtomicU32 = AtomicU32::new(30);
const VSYNC: u32 = 0;

fn set_fps(fps: u32) {
    FPS.store(if fps == VSYNC { VSYNC } else { fps.clamp(5, 240) }, Ordering::Relaxed);
}

/// Waits for the next tick. `frames`: how many frames this tick is worth
/// (big surfaces refresh at half the rate).
fn pace(start: Instant, frames: u32) {
    let fps = FPS.load(Ordering::Relaxed);
    if fps == VSYNC {
        for _ in 0..frames {
            // Blocks until DWM has composed the next frame; falls back to 60 Hz.
            if unsafe { windows::Win32::Graphics::Dwm::DwmFlush() }.is_err() {
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        return;
    }
    let budget = Duration::from_secs_f64(frames as f64 / fps.clamp(5, 240) as f64);
    if let Some(rest) = budget.checked_sub(start.elapsed()) {
        std::thread::sleep(rest);
    }
}

const HEADER: usize = 16;
/// Extra pixels captured around the pill (CSS px), for refraction and blur.
const MARGIN_CSS: f64 = 18.0;

fn capture_rect(t: &shell::GlassTarget) -> RECT {
    let m = (MARGIN_CSS * t.scale).round() as i32;
    RECT {
        left: (t.bounds.left - m).max(t.monitor.left),
        top: (t.bounds.top - m).max(t.monitor.top),
        right: (t.bounds.right + m).min(t.monitor.right),
        bottom: (t.bounds.bottom + m).min(t.monitor.bottom),
    }
}

fn open_backend(monitor: isize) -> Result<Box<dyn Backend>, String> {
    match std::env::var("OPENDOCK_GLASS").as_deref() {
        Ok("gdi") => return Ok(Box::new(gdi::ScreenCapture::new()?)),
        Ok("desktop") => return Ok(Box::new(wgc::DesktopCapture::new(wgc::Source::Desktop)?)),
        Ok("monitor") => return Ok(Box::new(wgc::DesktopCapture::new(wgc::Source::Monitor(monitor))?)),
        _ => {}
    }
    match composite::CompositeCapture::new() {
        Ok(b) => Ok(Box::new(b)),
        Err(e) => {
            eprintln!("[glass] {e}; falling back to the desktop window");
            Ok(Box::new(wgc::DesktopCapture::new(wgc::Source::Desktop)?))
        }
    }
}

fn target_monitor(t: &shell::GlassTarget) -> isize {
    let c = windows::Win32::Foundation::POINT { x: (t.dock.left + t.dock.right) / 2, y: (t.dock.top + t.dock.bottom) / 2 };
    crate::win::monitor_at(c.x, c.y).map(|m| m.handle).unwrap_or(0)
}

fn run(generation: u64, channel: Channel<InvokeResponseBody>) {
    let mut backend: Option<Box<dyn Backend>> = None;
    let (mut buf, mut last) = (Vec::new(), Vec::new());
    let mut last_origin = (i32::MIN, i32::MIN);
    let (mut grabs, mut sent, mut spent, mut since) = (0u32, 0u32, Duration::ZERO, Instant::now());

    while GENERATION.load(Ordering::SeqCst) == generation {
        let start = Instant::now();
        let Some(target) = shell::glass_target() else {
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        // (Re)open: at start, and after the dock moved screens (monitor mode).
        let monitor = target_monitor(&target);
        let stale = backend.as_ref().is_none_or(|b| b.monitor().is_some_and(|m| m != monitor));
        if stale {
            drop(backend.take()); // drop first: restores capture affinity before re-applying it
            match open_backend(monitor) {
                Ok(b) => backend = Some(b),
                Err(e) => return eprintln!("[glass] {e}"),
            }
        }
        let Some(backend) = backend.as_mut() else { continue };
        let r = capture_rect(&target);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w > 0 && h > 0 && backend.grab(r, &mut buf) {
            let origin = (r.left - target.origin.0, r.top - target.origin.1);
            if buf != last || origin != last_origin {
                let mut msg = Vec::with_capacity(HEADER + buf.len());
                msg.extend_from_slice(&(w as u32).to_le_bytes());
                msg.extend_from_slice(&(h as u32).to_le_bytes());
                msg.extend_from_slice(&origin.0.to_le_bytes());
                msg.extend_from_slice(&origin.1.to_le_bytes());
                msg.extend_from_slice(&buf);
                std::mem::swap(&mut last, &mut buf);
                last_origin = origin;
                if channel.send(InvokeResponseBody::Raw(msg)).is_err() {
                    break; // the page reloaded; it will start a new capture
                }
                sent += 1;
            }
        }
        grabs += 1;
        spent += start.elapsed();
        if cfg!(debug_assertions) && since.elapsed() >= Duration::from_secs(10) {
            eprintln!(
                "[glass] {} {w}x{h} · {grabs} grabs, {sent} sent in 10 s · {:.2} ms/grab",
                backend.name(),
                spent.as_secs_f64() * 1000.0 / grabs.max(1) as f64
            );
            (grabs, sent, spent, since) = (0, 0, Duration::ZERO, Instant::now());
        }
        // Big surfaces (gallery open) cost more per frame: refresh them less often.
        pace(start, if w * h > 600_000 { 2 } else { 1 });
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn glass_start(on_frame: Channel<InvokeResponseBody>, fps: Option<u32>) -> Result<(), String> {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(fps) = fps {
        set_fps(fps);
    }
    std::thread::Builder::new()
        .name("glass-capture".into())
        .spawn(move || run(generation, on_frame))
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Changes the capture rate of the running (or next) capture: 5–240 fps, or 0 for VSync.
#[tauri::command]
pub fn glass_set_fps(fps: u32) {
    set_fps(fps);
}

#[tauri::command]
pub fn glass_stop() {
    // The worker notices on its next tick and drops its backend
    // (which also restores normal capture in the fallback mode).
    GENERATION.fetch_add(1, Ordering::SeqCst);
}
