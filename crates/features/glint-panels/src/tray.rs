// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The system tray popover (TrayGrid): the notification-area icons in a
//! grid. Left click: the icon's action; right click: its menu.

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use glint_desktop::tray;
use glint_host::Ctx;
use glint_i18n::t;
use glint_ui as ui;

pub struct Tray {
    ctx: Ctx,
}

impl Tray {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

impl Render for Tray {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let items = tray::items();
        if items.is_empty() {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(ui::hint(t().tray_empty, &th));
        }
        let hover = th.hover;
        div()
            .size_full()
            .p(px(12.0))
            .child(div().grid().grid_cols(4).gap(px(8.0)).children(
                items.into_iter().enumerate().map(|(i, item)| {
                    let (left, right) = (item.clone(), item.clone());
                    div()
                        .id(("tray-item", i))
                        .h(px(48.0))
                        .rounded(px(12.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .tooltip_text(item.tooltip)
                        .child(ui::icon(item.glyph, 20.0, gpui::rgb(item.color).into()))
                        .on_click(move |_, _, _| tray::activate(&left, true))
                        .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                            cx.stop_propagation();
                            tray::activate(&right, false)
                        })
                }),
            ))
    }
}

trait TooltipText {
    fn tooltip_text(self, s: &'static str) -> Self;
}

impl TooltipText for gpui::Stateful<gpui::Div> {
    /// The tooltip needs a view of its own in GPUI; until the dock has one,
    /// the name goes to accessibility only.
    fn tooltip_text(self, s: &'static str) -> Self {
        use gpui::prelude::*;
        self.role(gpui::Role::Button).aria_label(s)
    }
}
