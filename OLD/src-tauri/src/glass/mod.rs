//! Desktop backdrop for the Clear Glass: live pixels of what is behind the
//! dock. The page paints them under its glass surfaces, so the SVG
//! refraction filter (backdrop-filter) has the desktop to bend; the
//! transparent window alone gives it nothing to sample.
//!
//! Backends:
//! - `composite::CompositeCapture` (default): the desktop window plus each
//!   window under the dock, captured one by one and stacked. Live windows are
//!   refracted, the dock is never in the picture (no glow), and nothing is
//!   excluded from capture, so OBS, Discord and screenshots still see the dock.
//! - `wgc::DesktopCapture` on the desktop window (`GLINT_GLASS=desktop`, or
//!   fallback): wallpaper + icons only.
//! - `wgc::DesktopCapture` on the dock's monitor (`GLINT_GLASS=monitor`):
//!   the whole screen with the dock excluded (`WDA_EXCLUDEFROMCAPTURE`), which
//!   also hides it from every recording app. Recreated when the dock moves.
//! - `gdi::ScreenCapture` (`GLINT_GLASS=gdi`): BitBlt of the screen. Kept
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
pub mod native;
mod wgc;

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Emitter};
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
    /// The picture of `r` as GPU layers (bottom first) for the native
    /// renderer, which must share the backend's device; whether a frame
    /// arrived since the last call. None: not available (GDI, no frame yet).
    fn layers(&mut self, _r: RECT, _out: &mut Vec<wgc::Layer>) -> Option<bool> {
        None
    }
}

/// Bumped on every start/stop: a worker exits as soon as its generation is stale.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Capture rate (Settings › Dock › Clear Glass), read by the worker on every
/// tick so it changes live, without reopening the capture sessions.
/// `VSYNC` (0): one grab per DWM composition, i.e. the screen's refresh rate.
static FPS: AtomicU32 = AtomicU32::new(30);
const VSYNC: u32 = 0;

/// A frame was sent and the page has not painted it yet. Nothing more is sent
/// until it says so (`glass_ack`): a channel keeps every unread message on the
/// Rust side, and frames sent faster than the page reads them piled up there
/// by the gigabyte.
static IN_FLIGHT: AtomicBool = AtomicBool::new(false);
/// A page that never acknowledges (reloaded, hung) is sent a frame again after this.
const ACK_TIMEOUT: Duration = Duration::from_secs(2);

/// What the capture really does, over the last couple of seconds (Settings shows it).
#[derive(Clone, Copy, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlassStats {
    /// Captures per second.
    grabs: f32,
    /// Frames sent to the page per second (only changed ones are sent).
    frames: f32,
    /// Average size of a sent frame, in KB (only the changed rectangle).
    frame_kb: f32,
    /// Average time of one capture, in ms.
    grab_ms: f32,
    /// The capture area, in physical px.
    width: u32,
    height: u32,
    /// Which capture backend runs ("composite", "desktop"...).
    backend: &'static str,
}
static STATS: Mutex<GlassStats> = Mutex::new(GlassStats {
    grabs: 0.0,
    frames: 0.0,
    frame_kb: 0.0,
    grab_ms: 0.0,
    width: 0,
    height: 0,
    backend: "",
});

/// What the worker is doing right now, for Settings: a capture that sends
/// nothing says why instead of "waiting" forever.
static PHASE: Mutex<&'static str> = Mutex::new("stopped");
/// The last error that stopped or hindered the capture.
static LAST_ERROR: Mutex<String> = Mutex::new(String::new());
/// The page asked for the whole picture (it lost its own, e.g. the GPU renderer failed).
static FULL_FRAME: AtomicBool = AtomicBool::new(false);

fn phase(p: &'static str) {
    *PHASE.lock() = p;
}

fn report_error(e: String) {
    eprintln!("[glass] {e}");
    *LAST_ERROR.lock() = e;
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

fn set_fps(fps: u32) {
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

/// Bumped to cut the wait between two grabs short.
static WAKE: AtomicU64 = AtomicU64::new(0);

/// The window or the glass bounds changed (a panel opened or closed): grab and
/// send a frame now instead of at the next tick, which at the idle rate is
/// up to a second away. Until then the page would draw the dock's glass with a
/// backdrop captured for the old window.
pub fn poke() {
    WAKE.fetch_add(1, Ordering::SeqCst);
    let _guard = WAKE_LOCK.lock();
    WAKE_CV.notify_all();
}

/// The worker sleeps on this until `poke`: a captured frame, the page's
/// acknowledgement, a moved or resized surface.
static WAKE_LOCK: Mutex<()> = Mutex::new(());
static WAKE_CV: parking_lot::Condvar = parking_lot::Condvar::new();
/// Longest sleep with nothing new (a window that appeared under the dock
/// has no capture session to wake us yet).
const IDLE_CHECK: Duration = Duration::from_millis(500);

/// Waits before the next capture: at least one frame time at the chosen rate
/// (the cap), then until something is new. A frame that arrived meanwhile
/// (WAKE moved since `woke`) is captured right away: nothing waits a full
/// tick, and a still desktop costs nothing.
fn pace(start: Instant, woke: u64) {
    let fps = FPS.load(Ordering::Relaxed);
    if fps == VSYNC {
        // Not DwmFlush: it blocks while nothing on screen is redrawn, which
        // stalled the capture (no frames, no glass). The page sends the
        // measured refresh rate instead; this is only a safety net.
        if let Some(rest) = Duration::from_micros(16_667).checked_sub(start.elapsed()) {
            std::thread::sleep(rest);
        }
    } else if let Some(rest) =
        Duration::from_secs_f64(1.0 / fps.clamp(1, 240) as f64).checked_sub(start.elapsed())
    {
        std::thread::sleep(rest);
    }
    let deadline = Instant::now() + IDLE_CHECK;
    let mut guard = WAKE_LOCK.lock();
    while WAKE.load(Ordering::SeqCst) == woke {
        if WAKE_CV.wait_until(&mut guard, deadline).timed_out() {
            break;
        }
    }
}

const HEADER: usize = 32;

/// Appends the `pw`×`ph` part at (`px`, `py`) of a BGRA image `w` wide as
/// opaque RGBA (the page puts it in a canvas as it is), in one pass into
/// preallocated space.
fn push_rgba(msg: &mut Vec<u8>, buf: &[u8], w: usize, px: usize, py: usize, pw: usize, ph: usize) {
    let from = msg.len();
    msg.resize(from + pw * ph * 4, 0);
    for (i, row) in (py..py + ph).enumerate() {
        let src = &buf[(row * w + px) * 4..(row * w + px + pw) * 4];
        let dst = &mut msg[from + i * pw * 4..from + (i + 1) * pw * 4];
        for (d, s) in dst
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(src.as_chunks::<4>().0)
        {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = 255;
        }
    }
}
/// Extra pixels captured around the pill (CSS px), for refraction and blur.
const MARGIN_CSS: f64 = 18.0;

fn capture_rect(t: &shell::DockGeometry) -> RECT {
    let m = (MARGIN_CSS * t.scale).round() as i32;
    RECT {
        left: (t.bounds.left - m).max(t.monitor.left),
        top: (t.bounds.top - m).max(t.monitor.top),
        right: (t.bounds.right + m).min(t.monitor.right),
        bottom: (t.bounds.bottom + m).min(t.monitor.bottom),
    }
}

fn open_backend(monitor: isize) -> Result<Box<dyn Backend>, String> {
    open_backend_on(monitor, None)
}

/// `gpu`: the device to capture on (the native renderer's), else a new one.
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
            eprintln!("[glass] {e}; falling back to the desktop window");
            Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Desktop,
                &gpu,
            )?))
        }
    }
}

fn target_monitor(t: &shell::DockGeometry) -> isize {
    let c = windows::Win32::Foundation::POINT {
        x: (t.dock.left + t.dock.right) / 2,
        y: (t.dock.top + t.dock.bottom) / 2,
    };
    crate::win::monitor_at(c.x, c.y)
        .map(|m| m.handle)
        .unwrap_or(0)
}

fn run(generation: u64, channel: Channel<InvokeResponseBody>) {
    let mut backend: Option<Box<dyn Backend>> = None;
    // `last`: what the page has painted, to send only what changed since.
    let (mut buf, mut last) = (Vec::new(), Vec::new());
    let mut last_frame = (0i32, 0i32, i32::MIN, i32::MIN);
    let mut sent_at = Instant::now();
    let (mut grabs, mut sent, mut bytes, mut spent, mut since) =
        (0u32, 0u32, 0usize, Duration::ZERO, Instant::now());
    IN_FLIGHT.store(false, Ordering::SeqCst);

    while GENERATION.load(Ordering::SeqCst) == generation {
        let start = Instant::now();
        let woke = WAKE.load(Ordering::SeqCst);
        let Some(target) = shell::glass_target() else {
            phase("dock hidden or not placed yet");
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        // (Re)open: at start, and after the dock moved screens (monitor mode).
        let monitor = target_monitor(&target);
        let stale = backend
            .as_ref()
            .is_none_or(|b| b.monitor().is_some_and(|m| m != monitor));
        if stale {
            drop(backend.take()); // drop first: restores capture affinity before re-applying it
            match open_backend(monitor) {
                Ok(b) => backend = Some(b),
                Err(e) => {
                    phase("capture unavailable");
                    return report_error(e);
                }
            }
        }
        let Some(backend) = backend.as_mut() else {
            continue;
        };
        // The page is still painting the last frame: no new one (and no capture,
        // which costs CPU). What changes meanwhile goes into the next frame.
        if IN_FLIGHT.load(Ordering::SeqCst) && sent_at.elapsed() < ACK_TIMEOUT {
            phase("waiting for the page to take the last frame");
            pace(start, woke);
            continue;
        }
        phase("capturing");
        if FULL_FRAME.swap(false, Ordering::SeqCst) {
            last_frame = (0, 0, i32::MIN, i32::MIN); // the next frame goes whole
        }
        let r = capture_rect(&target);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w > 0 && h > 0 && backend.grab(r, &mut buf) && buf.len() >= (w * h * 4) as usize {
            let (uw, uh) = (w as usize, h as usize);
            let frame = (w, h, r.left - target.origin.0, r.top - target.origin.1);
            // New size or place: everything. Otherwise only the changed rectangle.
            let part = if frame != last_frame || last.len() != buf.len() {
                Some((0, 0, uw, uh))
            } else {
                dirty_rect(&buf, &last, uw, uh)
            };
            if let Some((px, py, pw, ph)) = part {
                let mut msg = Vec::with_capacity(HEADER + pw * ph * 4);
                for v in [
                    frame.0 as u32,
                    frame.1 as u32,
                    frame.2 as u32,
                    frame.3 as u32,
                    px as u32,
                    py as u32,
                    pw as u32,
                    ph as u32,
                ] {
                    msg.extend_from_slice(&v.to_le_bytes());
                }
                push_rgba(&mut msg, &buf, uw, px, py, pw, ph);
                bytes += msg.len();
                std::mem::swap(&mut last, &mut buf);
                last_frame = frame;
                IN_FLIGHT.store(true, Ordering::SeqCst);
                sent_at = Instant::now();
                if channel.send(InvokeResponseBody::Raw(msg)).is_err() {
                    phase("stopped: the page went away");
                    break; // the page reloaded; it will start a new capture
                }
                sent += 1;
            }
        }
        grabs += 1;
        spent += start.elapsed();
        let window = since.elapsed();
        if window >= Duration::from_secs(2) {
            let secs = window.as_secs_f32();
            *STATS.lock() = GlassStats {
                grabs: grabs as f32 / secs,
                frames: sent as f32 / secs,
                frame_kb: bytes as f32 / 1024.0 / sent.max(1) as f32,
                grab_ms: spent.as_secs_f32() * 1000.0 / grabs.max(1) as f32,
                width: w.max(0) as u32,
                height: h.max(0) as u32,
                backend: backend.name(),
            };
            (grabs, sent, bytes, spent, since) = (0, 0, 0, Duration::ZERO, Instant::now());
        }
        pace(start, woke);
    }
}

/// Held by the running native renderer for its whole life (see `run_native`).
static NATIVE_SLOT: Mutex<()> = Mutex::new(());

/// The native renderer's loop (see `native`): same capture and pacing as
/// `run`, but the pixels go into a D3D11 texture on this thread and the glass
/// is drawn here, under the page. Nothing crosses the IPC per frame, and no
/// acknowledgement gates the next frame. `ready` gets the renderer's
/// creation result, so `glass_native_start` can fail at once and the page
/// keep its WebGPU glass.
fn run_native(generation: u64, app: AppHandle, ready: std::sync::mpsc::Sender<Result<(), String>>) {
    // One renderer at a time owns the dock window's composition target: the
    // previous session's must be gone (it exits at its next tick, woken now)
    // before this one creates its own, or that fails as "already composed".
    poke();
    let Some(_slot) = NATIVE_SLOT.try_lock_for(Duration::from_secs(3)) else {
        let _ = ready.send(Err("the previous native renderer did not stop".into()));
        return;
    };
    if GENERATION.load(Ordering::SeqCst) != generation {
        let _ = ready.send(Err("superseded".into()));
        return;
    }
    let mut renderer = match native::Renderer::new(shell::dock()) {
        Ok(r) => {
            let _ = ready.send(Ok(()));
            r
        }
        Err(e) => {
            phase("native renderer unavailable");
            report_error(e.clone());
            let _ = ready.send(Err(e));
            return;
        }
    };
    let fail = |e: String| {
        phase("native renderer failed");
        report_error(e.clone());
        let _ = app.emit("glass://native-failed", e);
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
    let (mut grabs, mut renders, mut bytes, mut spent, mut since) =
        (0u32, 0u32, 0usize, Duration::ZERO, Instant::now());

    while GENERATION.load(Ordering::SeqCst) == generation {
        let start = Instant::now();
        let woke = WAKE.load(Ordering::SeqCst);
        let Some(target) = shell::glass_target() else {
            if visible {
                renderer.hide();
                visible = false;
            }
            phase("dock hidden or not placed yet");
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        let monitor = target_monitor(&target);
        if backend
            .as_ref()
            .is_none_or(|b| b.monitor().is_some_and(|m| m != monitor))
        {
            drop(backend.take());
            match open_backend_on(monitor, shared.as_ref()) {
                Ok(b) => backend = Some(b),
                Err(e) => return fail(e),
            }
        }
        let Some(backend) = backend.as_mut() else {
            continue;
        };
        phase("capturing (native)");
        if FULL_FRAME.swap(false, Ordering::SeqCst) {
            last_frame = (0, 0, i32::MIN, i32::MIN);
        }
        let r = capture_rect(&target);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let mut changed = false;
        let frame = (w, h, r.left - target.origin.0, r.top - target.origin.1);
        let gpu = if shared.is_some() && w > 0 && h > 0 {
            backend.layers(r, &mut layers)
        } else {
            None
        };
        if let Some(fresh) = gpu {
            // Everything stays on the GPU: compose when a frame arrived or
            // something moved (the rectangle, a window, the stack).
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
                bytes += p.2 * p.3 * 4;
                std::mem::swap(&mut last, &mut buf);
                last_frame = frame;
                changed = true;
            }
        }
        grabs += 1;
        let scene = native::scene_version();
        if last_frame.2 != i32::MIN && (changed || scene != drawn_scene || !visible) {
            if let Err(e) = renderer.render((last_frame.2, last_frame.3)) {
                return fail(e);
            }
            if drawn_scene == u64::MAX {
                log::info!(
                    "glass: native first frame, {}x{} capture, {} surface(s)",
                    w,
                    h,
                    native::surface_count()
                );
            }
            drawn_scene = scene;
            visible = true;
            renders += 1;
        }
        spent += start.elapsed();
        let window = since.elapsed();
        if window >= Duration::from_secs(2) {
            let secs = window.as_secs_f32();
            *STATS.lock() = GlassStats {
                grabs: grabs as f32 / secs,
                // "Frames" here are presents of the native glass; KB are what went to the GPU.
                frames: renders as f32 / secs,
                frame_kb: bytes as f32 / 1024.0 / renders.max(1) as f32,
                grab_ms: spent.as_secs_f32() * 1000.0 / grabs.max(1) as f32,
                width: w.max(0) as u32,
                height: h.max(0) as u32,
                backend: backend.name(),
            };
            (grabs, renders, bytes, spent, since) = (0, 0, 0, Duration::ZERO, Instant::now());
        }
        pace(start, woke);
    }
    phase("stopped");
}

// ---------------------------------------------------------------- commands

/**
 * Which capture session is current. The page numbers every start/stop pair
 * (increasing, also across reloads), because Tauri does not keep commands in
 * order: React's dev double effect sends start, stop, start, and when the last
 * start overtook the stop, that stop killed the new capture (no glass at all).
 * Now a stop only stops the session it names, and an older start is ignored.
 */
#[derive(Default)]
struct Sessions {
    current: u64,
    stopped: bool,
}

impl Sessions {
    /// `true` if this start is the newest: it becomes the current session.
    fn start(&mut self, session: u64) -> bool {
        if session < self.current || (session == self.current && self.stopped) {
            return false;
        }
        self.current = session;
        self.stopped = false;
        true
    }
    /// `true` if this stop is for the current session (or a newer one not started yet).
    fn stop(&mut self, session: u64) -> bool {
        if session < self.current {
            return false;
        }
        self.current = session;
        self.stopped = true;
        true
    }
}

static SESSIONS: Mutex<Sessions> = Mutex::new(Sessions {
    current: 0,
    stopped: false,
});

#[tauri::command]
pub fn glass_start(
    on_frame: Channel<InvokeResponseBody>,
    fps: Option<u32>,
    session: Option<u64>,
) -> Result<(), String> {
    let generation = {
        let mut sessions = SESSIONS.lock();
        if let Some(id) = session
            && !sessions.start(id)
        {
            return Ok(()); // an older page effect, already superseded
        }
        GENERATION.fetch_add(1, Ordering::SeqCst) + 1
    };
    phase("starting");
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

/// The page painted the last frame: the next one may go.
#[tauri::command]
pub fn glass_ack() {
    IN_FLIGHT.store(false, Ordering::SeqCst);
    poke();
}

/// Stats plus what the worker is doing and its last error.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlassReport {
    #[serde(flatten)]
    stats: GlassStats,
    phase: &'static str,
    error: String,
}

/// What the capture really does (Settings › Appearance › Refresh).
#[tauri::command]
pub fn glass_stats() -> GlassReport {
    GlassReport {
        stats: *STATS.lock(),
        phase: *PHASE.lock(),
        error: LAST_ERROR.lock().clone(),
    }
}

/// The next frame is sent whole (the page lost its copy of the picture).
#[tauri::command]
pub fn glass_full_frame() {
    FULL_FRAME.store(true, Ordering::SeqCst);
    poke();
}

/// Starts the native glass (drawn by Rust under the page) instead of sending
/// frames to the page. Errors when it cannot run here: the page then starts
/// the WebGPU path (`glass_start`). Same session rules as `glass_start`.
#[tauri::command]
pub async fn glass_native_start(
    app: AppHandle,
    fps: Option<u32>,
    session: Option<u64>,
) -> Result<(), String> {
    // GLINT_NATIVE_GLASS=0: the WebGPU path, to compare the two.
    if std::env::var("GLINT_NATIVE_GLASS").is_ok_and(|v| v == "0") {
        return Err("native glass turned off (GLINT_NATIVE_GLASS=0)".into());
    }
    let generation = {
        let mut sessions = SESSIONS.lock();
        if let Some(id) = session
            && !sessions.start(id)
        {
            return Ok(());
        }
        GENERATION.fetch_add(1, Ordering::SeqCst) + 1
    };
    phase("starting (native)");
    if let Some(fps) = fps {
        set_fps(fps);
    }
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("glass-native".into())
        .spawn(move || run_native(generation, app, tx))
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|_| Err("native renderer did not start".into()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Where the page's glass surfaces are (client CSS px), sent when they move.
#[tauri::command]
pub fn glass_native_surfaces(surfaces: Vec<native::Surface>, dpr: f32) {
    native::set_surfaces(surfaces, dpr);
}

/// The glass look (Settings › Appearance › Clear Glass), sent when it changes.
#[tauri::command]
pub fn glass_native_look(look: native::Look) {
    native::set_look(look);
}

#[tauri::command]
pub fn glass_stop(session: Option<u64>) {
    let mut sessions = SESSIONS.lock();
    if let Some(id) = session
        && !sessions.stop(id)
    {
        return; // a stop for a session that was already replaced
    }
    // The worker notices on its next tick and drops its backend
    // (which also restores normal capture in the fallback mode).
    GENERATION.fetch_add(1, Ordering::SeqCst);
    phase("stopped");
}

#[cfg(test)]
mod session_tests {
    use super::Sessions;

    /// The page sends start(1), stop(1), start(2); every arrival order must end with session 2 running.
    #[test]
    fn any_arrival_order_keeps_the_newest_capture() {
        #[derive(Clone, Copy, Debug)]
        enum Cmd {
            Start(u64),
            Stop(u64),
        }
        let sent = [Cmd::Start(1), Cmd::Stop(1), Cmd::Start(2)];
        let orders = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for order in orders {
            let mut s = Sessions::default();
            let mut running: Option<u64> = None;
            for i in order {
                match sent[i] {
                    Cmd::Start(id) => {
                        if s.start(id) {
                            running = Some(id);
                        }
                    }
                    Cmd::Stop(id) => {
                        if s.stop(id) {
                            running = None;
                        }
                    }
                }
            }
            assert_eq!(running, Some(2), "order {order:?}");
        }
    }

    /// A real unmount (start(5) then stop(5)) stops, whatever the order.
    #[test]
    fn a_real_stop_stops() {
        let mut s = Sessions::default();
        assert!(s.start(5));
        assert!(s.stop(5));
        let mut s = Sessions::default();
        assert!(s.stop(5));
        assert!(
            !s.start(5),
            "a start arriving after its own stop must not run"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::dirty_rect;

    #[test]
    fn dirty_rect_bounds_every_change() {
        let (w, h) = (6, 4);
        let a = vec![0u8; w * h * 4];
        assert_eq!(dirty_rect(&a, &a, w, h), None);
        let mut b = a.clone();
        b[(w + 2) * 4] = 9; // pixel (2, 1), blue byte
        b[(3 * w + 4) * 4 + 3] = 9; // pixel (4, 3), alpha byte
        assert_eq!(dirty_rect(&b, &a, w, h), Some((2, 1, 3, 3)));
    }
}

#[cfg(test)]
mod perf {
    use super::dirty_rect;
    use std::time::Instant;

    /// Timing of the per-frame work on a 1724×596 capture (run with --ignored --nocapture).
    #[test]
    #[ignore]
    fn frame_work_timing() {
        let (w, h) = (1724usize, 596usize);
        let a: Vec<u8> = (0..w * h * 4).map(|i| (i * 31 % 251) as u8).collect();
        let mut b = a.clone();
        for p in b.iter_mut().step_by(7) {
            *p = p.wrapping_add(1);
        }
        let t = Instant::now();
        let part = dirty_rect(&a, &b, w, h).unwrap();
        let diff = t.elapsed();
        let t = Instant::now();
        let mut msg = Vec::with_capacity(32 + w * h * 4);
        for row in 0..h {
            let start = row * w * 4;
            msg.extend(
                a[start..start + w * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| [p[2], p[1], p[0], 255]),
            );
        }
        let old = t.elapsed();
        let t = Instant::now();
        let mut msg2 = Vec::with_capacity(32 + w * h * 4);
        super::push_rgba(&mut msg2, &a, w, 0, 0, w, h);
        let new = t.elapsed();
        assert_eq!(msg, msg2);
        println!("dirty_rect {diff:?} ({part:?}) | convert old {old:?} | convert new {new:?}");
    }
}

#[cfg(test)]
mod live {
    use super::Backend;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::RECT;

    /// Runs the real capture backends on this machine (run with --ignored --nocapture).
    #[test]
    #[ignore]
    fn capture_backends_deliver_frames() {
        let r = RECT {
            left: 0,
            top: 0,
            right: 800,
            bottom: 200,
        };
        let mut out = Vec::new();
        type Opened = Result<Box<dyn Backend>, String>;
        let backends: Vec<(&str, Opened)> = vec![
            (
                "desktop",
                super::wgc::DesktopCapture::new(super::wgc::Source::Desktop)
                    .map(|b| Box::new(b) as Box<dyn Backend>),
            ),
            (
                "composite",
                super::composite::CompositeCapture::new().map(|b| Box::new(b) as Box<dyn Backend>),
            ),
        ];
        for (name, b) in backends {
            let mut b = match b {
                Ok(b) => b,
                Err(e) => {
                    println!("{name}: open failed: {e}");
                    continue;
                }
            };
            let (mut ok, start) = (0, Instant::now());
            while start.elapsed() < Duration::from_secs(2) {
                let t = Instant::now();
                if b.grab(r, &mut out) && out.len() >= 800 * 200 * 4 {
                    ok += 1;
                    if ok == 1 {
                        println!(
                            "{name}: first frame after {:?}, grab {:?}",
                            start.elapsed(),
                            t.elapsed()
                        );
                    }
                }
                std::thread::sleep(Duration::from_millis(16));
            }
            println!("{name}: {ok} frames in 2 s");
        }
    }
}
