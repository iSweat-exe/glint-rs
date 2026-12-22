// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The launcher (Win+S, Alt+Space): a search field over Start's apps, those
//! of the dock and those running, Glint's commands and panels. With an empty
//! query, eight apps, those kept in the dock first. The arrows choose, Enter
//! opens, Escape closes. The panel is as tall as what it lists.
//!
//! Corners are concentric: the panel's radius is a row's plus the margin
//! between them.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod search;

use gpui::{
    AppContext as _, Context, Entity, Focusable as _, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window,
    div, prelude::FluentBuilder as _, px,
};

use glint_apps::{self as apps, App};
use glint_host::{Ctx, MenuKind, PanelKind};
use glint_i18n::t;
use glint_ui::{self as ui, Changed, Field, Theme, motion};

/// As many rows as the launcher shows.
const ROWS: usize = 8;

/// The panel's corners.
pub const RADIUS: f32 = 24.0;
/// Around its content, on all four sides.
const PAD: f32 = 8.0;
/// A row's corners, concentric with the panel's.
const ROW_R: f32 = RADIUS - PAD;

const FIELD_H: f32 = 48.0;
/// The line under the field, and the room around it.
const DIVIDER_H: f32 = 11.0;
/// "In your dock".
const HEADING_H: f32 = 24.0;
const ROW_H: f32 = 40.0;
/// What stands for the results when there is none.
const EMPTY_H: f32 = 48.0;

/// The panel's height with `rows` results, under a heading or not.
fn height_of(rows: usize, heading: bool) -> f32 {
    let results = if rows == 0 {
        EMPTY_H
    } else {
        rows as f32 * ROW_H
    };
    let heading = if heading { HEADING_H } else { 0.0 };
    2.0 * PAD + FIELD_H + DIVIDER_H + heading + results
}

pub struct Launcher {
    ctx: Ctx,
    field: Entity<Field>,
    selected: usize,
    /// Apps that run and are not kept in the dock.
    running: Vec<App>,
    /// The height the dock was last told.
    height: f32,
    _typed: Subscription,
}

/// What a row opens.
#[derive(Clone)]
enum What {
    App(App),
    Menu(MenuKind),
    Edit,
}

#[derive(Clone)]
struct Found {
    name: String,
    what: What,
}

impl Launcher {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(t().search, cx).font_size(21.0));
        let typed = cx.subscribe(&field, |l, _, _: &Changed, cx| {
            l.selected = 0;
            cx.notify();
        });
        // Those installed since.
        apps::prepare_installed();
        Self {
            ctx,
            field,
            selected: 0,
            running: apps::running_unpinned(&apps::running_now(), &[]),
            height: Self::height(),
            _typed: typed,
        }
    }

    /// The height it opens at, before it has listed anything: a full list.
    pub fn height() -> f32 {
        height_of(ROWS, true)
    }

    fn found(&self, cx: &Context<Self>) -> Vec<Found> {
        let query = self.field.read(cx).text().trim();
        let settings = &self.ctx.settings.read(cx).v;
        // Those of the dock first: ties keep this order.
        let pins = settings
            .pinned_apps()
            .map(|a| App::new(&a.name, a.path.clone(), a.matches.clone()));
        let all = apps::with_others(pins.chain(self.running.iter().cloned()));
        let (mut list, others): (Vec<&App>, Vec<&App>) = all
            .iter()
            .partition(|a| settings.holds(&a.path, &a.matches));
        list.extend(others);
        let app = |a: &&App| Found {
            name: a.name.clone(),
            what: What::App((*a).clone()),
        };
        if query.is_empty() {
            return list.iter().take(ROWS).map(app).collect();
        }
        let mut all: Vec<Found> = list.iter().map(app).collect();
        let l = &t().launch;
        let command = |name: &str, what| Found {
            name: name.to_string(),
            what,
        };
        all.push(command(l.settings, What::Menu(MenuKind::Settings)));
        all.push(command(l.edit, What::Edit));
        all.push(command(t().gallery.title, What::Menu(MenuKind::Gallery)));
        all.extend(
            PanelKind::ALL
                .into_iter()
                .map(|k| command(k.title(), What::Menu(MenuKind::Panel(k)))),
        );
        let score = |f: &Found| {
            let keys: &[String] = match &f.what {
                What::App(a) => &a.matches,
                _ => &[],
            };
            search::score(query, &f.name, keys)
        };
        let mut ranked: Vec<(f32, Found)> = all
            .into_iter()
            .map(|f| (score(&f), f))
            .filter(|(s, _)| *s > 0.0)
            .collect();
        // Stable.
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Letters merely in order are for when nothing else is found.
        if ranked.first().is_some_and(|f| f.0 > search::LAST_RESORT) {
            ranked.retain(|f| f.0 > search::LAST_RESORT);
        }
        ranked.into_iter().take(ROWS).map(|(_, f)| f).collect()
    }

    fn run(&self, found: &Found, window: &mut Window, cx: &mut Context<Self>) {
        match &found.what {
            What::App(a) => {
                apps::activate(a, None);
                self.ctx.close_menus(cx);
            }
            What::Menu(kind) => {
                let (host, kind) = (self.ctx.host.clone(), *kind);
                // Once this view is not being updated.
                window.defer(cx, move |window, cx| host.open(kind, window, cx));
            }
            What::Edit => {
                let host = self.ctx.host.clone();
                window.defer(cx, move |_, cx| host.edit(cx));
            }
        }
        self.field.update(cx, |f, cx| f.set_text("", cx));
    }

    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let found = self.found(cx);
        let last = found.len().saturating_sub(1);
        match e.keystroke.key.as_str() {
            "down" => {
                self.selected = if self.selected >= last {
                    0
                } else {
                    self.selected + 1
                }
            }
            "up" => self.selected = self.selected.checked_sub(1).unwrap_or(last),
            "enter" => {
                if let Some(f) = found.get(self.selected) {
                    self.run(f, window, cx);
                }
            }
            // A typed query goes first; the next Escape closes the launcher.
            "escape" if !self.field.read(cx).text().is_empty() => {
                self.field.update(cx, |f, cx| f.set_text("", cx));
                self.selected = 0;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

/// A result row: 40 px, 12 px of padding, 10 px gap; the selected one white,
/// over the accent pill.
fn result(i: usize, f: &Found, selected: bool, th: &Theme) -> gpui::Stateful<gpui::Div> {
    let fg = if selected { gpui::white() } else { th.fg };
    let dim = if selected {
        gpui::white().opacity(0.8)
    } else {
        th.dim
    };
    let hover = th.hover;
    let icon = match &f.what {
        What::App(a) => ui::app_tile(&a.path, &a.name, 26.0),
        _ => div()
            .size(px(26.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(ui::glyph("command", 18.0, dim))
            .into_any_element(),
    };
    div()
        .id(("launcher-app", i))
        .h(px(ROW_H))
        .flex_none()
        .px(px(12.0))
        .rounded(px(ROW_R))
        .flex()
        .items_center()
        .gap(px(10.0))
        .relative()
        .cursor_pointer()
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(icon)
        .child(
            ui::text(f.name.clone(), 14.0, fg)
                .flex_1()
                .min_w_0()
                .truncate(),
        )
        .when(!matches!(f.what, What::App(_)), |d| {
            d.child(ui::text(t().launch.command, 11.5, dim))
        })
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        // Nothing else in it takes the keyboard.
        if !self.field.focus_handle(cx).is_focused(window) {
            let field = self.field.clone();
            window.defer(cx, move |window, cx| {
                field.update(cx, |f, cx| f.focus(window, cx));
            });
        }
        let found = self.found(cx);
        let typed = !self.field.read(cx).text().trim().is_empty();
        // They are being listed, at launch.
        let nothing = if !apps::installed_listed() {
            t().x.loading.to_string()
        } else if typed {
            let query = self.field.read(cx).text().trim().to_string();
            glint_i18n::fmt(
                glint_i18n::pick("No result for “{}”", "Aucun résultat pour « {} »"),
                &[&query],
            )
        } else {
            t().x.no_result.to_string()
        };
        let in_dock = match found.first().map(|f| &f.what) {
            Some(What::App(a)) => {
                let settings = &self.ctx.settings.read(cx).v;
                !typed && settings.holds(&a.path, &a.matches)
            }
            _ => false,
        };
        let height = height_of(found.len(), in_dock);
        if height != self.height {
            self.height = height;
            let host = self.ctx.host.clone();
            // Once this view is not being drawn.
            window.defer(cx, move |window, cx| {
                host.launcher_height(height, window, cx)
            });
        }
        let selected = self.selected.min(found.len().saturating_sub(1));
        let rows: Vec<_> = found
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let f2 = f.clone();
                result(i, f, i == selected, &th)
                    .on_click(cx.listener(move |l, _, window, cx| l.run(&f2, window, cx)))
                    .on_mouse_move(cx.listener(move |l, _, _, cx| {
                        if l.selected != i {
                            l.selected = i;
                            cx.notify();
                        }
                    }))
            })
            .collect();
        div()
            .size_full()
            .p(px(PAD))
            .flex()
            .flex_col()
            .text_color(th.fg)
            .on_key_down(cx.listener(|l, e, window, cx| l.key(e, window, cx)))
            // The field: 12 px of padding, the 18 px magnifier, 21 px text.
            .child(
                div()
                    .h(px(FIELD_H))
                    .flex_none()
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::glyph("magnifier", 18.0, th.dim))
                    .child(Field::view(&self.field, &th, cx)),
            )
            .child(
                div()
                    .h(px(DIVIDER_H))
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(div().h(px(1.0)).w_full().bg(th.separator)),
            )
            .when(in_dock, |d| {
                d.child(
                    div()
                        .h(px(HEADING_H))
                        .flex_none()
                        .px(px(12.0))
                        .flex()
                        .items_center()
                        .child(
                            ui::text(t().launch.in_dock, 10.0, th.dim)
                                .font_weight(FontWeight::SEMIBOLD),
                        ),
                )
            })
            .when(found.is_empty(), |d| {
                d.child(
                    div()
                        .h(px(EMPTY_H))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui::hint(nothing.clone(), &th).text_center()),
                )
            })
            .when(!rows.is_empty(), |d| {
                let accent = th.accent;
                d.child(
                    div()
                        .relative()
                        .flex_none()
                        .flex()
                        .flex_col()
                        // The selected row's pill, sliding from one to another.
                        .child(motion::glide(
                            "selection",
                            selected as f32 * ROW_H,
                            motion::QUICK,
                            move |top| {
                                div()
                                    .absolute()
                                    .top(px(top))
                                    .left_0()
                                    .w_full()
                                    .h(px(ROW_H))
                                    .rounded(px(ROW_R))
                                    .bg(accent)
                            },
                        ))
                        .children(rows),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corners_are_concentric() {
        assert_eq!(RADIUS, ROW_R + PAD);
        // A row can take that radius.
        const { assert!(ROW_R <= ROW_H / 2.0) };
    }

    #[test]
    fn the_height_is_that_of_the_list_with_the_same_margin_under_it() {
        assert_eq!(height_of(8, true), 419.0);
        assert_eq!(height_of(8, true) - height_of(8, false), HEADING_H);
        assert_eq!(height_of(3, false) - height_of(2, false), ROW_H);
        // No result: room to say so.
        assert_eq!(height_of(0, false), height_of(1, false) - ROW_H + EMPTY_H);
    }
}
