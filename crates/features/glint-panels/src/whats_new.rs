// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The release notes of the version that just installed, over the dock until
//! "Continue" (WhatsNew.tsx). `- ` or `* ` lines are a list, `#` lines
//! headings.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px,
};

use glint_host::Ctx;
use glint_i18n::{fmt, t};
use glint_ui::{self as ui, Btn};
use glint_update::{self as update, Block};

const WIDTH: f32 = 380.0;

/// What the notes say, as blocks (the generic line when there are none).
fn blocks() -> (String, Vec<Block>) {
    let news = update::pending_whats_new();
    let version = news
        .as_ref()
        .map_or(update::VERSION.to_string(), |n| n.version.clone());
    let blocks = news
        .and_then(|n| n.notes)
        .map(|n| update::blocks(&n))
        .filter(|b| !b.is_empty())
        // None came with the update: those this Glint was built with.
        .or_else(|| {
            let mut all = update::history().into_iter();
            all.find(|(v, _)| *v == version).map(|(_, blocks)| blocks)
        })
        .unwrap_or_else(|| vec![Block::Paragraph(t().whats_new.fallback.into())]);
    (version, blocks)
}

/// Its size: the notes, a rough count of their wrapped lines.
pub fn size() -> (f32, f32) {
    let lines: f32 = blocks()
        .1
        .iter()
        .map(|b| match b {
            Block::Heading(_) => 1.6,
            Block::Item(s) | Block::Paragraph(s) => {
                (s.chars().count() as f32 / 44.0).ceil().max(1.0)
            }
        })
        .sum();
    (WIDTH, (150.0 + lines * 20.0).clamp(190.0, 520.0))
}

pub struct WhatsNew {
    ctx: Ctx,
}

impl WhatsNew {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

impl Render for WhatsNew {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let w = &t().whats_new;
        let (version, blocks) = blocks();
        let host = self.ctx.host.clone();
        div()
            .size_full()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::text(w.eyebrow.to_uppercase(), 11.0, th.accent))
            .child(ui::strong(fmt(w.label, &[&version]), 18.0, th.fg))
            .child(
                div()
                    .id("whats-new-notes")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .children(blocks.into_iter().map(|b| {
                        match b {
                            Block::Heading(s) => ui::strong(s, 13.0, th.fg).mt(px(4.0)),
                            Block::Item(s) => div()
                                .flex()
                                .gap(px(8.0))
                                .child(ui::text("•", 13.0, th.dim))
                                .child(ui::text(s, 13.0, th.fg).flex_1().min_w_0()),
                            Block::Paragraph(s) => ui::text(s, 13.0, th.fg),
                        }
                    })),
            )
            .child(div().flex().justify_end().child(ui::button(
                "whats-new-continue",
                w.carry_on,
                Btn::Primary,
                th,
                move |_, cx| {
                    update::mark_whats_new_shown();
                    host.close_menus(cx);
                },
            )))
    }
}
