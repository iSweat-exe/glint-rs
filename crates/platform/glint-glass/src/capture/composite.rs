// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Default backend: rebuilds what is *under* the dock, without the dock.
//!
//! Capturing the screen would include the dock itself (the glass would refract
//! its own rendering and glow), and excluding the dock from capture hides it
//! from OBS, Discord and screenshots too. Instead this backend stacks:
//!
//! 1. the desktop window (wallpaper + icons), and
//! 2. every visible top-level window below the dock in z-order that overlaps
//!    the glass, each through its own Windows Graphics Capture session.
//!
//! WGC hands out a window's own pixels even where other windows cover it, so
//! the dock is simply never part of the picture: no feedback loop, no capture
//! exclusion, and recordings keep showing the dock. Windows are blended bottom
//! to top with their alpha (rounded corners, translucent terminals), and the
//! walk stops at the first opaque window that covers the whole area.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetClassNameW, GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

use super::Backend;
use super::wgc::{DesktopCapture, Gpu, Layer, Source, frame_bounds};
use glint_platform as win;

/// At most this many windows are stacked (each one is a capture session).
const MAX_WINDOWS: usize = 6;
/// A window that left the area keeps its session this long (moving it back is instant).
const KEEP: Duration = Duration::from_secs(4);
/// After a failed capture (protected window...), wait before trying again.
const RETRY: Duration = Duration::from_secs(5);

const SKIP_CLASSES: &[&str] = &[
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

enum Slot {
    Live(Box<DesktopCapture>, Instant),
    Failed(Instant),
}

pub struct CompositeCapture {
    gpu: Gpu,
    desktop: DesktopCapture,
    windows: HashMap<isize, Slot>,
    scratch: Vec<u8>,
}

impl CompositeCapture {
    pub fn with_gpu(gpu: Gpu) -> Result<Self, String> {
        let desktop = DesktopCapture::with_gpu(Source::Desktop, &gpu)?;
        Ok(Self {
            gpu,
            desktop,
            windows: HashMap::new(),
            scratch: Vec::new(),
        })
    }
}

fn intersect(a: RECT, b: RECT) -> Option<RECT> {
    let r = RECT {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    };
    (r.right > r.left && r.bottom > r.top).then_some(r)
}

fn covers(outer: RECT, inner: RECT) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && outer.right >= inner.right
        && outer.bottom >= inner.bottom
}

/// Windows under the dock that overlap `area`, bottom to top.
fn windows_under(area: RECT) -> Vec<(isize, RECT)> {
    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(lparam.0 as *mut Vec<isize>);
            out.push(hwnd.0 as isize);
            true.into()
        }
    }
    let mut all: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut all as *mut _ as isize));
    }
    let dock = crate::windows_pair::ui_window().0 as isize;
    let own_pid = std::process::id();
    // EnumWindows goes front to back: start right below the dock.
    let start = all.iter().position(|&h| h == dock).map_or(0, |i| i + 1);
    let mut out = Vec::new();
    for &raw in &all[start..] {
        let h = win::hwnd(raw);
        unsafe {
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
                continue;
            }
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            if ex & WS_EX_TRANSPARENT.0 as isize != 0 {
                continue; // click-through overlays draw nothing worth refracting
            }
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4);
            if cloaked != 0 {
                continue;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == own_pid {
                continue;
            }
            let mut class = [0u16; 64];
            let n = GetClassNameW(h, &mut class) as usize;
            if SKIP_CLASSES.contains(&String::from_utf16_lossy(&class[..n]).as_str()) {
                continue;
            }
            let Some(bounds) = frame_bounds(h) else {
                continue;
            };
            if intersect(bounds, area).is_none() {
                continue;
            }
            out.push((raw, bounds));
            // Everything below an opaque window covering the whole area is hidden.
            let layered = ex & WS_EX_LAYERED.0 as isize != 0;
            if (!layered && covers(bounds, area)) || out.len() >= MAX_WINDOWS {
                break;
            }
        }
    }
    out.reverse();
    out
}

/// `dst` (w×h BGRA) ← `src` blended at (x, y). WGC pixels are premultiplied.
fn blend(dst: &mut [u8], w: usize, src: &[u8], sw: usize, sh: usize, x: usize, y: usize) {
    for row in 0..sh {
        let s = &src[row * sw * 4..(row + 1) * sw * 4];
        let o = ((y + row) * w + x) * 4;
        let d = &mut dst[o..o + sw * 4];
        for (dp, sp) in d
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(s.as_chunks::<4>().0)
        {
            let a = sp[3] as u32;
            if a == 255 {
                *dp = *sp;
            } else if a > 0 {
                let k = 255 - a;
                for c in 0..3 {
                    dp[c] = (sp[c] as u32 + dp[c] as u32 * k / 255).min(255) as u8;
                }
            }
        }
    }
}

impl Backend for CompositeCapture {
    fn name(&self) -> &'static str {
        "composite"
    }

    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool {
        if !self.desktop.grab(r, out) {
            return false;
        }
        let w = (r.right - r.left) as usize;
        let now = Instant::now();
        let mut scratch = std::mem::take(&mut self.scratch);

        for (raw, bounds) in windows_under(r) {
            let Some(part) = intersect(r, bounds) else {
                continue;
            };
            if let Some(cap) = self.window(raw, now) {
                // Until its first frame arrives, the window simply isn't drawn yet.
                if cap.grab(part, &mut scratch) {
                    let (pw, ph) = (
                        (part.right - part.left) as usize,
                        (part.bottom - part.top) as usize,
                    );
                    if scratch.len() >= pw * ph * 4 {
                        blend(
                            out,
                            w,
                            &scratch,
                            pw,
                            ph,
                            (part.left - r.left) as usize,
                            (part.top - r.top) as usize,
                        );
                    }
                }
            }
        }
        self.scratch = scratch;

        self.prune(now);
        true
    }

    /// Same stack, drawn by the GPU: the desktop, then each window blended
    /// over it, straight from their capture textures. No readback.
    fn layers(&mut self, r: RECT, out: &mut Vec<Layer>) -> Option<bool> {
        out.clear();
        let (desktop, mut fresh) = self.desktop.layer(r, false)?;
        out.push(desktop);
        let now = Instant::now();
        for (raw, bounds) in windows_under(r) {
            if intersect(r, bounds).is_none() {
                continue;
            }
            if let Some((layer, new)) = self.window(raw, now).and_then(|c| c.layer(r, true)) {
                fresh |= new;
                out.push(layer);
            }
        }
        self.prune(now);
        Some(fresh)
    }
}

impl CompositeCapture {
    /// The capture of window `raw`, opened on first use (and retried a while
    /// after a failure). Marks it used.
    fn window(&mut self, raw: isize, now: Instant) -> Option<&mut DesktopCapture> {
        let slot = self
            .windows
            .entry(raw)
            .or_insert(Slot::Failed(now.checked_sub(RETRY).unwrap_or(now)));
        if let Slot::Failed(when) = slot {
            if now.duration_since(*when) < RETRY {
                return None;
            }
            *slot = match DesktopCapture::with_gpu(Source::Window(raw), &self.gpu) {
                Ok(c) => Slot::Live(Box::new(c), now),
                Err(e) => {
                    eprintln!("[glass] {e}");
                    Slot::Failed(now)
                }
            };
        }
        match slot {
            Slot::Live(cap, used) => {
                *used = now;
                Some(cap)
            }
            Slot::Failed(_) => None,
        }
    }

    /// Drops sessions of windows that stayed away (closed, moved, minimized).
    fn prune(&mut self, now: Instant) {
        self.windows.retain(|_, s| match s {
            Slot::Live(_, used) => now.duration_since(*used) < KEEP,
            Slot::Failed(when) => now.duration_since(*when) < RETRY * 4,
        });
    }
}
