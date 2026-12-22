// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Choosing the drop's widgets: those on it first, in order, then the others.

use glint_i18n::pick;
use glint_settings::DropWidget;
use glint_ui::{self as ui, zpx};
use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use super::layout::INNER;
use super::{Look, cards};
use crate::View;

const HEAD: f32 = 38.0;
const ROW: f32 = 32.0;

/// What the panel takes, whatever is on the drop.
pub(crate) const HEIGHT: f32 = HEAD + ROW * DropWidget::ALL.len() as f32;

/// Each widget once, in the order first seen.
pub(crate) fn cleaned(list: &[DropWidget]) -> Vec<DropWidget> {
    let mut out = Vec::new();
    for w in list {
        if !out.contains(w) {
            out.push(*w);
        }
    }
    out
}

/// Added at the end, or taken away.
pub(crate) fn toggled(list: &[DropWidget], widget: DropWidget) -> Vec<DropWidget> {
    let mut out = cleaned(list);
    match out.iter().position(|w| *w == widget) {
        Some(i) => {
            out.remove(i);
        }
        None => out.push(widget),
    }
    out
}

/// One place up (`by` -1) or down (1), if it can.
pub(crate) fn moved(list: &[DropWidget], widget: DropWidget, by: isize) -> Vec<DropWidget> {
    let mut out = cleaned(list);
    if let Some(i) = out.iter().position(|w| *w == widget)
        && let Some(to) = i.checked_add_signed(by)
        && to < out.len()
    {
        out.swap(i, to);
    }
    out
}

fn button(
    id: (&'static str, usize),
    glyph: &'static str,
    look: &Look,
    enabled: bool,
    cx: &mut Context<View>,
    run: impl Fn(&mut View, &mut Context<View>) + 'static,
) -> impl IntoElement {
    let hover = look.hover;
    div()
        .id(id)
        .size(zpx(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .opacity(if enabled { 1.0 } else { 0.25 })
        .child(ui::glyph(glyph, 12.0, look.fg))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |bar, _, _, cx| {
            cx.stop_propagation();
            if enabled {
                run(bar, cx);
            }
        }))
}

pub(crate) fn view(chosen: &[DropWidget], look: &Look, cx: &mut Context<View>) -> Div {
    let rest = DropWidget::ALL.into_iter().filter(|w| !chosen.contains(w));
    let rows: Vec<_> = chosen
        .iter()
        .copied()
        .chain(rest)
        .enumerate()
        .map(|(i, w)| {
            let at = chosen.iter().position(|c| *c == w);
            let ink = if at.is_some() { look.fg } else { look.dim };
            let actions = div().flex().items_center().gap(zpx(2.0));
            let actions = match at {
                Some(at) => actions
                    .child(button(
                        ("drop-up", i),
                        "chevron-up",
                        look,
                        at > 0,
                        cx,
                        move |v, cx| v.set_widgets(moved(v.widgets(), w, -1), cx),
                    ))
                    .child(button(
                        ("drop-down", i),
                        "pull-down",
                        look,
                        at + 1 < chosen.len(),
                        cx,
                        move |v, cx| v.set_widgets(moved(v.widgets(), w, 1), cx),
                    ))
                    .child(button(
                        ("drop-remove", i),
                        "minus",
                        look,
                        true,
                        cx,
                        move |v, cx| v.set_widgets(toggled(v.widgets(), w), cx),
                    )),
                None => actions.child(button(
                    ("drop-add", i),
                    "plus",
                    look,
                    true,
                    cx,
                    move |v, cx| v.set_widgets(toggled(v.widgets(), w), cx),
                )),
            };
            div()
                .h(zpx(ROW))
                .flex()
                .items_center()
                .gap(zpx(10.0))
                .px(zpx(4.0))
                .child(ui::glyph(cards::icon(w), 14.0, ink))
                .child(ui::strong(cards::name(w), 12.5, ink).flex_1())
                .child(actions)
        })
        .collect();
    let hover = look.hover;
    let done = div()
        .id("drop-done")
        .h(zpx(24.0))
        .px(zpx(10.0))
        .flex()
        .items_center()
        .rounded_full()
        .border(px(1.0))
        .border_color(look.track)
        .child(ui::strong(pick("Done", "Terminé"), 11.5, look.fg))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(|bar, _, _, cx| {
            cx.stop_propagation();
            bar.close_gallery(cx);
        }));
    div()
        .w(zpx(INNER))
        .flex()
        .flex_col()
        .child(
            div()
                .h(zpx(HEAD))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(ui::strong(pick("Widgets", "Widgets"), 13.0, look.fg))
                        .child(ui::text(
                            pick(
                                "The first three show while it is closed.",
                                "Les trois premiers restent visibles fermée.",
                            ),
                            10.5,
                            look.dim,
                        )),
                )
                .child(done),
        )
        .children(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use DropWidget::{Ai, Clock, Music};

    #[test]
    fn widgets_are_added_taken_and_moved() {
        assert_eq!(cleaned(&[Ai, Ai, Music]), [Ai, Music]);
        assert_eq!(toggled(&[Ai, Music], Clock), [Ai, Music, Clock]);
        assert_eq!(toggled(&[Ai, Music], Ai), [Music]);
        assert_eq!(moved(&[Ai, Music, Clock], Clock, -1), [Ai, Clock, Music]);
        assert_eq!(moved(&[Ai, Music], Ai, -1), [Ai, Music]);
        assert_eq!(moved(&[Ai, Music], Music, 1), [Ai, Music]);
    }
}
