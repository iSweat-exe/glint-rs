// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The live previews of an app's windows (WindowPreview.tsx): its windows'
//! titles and close buttons, over slots DWM draws the windows in.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use glint_apps::{AppWindow, Preview};
use glint_host::Ctx;
use glint_ui as ui;
use glint_ui::bubble::{self, Bubble};
use gpui::{
    Bounds, Context, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    StatefulInteractiveElement, Styled, Window, canvas, div, px,
};

const THUMB_H: f32 = 150.0;
/// The thumbnails never shrink under this, to fit a narrow screen.
const THUMB_LEAST_H: f32 = 80.0;
/// The widest frame, at `THUMB_H`: a bit over 16:9.
const THUMB_MAX_W: f32 = 280.0;
/// Room for the icon, a few letters and the close button.
const COLUMN_MIN_W: f32 = 120.0;
const MAX_WINDOWS: usize = 6;
const PAD: f32 = 8.0;
const COLUMN_PAD: f32 = 6.0;
const TITLE_H: f32 = 24.0;
/// Who owns the bubble of a title.
const TITLE_TIP: &str = "preview-title";

/// A window's frame: its proportions, as large as fits for thumbnails
/// `height` high, so that nothing shows around what DWM draws.
fn frame(w: &AppWindow, height: f32) -> (f32, f32) {
    let widest = height * THUMB_MAX_W / THUMB_H;
    if w.width <= 0 || w.height <= 0 {
        return (widest, height);
    }
    let k = (widest / w.width as f32).min(height / w.height as f32);
    (w.width as f32 * k, w.height as f32 * k)
}

fn column_width(w: &AppWindow, height: f32) -> f32 {
    frame(w, height).0.max(COLUMN_MIN_W) + 2.0 * COLUMN_PAD
}

fn panel_width(windows: &[AppWindow], height: f32) -> f32 {
    let columns: f32 = windows
        .iter()
        .take(MAX_WINDOWS)
        .map(|w| column_width(w, height))
        .sum();
    columns + 2.0 * PAD
}

/// The thumbnails' height for these windows: less when the panel would be
/// wider than `room`.
pub fn thumb_height(windows: &[AppWindow], room: f32) -> f32 {
    let mut height = THUMB_H;
    while height > THUMB_LEAST_H && panel_width(windows, height) > room {
        height -= 5.0;
    }
    height
}

/// The panel's size for these windows, their thumbnails `height` high.
pub fn size(windows: &[AppWindow], height: f32) -> (f32, f32) {
    (
        panel_width(windows, height),
        2.0 * PAD + 2.0 * COLUMN_PAD + TITLE_H + height,
    )
}

/// What DWM draws, kept while the panel is open.
#[derive(Clone, Default)]
pub struct Thumbs(Rc<RefCell<Drawn>>);

#[derive(Default)]
struct Drawn {
    windows: HashMap<isize, Preview>,
    /// The panel is closing: it is still drawn, its windows must not be.
    closed: bool,
}

impl Thumbs {
    /// Takes the windows off the screen, for good.
    pub fn close(&self) {
        let mut d = self.0.borrow_mut();
        d.windows.clear();
        d.closed = true;
    }
}

pub struct Previews {
    ctx: Ctx,
    windows: Vec<AppWindow>,
    /// The thumbnails' height.
    height: f32,
    /// The dock's window, the previews are drawn in.
    ui: isize,
    thumbs: Thumbs,
    /// The app's path and name: its icon stands in for a window DWM cannot draw.
    app: (String, String),
}

impl Previews {
    pub fn new(
        ctx: Ctx,
        windows: Vec<AppWindow>,
        height: f32,
        ui: isize,
        thumbs: Thumbs,
        app: (String, String),
    ) -> Self {
        Self {
            ctx,
            windows,
            height,
            ui,
            thumbs,
            app,
        }
    }

    /// The panel stopped moving: DWM can draw.
    fn slot(&self, id: isize) -> impl IntoElement + use<> {
        let (ui, thumbs) = (self.ui, self.thumbs.clone());
        canvas(
            |_, _, _| {},
            move |b: Bounds<Pixels>, _, window, _| {
                let k = window.scale_factor();
                let at = |p: Pixels| (f32::from(p) * k).round() as i32;
                let mut drawn = thumbs.0.borrow_mut();
                if drawn.closed {
                    return;
                }
                let all = &mut drawn.windows;
                if let std::collections::hash_map::Entry::Vacant(e) = all.entry(id)
                    && let Some(p) = Preview::new(ui, id)
                {
                    e.insert(p);
                }
                if let Some(p) = all.get_mut(&id) {
                    p.place(at(b.left()), at(b.top()), at(b.right()), at(b.bottom()));
                }
            },
        )
        .size_full()
    }
}

impl Render for Previews {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let hover = th.hover;
        let height = self.height;
        let columns: Vec<_> = self
            .windows
            .iter()
            .take(MAX_WINDOWS)
            .enumerate()
            .map(|(i, w)| {
                let id = w.id;
                let ctx = self.ctx.clone();
                let (frame_w, frame_h) = frame(w, height);
                div()
                    .id(("preview", i))
                    .flex_none()
                    .w(px(column_width(w, height)))
                    .p(px(COLUMN_PAD))
                    .rounded(px(12.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(TITLE_H))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_none().child(ui::app_tile(
                                &self.app.0,
                                &self.app.1,
                                16.0,
                            )))
                            .child({
                                // The title is cut to the thumbnail's width: the
                                // whole of it, in a bubble (a `title` attribute
                                // in WindowPreview.tsx).
                                let full = w.title.clone();
                                ui::text(w.title.clone(), 11.5, th.fg)
                                    .id(("preview-title", i))
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .on_mouse_move(move |e, window, _| {
                                        if !full.is_empty()
                                            && bubble::show(Bubble {
                                                owner: TITLE_TIP.into(),
                                                at: e.position,
                                                t: 0.0,
                                                title: None,
                                                text: full.clone(),
                                                small: true,
                                            })
                                        {
                                            window.refresh();
                                        }
                                    })
                                    .on_hover(|on, window, _| {
                                        if !*on && bubble::clear_of(TITLE_TIP) {
                                            window.refresh();
                                        }
                                    })
                            })
                            .child(
                                div()
                                    .id(("preview-close", i))
                                    .size(px(18.0))
                                    .flex_none()
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(hover))
                                    .child(ui::glyph("close", 8.0, th.dim))
                                    .on_click(cx.listener(move |p, _, _, cx| {
                                        cx.stop_propagation();
                                        bubble::clear_of(TITLE_TIP);
                                        glint_apps::close_window(id);
                                        p.windows.retain(|w| w.id != id);
                                        p.thumbs.0.borrow_mut().windows.remove(&id);
                                        if p.windows.is_empty() {
                                            p.ctx.close_menus(cx);
                                        }
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .h(px(height))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(frame_w))
                                    .h(px(frame_h))
                                    .rounded(px(6.0))
                                    .bg(th.fill)
                                    .relative()
                                    // Under the window: seen only where DWM
                                    // draws nothing.
                                    .child(
                                        div()
                                            .absolute()
                                            .size_full()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(ui::app_tile(&self.app.0, &self.app.1, 40.0)),
                                    )
                                    .child(div().absolute().size_full().child(self.slot(id))),
                            ),
                    )
                    .on_click(move |_, _, cx| {
                        glint_apps::focus_window(id);
                        ctx.close_menus(cx);
                    })
            })
            .collect();
        div()
            .size_full()
            .p(px(PAD))
            .flex()
            .text_color(th.fg)
            .children(columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(width: i32, height: i32) -> AppWindow {
        AppWindow {
            id: 1,
            title: String::new(),
            width,
            height,
        }
    }

    #[test]
    fn a_frame_has_the_window_s_proportions() {
        let (w, h) = frame(&window(1920, 1080), 150.0);
        assert!((w / h - 16.0 / 9.0).abs() < 0.01 && h == 150.0);
        // Very wide: as wide as allowed, and lower.
        let (w, h) = frame(&window(3440, 1000), 150.0);
        assert!(w == THUMB_MAX_W && h < 150.0);
        // Narrow: its column still has room for the title.
        assert_eq!(column_width(&window(400, 900), 150.0), 132.0);
    }

    #[test]
    fn thumbnails_shrink_to_fit_the_screen() {
        let six = vec![window(1920, 1080); 6];
        assert_eq!(thumb_height(&six[..2], 1900.0), THUMB_H);
        let h = thumb_height(&six, 1256.0);
        assert!(h < THUMB_H && size(&six, h).0 <= 1256.0);
    }
}
