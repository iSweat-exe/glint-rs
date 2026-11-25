// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clipboard panel (ClipboardPanel.tsx): pinned entries, then recent ones.
//! Click: back on the clipboard; pin and delete buttons on each.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::frame;
use glint_clipboard as clipboard;
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, t};
use glint_ui::{self as ui, Theme};

pub struct Panel {
    ctx: Ctx,
    entries: Vec<clipboard::Entry>,
    scroll: ScrollHandle,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            entries: clipboard::history(),
            scroll: ScrollHandle::new(),
        }
    }

    fn entry(&self, e: &clipboard::Entry, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let id = e.id;
        let (pinned, ctx) = (e.pinned, self.ctx.clone());
        let pin = {
            let this = cx.entity().downgrade();
            move |_: &mut Window, cx: &mut gpui::App| {
                clipboard::pin(id, !pinned);
                this.update(cx, |p, cx| {
                    if let Some(e) = p.entries.iter_mut().find(|e| e.id == id) {
                        e.pinned = !pinned;
                    }
                    cx.notify();
                })
                .ok();
            }
        };
        let delete = {
            let this = cx.entity().downgrade();
            move |_: &mut Window, cx: &mut gpui::App| {
                clipboard::delete(id);
                this.update(cx, |p, cx| {
                    p.entries.retain(|e| e.id != id);
                    cx.notify();
                })
                .ok();
            }
        };
        ui::list_row(("clip", id as usize), th)
            .py(px(6.0))
            .bg(th.fill)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(ui::text(e.text, 12.5, th.fg).truncate())
                    .child(ui::text(
                        format!(
                            "{} · {}",
                            e.app,
                            fmt(t().common.minutes_ago, &[&e.minutes_ago])
                        ),
                        10.5,
                        th.dim,
                    )),
            )
            .child(ui::icon_button(
                ("clip-pin", id as usize),
                if pinned { "\u{E77A}" } else { "\u{E718}" },
                26.0,
                th,
                pin,
            ))
            .child(ui::icon_button(
                ("clip-del", id as usize),
                "\u{E74D}",
                26.0,
                th,
                delete,
            ))
            .on_click(move |_, _, cx| {
                clipboard::use_entry(id);
                ctx.close_menus(cx);
            })
            .into_any_element()
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let p = &t().p;
        let entries = self.entries.clone();
        let (pinned, recent): (Vec<_>, Vec<_>) = entries.iter().partition(|e| e.pinned);
        let mut list: Vec<AnyElement> = Vec::new();
        for (title, group) in [(p.pinned, pinned), (p.recent, recent)] {
            if group.is_empty() {
                continue;
            }
            list.push(ui::text(title, 12.0, th.dim).into_any_element());
            for e in group {
                list.push(self.entry(e, &th, cx));
            }
        }
        frame(PanelKind::Clipboard, &th).child(
            div()
                .id("clip-scroll")
                .flex_1()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(list),
        )
    }
}
