// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings: a sidebar with a page
//! for each subject, each a column of sections. Every
//! control writes `DockSettings` (saved to disk); what the dock applies
//! itself (glass, language, frame rate) takes effect at once, the rest goes
//! to the services (glint-dock's `apply_settings`).

#![forbid(unsafe_code)]

mod about;
mod animations;
mod appearance;
mod claude;
mod dock;
mod general;
mod mascot;
mod previews;
mod top_bar;

use gpui::{
    App, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px,
};

use glint_desktop::autostart;
use glint_host::{Ctx, Settings};
use glint_i18n::t;
use glint_settings::{DockSettings, Preset};
use glint_system::stats;
use glint_ui::{self as ui};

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

pub fn open_on_about() {
    ON_ABOUT.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub struct SettingsPanel {
    ctx: Ctx,
    page: Page,
    language_open: bool,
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
    /// The version whose notes show (About).
    notes_open: Option<usize>,
}

impl SettingsPanel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        // GLINT_DOCK_OPEN=settings/dock, settings/about... opens on that page.
        let page = match std::env::var("GLINT_DOCK_OPEN").ok().as_deref() {
            Some("settings/dock") => Page::Dock,
            Some("settings/animations") => Page::Animations,
            Some("settings/top-bar") => Page::TopBar,
            Some("settings/mascot") => Page::Mascot,
            Some("settings/claude") => Page::Claude,
            Some("settings/general") => Page::General,
            Some("settings/about") => Page::About,
            _ if ON_ABOUT.swap(false, std::sync::atomic::Ordering::Relaxed) => Page::About,
            _ => Page::Appearance,
        };
        // Opening Settings looks for an update once, if none was asked for yet.
        if glint_update::status() == glint_update::Status::Idle {
            glint_update::check(false);
        }
        Self {
            ctx,
            page,
            language_open: false,
            consent_open: false,
            startup: autostart::get(),
            undo: None,
            stats: None,
            measuring: false,
            config_note: None,
            pending_import: None,
            scroll: ScrollHandle::new(),
            notes_open: Some(0),
        }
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
        let pages = [
            (Page::Appearance, "settings-appearance", tt.appearance),
            (Page::Dock, "settings-dock", tt.dock),
            (Page::Animations, "settings-animations", tt.animations),
            (Page::TopBar, "settings-topbar", tt.top_bar),
            (Page::Mascot, "settings-mascot", tt.mascot),
            (Page::Claude, "settings-claude", "Claude"),
            (Page::General, "settings-general", tt.general),
            (Page::About, "settings-about", tt.about),
        ];
        let title = pages.iter().find(|p| p.0 == self.page).map_or("", |p| p.2);
        let content = match self.page {
            Page::Appearance => self.appearance(&s, &th, cx),
            Page::Dock => self.dock(&s, &th, cx),
            Page::Animations => self.animations(&s, &th, cx),
            Page::TopBar => self.top_bar(&s, &th, cx),
            Page::Mascot => self.mascot(&s, &th, cx),
            Page::Claude => vec![self.claude(&s, &th, cx)],
            Page::General => self.general(&s, &th, cx),
            Page::About => self.about(&th, cx),
        };
        let ctx = self.ctx.clone();
        div()
            .size_full()
            .flex()
            .text_color(th.fg)
            // Sidebar (`.sidebar`): 8 px from the panel's edges, a surface
            // of radius 18, 14/8 px of padding; title 22/700; items 34 px.
            .child(
                div()
                    .w(px(196.0))
                    .h_full()
                    .flex_none()
                    .py(px(8.0))
                    .pl(px(8.0))
                    .child(
                        div()
                            .size_full()
                            .relative()
                            .py(px(14.0))
                            .px(px(8.0))
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .child(glint_ui::paint::continuous(
                                18.0,
                                th.surface,
                                Some(th.surface_stroke),
                            ))
                            .child(div().mx(px(8.0)).child(
                                ui::strong(tt.title, 22.0, th.fg).font_weight(FontWeight::BOLD),
                            ))
                            .child(div().flex().flex_col().gap(px(2.0)).children(
                                pages.into_iter().map(|(page, icon, label)| {
                                    ui::nav_item(
                                        ("settings-page", page as usize),
                                        ui::picture(icon, 20.0).into_any_element(),
                                        label,
                                        page == self.page,
                                        (34.0, 8.0, 9.0, 10.0, 13.0),
                                        &th,
                                    )
                                    .on_click(cx.listener(
                                        move |p, _, _, cx| {
                                            p.page = page;
                                            p.language_open = false;
                                            p.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
                                            cx.notify();
                                        },
                                    ))
                                }),
                            )),
                    ),
            )
            // Page: header (16 16 6 22, title 17/700), scroll (6 22 20, gap 18).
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
                            .pt(px(16.0))
                            .pr(px(16.0))
                            .pb(px(6.0))
                            .pl(px(22.0))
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
                    .child(
                        div()
                            .id("settings-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div()
                                    .pt(px(6.0))
                                    .px(px(22.0))
                                    .pb(px(20.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(18.0))
                                    .children(content),
                            ),
                    ),
            )
    }
}
