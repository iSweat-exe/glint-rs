// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The widget gallery (Gallery.tsx, Gallery.module.css): a sidebar (search,
//! "Apps & Dock", "All Widgets", the 12 categories) and the widgets, grouped
//! by category under "All Widgets". A card is an example of its widget at its
//! default size (zoomed 1.34); a click, or dragging it there, adds it to the
//! bar.

#![cfg(windows)]
#![forbid(unsafe_code)]

use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Task, Window, canvas, div, prelude::FluentBuilder as _, px,
};

use glint_apps as apps;
use glint_host::{Ctx, Dragged, Settings};
use glint_i18n::{pick, t};
use glint_settings::{DropWidget, PinnedApp};
use glint_ui::{self as ui, Btn, Changed, Field, Theme};
use glint_widgets::catalog::WIDGETS;
use glint_widgets::metrics::UNIT;
use glint_widgets::{Category, Instance, Widget};

/// tokens.ts `galleryZoom`.
const ZOOM: f32 = 1.34;
/// The widgets this close to the screen are made already (a row), so that they
/// are there, pictures and all, when scrolled to.
const AHEAD: Pixels = px(140.0);
/// How long a card says that its widget was added.
const ADDED: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    AppsDock,
    All,
    Category(Category),
    /// The widgets of the top bar's drop.
    Drop,
}

pub struct Gallery {
    ctx: Ctx,
    page: Page,
    field: Entity<Field>,
    scroll: ScrollHandle,
    /// The widget just added.
    added: Option<&'static str>,
    _added: Option<Task<()>>,
    _typed: Subscription,
}

impl Gallery {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(t().gallery.search_widgets, cx).font_size(15.0));
        // Those installed since.
        apps::prepare_installed();
        let typed = cx.subscribe(&field, |g, field, _: &Changed, cx| {
            // A search goes through every widget.
            if matches!(g.page, Page::Category(_)) && !field.read(cx).text().trim().is_empty() {
                g.page = Page::All;
            }
            cx.notify();
        });
        Self {
            ctx,
            page: Page::All,
            field,
            scroll: ScrollHandle::new(),
            added: None,
            _added: None,
            _typed: typed,
        }
    }

    /// Opened from the top bar: on its drop's widgets.
    pub fn on_drop(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let mut gallery = Self::new(ctx, cx);
        gallery.page = Page::Drop;
        gallery
    }

    fn query(&self, cx: &gpui::App) -> String {
        self.field.read(cx).text().trim().to_lowercase()
    }
}

/// The drop's widgets the search keeps.
fn drop_widgets(query: &str) -> impl Iterator<Item = DropWidget> {
    DropWidget::ALL
        .into_iter()
        .filter(move |w| matches(query, glint_menubar::widget_name(*w)))
}

/// Every word of the query is in the text.
fn matches(query: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    query.split_whitespace().all(|w| text.contains(w))
}

/// What follows the cursor while it is dragged.
struct Ghost(String);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.0))
            .py(px(7.0))
            .rounded(px(12.0))
            .bg(gpui::black().opacity(0.75))
            .text_color(gpui::white())
            .text_size(px(13.0))
            .child(self.0.clone())
    }
}

fn category_icon(c: Option<Category>, size: f32) -> AnyElement {
    let name = match c {
        None => "all",
        Some(Category::Clocks) => "clocks",
        Some(Category::Productivity) => "productivity",
        Some(Category::System) => "system",
        Some(Category::AppsFiles) => "apps-files",
        Some(Category::MediaAudio) => "media-audio",
        Some(Category::Ai) => "ai",
        Some(Category::Analytics) => "analytics",
        Some(Category::Social) => "social",
        Some(Category::Stocks) => "stocks",
        Some(Category::Finance) => "finance",
        Some(Category::Weather) => "weather",
        Some(Category::OnlineMail) => "online-mail",
    };
    ui::picture(&format!("cat-{name}"), size).into_any_element()
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let g = &t().gallery;
        let query = self.query(cx);
        let title: SharedString = match self.page {
            Page::AppsDock => g.apps_dock.into(),
            Page::All => g.all.into(),
            Page::Category(c) => c.name().into(),
            Page::Drop => pick("Top bar drop", "Goutte de la barre").into(),
        };
        let count = match self.page {
            Page::AppsDock => apps::installed_apps()
                .iter()
                .filter(|a| matches(&query, &a.name))
                .count(),
            Page::Drop => drop_widgets(&query).count(),
            page => WIDGETS.iter().filter(|w| shown(w, page, &query)).count(),
        };
        let content = match self.page {
            Page::AppsDock => self.apps_dock(&query, &th, cx),
            Page::Drop => self.drop_cards(&query, &th, cx),
            page => self.widgets(page, &query, &th, cx),
        };
        let in_bar = self
            .ctx
            .settings
            .read(cx)
            .v
            .bar_slots()
            .iter()
            .filter(|s| *s != "apps" && *s != glint_settings::SEPARATOR)
            .count();
        // Sidebar entries: 46 px, 14 px of padding, 13 px gap, radius 12, 15/500.
        let metrics = (46.0, 14.0, 13.0, 12.0, 15.0);
        let mut nav: Vec<AnyElement> = Vec::new();
        let entries = [(Page::AppsDock, g.apps_dock), (Page::All, g.all)];
        for (i, (page, label)) in entries.into_iter().enumerate() {
            let selected = page == self.page;
            let icon = if page == Page::AppsDock {
                ui::glyph(
                    "apps-grid",
                    20.0,
                    if selected { gpui::white() } else { th.fg },
                )
                .into_any_element()
            } else {
                category_icon(None, 22.0)
            };
            nav.push(
                ui::nav_item(("gallery-page", i), icon, label, selected, metrics, &th)
                    .on_click(cx.listener(move |p, _, _, cx| p.go(page, cx)))
                    .into_any_element(),
            );
        }
        let selected = self.page == Page::Drop;
        let ink = if selected { gpui::white() } else { th.fg };
        nav.push(
            ui::nav_item(
                "gallery-drop",
                ui::glyph("settings-topbar", 20.0, ink).into_any_element(),
                pick("Top bar drop", "Goutte de la barre"),
                selected,
                metrics,
                &th,
            )
            .on_click(cx.listener(|p, _, _, cx| p.go(Page::Drop, cx)))
            .into_any_element(),
        );
        for (i, c) in Category::ALL.into_iter().enumerate() {
            let page = Page::Category(c);
            nav.push(
                ui::nav_item(
                    ("gallery-cat", i),
                    category_icon(Some(c), 22.0),
                    c.name(),
                    page == self.page,
                    metrics,
                    &th,
                )
                .on_click(cx.listener(move |p, _, _, cx| p.go(page, cx)))
                .into_any_element(),
            );
        }
        let ctx = self.ctx.clone();
        div()
            .size_full()
            .flex()
            .text_color(th.fg)
            // Sidebar: 272 px, padding 20 16 20 18, gap 14, a divider on its right.
            .child(
                div()
                    .id("gallery-nav")
                    .w(px(272.0))
                    .h_full()
                    .flex_none()
                    .pt(px(20.0))
                    .pr(px(16.0))
                    .pb(px(20.0))
                    .pl(px(18.0))
                    .border_r_1()
                    .border_color(th.separator)
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(search_field(&self.field, &th, cx))
                    .child(div().flex().flex_col().gap(px(2.0)).children(nav)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    // Header: padding 26 26 12 30, gap 12; title 25/700; count; "N in bar"; close (38).
                    .child(
                        div()
                            .flex_none()
                            .pt(px(26.0))
                            .pr(px(26.0))
                            .pb(px(12.0))
                            .pl(px(30.0))
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(ui::strong(title, 25.0, th.fg).font_weight(FontWeight::BOLD))
                            .child(
                                div()
                                    .px(px(9.0))
                                    .py(px(3.0))
                                    .rounded_full()
                                    .bg(th.hover)
                                    .child(
                                        ui::text(count.to_string(), 13.0, th.dim)
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            )
                            .when(self.page == Page::Drop, |d| {
                                let n = self.ctx.settings.read(cx).v.drop_widgets.len();
                                d.child(
                                    ui::text(
                                        glint_i18n::fmt(
                                            pick("{} in the drop", "{} dans la goutte"),
                                            &[&n],
                                        ),
                                        13.0,
                                        th.dim,
                                    )
                                    .font_weight(FontWeight::MEDIUM),
                                )
                            })
                            .when(!matches!(self.page, Page::AppsDock | Page::Drop), |d| {
                                d.child(
                                    ui::text(glint_i18n::fmt(g.in_bar, &[&in_bar]), 13.0, th.dim)
                                        .font_weight(FontWeight::MEDIUM),
                                )
                            })
                            .child(div().flex_1())
                            .child(
                                ui::close_button("gallery-close", 38.0, &th, move |_, cx| {
                                    ctx.close_menus(cx)
                                })
                                .role(gpui::Role::Button)
                                .aria_label(t().common.close),
                            ),
                    )
                    // Scroll: padding 4 30 32.
                    .child(
                        div()
                            .id("gallery-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div()
                                    .pt(px(4.0))
                                    .px(px(30.0))
                                    .pb(px(32.0))
                                    .flex()
                                    .flex_col()
                                    .children(content),
                            ),
                    ),
            )
    }
}

impl Gallery {
    fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        let hint = if page == Page::AppsDock {
            t().gallery.search_apps
        } else {
            t().gallery.search_widgets
        };
        self.field.update(cx, |f, cx| {
            f.set_placeholder(hint);
            f.set_text("", cx);
        });
        self.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn widgets(
        &self,
        page: Page,
        query: &str,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let g = &t().gallery;
        let categories: Vec<Category> = match page {
            Page::Category(c) => vec![c],
            _ => Category::ALL.to_vec(),
        };
        let mut out = Vec::new();
        for (n, c) in categories.into_iter().enumerate() {
            let list: Vec<&'static Widget> = WIDGETS
                .iter()
                .filter(|w| w.category == c && shown(w, page, query))
                .collect();
            if list.is_empty() && !query.is_empty() {
                continue;
            }
            let mut group = div().flex().flex_col().when(n > 0, |d| d.mt(px(26.0)));
            // Group title: 15/500 secondary, margin 8 0 16, gap 9, glyph 18.
            if page == Page::All {
                group = group.child(
                    div()
                        .mt(px(8.0))
                        .mb(px(16.0))
                        .flex()
                        .items_center()
                        .gap(px(9.0))
                        .child(category_icon(Some(c), 18.0))
                        .child(ui::text(c.name(), 15.0, th.dim).font_weight(FontWeight::MEDIUM)),
                );
            }
            if list.is_empty() {
                group = group.child(ui::hint(g.coming_soon, th));
            } else {
                group = group.child(
                    div().flex().flex_wrap().items_end().gap(px(22.0)).children(
                        list.into_iter()
                            .map(|w| self.card(w, th, cx))
                            .collect::<Vec<_>>(),
                    ),
                );
            }
            out.push(group.into_any_element());
        }
        if out.is_empty() {
            out.push(ui::hint(t().x.no_result, th).into_any_element());
        }
        out
    }

    /// A widget's card: an example of it, its name under it (13/500, 9 px gap).
    fn card(&self, w: &'static Widget, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let (at, th_of_face, ctx) = (Instance::sample(w), *th, self.ctx.clone());
        let face = near_screen(px(at.width() * ZOOM), px(UNIT * ZOOM), move |window, cx| {
            ui::zoom(ZOOM, || {
                glint_widgets::widget(at, (false, true), &th_of_face, &ctx, window, cx)
            })
        });
        let added = self.added == Some(w.id);
        div()
            .id(w.id)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(9.0))
            .role(gpui::Role::Button)
            .aria_label(SharedString::from(w.name.get()))
            .child(
                div()
                    .relative()
                    .rounded(px(18.0 * ZOOM))
                    .hover(|s| s.opacity(0.9))
                    .child(face)
                    .when(added, |d| d.child(check(th))),
            )
            .child(
                ui::text(w.name.get(), 13.0, th.dim)
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap(),
            )
            .on_click(cx.listener(move |g, _, _, cx| g.add(w.id, cx)))
            .on_drag(Dragged::Slot(w.id.into()), move |_, _, _, cx| {
                cx.new(|_| Ghost(w.name.get().into()))
            })
            .into_any_element()
    }

    /// The drop's widgets: each as it would show there; a click puts it on
    /// the drop or takes it off.
    fn drop_cards(&self, query: &str, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let v = self.ctx.settings.read(cx).v.clone();
        let cards: Vec<_> = drop_widgets(query)
            .map(|w| {
                let on = v.drop_widgets.contains(&w);
                let name = glint_menubar::widget_name(w);
                div()
                    .id(("drop-widget", w as usize))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(9.0))
                    .role(gpui::Role::Button)
                    .aria_label(SharedString::from(name))
                    .child(
                        div()
                            .relative()
                            .hover(|s| s.opacity(0.9))
                            .child(glint_menubar::preview(w, &v))
                            .when(on, |d| d.child(check(th))),
                    )
                    .child(ui::text(name, 13.0, th.dim).font_weight(FontWeight::MEDIUM))
                    .on_click(cx.listener(move |g, _, _, cx| {
                        g.ctx.settings.update(cx, |s, cx| {
                            s.set(cx, |d| match d.drop_widgets.iter().position(|x| *x == w) {
                                Some(i) => {
                                    d.drop_widgets.remove(i);
                                }
                                None => d.drop_widgets.push(w),
                            });
                        });
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        if cards.is_empty() {
            return vec![ui::hint(t().x.no_result, th).into_any_element()];
        }
        vec![
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap(px(22.0))
                .children(cards)
                .into_any_element(),
        ]
    }

    /// Adds a widget to the bar; its card says so for a moment.
    fn add(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |d| d.add_slot(id, None)));
        self.added = Some(id);
        self._added = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ADDED).await;
            this.update(cx, |g, cx| {
                g.added = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// AppsPanel: tool cards (radius 20, 14/16 px of padding, a 46 px glyph
    /// box), then the apps (rows of 52 px, 34 px icons, an "Add" pill).
    fn apps_dock(&self, query: &str, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let g = &t().gallery;
        let settings = self.ctx.settings.clone();
        let special = |id: &'static str,
                       glyph: &'static str,
                       name: &'static str,
                       text: &'static str,
                       add: fn(&mut glint_settings::DockSettings)| {
            let settings = settings.clone();
            div()
                .flex_1()
                .py(px(14.0))
                .px(px(16.0))
                .rounded(px(20.0))
                .bg(th.fill)
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .size(px(46.0))
                        .flex_none()
                        .rounded(px(12.0))
                        .bg(th.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui::icon(glyph, 20.0, th.fg)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(ui::text(name, 13.0, th.fg).font_weight(FontWeight::SEMIBOLD))
                        .child(ui::hint(text, th)),
                )
                .child(ui::button(
                    id,
                    t().common.add,
                    Btn::Primary,
                    th,
                    move |_, cx| settings.update(cx, |s, cx| s.set(cx, add)),
                ))
        };
        vec![
            div()
                .flex()
                .gap(px(12.0))
                .child(special(
                    "add-folder",
                    "\u{E8B7}",
                    g.folder,
                    g.folder_text,
                    |d| d.add_folder(t().x.folder_name),
                ))
                .child(special(
                    "add-separator",
                    "\u{E76F}",
                    g.separator,
                    g.separator_text,
                    |d| d.add_slot(glint_settings::SEPARATOR, None),
                ))
                .into_any_element(),
            div()
                .mt(px(26.0))
                .mb(px(12.0))
                .child(ui::text(g.applications, 15.0, th.dim).font_weight(FontWeight::MEDIUM))
                .into_any_element(),
            div()
                .grid()
                .grid_cols(2)
                .gap(px(4.0))
                .children(
                    apps::installed_apps()
                        .iter()
                        .filter(|a| matches(query, &a.name))
                        .enumerate()
                        .map(|(i, a)| {
                            let pinned = self.ctx.settings.read(cx).v.holds(&a.path, &a.matches);
                            let app = PinnedApp {
                                name: a.name.clone(),
                                path: a.path.clone(),
                                matches: a.matches.clone(),
                            };
                            let (dragged, ghost) = (app.clone(), a.name.clone());
                            let hover = th.hover;
                            div()
                                .id(("gallery-app", i))
                                .h(px(52.0))
                                .pl(px(8.0))
                                .pr(px(10.0))
                                .rounded(px(14.0))
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .hover(move |s| s.bg(hover))
                                .when(!pinned, |d| {
                                    d.on_drag(Dragged::App(dragged), move |_, _, _, cx| {
                                        cx.new(|_| Ghost(ghost.clone()))
                                    })
                                })
                                .child(
                                    div()
                                        .rounded(px(8.0))
                                        .overflow_hidden()
                                        .child(ui::app_tile(&a.path, &a.name, 34.0)),
                                )
                                .child(
                                    ui::text(a.name.clone(), 13.0, th.fg)
                                        .font_weight(FontWeight::MEDIUM)
                                        .flex_1()
                                        .truncate(),
                                )
                                .child(if pinned {
                                    let (path, exes) = (app.path.clone(), app.matches.clone());
                                    ui::button(
                                        ("gallery-in-dock", i),
                                        g.in_dock,
                                        Btn::Secondary,
                                        th,
                                        change(&settings, move |d| d.release(&path, &exes)),
                                    )
                                } else {
                                    ui::button(
                                        ("gallery-add-app", i),
                                        t().common.add,
                                        Btn::Primary,
                                        th,
                                        change(&settings, move |d| d.pin(app.clone(), None)),
                                    )
                                })
                        }),
                )
                .into_any_element(),
        ]
    }
}

/// A `width` by `height` place, its content made only while it is on the screen
/// or less than `AHEAD` from it: what is not there takes no memory.
fn near_screen(
    width: Pixels,
    height: Pixels,
    content: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let mut near = window.content_mask().bounds;
            near.origin.y -= AHEAD;
            near.size.height += AHEAD * 2.0;
            near.intersects(&bounds).then(|| {
                let mut made = content(window, cx);
                made.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
                made
            })
        },
        |_, made, window, cx| {
            if let Some(mut made) = made {
                made.paint(window, cx);
            }
        },
    )
    .w(width)
    .h(height)
    .flex_none()
}

/// A control that changes the settings.
fn change(
    settings: &Entity<Settings>,
    f: impl Fn(&mut glint_settings::DockSettings) + 'static,
) -> impl Fn(&mut Window, &mut gpui::App) + 'static {
    let settings = settings.clone();
    move |_, cx| settings.update(cx, |s, cx| s.set(cx, &f))
}

/// A widget the page and the search show. It is searched in both languages.
fn shown(w: &Widget, page: Page, query: &str) -> bool {
    let of_page = match page {
        Page::Category(c) => w.category == c,
        _ => true,
    };
    let text = || {
        format!(
            "{} {} {} {} {} {} {} {}",
            w.name.0,
            w.name.1,
            w.about.0,
            w.about.1,
            w.words.0,
            w.words.1,
            w.category.name(),
            w.id
        )
    };
    of_page && (query.is_empty() || matches(query, &text()))
}

/// On a card whose widget was just added (`.added`).
fn check(th: &Theme) -> impl IntoElement {
    div()
        .absolute()
        .top(px(-6.0))
        .right(px(-6.0))
        .size(px(22.0))
        .rounded_full()
        .bg(th.green)
        .flex()
        .items_center()
        .justify_center()
        .child(ui::glyph("check-bold", 12.0, gpui::white()))
}

/// The search field (`.search`): 46 px, a pill on `--c-field`, the 17 px
/// magnifier, 15 px text.
fn search_field(field: &Entity<Field>, th: &Theme, cx: &gpui::App) -> impl IntoElement + use<> {
    div()
        .w_full()
        .h(px(46.0))
        .flex_none()
        .px(px(16.0))
        .rounded_full()
        .bg(th.field)
        .flex()
        .items_center()
        .gap(px(9.0))
        .child(ui::glyph("search", 17.0, th.dim))
        .child(Field::view(field, th, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_is_searched() {
        assert!(matches("cla us", "Claude Usage"));
        assert!(!matches("cla osu", "Claude Usage"));
        assert!(matches("", "anything"));
    }

    #[test]
    fn widgets_are_found_in_both_languages() {
        let found = |q: &str| WIDGETS.iter().filter(|w| shown(w, Page::All, q)).count();
        assert!(found("battery") >= 5 && found("batterie") >= 5);
        assert_eq!(found(""), WIDGETS.len());
        assert_eq!(found("zzzz"), 0);
    }
}
