// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drop's right-click menu, and its submenu: what is quickly visible.

use glint_i18n::pick;
use glint_settings::DropWidget;
use glint_ui::{self as ui};
use gpui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

use super::{Look, Zone, cards};
use crate::View;

const WIDTH: f32 = 224.0;
const SUB_WIDTH: f32 = 214.0;
const ROW: f32 = 28.0;
const PAD: f32 = 6.0;
const SEPARATOR: f32 = 9.0;
/// The room kept to the window's edges.
const EDGE: f32 = 4.0;

/// The menu, as it is out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Open {
    /// Where it was asked for, in the window.
    pub at: (f32, f32),
    /// The widget under the pointer, and where it is.
    pub on: Option<(DropWidget, Zone)>,
    /// The submenu is out.
    pub sub: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
    Remove(DropWidget, Zone),
    Quick,
    Add,
    Separator,
    Settings,
}

fn rows(on: Option<(DropWidget, Zone)>) -> Vec<Row> {
    let mut rows: Vec<Row> = on.map(|(w, z)| Row::Remove(w, z)).into_iter().collect();
    rows.extend([Row::Quick, Row::Add, Row::Separator, Row::Settings]);
    rows
}

fn height(rows: &[Row]) -> f32 {
    let separators = rows.iter().filter(|r| **r == Row::Separator).count();
    2.0 * PAD + ROW * (rows.len() - separators) as f32 + SEPARATOR * separators as f32
}

/// Left, top, width and height.
pub(crate) type Area = (f32, f32, f32, f32);

/// The menu's place and its submenu's, within a window `room` wide and high.
pub(crate) fn areas(menu: &Open, room: (f32, f32)) -> (Area, Option<Area>) {
    let all = rows(menu.on);
    let h = height(&all);
    let x = menu.at.0.min(room.0 - WIDTH - EDGE).max(EDGE);
    let y = menu.at.1.min(room.1 - h - EDGE).max(EDGE);
    let sub = menu.sub.then(|| {
        let h = 2.0 * PAD + ROW * DropWidget::ALL.len() as f32;
        let right = x + WIDTH + EDGE;
        let left = if right + SUB_WIDTH + EDGE <= room.0 {
            right
        } else {
            x - SUB_WIDTH - EDGE
        };
        // Beside its row.
        let above = all.iter().take_while(|r| **r != Row::Quick).count();
        let top = (y + ROW * above as f32).min(room.1 - h - EDGE).max(EDGE);
        (left, top, SUB_WIDTH, h)
    });
    ((x, y, WIDTH, h), sub)
}

fn row(
    id: (&'static str, usize),
    mark: Option<&'static str>,
    text: impl Into<SharedString>,
    accent: Hsla,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(ROW))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(7.0))
        .text_size(px(13.0))
        .cursor_pointer()
        .hover(move |s| s.bg(accent).text_color(gpui::white()))
        // The mark's room, kept so that the words line up.
        .child(
            div()
                .w(px(12.0))
                .flex()
                .justify_center()
                .children(mark.map(|m| div().child(m))),
        )
        .child(div().flex_1().child(text.into()))
}

fn panel(area: Area, look: &Look) -> gpui::Div {
    div()
        // What is under it takes no click and no hover.
        .occlude()
        .absolute()
        .left(px(area.0))
        .top(px(area.1))
        .w(px(area.2))
        .p(px(PAD))
        .rounded(px(13.0))
        .bg(look.fill)
        .border_1()
        .border_color(look.stroke)
        .text_color(look.fg)
        .flex()
        .flex_col()
}

/// The menu and its submenu, over the bar.
pub(crate) fn view(
    menu: &Open,
    quick: &[DropWidget],
    room: (f32, f32),
    look: &Look,
    accent: Hsla,
    cx: &mut Context<View>,
) -> Vec<AnyElement> {
    let (area, sub) = areas(menu, room);
    let main: Vec<AnyElement> = rows(menu.on)
        .into_iter()
        .enumerate()
        .map(|(i, what)| {
            let id = ("drop-menu", i);
            let item = match what {
                Row::Separator => {
                    return div()
                        .h(px(SEPARATOR))
                        .flex()
                        .items_center()
                        .px(px(8.0))
                        .child(div().h(px(1.0)).w_full().bg(look.track))
                        .into_any_element();
                }
                Row::Remove(widget, zone) => {
                    let text = match zone {
                        Zone::Panel => pick("Remove from the drop", "Retirer de la goutte"),
                        Zone::Quick => pick("Remove from quick view", "Retirer de l'aperçu"),
                    };
                    row(id, None, text, accent).on_click(cx.listener(move |bar, _, _, cx| {
                        bar.remove_widget(widget, zone, cx);
                        bar.close_context(cx);
                    }))
                }
                Row::Quick => row(id, None, pick("Quick view", "Aperçu rapide"), accent)
                    .when(menu.sub, |d| d.bg(accent).text_color(gpui::white()))
                    .child(ui::glyph(
                        "chevron-right",
                        10.0,
                        if menu.sub { gpui::white() } else { look.fg },
                    )),
                Row::Add => row(
                    id,
                    None,
                    pick("Add widgets…", "Ajouter des widgets…"),
                    accent,
                )
                .on_click(cx.listener(|bar, _, _, cx| bar.open_gallery(cx))),
                Row::Settings => row(
                    id,
                    None,
                    pick("Glint Settings…", "Réglages de Glint…"),
                    accent,
                )
                .on_click(cx.listener(|bar, _, _, cx| bar.open_settings(cx))),
            };
            // The submenu comes under its row, and goes under the others.
            item.on_hover(cx.listener(move |bar, on: &bool, window, cx| {
                if *on {
                    bar.set_submenu(what == Row::Quick, window, cx);
                }
            }))
            .into_any_element()
        })
        .collect();
    let mut out = vec![panel(area, look).children(main).into_any_element()];
    if let Some(area) = sub {
        let widgets = DropWidget::ALL.into_iter().enumerate().map(|(i, widget)| {
            let shown = quick.contains(&widget);
            row(
                ("drop-quick-row", i),
                shown.then_some("✓"),
                cards::name(widget),
                accent,
            )
            .on_click(cx.listener(move |bar, _, window, cx| {
                bar.toggle_quick(widget, window, cx);
            }))
        });
        out.push(panel(area, look).children(widgets).into_any_element());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_stays_in_the_window_and_its_submenu_turns() {
        let room = (1000.0, 600.0);
        let near = Open {
            at: (100.0, 20.0),
            on: None,
            sub: true,
        };
        let ((x, y, w, _), sub) = areas(&near, room);
        assert_eq!((x, y), (100.0, 20.0));
        assert_eq!(sub.unwrap().0, x + w + EDGE);
        let corner = Open {
            at: (995.0, 598.0),
            on: Some((DropWidget::Clock, Zone::Quick)),
            sub: true,
        };
        let ((x, y, w, h), sub) = areas(&corner, room);
        assert!(x + w <= room.0 && y + h <= room.1);
        let (sx, sy, sw, sh) = sub.unwrap();
        assert!(sx + sw <= x && sy + sh <= room.1);
    }
}
