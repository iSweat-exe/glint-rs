// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! An app's icon. Only the icons on screen are loaded, and they are dropped
//! when they leave it: there is no other cache.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glint_apps::AppIcon;
use gpui::{
    Bounds, Corners, IntoElement as _, ParentElement, Pixels, RenderImage, Styled, Window, canvas,
    div, point, prelude::FluentBuilder as _, px, rgb, size,
};

use crate::theme::WHITE;
use crate::{picture, strong, zoom, zoomed};

/// An app's icon (AppIcon.tsx): the shell's icon once extracted, Windows'
/// logo for Start (34/46 of the lens), else the grey letter tile (40/46,
/// radius 22.5 %).
pub fn app_tile(path: &str, name: &str, side: f32) -> gpui::AnyElement {
    let side = zoomed(side);
    // What is inside is sized from the side, already scaled.
    zoom(1.0, || app_tile_at(path, name, side))
}

fn app_tile_at(path: &str, name: &str, side: f32) -> gpui::AnyElement {
    if path == glint_apps::START {
        return div()
            .size(px(side))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(picture("windows", side * 34.0 / 46.0))
            .into_any_element();
    }
    let came = came(path);
    let path = path.to_string();
    // It asks for its icon when painted, if any of it is on screen.
    let icon = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let screen = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
            let seen = bounds.intersect(&window.content_mask().bounds);
            let seen = seen.intersect(&screen).size;
            if !path.is_empty() && seen.width > px(0.0) && seen.height > px(0.0) {
                paint_icon(&path, bounds, window);
            }
        },
    )
    .absolute()
    .size_full();
    let s = side * 40.0 / 46.0;
    let initial: String = name
        .trim()
        .chars()
        .next()
        .map_or("?".into(), |c| c.to_uppercase().collect());
    div()
        .relative()
        .size(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .when(!came, |d| {
            d.child(
                div()
                    .size(px(s))
                    .rounded(px(s * 0.225))
                    .bg(gpui::linear_gradient(
                        180.0,
                        gpui::linear_color_stop(rgb(0xa1a1a6), 0.0),
                        gpui::linear_color_stop(rgb(0x6e6e73), 1.0),
                    ))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(strong(initial, side * 20.0 / 46.0, WHITE)),
            )
        })
        .child(icon)
        .into_any_element()
}

/// The sizes an icon is kept in, px. GPUI draws images without mipmaps: a
/// 256 px icon drawn at 46 px would be jagged. The smallest size that is
/// large enough is drawn, so icons are sharp at rest and magnified.
const LEVELS: [u32; 7] = [32, 48, 64, 96, 128, 192, 256];

/// An icon not drawn for this long is dropped.
const KEPT: Duration = Duration::from_secs(1);

/// An icon on screen: its pixels, and the sizes made of it so far.
struct Icon {
    source: AppIcon,
    levels: [Option<Arc<RenderImage>>; LEVELS.len()],
    /// When it was last drawn, and in which frame.
    drawn: (Instant, u64),
    /// Asked for larger.
    reloading: bool,
}

impl Icon {
    fn new(source: AppIcon) -> Self {
        Self {
            source,
            levels: Default::default(),
            drawn: (Instant::now(), FRAME.get()),
            reloading: false,
        }
    }

    /// The icon for `size` px (device px).
    fn image(&mut self, size: f32) -> Option<Arc<RenderImage>> {
        let i = level(size);
        if self.levels[i].is_none() {
            let (w, h, bgra) = self.source.scaled(LEVELS[i]);
            let pixels = image::RgbaImage::from_raw(w, h, bgra)?;
            self.levels[i] = Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])));
        }
        self.levels[i].clone()
    }
}

fn level(size: f32) -> usize {
    LEVELS
        .iter()
        .position(|l| *l as f32 >= size)
        .unwrap_or(LEVELS.len() - 1)
}

thread_local! {
    /// The icons on screen.
    static ICONS: RefCell<HashMap<String, Icon>> = RefCell::default();
    /// Images to take out of GPUI's atlas (a larger icon replaced them).
    static REPLACED: RefCell<Vec<Arc<RenderImage>>> = RefCell::default();
    static FRAME: Cell<u64> = const { Cell::new(0) };
    /// The frame, and when, untaken icons were last dropped.
    static SWEPT: Cell<Option<(u64, Instant)>> = const { Cell::new(None) };
}

/// A frame starts: the whole window is drawn.
pub fn icons_frame() {
    FRAME.set(FRAME.get() + 1);
}

/// Says an icon is still on screen: one shown by a window that is not drawn
/// with the dock's frames (the top bar).
pub fn keep_icon(path: &str) {
    ICONS.with_borrow_mut(|icons| {
        if let Some(icon) = icons.get_mut(path) {
            icon.drawn = (Instant::now(), FRAME.get());
        }
    });
}

/// Drops the icons that left the screen. Called now and then.
pub fn drop_unseen_icons(window: &mut Window) {
    let (now, frame) = (Instant::now(), FRAME.get());
    let mut gone = REPLACED.take();
    ICONS.with_borrow_mut(|icons| {
        icons.retain(|path, icon| {
            let (at, in_frame) = icon.drawn;
            // Without a newer frame, it is still on screen.
            if in_frame == frame || now - at < KEPT {
                return true;
            }
            gone.extend(icon.levels.iter_mut().filter_map(Option::take));
            glint_apps::forget_icon(path);
            false
        });
    });
    for image in gone {
        if let Err(e) = window.drop_image(image) {
            log::debug!("icons: atlas: {e:#}");
        }
    }
    // What came and was not taken by a frame drawn since is for nobody.
    match SWEPT.get() {
        Some((f, at)) if frame < f + 2 || now - at < KEPT => {}
        _ => {
            SWEPT.set(Some((frame, now)));
            glint_apps::drop_untaken_icons();
        }
    }
}

/// The icon came: the letter tile is not drawn any more. The pixels move
/// from the service to here the first time: they are never held twice.
fn came(path: &str) -> bool {
    ICONS.with_borrow_mut(|icons| {
        let known = icons.get(path);
        if known.is_none_or(|i| i.reloading)
            && let Some(source) = glint_apps::take_icon(path)
            && let Some(old) = icons.insert(path.to_string(), Icon::new(source))
        {
            REPLACED.with_borrow_mut(|r| r.extend(old.levels.into_iter().flatten()));
        }
        icons.contains_key(path)
    })
}

fn paint_icon(path: &str, bounds: Bounds<Pixels>, window: &mut Window) {
    let side = f32::from(bounds.size.width);
    let wanted = side * window.scale_factor();
    let Some((image, (w, h))) = ICONS.with_borrow_mut(|icons| {
        let Some(icon) = icons.get_mut(path) else {
            glint_apps::ask_icon(path, wanted.ceil() as u32);
            return None;
        };
        icon.drawn = (Instant::now(), FRAME.get());
        let (w, h) = icon.source.size();
        if icon.source.is_small() && !icon.reloading && wanted > w.max(h) as f32 {
            icon.reloading = true;
            glint_apps::forget_icon(path);
            glint_apps::ask_icon(path, wanted.ceil() as u32);
        }
        Some((icon.image(wanted)?, (w, h)))
    }) else {
        return;
    };
    // Whole, centred, whatever its proportions.
    let longest = w.max(h).max(1) as f32;
    let fit = size(px(side * w as f32 / longest), px(side * h as f32 / longest));
    let origin = point(
        bounds.origin.x + (bounds.size.width - fit.width) / 2.0,
        bounds.origin.y + (bounds.size.height - fit.height) / 2.0,
    );
    let fit = Bounds::new(origin, fit);
    if let Err(e) = window.paint_image(fit, fit, Corners::default(), image, 0, false) {
        log::debug!("icon: {path}: {e:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_size_large_enough_is_drawn() {
        assert_eq!(LEVELS[level(46.0)], 48);
        assert_eq!(LEVELS[level(64.0)], 64);
        assert_eq!(LEVELS[level(92.0)], 96);
        assert_eq!(LEVELS[level(184.0)], 192);
        assert_eq!(LEVELS[level(400.0)], 256);
    }
}
