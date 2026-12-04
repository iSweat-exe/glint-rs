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

const THUMB_H: f32 = 104.0;
const THUMB_MIN_W: f32 = 112.0;
const THUMB_MAX_W: f32 = 196.0;
const MAX_WINDOWS: usize = 6;
const PAD: f32 = 8.0;
const COLUMN_PAD: f32 = 6.0;
const TITLE_H: f32 = 24.0;
/// Who owns the bubble of a title.
const TITLE_TIP: &str = "preview-title";

fn thumb_width(w: &AppWindow) -> f32 {
    if w.height <= 0 {
        return THUMB_MAX_W;
    }
    (THUMB_H * w.width as f32 / w.height as f32).clamp(THUMB_MIN_W, THUMB_MAX_W)
}

/// The panel's size for these windows.
pub fn size(windows: &[AppWindow]) -> (f32, f32) {
    let columns: f32 = windows
        .iter()
        .take(MAX_WINDOWS)
        .map(|w| thumb_width(w) + 2.0 * COLUMN_PAD)
        .sum();
    (
        columns + 2.0 * PAD,
        2.0 * PAD + 2.0 * COLUMN_PAD + TITLE_H + THUMB_H,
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
        ui: isize,
        thumbs: Thumbs,
        app: (String, String),
    ) -> Self {
        Self {
            ctx,
            windows,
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
        let columns: Vec<_> = self
            .windows
            .iter()
            .take(MAX_WINDOWS)
            .enumerate()
            .map(|(i, w)| {
                let id = w.id;
                let ctx = self.ctx.clone();
                div()
                    .id(("preview", i))
                    .flex_none()
                    .w(px(thumb_width(w) + 2.0 * COLUMN_PAD))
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
                            .h(px(THUMB_H))
                            .rounded(px(6.0))
                            .bg(th.fill)
                            .relative()
                            // Under the window: seen only where DWM draws nothing.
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
