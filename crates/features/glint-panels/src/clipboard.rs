// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clipboard panel (ClipboardPanel.tsx): pinned entries, then recent ones.
//! Click: back on the clipboard; pin and delete buttons on each.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::frame;
use glint_clipboard::{self as clipboard, Entry, Kind, Status};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{ago, t};
use glint_platform::time::unix_ms;
use glint_ui::{self as ui, Btn, Fit, Photo, Theme};

pub struct Panel {
    ctx: Ctx,
    scroll: ScrollHandle,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            scroll: ScrollHandle::new(),
        }
    }

    fn entry(&self, i: usize, e: &Entry, th: &Theme) -> AnyElement {
        let x = &t().x;
        let ctx = self.ctx.clone();
        let (pinned, id) = (e.pinned, e.id.clone());
        let (to_pin, to_delete) = (e.id.clone(), e.id.clone());
        let words = e.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let label = match e.kind {
            _ if !words.is_empty() => words,
            Kind::Image => x.clip_image.into(),
            Kind::Files => x.clip_files.into(),
            _ => x.clip_other.into(),
        };
        let when = ago(((unix_ms() - e.at).max(0) / 60_000) as u32);
        ui::list_row(("clip", i), th)
            .py(px(6.0))
            .bg(th.fill)
            .when_some(e.thumb.clone(), |d, png| {
                d.child(
                    div()
                        .relative()
                        .w(px(56.0))
                        .h(px(34.0))
                        .flex_none()
                        .rounded(px(6.0))
                        .overflow_hidden()
                        .bg(th.strong)
                        .child(ui::photo(Photo::Bytes(png), Fit::Cover, 6.0)),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(ui::text(label, 12.5, th.fg).truncate())
                    .child(ui::text(
                        if pinned { t().p.pinned.into() } else { when },
                        10.5,
                        th.dim,
                    )),
            )
            .when(e.can_pin(), |d| {
                d.child(ui::icon_button(
                    ("clip-pin", i),
                    if pinned { "\u{E77A}" } else { "\u{E718}" },
                    26.0,
                    th,
                    move |_, cx| {
                        cx.stop_propagation();
                        clipboard::pin(&to_pin, !pinned);
                    },
                ))
            })
            .child(ui::icon_button(
                ("clip-del", i),
                "\u{E74D}",
                26.0,
                th,
                move |_, cx| {
                    cx.stop_propagation();
                    clipboard::delete(&to_delete);
                },
            ))
            .on_click(move |_, _, cx| {
                clipboard::use_entry(&id);
                ctx.close_menus(cx);
            })
            .into_any_element()
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let (p, x) = (&t().p, &t().x);
        let history = clipboard::history();
        let mut list: Vec<AnyElement> = Vec::new();
        if let Some(h) = &history {
            let notice = match h.status {
                Status::Disabled => Some(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(ui::empty(x.clip_off, x.clip_off_why, &th))
                        .child(ui::button(
                            "clip-settings",
                            x.clip_turn_on,
                            Btn::Primary,
                            &th,
                            |_, _| clipboard::open_settings(),
                        )),
                ),
                Status::Unavailable => Some(ui::hint(x.clip_unavailable, &th)),
                Status::Ok if h.entries.is_empty() => Some(ui::hint(x.clip_empty, &th)),
                Status::Ok => None,
            };
            list.extend(notice.map(IntoElement::into_any_element));
            let pins = h.entries.iter().filter(|e| e.pinned).count();
            for (i, e) in h.entries.iter().enumerate() {
                if i == 0 && pins > 0 {
                    list.push(ui::text(p.pinned, 12.0, th.dim).into_any_element());
                }
                if i == pins {
                    list.push(ui::text(p.recent, 12.0, th.dim).into_any_element());
                }
                list.push(self.entry(i, e, &th));
            }
        } else {
            list.push(ui::hint(x.loading, &th).into_any_element());
        }
        frame(PanelKind::Clipboard, &th)
            .child(
                div()
                    .id("clip-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(list),
            )
            .children(clipboard::error().map(|e| ui::text(e, 11.5, th.red)))
    }
}
