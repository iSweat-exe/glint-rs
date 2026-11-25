// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The launcher (Launcher.tsx, Launcher.module.css, Alt+Space): the search
//! field and, with an empty query, eight apps (those in the dock first,
//! under "In your dock"); the first one is selected. Typing (and with it
//! Glint's commands, which come up on a query) arrives with keyboard focus:
//! the dock never takes the keyboard yet.

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use glint_apps as apps;
use glint_host::Ctx;
use glint_i18n::t;
use glint_ui::{self as ui, Theme};

/// Launcher.tsx: an empty query shows this many apps.
const EMPTY_APPS: usize = 8;

pub struct Launcher {
    ctx: Ctx,
}

impl Launcher {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }

    /// The launcher's height for its content: padding, field, results.
    pub fn height() -> f32 {
        8.0 + 48.0 + 4.0 + 6.0 + 20.0 + EMPTY_APPS as f32 * 40.0 + 8.0
    }
}

/// A result row (`.result`): 40 px, 12 px of padding, 10 px gap, radius 26;
/// the selected one on the accent pill, white.
fn result(
    id: impl Into<gpui::ElementId>,
    icon: impl IntoElement,
    name: impl Into<gpui::SharedString>,
    selected: bool,
    th: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let fg = if selected { gpui::white() } else { th.fg };
    let hover = th.hover;
    div()
        .id(id)
        .h(px(40.0))
        .flex_none()
        .px(px(12.0))
        .rounded(px(26.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .when(selected, |d| d.bg(th.accent))
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(icon)
        .child(ui::text(name, 14.0, fg).flex_1().truncate())
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let l = &t().launch;
        let all = apps::installed_apps();
        let (mut list, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|a| a.pinned);
        list.extend(others);
        list.truncate(EMPTY_APPS);
        let rows: Vec<AnyElement> = list
            .into_iter()
            .enumerate()
            .map(|(i, a)| {
                let ctx = self.ctx.clone();
                result(
                    ("launcher-app", i),
                    ui::app_tile(&a.path, &a.name, 26.0),
                    a.name.clone(),
                    i == 0,
                    &th,
                )
                .on_click(move |_, _, cx| {
                    apps::activate(&a);
                    ctx.close_menus(cx);
                })
                .into_any_element()
            })
            .collect();
        div()
            .size_full()
            .p(px(8.0))
            .flex()
            .flex_col()
            .text_color(th.fg)
            // The field (`.field`): 48 px, 12 px of padding, the 18 px magnifier, 21 px text.
            .child(
                div()
                    .h(px(48.0))
                    .flex_none()
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::glyph("magnifier", 18.0, th.dim))
                    .child(ui::text(t().search, 21.0, th.dim.opacity(0.8))),
            )
            // Results: 4 px down, a 0.5 px divider, 6 px of padding.
            .child(
                div()
                    .mt(px(4.0))
                    .pt(px(6.0))
                    .border_t(px(0.5))
                    .border_color(th.separator)
                    .flex()
                    .flex_col()
                    .child(
                        div().pt(px(4.0)).px(px(12.0)).pb(px(6.0)).child(
                            ui::text(l.in_dock, 10.0, th.dim).font_weight(FontWeight::SEMIBOLD),
                        ),
                    )
                    .children(rows),
            )
    }
}
