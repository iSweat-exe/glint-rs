// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's windows on the screen. GPUI's buffers and the glass's are as big
//! as their windows, so these are a band along the bar's edge, and take the
//! whole work area only while something reaches up into it (the launcher, the
//! settings, a tall panel).
//!
//! The dock lays itself out in the work area all the same: "area" coordinates
//! are those of a window over all of it. The window shows the part of the area
//! at the bar's edge: at the bottom, what is drawn is moved up by the height
//! the window lacks (`above`).

use super::*;

/// Room over the bar (under it, at the top) of the window at rest: titles,
/// previews, the right-click menu, bouncing icons. What reaches further takes
/// the whole work area.
const BAND_ROOM: f32 = 320.0;
/// The window stays tall this long after nothing needs it.
const SHRINK_AFTER: Duration = Duration::from_secs(3);
/// A resize asked and not done after this long: Windows did otherwise.
const RESIZE_PATIENCE: Duration = Duration::from_millis(500);

/// The window's client area on the work area `work`: all of it, or `band` px
/// along the bar's edge.
fn client_for(work: RECT, top: bool, band: Option<i32>) -> RECT {
    let Some(band) = band.map(|b| b.min(work.bottom - work.top)) else {
        return work;
    };
    if top {
        RECT {
            bottom: work.top + band,
            ..work
        }
    } else {
        RECT {
            top: work.bottom - band,
            ..work
        }
    }
}

/// The area of a window whose client area is `client`: `full` px tall (the
/// work area's height), from the bar's edge.
fn area_for(client: RECT, top: bool, full: i32) -> RECT {
    let full = full.max(client.bottom - client.top);
    if top {
        RECT {
            bottom: client.top + full,
            ..client
        }
    } else {
        RECT {
            top: client.bottom - full,
            ..client
        }
    }
}

/// Something `h` tall at `y`, with `reach` around it, goes out of the band of
/// `band` px at the bar's edge of an area `area` tall.
fn out_of_band(y: f32, h: f32, reach: f32, area: f32, band: f32, top: bool) -> bool {
    if top {
        y + h + reach > band
    } else {
        y - reach < area - band
    }
}

impl Dock {
    /// The dock's area: the window's width, the work area's height.
    pub(super) fn area(&self, window: &Window) -> (f32, f32) {
        let s = window.viewport_size();
        (f32::from(s.width), f32::from(s.height).max(self.full_h))
    }

    /// How much of the area is over the window.
    pub(super) fn above(&self, window: &Window) -> f32 {
        if self.top {
            0.0
        } else {
            self.area(window).1 - f32::from(window.viewport_size().height)
        }
    }

    fn band_height(&self) -> f32 {
        self.m.margin + self.m.height + BAND_ROOM
    }

    /// The window is to take the whole work area: at once when something needs
    /// it, and a while after nothing does.
    fn wants_tall(&mut self) -> bool {
        let (band, reach) = (self.band_height(), menus::SHADOW.reach());
        let needed = !self.banded
            || self.menus.iter().any(|m| {
                let reach = reach + m.grow.nudge.abs();
                out_of_band(m.shape.y, m.shape.h, reach, self.full_h, band, self.top)
            });
        if needed {
            (self.tall, self.low_since) = (true, None);
        } else if self.tall
            // Away, nothing shows of the change.
            && (self.hidden
                || self.low_since.get_or_insert_with(Instant::now).elapsed() >= SHRINK_AFTER)
        {
            (self.tall, self.low_since) = (false, None);
        }
        self.tall
    }

    /// Keeps the dock on the work area (it grows when the taskbar is hidden,
    /// shrinks when it is back), over all of it or in a band.
    pub(super) fn follow_work_area(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(now), Some(whole)) = (win::client_rect(self.ui), win::window_rect(self.ui))
        else {
            return;
        };
        let middle = ((now.left + now.right) / 2, (now.top + now.bottom) / 2);
        // The screen the dock moved to, or the one it is on.
        let monitor =
            win::monitor_by_handle(self.home).or_else(|| win::monitor_at(middle.0, middle.1));
        let Some(monitor) = monitor else {
            return;
        };
        let mut work = monitor.work;
        // The space reserved is the dock's own.
        if self.reserved {
            if self.top {
                work.top = monitor.rect.top;
            } else {
                work.bottom = monitor.rect.bottom;
            }
        }
        if work.right <= work.left || work.bottom <= work.top {
            return;
        }
        let k = window.scale_factor();
        self.full_h = (work.bottom - work.top) as f32 / k;
        let new_area = self.work != Some(work);
        if new_area {
            self.work = Some(work);
            self.asked = None;
        }
        let band = (!self.wants_tall()).then(|| (self.band_height() * k).round() as i32);
        let wanted = client_for(work, self.top, band);
        // Windows is asked once per place: it may put the window otherwise.
        if self.asked == Some(wanted) {
            return;
        }
        self.asked = Some(wanted);
        if now == wanted && self.resizing.is_none() {
            return;
        }
        // The client area on `wanted`: the frame goes around it.
        let to = RECT {
            left: wanted.left - (now.left - whole.left),
            top: wanted.top - (now.top - whole.top),
            right: wanted.right + (whole.right - now.right),
            bottom: wanted.bottom + (whole.bottom - now.bottom),
        };
        if new_area {
            // Their places were those of the previous area.
            self.close_menus_of_old_bar(cx);
        }
        // Until it is drawn again, the last picture stays at the window's top
        // left: clipped to where things will be, it shows nothing rather than
        // the bar at the wrong height.
        self.resizing = Some((Instant::now(), wanted));
        if !self.region.is_empty() {
            self.apply_region(k);
        }
        // From another thread: moved from here, GPUI would hear of its new
        // size in the middle of this update, and drop it.
        let ui = self.ui.0 as isize;
        cx.background_executor()
            .spawn(async move { win::resize_and_repaint(win::hwnd(ui), to) })
            .detach();
        cx.notify();
    }

    /// The glass window on the dock's client area, and the glass target.
    /// Checked on every tick and frame: a no-op unless the dock window moved.
    pub(super) fn place_glass(&mut self, window: &Window) {
        let Some(client) = win::client_rect(self.ui) else {
            return;
        };
        if let Some((since, to)) = self.resizing
            && (to == client || since.elapsed() >= RESIZE_PATIENCE)
        {
            self.resizing = None;
            self.region.clear();
        }
        let k = window.scale_factor();
        let area = area_for(client, self.top, (self.full_h * k).round() as i32);
        if self.client == Some(client) && self.placed == Some(area) {
            return;
        }
        (self.client, self.placed) = (Some(client), Some(area));
        self.region.clear(); // re-applied with the new place
        if let Some(g) = &self.glass {
            g.place(client);
        }
        let monitor = win::monitor_at(
            (client.left + client.right) / 2,
            (client.top + client.bottom) / 2,
        );
        glass::set_target(monitor.map(|m| glass::Target {
            client,
            monitor: m.rect,
            scale: k as f64,
        }));
    }

    /// Clips both windows to `self.region`, where they are or, while a resize
    /// is on its way, where they will be.
    pub(super) fn apply_region(&self, k: f32) {
        let (Some(window), Some(now)) = (win::window_rect(self.ui), win::client_rect(self.ui))
        else {
            return;
        };
        let client = self.resizing.map_or(now, |(_, to)| to);
        let area = area_for(client, self.top, (self.full_h * k).round() as i32);
        // The dock window's region is in window coordinates: its client area
        // may start inside it.
        let frame = (
            client.left - (now.left - window.left),
            client.top - (now.top - window.top),
        );
        let at = |(x, y): (i32, i32)| -> Vec<(RECT, i32)> {
            let (dx, dy) = (area.left - x, area.top - y);
            self.region
                .iter()
                .map(|(r, radius)| {
                    let moved = RECT {
                        left: r.left + dx,
                        top: r.top + dy,
                        right: r.right + dx,
                        bottom: r.bottom + dy,
                    };
                    (moved, *radius)
                })
                .collect()
        };
        win::set_region(self.ui, win::region(&at(frame)));
        if let Some(g) = &self.glass {
            g.set_region(win::region(&at((client.left, client.top))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn the_band_is_at_the_bars_edge_and_the_area_stays_the_work_area() {
        assert_eq!(client_for(WORK, false, None), WORK);
        let band = client_for(WORK, false, Some(400));
        assert_eq!((band.top, band.bottom), (680, 1080));
        assert_eq!(area_for(band, false, 1080), WORK);
        let band = client_for(WORK, true, Some(400));
        assert_eq!((band.top, band.bottom), (0, 400));
        assert_eq!(area_for(band, true, 1080), WORK);
        // A screen lower than the band.
        assert_eq!(client_for(WORK, false, Some(2000)), WORK);
    }

    #[test]
    fn only_what_reaches_out_of_the_band_needs_the_whole_area() {
        // A menu over a bottom bar: 100 px tall, above 1000.
        assert!(!out_of_band(900.0, 100.0, 30.0, 1080.0, 400.0, false));
        assert!(out_of_band(200.0, 800.0, 30.0, 1080.0, 400.0, false));
        assert!(!out_of_band(80.0, 100.0, 30.0, 1080.0, 400.0, true));
        assert!(out_of_band(80.0, 800.0, 30.0, 1080.0, 400.0, true));
    }
}
