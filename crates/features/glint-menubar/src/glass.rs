// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The glass under the drop and under the bar: the dock's own engine, a second
//! pane of it, in a window right under the bar's.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use glint_geometry::motion::Shape;
use glint_glass::{GlassWindow, Shadow, Surface, Target, bar};
use glint_platform::{self as win, HWND, RECT};
use glint_settings::BarTheme;

use crate::HEIGHT;
use crate::drop::{SHOULDER, radius, worn};

/// How far past the screen's edges the bar's glass goes, so that its highlight
/// shows along the bottom alone.
const OVERHANG: f32 = 32.0;

#[derive(Default)]
pub(crate) struct Pane {
    window: Option<GlassWindow>,
    /// The engine gave up: the drop is its tint alone.
    failed: Arc<AtomicBool>,
    /// Where it was last put: the client area and the region's parts.
    put: Option<(RECT, i32, RECT)>,
}

impl Pane {
    pub fn is_on(&self) -> bool {
        self.window.is_some() && !self.failed.load(Ordering::Relaxed)
    }

    /// Opens or closes the pane with the themes of the drop (`theme`) and of
    /// the bar, and keeps it on the bar. `drop`: the size of the drop's shape,
    /// logical px. True when it just opened: its surfaces are to be drawn.
    pub fn follow(
        &mut self,
        theme: BarTheme,
        bar_theme: BarTheme,
        ui: HWND,
        client: RECT,
        monitor: RECT,
        k: f32,
        drop: Option<(f32, f32)>,
    ) -> bool {
        let under_bar = bar_theme == BarTheme::Glass;
        let under_drop = worn(theme, bar_theme) == BarTheme::Glass;
        let glassy = under_bar || under_drop;
        // No glass with a contrast theme or without transparency effects.
        let wanted = glassy && !glint_ui::access::flat() && !self.failed.load(Ordering::Relaxed);
        if !wanted {
            // Other themes: the next time starts afresh.
            if !glassy {
                self.failed = Arc::default();
            }
            self.close();
            return false;
        }
        let opening = self.window.is_none();
        if opening {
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
                    return false;
                }
            }
        }
        let Some(window) = &self.window else {
            return false;
        };
        // Nothing outside the bar and the drop takes a click or shows.
        let (w, h) = drop.filter(|_| under_drop).unwrap_or_default();
        let strip = if under_bar {
            (HEIGHT * k).round() as i32
        } else {
            0
        };
        let width = (client.right - client.left) as f32;
        let part = RECT {
            left: ((width - w * k) / 2.0) as i32,
            top: 0,
            right: ((width + w * k) / 2.0).ceil() as i32,
            bottom: (h * k).ceil() as i32,
        };
        if self.put != Some((client, strip, part)) {
            self.put = Some((client, strip, part));
            window.place(client);
            let bar_part = RECT {
                left: 0,
                top: 0,
                right: client.right - client.left,
                bottom: strip,
            };
            window.set_region(win::region(&[(bar_part, 0), (part, 0)]));
            window.show(true);
        }
        bar::set_target(Some(Target {
            client,
            monitor,
            scale: f64::from(k),
        }));
        opening
    }

    /// The bar, if it is of glass, and the drop as it is drawn now: its size
    /// and how far open, in the middle of a window `width` wide.
    pub fn draw(
        &self,
        bar_glass: bool,
        drop: Option<((f32, f32), f32)>,
        width: f32,
        moving: bool,
        k: f32,
    ) {
        if self.window.is_none() {
            return;
        }
        let strip = bar_glass.then(|| Surface {
            shape: Shape {
                x: -OVERHANG,
                y: -OVERHANG,
                w: width + 2.0 * OVERHANG,
                h: HEIGHT + OVERHANG,
                r: 0.0,
                opacity: 1.0,
            },
            grow: None,
            slides: false,
            live: false,
            reach: None,
            shadow: Shadow::NONE,
            shoulder: 0.0,
        });
        // The drop over the bar: drawn last.
        let surfaces = strip
            .into_iter()
            .chain(drop.into_iter().map(|((w, h), open)| Surface {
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
            }))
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
