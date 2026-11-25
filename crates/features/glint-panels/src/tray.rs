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
        let items = tray::items().unwrap_or_default();
        if items.is_empty() {
            return div()
                .id("tray")
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(ui::hint(t().tray_empty, &th));
        }
        let hover = th.hover;
        div()
            .id("tray")
            .size_full()
            .overflow_y_scroll()
            .p(px(12.0))
            .child(
                div()
                    .grid()
                    .grid_cols(4)
                    .gap(px(8.0))
                    .children(items.iter().enumerate().map(|(i, item)| {
                        let (left, right) = (item.path.clone(), item.path.clone());
                        let ctx = self.ctx.clone();
                        div()
                            .id(("tray-item", i))
                            .h(px(48.0))
                            .rounded(px(12.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .role(gpui::Role::Button)
                            .aria_label(gpui::SharedString::from(item.name.clone()))
                            .child(match &item.icon {
                                Some(png) => div()
                                    .relative()
                                    .size(px(20.0))
                                    .child(ui::photo(
                                        ui::Photo::Bytes(png.clone()),
                                        ui::Fit::Contain,
                                        0.0,
                                    ))
                                    .into_any_element(),
                                None => ui::app_tile(&item.path, &item.name, 24.0),
                            })
                            .on_click(move |_, _, cx| {
                                glint_apps::activate_path(&left);
                                ctx.close_menus(cx);
                            })
                            .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                                cx.stop_propagation();
                                tray::menu(&right);
                            })
                    })),
            )
    }
}
