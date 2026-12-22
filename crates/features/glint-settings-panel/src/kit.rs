// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings' own parts: one card a setting, its name, what it does, and
//! its control, large. A setting that does nothing now is greyed and says why.
//!
//! Corners are concentric: an outer radius is the inner one plus the margin
//! between them. The panel's is 34; at `INSET` from it, cards and the sidebar
//! have `CARD_R`; at `INSET` inside those, what they hold has `INNER_R`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use glint_i18n::{pick, t};
use glint_ui::{self as ui, Btn, Theme, motion};

use crate::catalog::Key;

/// Around the cards, the sidebar, and inside them.
pub(crate) const INSET: f32 = 12.0;
/// The panel's 34, less `INSET`.
pub(crate) const CARD_R: f32 = 22.0;
/// `CARD_R` less `INSET`.
pub(crate) const INNER_R: f32 = 10.0;

/// A part of a page, and the settings it holds (for the search to find it).
pub(crate) struct Item {
    pub keys: Vec<Key>,
    pub el: AnyElement,
}

impl Item {
    pub fn new(key: Key, el: impl IntoElement) -> Self {
        Self {
            keys: vec![key],
            el: el.into_any_element(),
        }
    }

    /// Something between the settings: a heading, a button.
    pub fn plain(el: impl IntoElement) -> Self {
        Self {
            keys: Vec::new(),
            el: el.into_any_element(),
        }
    }
}

/// What a setting's card is drawn from.
#[derive(Clone, Copy)]
pub(crate) struct Card<'a> {
    pub key: Key,
    pub th: &'a Theme,
    /// The search led here: it is outlined.
    pub found: bool,
    /// Why it does nothing now; `None` when it does.
    pub why_not: Option<&'static str>,
}

impl Card<'_> {
    pub fn enabled(&self) -> bool {
        self.why_not.is_none()
    }

    fn frame(&self) -> Div {
        let th = self.th;
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(INSET))
            .rounded(px(CARD_R))
            .bg(th.fill)
            .border(px(1.5))
            .border_color(if self.found {
                th.accent
            } else {
                th.surface_stroke
            })
    }

    fn head(&self, hint: &'static str) -> Div {
        let th = self.th;
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .when(!self.enabled(), |d| d.opacity(0.45))
            .child(ui::text(self.key.title(), 13.5, th.fg).font_weight(FontWeight::SEMIBOLD))
            .child(ui::hint(hint, th))
    }

    fn reason(&self) -> Option<Div> {
        let th = self.th;
        self.why_not
            .map(|why| ui::text(why, 12.0, th.accent).font_weight(FontWeight::MEDIUM))
    }

    /// The name and the hint, the control under them.
    pub fn block(&self, control: impl IntoElement) -> Item {
        Item::new(
            self.key,
            self.frame()
                .child(self.head(self.key.hint()))
                .child(
                    div()
                        .when(!self.enabled(), |d| d.opacity(0.45))
                        .child(control),
                )
                .children(self.reason()),
        )
    }

    /// The name and the hint, the control on their right.
    pub fn row(&self, control: impl IntoElement) -> Item {
        Item::new(
            self.key,
            self.frame()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.0))
                        .child(self.head(self.key.hint()))
                        .child(
                            div()
                                .flex_none()
                                .when(!self.enabled(), |d| d.opacity(0.45))
                                .child(control),
                        ),
                )
                .children(self.reason()),
        )
    }

    /// A switch, which says whether it is on.
    pub fn switch(&self, on: bool, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Item {
        let th = self.th;
        let enabled = self.enabled();
        self.row(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(ui::text(
                    if on {
                        pick("On", "Activé")
                    } else {
                        pick("Off", "Désactivé")
                    },
                    12.0,
                    th.dim,
                ))
                .child(ui::toggle(
                    ("switch", self.key as usize),
                    on,
                    th,
                    move |v, w, cx| {
                        if enabled {
                            f(v, w, cx);
                        }
                    },
                )),
        )
    }

    /// A slider with its value, and a button back to `default` once moved.
    pub fn slider(
        &self,
        value: impl Into<SharedString>,
        moved: bool,
        reset: impl Fn(&mut Window, &mut App) + 'static,
        slider: impl IntoElement,
    ) -> Item {
        let th = self.th;
        let enabled = self.enabled();
        Item::new(
            self.key,
            self.frame()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(self.head(self.key.hint()))
                        .children((moved && enabled).then(|| {
                            ui::button(
                                ("reset", self.key as usize),
                                t().common.reset,
                                Btn::Secondary,
                                th,
                                reset,
                            )
                        }))
                        .child(
                            div()
                                .flex_none()
                                .min_w(px(56.0))
                                .flex()
                                .justify_end()
                                .child(
                                    ui::text(value, 13.0, th.fg).font_weight(FontWeight::SEMIBOLD),
                                ),
                        ),
                )
                .child(div().when(!enabled, |d| d.opacity(0.45)).child(slider))
                .children(self.reason()),
        )
    }

    /// Large cards to choose from, `now` the one in use.
    pub fn choices(
        &self,
        now: Option<usize>,
        options: Vec<Choice>,
        pick_one: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Item {
        let th = self.th;
        let enabled = self.enabled();
        let pick_one = Rc::new(pick_one);
        let hover = th.hover;
        let id = self.key as usize;
        let places = motion::Places::default();
        let highlight = motion::Highlight {
            radius: INNER_R,
            fill: th.accent.opacity(0.14),
            border: Some((2.0, th.accent)),
            shadow: None,
        };
        let row = div()
            .relative()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(motion::chosen(("chosen", id), &places, now, highlight));
        self.block(row.children(options.into_iter().enumerate().map(|(i, c)| {
            let selected = now == Some(i);
            let drawn = c.picture.is_some();
            let pick_one = pick_one.clone();
            let card = div()
                .id(("choice", id * 100 + i))
                .min_w(px(if drawn { 92.0 } else { 70.0 }))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .map(|d| match drawn {
                    true => d.p(px(4.0)),
                    false => d.p(px(8.0)),
                })
                .rounded(px(INNER_R))
                .border(px(2.0))
                // The chosen one's is the sliding highlight.
                .border_color(if selected {
                    gpui::transparent_black()
                } else {
                    th.surface_stroke
                })
                .when(enabled, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(move |_, w, cx| pick_one(i, w, cx))
                })
                .children(c.picture)
                .child(
                    ui::text(c.label, 12.0, if selected { th.fg } else { th.dim }).font_weight(
                        if selected {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        },
                    ),
                )
                .children(c.note.map(|n| ui::text(n, 11.0, th.dim)))
                .flex_1();
            div()
                .relative()
                .flex()
                .flex_col()
                .child(motion::place(&places, i))
                .child(card)
        })))
    }
}

/// One card of `Card::choices`.
pub(crate) struct Choice {
    pub label: SharedString,
    /// A small drawing of what it gives.
    pub picture: Option<AnyElement>,
    /// A figure under the name ("280 ms").
    pub note: Option<SharedString>,
}

impl Choice {
    pub fn text(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            picture: None,
            note: None,
        }
    }

    pub fn drawn(label: impl Into<SharedString>, picture: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            picture: Some(picture.into_any_element()),
            note: None,
        }
    }

    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// A heading over a group of settings.
pub(crate) fn group(title: &'static str, th: &Theme) -> Item {
    Item::plain(
        div()
            .pt(px(6.0))
            .child(ui::text(title, 13.0, th.dim).font_weight(FontWeight::BOLD)),
    )
}
