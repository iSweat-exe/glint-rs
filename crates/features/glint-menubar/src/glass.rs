// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The glass under the drop: the dock's own engine, a second pane of it, in a
//! window right under the bar's.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use glint_geometry::motion::Shape;
use glint_glass::{GlassWindow, Shadow, Surface, Target, bar};
use glint_platform::{self as win, HWND, RECT};
use glint_settings::BarTheme;

use crate::drop::{SHOULDER, radius};

#[derive(Default)]
pub(crate) struct Pane {
    window: Option<GlassWindow>,
    /// The engine gave up: the drop is its tint alone.
    failed: Arc<AtomicBool>,
    /// Where it was last put: the client area and the region's part.
    put: Option<(RECT, RECT)>,
}

impl Pane {
    pub fn is_on(&self) -> bool {
        self.window.is_some() && !self.failed.load(Ordering::Relaxed)
    }

    /// Opens or closes the pane with the theme, and keeps it on the bar.
    /// `drop`: the size of the drop's shape, logical px.
    pub fn follow(
        &mut self,
        theme: BarTheme,
        ui: HWND,
        client: RECT,
        monitor: RECT,
        k: f32,
        drop: Option<(f32, f32)>,
    ) {
        // No glass with a contrast theme or without transparency effects.
        let wanted = theme == BarTheme::Glass
            && !glint_ui::access::flat()
            && !self.failed.load(Ordering::Relaxed);
        if !wanted {
            // Another theme: the next time starts afresh.
            if theme != BarTheme::Glass {
                self.failed = Arc::default();
            }
            self.close();
            return;
        }
        if self.window.is_none() {
            match GlassWindow::create() {
                Ok(window) => {
                    window.own(ui);
                    let failed = self.failed.clone();
                    bar::start(ui, window.hwnd(), move |e| {
                        log::warn!("menu bar glass: {e}");
                        failed.store(true, Ordering::Relaxed);
                    });
                    self.window = Some(window);
                }
                Err(e) => {
                    log::warn!("menu bar glass: {e}");
                    self.failed.store(true, Ordering::Relaxed);
                    return;
                }
            }
        }
        let Some(window) = &self.window else {
            return;
        };
        // Nothing outside the drop takes a click or shows.
        let (w, h) = drop.unwrap_or_default();
        let width = (client.right - client.left) as f32;
        let part = RECT {
            left: ((width - w * k) / 2.0) as i32,
            top: 0,
            right: ((width + w * k) / 2.0).ceil() as i32,
            bottom: (h * k).ceil() as i32,
        };
        if self.put != Some((client, part)) {
            self.put = Some((client, part));
            window.place(client);
            window.set_region(win::region(&[(part, 0)]));
            window.show(true);
        }
        bar::set_target(Some(Target {
            client,
            monitor,
            scale: f64::from(k),
        }));
    }

    /// The drop as it is drawn now: its size and how far open, in the middle
    /// of a window `width` wide.
    pub fn draw(&self, drop: Option<((f32, f32), f32)>, width: f32, moving: bool, k: f32) {
        if self.window.is_none() {
            return;
        }
        let surfaces = drop
            .into_iter()
            .map(|((w, h), open)| Surface {
                shape: Shape {
                    x: (width - w) / 2.0,
                    y: 0.0,
                    w,
                    h,
                    r: radius(open, w, h),
                    opacity: 1.0,
                },
                grow: None,
                slides: false,
                live: moving,
                reach: None,
                shadow: Shadow::NONE,
                shoulder: SHOULDER,
            })
            .collect();
        bar::set_surfaces(surfaces, k);
    }

    pub fn hide(&mut self) {
        self.put = None;
        if let Some(window) = &self.window {
            window.show(false);
            bar::set_target(None);
        }
    }

    pub fn set_topmost(&self, on: bool) {
        if let Some(window) = &self.window {
            win::set_topmost(window.hwnd(), on);
        }
    }

    fn close(&mut self) {
        if self.window.is_some() {
            bar::set_target(None);
            bar::stop();
            self.window = None;
            self.put = None;
        }
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.close();
    }
}
