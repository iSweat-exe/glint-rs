//! The Clear Glass engine without Tauri: capture what is under the dock and
//! draw the glass in the glass window (`window.rs`), on a thread of its own.
//!
//! Copied from src-tauri/src/glass/mod.rs (the native path only). The page,
//! its IPC commands and the WebGPU fallback are gone; what the page used to
//! send now comes straight from the dock, in-process:
//! - `set_target`: where the dock window is (screen px), or `None` while hidden;
//! - `native::set_surfaces` / `native::set_look` / `native::set_slide`: the scene
//!   (the pill, open menus and panels, each with its motion).
//!
//! Capture backends are the Tauri app's, unchanged (`composite`: the desktop
//! window plus each window under the dock, stacked on the GPU; `GLINT_GLASS`
//! = desktop / monitor / gdi for the others). The composite backend skips
//! every window of this process, so neither the dock nor the glass window is
//! ever part of the picture.

mod composite;
mod gdi;
pub mod native;
mod wgc;
pub mod window;

use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

use crate::win;

pub trait Backend {
    fn name(&self) -> &'static str;
    /// Monitor this backend captures, if it is tied to one.
    fn monitor(&self) -> Option<isize> {
        None
    }
    /// Copies the BGRA pixels of screen rectangle `r` into `out`.
    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool;
    /// The picture of `r` as GPU layers (bottom first) for the native
    /// renderer, which must share the backend's device; whether a frame
    /// arrived since the last call. None: not available (GDI, no frame yet).
    fn layers(&mut self, _r: RECT, _out: &mut Vec<wgc::Layer>) -> Option<bool> {
        None
    }
}

// ---------------------------------------------------------------- our windows

static UI: AtomicIsize = AtomicIsize::new(0);
static GLASS: AtomicIsize = AtomicIsize::new(0);

/// The dock (GPUI) window: the composite capture starts below it.
pub fn ui_window() -> HWND {
    win::hwnd(UI.load(Ordering::SeqCst))
}

/// Monitor capture and GDI see the whole screen: both our windows must be
/// left out of it, or the glass would refract itself.
pub(crate) fn exclude_ours_from_capture(on: bool) -> windows::core::Result<()> {
    for raw in [UI.load(Ordering::SeqCst), GLASS.load(Ordering::SeqCst)] {
        if raw != 0 {
            unsafe {
                SetWindowDisplayAffinity(
                    win::hwnd(raw),
                    if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE },
                )?
            };
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- target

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

static TARGET: Mutex<Option<Target>> = Mutex::new(None);

/// The dock moved or showed (`Some`), or is hidden (`None`: nothing captured).
pub fn set_target(t: Option<Target>) {
    let mut cur = TARGET.lock();
    if *cur != t {
        *cur = t;
        drop(cur);
        poke();
    }
}

fn target() -> Option<Target> {
    *TARGET.lock()
}

/// Extra pixels captured around the surfaces (logical px), for refraction and blur.
const MARGIN: f64 = 18.0;

/// What the glass needs under it: the surfaces at rest plus the margin (down
/// to the window's bottom for those that slide away), on the monitor. The
/// dock window covers the screen; only this part is captured.
fn capture_rect(t: &Target, surfaces: (f32, f32, f32, f32), slides: bool, dpr: f32) -> RECT {
    let (l, top, r, b) = surfaces;
    let k = dpr as f64;
    let m = (MARGIN * k).round() as i32;
    let px = |v: f32| (v as f64 * k).round() as i32;
    let bottom = if slides {
        t.client.bottom
    } else {
        t.client.top + px(b)
    };
    RECT {
        left: (t.client.left + px(l) - m).max(t.monitor.left),
        top: (t.client.top + px(top) - m).max(t.monitor.top),
        right: (t.client.left + px(r) + m).min(t.monitor.right),
        bottom: (bottom + m).min(t.monitor.bottom),
    }
}

fn target_monitor(t: &Target) -> isize {
    let (x, y) = (
        (t.client.left + t.client.right) / 2,
        (t.client.top + t.client.bottom) / 2,
    );
    win::monitor_at(x, y).map(|m| m.handle).unwrap_or(0)
}

// ---------------------------------------------------------------- pacing

/// Bumped on every start/stop: a worker exits as soon as its generation is stale.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Captures per second at most (0 = one per refresh, `VSYNC`).
static FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(60);
const VSYNC: u32 = 0;

/// Bumped to cut the wait between two grabs short.
static WAKE: AtomicU64 = AtomicU64::new(0);
static WAKE_LOCK: Mutex<()> = Mutex::new(());
static WAKE_CV: parking_lot::Condvar = parking_lot::Condvar::new();
/// Longest sleep with nothing new (a window that appeared under the dock
/// has no capture session to wake us yet).
const IDLE_CHECK: Duration = Duration::from_millis(500);

/// Something changed (a captured frame, the scene, the target): work now.
pub fn poke() {
    WAKE.fetch_add(1, Ordering::SeqCst);
    let _guard = WAKE_LOCK.lock();
    WAKE_CV.notify_all();
}

fn wait_for_poke(woke: u64, longest: Duration) {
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
fn pace(start: Instant, woke: u64) {
    let fps = FPS.load(Ordering::Relaxed);
    let frame = if fps == VSYNC {
        Duration::from_micros(16_667)
    } else {
        Duration::from_secs_f64(1.0 / fps.clamp(1, 240) as f64)
    };
    if let Some(rest) = frame.checked_sub(start.elapsed()) {
        std::thread::sleep(rest);
    }
    wait_for_poke(woke, IDLE_CHECK);
}

pub fn set_fps(fps: u32) {
    FPS.store(
        if fps == VSYNC {
            VSYNC
        } else {
            fps.clamp(1, 240)
        },
        Ordering::Relaxed,
    );
    poke();
}

/// The smallest rectangle (x, y, w, h) holding every pixel that differs
/// between two BGRA images of `w` x `h`; `None` when they are the same.
fn dirty_rect(a: &[u8], b: &[u8], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let row = w * 4;
    let (mut top, mut bottom, mut left, mut right) = (usize::MAX, 0, usize::MAX, 0);
    for y in 0..h {
        let (ra, rb) = (&a[y * row..(y + 1) * row], &b[y * row..(y + 1) * row]);
        if ra == rb {
            continue;
        }
        top = top.min(y);
        bottom = y;
        let first = ra.iter().zip(rb).position(|(p, q)| p != q).unwrap_or(0) / 4;
        let last = row
            - 1
            - ra.iter()
                .rev()
                .zip(rb.iter().rev())
                .position(|(p, q)| p != q)
                .unwrap_or(0);
        left = left.min(first);
        right = right.max(last / 4);
    }
    (top != usize::MAX).then(|| (left, top, right - left + 1, bottom - top + 1))
}

/// `gpu`: the device to capture on (the renderer's), else a new one.
fn open_backend_on(monitor: isize, gpu: Option<&wgc::Gpu>) -> Result<Box<dyn Backend>, String> {
    let gpu = match gpu {
        Some(g) => g.clone(),
        None => wgc::Gpu::new()?,
    };
    match std::env::var("GLINT_GLASS").as_deref() {
        Ok("gdi") => return Ok(Box::new(gdi::ScreenCapture::new()?)),
        Ok("desktop") => {
            return Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Desktop,
                &gpu,
            )?));
        }
        Ok("monitor") => {
            return Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Monitor(monitor),
                &gpu,
            )?));
        }
        _ => {}
    }
    match composite::CompositeCapture::with_gpu(gpu.clone()) {
        Ok(b) => Ok(Box::new(b)),
        Err(e) => {
            log::warn!("glass: {e}; falling back to the desktop window");
            Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Desktop,
                &gpu,
            )?))
        }
    }
}

// ---------------------------------------------------------------- engine

/// Starts the glass for the dock window `ui`, drawn in `glass` (the glass
/// window). Returns at once; `on_error` is called (from the worker thread)
/// if the renderer cannot start or stops working: the dock then draws an
/// opaque-looking pane instead.
pub fn start(ui: HWND, glass: HWND, on_error: impl Fn(String) + Send + 'static) {
    UI.store(ui.0 as isize, Ordering::SeqCst);
    GLASS.store(glass.0 as isize, Ordering::SeqCst);
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let glass = glass.0 as isize;
    let spawned = std::thread::Builder::new()
        .name("glass".into())
        .spawn(move || run(generation, win::hwnd(glass), &on_error));
    if let Err(e) = spawned {
        log::error!("glass: no thread: {e}");
    }
}

pub fn stop() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    poke();
}

fn run(generation: u64, glass: HWND, on_error: &dyn Fn(String)) {
    let mut renderer = match native::Renderer::new(glass) {
        Ok(r) => r,
        Err(e) => {
            log::error!("glass: renderer unavailable: {e}");
            return on_error(e);
        }
    };
    let fail = |e: String| {
        log::error!("glass: renderer failed: {e}");
        on_error(e);
    };
    // Capture on the renderer's device and compose on the GPU, unless
    // GLINT_GLASS_GPU=0 (frames read back and uploaded, for comparison).
    let shared = if std::env::var("GLINT_GLASS_GPU").is_ok_and(|v| v == "0") {
        None
    } else {
        match wgc::Gpu::from_device(renderer.device()) {
            Ok(g) => Some(g),
            Err(e) => {
                log::warn!("glass: no shared device ({e}), frames go through the CPU");
                None
            }
        }
    };
    let mut backend: Option<Box<dyn Backend>> = None;
    let (mut buf, mut last) = (Vec::new(), Vec::new());
    let mut layers: Vec<wgc::Layer> = Vec::new();
    let mut layer_keys: Vec<wgc::LayerKey> = Vec::new();
    let mut last_frame = (0i32, 0i32, i32::MIN, i32::MIN);
    let mut drawn_scene = u64::MAX;
    let mut visible = false;
    let (mut renders, mut since) = (0u32, Instant::now());

    while GENERATION.load(Ordering::SeqCst) == generation {
        let start = Instant::now();
        let woke = WAKE.load(Ordering::SeqCst);
        let Some(target) = target() else {
            if visible {
                renderer.hide();
                visible = false;
            }
            // Hidden: nothing to capture. `set_target` wakes us when the dock shows.
            wait_for_poke(woke, IDLE_CHECK);
            continue;
        };
        let monitor = target_monitor(&target);
        if backend
            .as_ref()
            .is_none_or(|b| b.monitor().is_some_and(|m| m != monitor))
        {
            drop(backend.take());
            match open_backend_on(monitor, shared.as_ref()) {
                Ok(b) => {
                    log::info!("glass: capturing with the {} backend", b.name());
                    backend = Some(b);
                }
                Err(e) => return fail(e),
            }
        }
        let Some(backend) = backend.as_mut() else {
            continue;
        };
        let Some((surfaces, slides, dpr)) = native::bounds() else {
            // Nothing to draw yet (or any more): nothing to capture.
            if visible {
                renderer.hide();
                visible = false;
            }
            wait_for_poke(woke, IDLE_CHECK);
            continue;
        };
        let r = capture_rect(&target, surfaces, slides, dpr);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let mut changed = false;
        let frame = (w, h, r.left - target.client.left, r.top - target.client.top);
        let gpu = if shared.is_some() && w > 0 && h > 0 {
            backend.layers(r, &mut layers)
        } else {
            None
        };
        if let Some(fresh) = gpu {
            let same = layers.len() == layer_keys.len()
                && layers.iter().zip(&layer_keys).all(|(l, k)| l.key() == *k);
            if fresh || !same || frame != last_frame {
                if let Err(e) = renderer.compose((w as u32, h as u32), &layers) {
                    return fail(e);
                }
                layer_keys.clear();
                layer_keys.extend(layers.iter().map(wgc::Layer::key));
                last_frame = frame;
                changed = true;
            }
            layers.clear(); // no texture view kept past the tick
        } else if w > 0 && h > 0 && backend.grab(r, &mut buf) && buf.len() >= (w * h * 4) as usize {
            let (uw, uh) = (w as usize, h as usize);
            let part = if frame != last_frame || last.len() != buf.len() {
                Some((0, 0, uw, uh))
            } else {
                dirty_rect(&buf, &last, uw, uh)
            };
            if let Some(p) = part {
                if let Err(e) = renderer.upload(&buf, w as u32, h as u32, p) {
                    return fail(e);
                }
                std::mem::swap(&mut last, &mut buf);
                last_frame = frame;
                changed = true;
            }
        }
        let scene = native::scene_version();
        let animating = native::animating(Instant::now());
        if last_frame.2 != i32::MIN && (changed || animating || scene != drawn_scene || !visible) {
            if let Err(e) = renderer.render((last_frame.2, last_frame.3)) {
                return fail(e);
            }
            if drawn_scene == u64::MAX {
                log::info!(
                    "glass: first frame, {w}x{h} capture, {} surface(s)",
                    native::surface_count()
                );
            }
            drawn_scene = scene;
            visible = true;
            renders += 1;
        }
        if since.elapsed() >= Duration::from_secs(5) {
            log::debug!(
                "glass: {:.1} presents/s",
                renders as f32 / since.elapsed().as_secs_f32()
            );
            (renders, since) = (0, Instant::now());
        }
        // While the dock slides, one frame per vblank: Present(1) with a
        // frame latency of 1 already waits for it, so no extra sleep.
        if !animating {
            pace(start, woke);
        }
    }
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

    #[test]
    fn dirty_rect_finds_the_changed_pixels() {
        let (w, h) = (4, 3);
        let a = vec![0u8; w * h * 4];
        let mut b = a.clone();
        assert_eq!(dirty_rect(&a, &b, w, h), None);
        b[(w + 2) * 4] = 9; // pixel (2, 1)
        assert_eq!(dirty_rect(&a, &b, w, h), Some((2, 1, 1, 1)));
    }
}
