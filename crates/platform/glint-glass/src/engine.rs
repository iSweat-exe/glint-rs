// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The render thread: captures, composes, draws.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use glint_platform::{self as win, HWND};

use crate::capture::{Backend, open_backend_on, wgc};
use crate::pacing::{IDLE_CHECK, WAKE, pace, pace_motion, poke, wait_for_poke};
use crate::renderer;
use crate::scene;
use crate::target::{capture_rect, target, target_monitor};
use crate::windows_pair::{DOCK, GLASS, PANES, UI, pane as current_pane, set_pane};

/// Away this long, the dock lets go of the capture and of its textures.
const RELEASE_AFTER: Duration = Duration::from_secs(5);
/// With no shape of glass at all this long (another theme), the renderer goes
/// too, and the graphics device with it unless the genie holds it.
const FORGET_AFTER: Duration = Duration::from_secs(30);

/// Bumped on every start/stop: a worker exits as soon as its generation is stale.
static GENERATION: [AtomicU64; PANES] = [AtomicU64::new(0), AtomicU64::new(0)];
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

/// Starts the glass for the dock window `ui`, drawn in `glass` (the glass
/// window). Returns at once; `on_error` is called (from the worker thread)
/// if the renderer cannot start or stops working: the dock then draws an
/// opaque-looking pane instead.
pub fn start(ui: HWND, glass: HWND, on_error: impl Fn(String) + Send + 'static) {
    start_of(DOCK, ui, glass, on_error);
}

pub(crate) fn start_of(
    pane: usize,
    ui: HWND,
    glass: HWND,
    on_error: impl Fn(String) + Send + 'static,
) {
    UI[pane].store(ui.0 as isize, Ordering::SeqCst);
    GLASS[pane].store(glass.0 as isize, Ordering::SeqCst);
    let generation = GENERATION[pane].fetch_add(1, Ordering::SeqCst) + 1;
    let glass = glass.0 as isize;
    let spawned = std::thread::Builder::new()
        .name("glass".into())
        .spawn(move || {
            set_pane(pane);
            run(generation, win::hwnd(glass), &on_error)
        });
    if let Err(e) = spawned {
        log::error!("glass: no thread: {e}");
    }
}

pub fn stop() {
    stop_of(DOCK);
}

pub(crate) fn stop_of(pane: usize) {
    GENERATION[pane].fetch_add(1, Ordering::SeqCst);
    poke();
}

/// The renderer, and the captures' way onto its device (none: through the CPU).
fn create(glass: HWND) -> Result<(renderer::Renderer, Option<wgc::Gpu>), String> {
    let renderer = renderer::Renderer::new(glass)?;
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
    Ok((renderer, shared))
}

fn run(generation: u64, glass: HWND, on_error: &dyn Fn(String)) {
    // Made when there is glass to draw: never, with a dark or white theme.
    let mut made: Option<(renderer::Renderer, Option<wgc::Gpu>)> = None;
    let fail = |e: String| {
        log::error!("glass: renderer failed: {e}");
        on_error(e);
    };
    let mut backend: Option<Box<dyn Backend>> = None;
    let (mut buf, mut last) = (Vec::new(), Vec::new());
    let mut layers: Vec<wgc::Layer> = Vec::new();
    let mut layer_keys: Vec<wgc::LayerKey> = Vec::new();
    let mut last_frame = (0i32, 0i32, i32::MIN, i32::MIN);
    let mut drawn_scene = u64::MAX;
    // The window's client area then: resized, it is drawn again, or its swap
    // chain would keep the size it had.
    let mut drawn_client = None;
    let mut visible = false;
    let (mut renders, mut since) = (0u32, Instant::now());
    let mut due = Instant::now();
    // Since when there is nothing to draw, and whether what drew it was freed.
    let (mut away, mut released) = (None::<Instant>, false);

    while GENERATION[current_pane()].load(Ordering::SeqCst) == generation {
        let start = Instant::now();
        let woke = WAKE.load(Ordering::SeqCst);
        // Hidden, or nothing to draw: nothing to capture. `set_target` and the
        // scene wake us when there is.
        let shown = target().zip(scene::bounds());
        let Some((target, (surfaces, slides, dpr))) = shown else {
            if let Some((renderer, _)) = made.as_mut() {
                if visible {
                    renderer.hide();
                    visible = false;
                }
                let gone = away.get_or_insert(start).elapsed();
                if !released && gone >= RELEASE_AFTER {
                    backend = None;
                    renderer.release();
                    (buf, last) = (Vec::new(), Vec::new());
                    (layers, layer_keys) = (Vec::new(), Vec::new());
                    last_frame = (0, 0, i32::MIN, i32::MIN);
                    released = true;
                }
                if released && gone >= FORGET_AFTER && scene::bounds().is_none() {
                    made = None;
                    drawn_scene = u64::MAX;
                }
            }
            wait_for_poke(woke, IDLE_CHECK);
            continue;
        };
        (away, released) = (None, false);
        if made.is_none() {
            match create(glass) {
                Ok(new) => made = Some(new),
                Err(e) => return fail(e),
            }
        }
        let Some((renderer, shared)) = made.as_mut() else {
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
        let scene = scene::scene_version();
        let animating = scene::animating(Instant::now());
        let resized = drawn_client != Some(target.client);
        if last_frame.2 != i32::MIN
            && (changed || animating || scene != drawn_scene || !visible || resized)
        {
            if let Err(e) = renderer.render((last_frame.2, last_frame.3)) {
                return fail(e);
            }
            if drawn_scene == u64::MAX {
                log::info!(
                    "glass: first frame, {w}x{h} capture, {} surface(s)",
                    scene::surface_count()
                );
            }
            drawn_scene = scene;
            drawn_client = Some(target.client);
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
        // While the dock slides, one frame per vblank (Present(1) with a
        // frame latency of 1 already waits for it), unless a limit is set.
        if animating {
            pace_motion(&mut due);
        } else {
            pace(start, woke);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
