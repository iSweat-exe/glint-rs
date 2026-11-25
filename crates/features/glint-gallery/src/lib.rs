// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The widget gallery (Gallery.tsx, Gallery.module.css): a sidebar (search,
//! "Apps & Dock", "All Widgets", the 12 categories) and the widgets, grouped
//! by category under "All Widgets". Widgets are not ported, so a card is the
//! placeholder skeleton of the widget at its default size (zoomed 1.34, as
//! the gallery shows widgets) and opens the widget's panel instead of adding
//! it. Search is drawn but does not type yet (the dock never takes the
//! keyboard).

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use glint_apps as apps;
use glint_core::mock;
use glint_host::Ctx;
use glint_host::MenuKind;
use glint_i18n::t;
use glint_ui::{self as ui, Btn, Theme};
use glint_widgets::catalog::{Category, WIDGETS, Widget};

/// tokens.ts `galleryZoom`.
const ZOOM: f32 = 1.34;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    AppsDock,
    All,
    Category(Category),
}

pub struct Gallery {
    ctx: Ctx,
    page: Page,
    scroll: ScrollHandle,
}

impl Gallery {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            page: Page::All,
            scroll: ScrollHandle::new(),
        }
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
        let (title, search): (SharedString, &str) = match self.page {
            Page::AppsDock => (g.apps_dock.into(), g.search_apps),
            Page::All => (g.all.into(), g.search_widgets),
            Page::Category(c) => (c.name().into(), g.search_widgets),
        };
        let count = match self.page {
            Page::AppsDock => apps::installed_apps().len(),
            Page::All => WIDGETS.len(),
            Page::Category(c) => WIDGETS.iter().filter(|w| w.category == c).count(),
        };
        let content = match self.page {
            Page::AppsDock => self.apps_dock(&th),
            page => self.widgets(page, &th),
        };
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
                    .child(search_field(search, &th))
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
                            .when(self.page != Page::AppsDock, |d| {
                                d.child(
                                    ui::text(
                                        glint_i18n::fmt(
                                            g.in_bar,
                                            &[&glint_widgets::BarWidget::DEFAULT.len()],
                                        ),
                                        13.0,
                                        th.dim,
                                    )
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
        self.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn widgets(&self, page: Page, th: &Theme) -> Vec<AnyElement> {
        let g = &t().gallery;
        let categories: Vec<Category> = match page {
            Page::Category(c) => vec![c],
            _ => Category::ALL.to_vec(),
        };
        let mut out = Vec::new();
        for (n, c) in categories.into_iter().enumerate() {
            let list: Vec<Widget> = WIDGETS
                .iter()
                .filter(|w| w.category == c)
                .copied()
                .collect();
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
                    div()
                        .flex()
                        .flex_wrap()
                        .items_end()
                        .gap(px(22.0))
                        .children(list.into_iter().map(|w| self.card(w, th))),
                );
            }
            out.push(group.into_any_element());
        }
        out
    }

    /// A widget's card: its placeholder (PlaceholderPreview.tsx) at its
    /// default size, zoomed 1.34, its name under it (13/500, 9 px gap).
    fn card(&self, w: Widget, th: &Theme) -> AnyElement {
        let host = self.ctx.host.clone();
        let index = WIDGETS.iter().position(|x| x.id == w.id).unwrap_or(0);
        let z = |v: f32| px(v * ZOOM);
        let bone = |width: f32, thin: bool| {
            div()
                .w(z(width))
                .h(z(if thin { 6.0 } else { 8.0 }))
                .rounded(z(4.0))
                .bg(th.strong)
        };
        let lines = |a: f32, b: f32| {
            div()
                .flex()
                .flex_col()
                .gap(z(7.0))
                .child(bone(a, false))
                .child(bone(b, true))
        };
        let skeleton = match w.units {
            1 => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(div().size(z(38.0)).rounded(z(10.0)).bg(th.strong)),
            2 => div()
                .size_full()
                .px(z(12.0))
                .flex()
                .items_center()
                .gap(z(10.0))
                .child(
                    div()
                        .size(z(34.0))
                        .flex_none()
                        .rounded(z(9.0))
                        .bg(th.strong),
                )
                .child(lines(52.0, 34.0)),
            u => div()
                .size_full()
                .pl(z(13.0))
                .pr(z(14.0))
                .flex()
                .items_center()
                .gap(z(12.0))
                .child(
                    div()
                        .size(z(34.0))
                        .flex_none()
                        .rounded(z(9.0))
                        .bg(th.strong),
                )
                .child(
                    div()
                        .w(gpui::relative(0.34))
                        .flex_none()
                        .child(lines(48.0, 30.0)),
                )
                .child(
                    div()
                        .flex_1()
                        .h(z(38.0))
                        .pl(z(12.0))
                        .border_l_1()
                        .border_color(th.separator)
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(z(6.0))
                        .child(bone(if u >= 5 { 120.0 } else { 56.0 }, false))
                        .child(bone(if u >= 5 { 90.0 } else { 40.0 }, true)),
                ),
        };
        let width = glint_widgets::metrics::width(w.units) * ZOOM;
        div()
            .id(("widget-card", index))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(9.0))
            .when(w.panel.is_some(), |d| d.cursor_pointer())
            .child(
                div()
                    .w(px(width))
                    .h(px(64.0 * ZOOM))
                    .rounded(px(18.0 * ZOOM))
                    .bg(th.fill)
                    .border(px(0.5))
                    .border_color(th.surface_stroke)
                    .when(w.panel.is_some(), |d| d.hover(|s| s.opacity(0.9)))
                    .child(skeleton),
            )
            .child(
                ui::text(w.name, 13.0, th.dim)
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap(),
            )
            .when_some(w.panel, |d, kind| {
                d.on_click(move |_, window, cx| {
                    host.open(MenuKind::Panel(kind), window, cx);
                })
            })
            .into_any_element()
    }

    /// AppsPanel: tool cards (radius 20, 14/16 px of padding, a 46 px glyph
    /// box), then the apps (rows of 52 px, 34 px icons, an "Add" pill).
    fn apps_dock(&self, th: &Theme) -> Vec<AnyElement> {
        let g = &t().gallery;
        let special =
            |id: &'static str, glyph: &'static str, name: &'static str, text: &'static str| {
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
                        move |_, _| mock(format_args!("add a {name} to the dock")),
                    ))
            };
        vec![
            div()
                .flex()
                .gap(px(12.0))
                .child(special("add-folder", "\u{E8B7}", g.folder, g.folder_text))
                .child(special(
                    "add-separator",
                    "\u{E76F}",
                    g.separator,
                    g.separator_text,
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
                        .into_iter()
                        .enumerate()
                        .map(|(i, a)| {
                            let (pinned, name) = (a.pinned, a.name.clone());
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
                                    ui::button(
                                        ("gallery-in-dock", i),
                                        g.in_dock,
                                        Btn::Secondary,
                                        th,
                                        |_, _| {},
                                    )
                                } else {
                                    ui::button(
                                        ("gallery-add-app", i),
                                        t().common.add,
                                        Btn::Primary,
                                        th,
                                        move |_, _| mock(format_args!("pin {name} to the dock")),
                                    )
                                })
                        }),
                )
                .into_any_element(),
        ]
    }
}

/// The search field (`.search`): 46 px, a pill on `--c-field`, the 17 px
/// magnifier, 15 px text. Drawn; typing comes with keyboard focus.
pub fn search_field(placeholder: &str, th: &Theme) -> impl IntoElement {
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
        .child(ui::text(placeholder.to_string(), 15.0, th.dim.opacity(0.8)))
}
