// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings: a sidebar with a search and a page for each subject, each a
//! column of cards, one a setting (`kit.rs`; their texts, `catalog.rs`).
//! Every control writes `DockSettings` (saved to disk); what the dock applies
//! itself (glass, language, frame rate) takes effect at once, the rest goes
//! to the services (glint-dock's `apply_settings`).

#![forbid(unsafe_code)]

mod about;
mod animations;
mod appearance;
mod catalog;
mod claude;
mod dock;
mod general;
mod kit;
mod mascot;
mod pictures;
mod previews;
mod top_bar;

use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{
    App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px,
};

use glint_desktop::autostart;
use glint_host::{Ctx, Settings};
use glint_i18n::{pick, t};
use glint_settings::{DockSettings, Preset};
use glint_system::stats;
use glint_ui::{self as ui, Changed, Field, Theme};

use crate::catalog::Key;
use crate::kit::{Card, Item};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Appearance,
    Dock,
    Animations,
    TopBar,
    Mascot,
    Claude,
    General,
    About,
}

/// The next Settings opens on About (the "Update to…" entry).
static ON_ABOUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The page last looked at: Settings opens there again.
static LAST_PAGE: AtomicUsize = AtomicUsize::new(0);

const PAGES: [Page; 8] = [
    Page::Appearance,
    Page::Dock,
    Page::Animations,
    Page::TopBar,
    Page::Mascot,
    Page::Claude,
    Page::General,
    Page::About,
];

impl Page {
    fn name(self) -> &'static str {
        let tt = &t().s;
        match self {
            Page::Appearance => tt.appearance,
            Page::Dock => tt.dock,
            Page::Animations => tt.animations,
            Page::TopBar => tt.top_bar,
            Page::Mascot => tt.mascot,
            Page::Claude => "Claude",
            Page::General => tt.general,
            Page::About => tt.about,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Appearance => "settings-appearance",
            Page::Dock => "settings-dock",
            Page::Animations => "settings-animations",
            Page::TopBar => "settings-topbar",
            Page::Mascot => "settings-mascot",
            Page::Claude => "settings-claude",
            Page::General => "settings-general",
            Page::About => "settings-about",
        }
    }
}

pub fn open_on_about() {
    ON_ABOUT.store(true, Ordering::Relaxed);
}

pub struct SettingsPanel {
    ctx: Ctx,
    page: Page,
    /// What is looked for.
    search: Entity<Field>,
    /// The setting the search led to: outlined.
    found: Option<Key>,
    /// It is to be scrolled to.
    show_found: bool,
    consent_open: bool,
    startup: bool,
    /// The layout before the last one applied (Undo), once one was applied here.
    undo: Option<(Option<Preset>, Option<Vec<String>>)>,
    stats: Option<stats::Stats>,
    measuring: bool,
    config_note: Option<String>,
    /// A file read and waiting for a yes: what it holds, and the settings.
    pending_import: Option<(String, glint_settings::DockSettings)>,
    scroll: ScrollHandle,
    portraits: mascot::Portraits,
    /// The version whose notes show (About).
    notes_open: Option<usize>,
}

impl SettingsPanel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        // GLINT_DOCK_OPEN=settings/dock, settings/about... opens on that page.
        let page = match std::env::var("GLINT_DOCK_OPEN").ok().as_deref() {
            Some("settings/dock") => Page::Dock,
            Some("settings/animations") => Page::Animations,
            Some("settings/top-bar") => Page::TopBar,
            Some("settings/mascot") => Page::Mascot,
            Some("settings/claude") => Page::Claude,
            Some("settings/general") => Page::General,
            Some("settings/about") => Page::About,
            _ if ON_ABOUT.swap(false, Ordering::Relaxed) => Page::About,
            _ => PAGES[LAST_PAGE.load(Ordering::Relaxed) % PAGES.len()],
        };
        // Opening Settings looks for an update once, if none was asked for yet.
        if glint_update::status() == glint_update::Status::Idle {
            glint_update::check(false);
        }
        let search = cx.new(|cx| Field::new("", cx));
        cx.subscribe(&search, |p, _, _: &Changed, cx| {
            p.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            cx.notify();
        })
        .detach();
        Self {
            ctx,
            page,
            search,
            found: None,
            show_found: false,
            consent_open: false,
            startup: autostart::get(),
            undo: None,
            stats: None,
            measuring: false,
            config_note: None,
            pending_import: None,
            scroll: ScrollHandle::new(),
            portraits: Default::default(),
            notes_open: Some(0),
        }
    }

    /// A page from its top, the search done with.
    fn go_to(&mut self, page: Page, found: Option<Key>, cx: &mut Context<Self>) {
        self.page = page;
        LAST_PAGE.store(
            PAGES.iter().position(|p| *p == page).unwrap_or(0),
            Ordering::Relaxed,
        );
        self.found = found;
        self.show_found = found.is_some();
        self.search.update(cx, |f, cx| f.set_text("", cx));
        self.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
        cx.notify();
    }

    /// The card of `key`, and why it does nothing now.
    fn card<'a>(&self, key: Key, why_not: Option<&'static str>, th: &'a Theme) -> Card<'a> {
        Card {
            key,
            th,
            found: self.found == Some(key),
            why_not,
        }
    }

    /// What the search found, each a way to its setting.
    fn results(&self, query: &str, th: &Theme, cx: &mut Context<Self>) -> Vec<Item> {
        let found = catalog::search(query, Page::name);
        if found.is_empty() {
            return vec![Item::plain(ui::hint(
                pick(
                    "No setting with these words.",
                    "Aucun réglage avec ces mots.",
                ),
                th,
            ))];
        }
        found
            .into_iter()
            .map(|key| {
                Item::plain(
                    ui::list_row(("result", key as usize), th)
                        .p(px(kit::INSET))
                        .rounded(px(kit::CARD_R))
                        .bg(th.fill)
                        .child(ui::picture(key.page().icon(), 22.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    ui::text(key.title(), 13.5, th.fg)
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(ui::text(key.hint(), 11.5, th.dim).truncate()),
                        )
                        .child(ui::text(key.page().name(), 11.5, th.accent))
                        .on_click(cx.listener(move |p, _, _, cx| {
                            p.go_to(key.page(), Some(key), cx);
                        })),
                )
            })
            .collect()
    }
}

/// A control callback that changes the settings.
fn on<T: 'static>(
    s: &Entity<Settings>,
    f: impl Fn(&mut DockSettings, T) + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let s = s.clone();
    move |v, _, cx| s.update(cx, |st, cx| st.set(cx, |d| f(d, v)))
}

/// A control callback that changes this view.
fn me<T: 'static>(
    cx: &Context<SettingsPanel>,
    f: impl Fn(&mut SettingsPanel, T, &mut Context<SettingsPanel>) + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let this = cx.entity().downgrade();
    move |v, _, cx| {
        this.update(cx, |p, cx| {
            f(p, v, cx);
            cx.notify();
        })
        .ok();
    }
}

impl Render for SettingsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let s = self.ctx.settings.read(cx).v.clone();
        let tt = &t().s;
        self.search.update(cx, |f, _| {
            f.set_placeholder(pick("Search a setting…", "Chercher un réglage…"))
        });
        let query = self.search.read(cx).text().trim().to_string();
        let searching = !query.is_empty();
        let items = if searching {
            self.results(&query, &th, cx)
        } else {
            match self.page {
                Page::Appearance => self.appearance(&s, &th, cx),
                Page::Dock => self.dock(&s, &th, cx),
                Page::Animations => self.animations(&s, &th, cx),
                Page::TopBar => self.top_bar(&s, &th, cx),
                Page::Mascot => self.mascot(&s, &th, cx),
                Page::Claude => vec![Item::new(Key::Claude, self.claude(&s, &th, cx))],
                Page::General => self.general(&s, &th, cx),
                Page::About => self.about(&th, cx),
            }
        };
        if self.show_found
            && let Some(key) = self.found
            && let Some(at) = items.iter().position(|i| i.keys.contains(&key))
        {
            self.show_found = false;
            self.scroll.scroll_to_item(at);
        }
        let title = if searching {
            pick("Search results", "Résultats de la recherche")
        } else {
            self.page.name()
        };
        let ctx = self.ctx.clone();
        div()
            .size_full()
            .flex()
            .text_color(th.fg)
            // Sidebar: `INSET` from the panel's edges, `INSET` inside; title
            // 22/700; items 34 px. Corners: see `kit.rs`.
            .child(
                div()
                    .w(px(220.0))
                    .h_full()
                    .flex_none()
                    .py(px(kit::INSET))
                    .pl(px(kit::INSET))
                    .child(
                        div()
                            .size_full()
                            .relative()
                            .p(px(kit::INSET))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(glint_ui::paint::continuous(
                                kit::CARD_R,
                                th.surface,
                                Some(th.surface_stroke),
                            ))
                            .child(div().mx(px(8.0)).child(
                                ui::strong(tt.title, 22.0, th.fg).font_weight(FontWeight::BOLD),
                            ))
                            .child(
                                div()
                                    .on_key_down(cx.listener(|p, e: &KeyDownEvent, _, cx| {
                                        match e.keystroke.key.as_str() {
                                            // The first one found.
                                            "enter" => {
                                                let query = p.search.read(cx).text().to_string();
                                                let first = catalog::search(&query, Page::name)
                                                    .into_iter()
                                                    .next();
                                                if let Some(key) = first
                                                    && !query.trim().is_empty()
                                                {
                                                    cx.stop_propagation();
                                                    p.go_to(key.page(), Some(key), cx);
                                                }
                                            }
                                            "escape" if !p.search.read(cx).text().is_empty() => {
                                                cx.stop_propagation();
                                                p.search.update(cx, |f, cx| f.set_text("", cx));
                                            }
                                            _ => {}
                                        }
                                    }))
                                    .child(
                                        Field::boxed(&self.search, &th, cx)
                                            .rounded(px(kit::INNER_R)),
                                    ),
                            )
                            .child(div().flex().flex_col().gap(px(2.0)).children(
                                PAGES.into_iter().map(|page| {
                                    ui::nav_item(
                                        ("settings-page", page as usize),
                                        ui::picture(page.icon(), 20.0).into_any_element(),
                                        page.name(),
                                        page == self.page && !searching,
                                        (34.0, 8.0, 9.0, kit::INNER_R, 13.0),
                                        &th,
                                    )
                                    .on_click(
                                        cx.listener(move |p, _, _, cx| p.go_to(page, None, cx)),
                                    )
                                }),
                            )),
                    ),
            )
            // Page: the title over the cards' content; the close button (28)
            // round the panel's own corner; cards `INSET` from the edges.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_none()
                            // 34, the panel's radius, less half the button.
                            .pt(px(20.0))
                            .pr(px(20.0))
                            .pb(px(8.0))
                            .pl(px(2.0 * kit::INSET))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(ui::strong(title, 17.0, th.fg).font_weight(FontWeight::BOLD))
                            .child(
                                ui::close_button("settings-close", 28.0, &th, move |_, cx| {
                                    ctx.close_menus(cx)
                                })
                                .role(gpui::Role::Button)
                                .aria_label(tt.close),
                            ),
                    )
                    // The cards are the scroll's own children, to be scrolled to.
                    .child(
                        div()
                            .id("settings-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .mb(px(kit::INSET))
                            .px(px(kit::INSET))
                            .children(items.into_iter().map(|i| div().flex_none().child(i.el))),
                    ),
            )
    }
}
