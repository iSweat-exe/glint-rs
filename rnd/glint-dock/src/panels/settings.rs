//! Settings, as the Tauri app's SettingsPanel.tsx: a sidebar with three
//! pages (Appearance, Dock, General), each a column of sections. Every
//! control writes `DockSettings` (saved to disk); what the dock applies
//! itself (glass, language, frame rate) takes effect at once, the rest goes
//! to the backend's mocks (`dock.rs` `apply_settings`).

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div, hsla,
    linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px, rgb,
};

use super::Ctx;
use crate::backend::settings::{
    Accent, BarSize, CLAUDE_CONSENT_VERSION, DockSettings, DockStyle, Glass, GlassFps, Language,
    Position, Preset, Settings, TINTED,
};
use crate::backend::{ai_usage, autostart, config_file, diagnostics, stats, updates};
use crate::menus::Kind;
use crate::strings::{fmt, system_is_french, t};
use crate::ui::{self, Btn, Range, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Appearance,
    Dock,
    General,
}

enum Update {
    Idle,
    Checking,
    Done(updates::Check),
}

pub struct SettingsPanel {
    ctx: Ctx,
    page: Page,
    language_open: bool,
    consent_open: bool,
    startup: bool,
    /// The layout before the last one applied (Undo), once one was applied here.
    undo: Option<Option<Preset>>,
    update: Update,
    stats: Option<stats::Stats>,
    config_note: Option<String>,
    scroll: ScrollHandle,
}

impl SettingsPanel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        // GLINT_DOCK_OPEN=settings/dock or settings/general opens on that page.
        let page = match std::env::var("GLINT_DOCK_OPEN").ok().as_deref() {
            Some("settings/dock") => Page::Dock,
            Some("settings/general") => Page::General,
            _ => Page::Appearance,
        };
        Self {
            ctx,
            page,
            language_open: false,
            consent_open: false,
            startup: autostart::get(),
            undo: None,
            update: Update::Idle,
            stats: None,
            config_note: None,
            scroll: ScrollHandle::new(),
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
            (Page::General, "settings-general", tt.general),
        ];
        let title = pages.iter().find(|p| p.0 == self.page).map_or("", |p| p.2);
        let content = match self.page {
            Page::Appearance => self.appearance(&s, &th, cx),
            Page::Dock => self.dock(&s, &th, cx),
            Page::General => self.general(&s, &th, cx),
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
                            .child(crate::paint::continuous(18.0, th.surface, Some(th.surface_stroke)))
                            .child(
                                div()
                                    .mx(px(8.0))
                                    .child(ui::strong(tt.title, 22.0, th.fg).font_weight(FontWeight::BOLD)),
                            )
                            .child(div().flex().flex_col().gap(px(2.0)).children(pages.into_iter().map(
                                |(page, icon, label)| {
                                    ui::nav_item(
                                        ("settings-page", page as usize),
                                        ui::picture(icon, 20.0).into_any_element(),
                                        label,
                                        page == self.page,
                                        (34.0, 8.0, 9.0, 10.0, 13.0),
                                        &th,
                                    )
                                    .on_click(cx.listener(move |p, _, _, cx| {
                                        p.page = page;
                                        p.language_open = false;
                                        p.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
                                        cx.notify();
                                    }))
                                },
                            ))),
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
                                ui::close_button("settings-close", 28.0, &th, move |_, cx| ctx.close_menus(cx))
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

impl SettingsPanel {
    // -------------------------------------------------------- Appearance

    fn appearance(&mut self, s: &DockSettings, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Theme: three cards with a preview.
        let styles = [
            (DockStyle::White, tt.white),
            (DockStyle::Black, tt.dark),
            (DockStyle::Clear, tt.clear),
        ];
        out.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(ui::strong(tt.theme, 13.0, th.fg))
                .child(div().flex().gap(px(10.0)).children(styles.into_iter().map(|(style, label)| {
                    let set = on(st, move |d, _: ()| d.dock_style = style);
                    let selected = s.dock_style == style;
                    div()
                        .id(("theme", style as usize))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(8.0))
                        .cursor_pointer()
                        .child(
                            div()
                                .relative()
                                .child(style_preview(style))
                                .when(selected, |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .top(px(-4.0))
                                            .left(px(-4.0))
                                            .right(px(-4.0))
                                            .bottom(px(-4.0))
                                            .rounded(px(15.0))
                                            .border(px(2.5))
                                            .border_color(th.accent),
                                    )
                                }),
                        )
                        .child(
                            ui::text(label, 12.0, if selected { th.fg } else { th.dim }).font_weight(
                                if selected { FontWeight::BOLD } else { FontWeight::MEDIUM },
                            ),
                        )
                        .on_click(move |_, w, cx| set((), w, cx))
                })))
                .child(div().px(px(4.0)).child(ui::hint(
                    if s.dock_style == DockStyle::Clear {
                        tt.theme_hint_clear
                    } else {
                        tt.theme_hint
                    },
                    th,
                )))
                .into_any_element(),
        );

        if s.dock_style == DockStyle::Clear {
            let g = s.glass;
            let look = if g.tint == 0.0 {
                Some(0)
            } else if g.tint == TINTED {
                Some(1)
            } else {
                None
            };
            let def = Glass::default();
            let slider = |id: &'static str, value: f32, range: Range, set: fn(&mut Glass, f32)| {
                ui::slider(
                    id,
                    value,
                    range,
                    true,
                    th,
                    on(st, move |d, v: f32| set(&mut d.glass, v)),
                )
            };
            out.push(
                ui::section(
                    tt.glass,
                    Some(tt.glass_hint.into()),
                    th,
                    vec![
                        ui::row(
                            tt.look,
                            None,
                            th,
                            ui::segmented(
                                "glass-look",
                                vec![tt.look_clear.into(), tt.tinted.into()],
                                look,
                                th,
                                on(st, |d, i: usize| d.glass.tint = if i == 0 { 0.0 } else { TINTED }),
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.tint,
                            format!("{:.0} %", g.tint * 100.0),
                            Some(tt.tint_hint.into()),
                            th,
                            slider("glass-tint", g.tint, range(0.0, 1.0, 0.05, def.tint), |g, v| g.tint = v),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.refraction,
                            format!("{:.2}", g.refraction),
                            Some(tt.refraction_hint.into()),
                            th,
                            slider(
                                "glass-refraction",
                                g.refraction,
                                range(0.0, 2.0, 0.05, def.refraction),
                                |g, v| g.refraction = v,
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.frost,
                            format!("{:.1} px", g.frost),
                            Some(tt.frost_hint.into()),
                            th,
                            slider("glass-frost", g.frost, range(0.0, 8.0, 0.5, def.frost), |g, v| g.frost = v),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.fringe,
                            format!("{:.2}", g.fringe),
                            Some(tt.fringe_hint.into()),
                            th,
                            slider("glass-fringe", g.fringe, range(0.0, 0.2, 0.01, def.fringe), |g, v| {
                                g.fringe = v
                            }),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.rim,
                            format!("{:.0} %", g.rim * 100.0),
                            Some(tt.rim_hint.into()),
                            th,
                            slider("glass-rim", g.rim, range(0.0, 1.0, 0.05, def.rim), |g, v| g.rim = v),
                        )
                        .into_any_element(),
                        div()
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .justify_end()
                            .child(ui::button(
                                "glass-reset",
                                t().common.reset,
                                Btn::Secondary,
                                th,
                                {
                                    let set = on(st, |d, _: ()| d.glass = Glass::default());
                                    move |w, cx| set((), w, cx)
                                },
                            ))
                            .into_any_element(),
                    ],
                )
                .into_any_element(),
            );

            let fps: Vec<SharedString> = GlassFps::ALL
                .iter()
                .map(|f| match f {
                    GlassFps::Auto => tt.auto.into(),
                    GlassFps::Display => tt.display.into(),
                    f => fmt(tt.fps, &[&f.cap()]).into(),
                })
                .collect();
            out.push(
                ui::section(
                    tt.refresh,
                    Some(tt.refresh_hint.into()),
                    th,
                    vec![
                        ui::row(
                            tt.frame_rate,
                            None,
                            th,
                            ui::segmented(
                                "glass-fps",
                                fps,
                                GlassFps::ALL.iter().position(|f| *f == s.glass_fps),
                                th,
                                on(st, |d, i: usize| d.glass_fps = GlassFps::ALL[i]),
                            ),
                        )
                        .into_any_element(),
                    ],
                )
                .into_any_element(),
            );
        }

        out.push(
            ui::section(
                tt.color,
                Some(tt.color_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.accent_wallpaper,
                        Some(
                            if s.accent_from_wallpaper {
                                tt.accent_wallpaper_on
                            } else {
                                tt.accent_wallpaper_off
                            }
                            .into(),
                        ),
                        th,
                        ui::toggle(
                            "accent-wallpaper",
                            s.accent_from_wallpaper,
                            th,
                            on(st, |d, v: bool| d.accent_from_wallpaper = v),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.accent_color,
                        None,
                        th,
                        div().flex().gap(px(8.0)).children(Accent::ALL.into_iter().map(|a| {
                            let set = on(st, move |d, _: ()| {
                                d.accent = a;
                                d.accent_from_wallpaper = false;
                            });
                            ui::swatch(
                                ("accent", a as usize),
                                rgb(a.rgb()).into(),
                                !s.accent_from_wallpaper && s.accent == a,
                                th,
                                move |w, cx| set((), w, cx),
                            )
                            .role(gpui::Role::RadioButton)
                            .aria_label(tt.accents[a as usize])
                        })),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );
        let _ = cx;
        out
    }

    // -------------------------------------------------------- Dock

    fn dock(&mut self, s: &DockSettings, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Default layouts: two columns of cards, and Undo once one was applied.
        let cards: Vec<AnyElement> = Preset::ALL
            .into_iter()
            .map(|p| {
                let (name, description) = tt.preset_items[p as usize];
                let pick = {
                    let st = st.clone();
                    let this = cx.entity().downgrade();
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        let before = st.read(cx).v.preset;
                        st.update(cx, |s, cx| s.set(cx, |d| d.preset = Some(p)));
                        this.update(cx, |me, cx| {
                            me.undo = Some(before);
                            cx.notify();
                        })
                        .ok();
                        crate::backend::mock(format_args!("apply the {p:?} layout (widgets not ported)"));
                    }
                };
                div()
                    .id(("preset", p as usize))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .cursor_pointer()
                    .child(preset_preview(p, th))
                    .child(div().h(px(2.0)))
                    .child(
                        ui::text(name, 13.0, if s.preset == Some(p) { th.accent } else { th.fg })
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui::text(description, 11.0, th.dim).line_height(gpui::relative(1.3)))
                    .on_click(pick)
                    .into_any_element()
            })
            .collect();
        out.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(ui::strong(tt.presets, 13.0, th.fg))
                        .when_some(self.undo, |d, before| {
                            let undo = {
                                let st = st.clone();
                                let this = cx.entity().downgrade();
                                move |_: &mut Window, cx: &mut App| {
                                    st.update(cx, |s, cx| s.set(cx, |d| d.preset = before));
                                    this.update(cx, |me, cx| {
                                        me.undo = None;
                                        cx.notify();
                                    })
                                    .ok();
                                }
                            };
                            d.child(ui::button("preset-undo", t().common.undo, Btn::Secondary, th, undo))
                        }),
                )
                .child(div().grid().grid_cols(3).gap_x(px(10.0)).gap_y(px(12.0)).pt(px(4.0)).children(cards))
                .child(div().px(px(4.0)).child(ui::hint(tt.presets_hint, th)))
                .into_any_element(),
        );

        let sizes = [BarSize::Small, BarSize::Normal, BarSize::Full];
        let positions = [Position::Bottom, Position::Top];
        out.push(
            ui::section(
                tt.size_position,
                None,
                th,
                vec![
                    ui::row(
                        tt.bar_size,
                        None,
                        th,
                        ui::segmented(
                            "bar-size",
                            vec![tt.small.into(), tt.normal.into(), tt.full.into()],
                            sizes.iter().position(|b| *b == s.bar_size),
                            th,
                            on(st, move |d, i: usize| d.bar_size = sizes[i]),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.position,
                        None,
                        th,
                        ui::segmented(
                            "position",
                            vec![tt.bottom.into(), tt.top.into()],
                            positions.iter().position(|p| *p == s.position),
                            th,
                            on(st, move |d, i: usize| d.position = positions[i]),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        let m = s.magnification;
        out.push(
            ui::section(
                tt.magnification,
                Some(tt.magnification_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.magnification,
                        None,
                        th,
                        ui::toggle(
                            "magnify",
                            m.enabled,
                            th,
                            on(st, |d, v: bool| d.magnification.enabled = v),
                        ),
                    )
                    .into_any_element(),
                    ui::slider_row(
                        tt.size,
                        format!("{:.2}×", m.size),
                        None,
                        th,
                        ui::slider(
                            "magnify-size",
                            m.size,
                            range(1.2, 2.0, 0.05, 1.6),
                            m.enabled,
                            th,
                            on(st, |d, v: f32| d.magnification.size = v),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        out.push(
            ui::section(
                tt.editing,
                None,
                th,
                vec![
                    ui::row(
                        tt.wiggle,
                        Some(tt.wiggle_hint.into()),
                        th,
                        ui::toggle("wiggle", s.wiggle, th, on(st, |d, v: bool| d.wiggle = v)),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );
        out
    }

    // -------------------------------------------------------- General

    fn general(&mut self, s: &DockSettings, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Language: a popup button, its list under it once open.
        let lang_name = |l: Language| -> SharedString {
            if l == Language::System {
                fmt(
                    tt.language_system,
                    &[&if system_is_french() { "Français" } else { "English" }],
                )
                .into()
            } else {
                l.native_name().into()
            }
        };
        let mut rows = vec![
            ui::row(
                tt.language,
                None,
                th,
                div()
                    .id("language")
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(8.0))
                    .bg(th.strong)
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .child(ui::text(lang_name(s.language), 12.5, th.fg))
                    .child(ui::icon("\u{E70D}", 10.0, th.dim))
                    .on_click(cx.listener(|p, _, _, cx| {
                        p.language_open = !p.language_open;
                        cx.notify();
                    })),
            )
            .into_any_element(),
        ];
        if self.language_open {
            for l in Language::ALL {
                let pick = {
                    let set = on(st, move |d, _: ()| d.language = l);
                    let close = me(cx, |p, _: (), _| p.language_open = false);
                    move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
                        set((), w, cx);
                        close((), w, cx);
                    }
                };
                rows.push(
                    ui::list_row(("language-item", l as usize), th)
                        .mx(px(6.0))
                        .min_h(px(32.0))
                        .child(div().w(px(16.0)).when(s.language == l, |d| {
                            d.child(ui::icon("\u{E73E}", 12.0, th.accent))
                        }))
                        .child(ui::text(lang_name(l), 13.0, th.fg))
                        .on_click(pick)
                        .into_any_element(),
                );
            }
        }
        out.push(ui::section(tt.language, Some(tt.language_hint.into()), th, rows).into_any_element());

        let dock = self.ctx.dock.clone();
        out.push(
            ui::section(
                tt.behavior,
                None,
                th,
                vec![
                    ui::row(
                        tt.startup,
                        Some(tt.startup_hint.into()),
                        th,
                        ui::toggle(
                            "startup",
                            self.startup,
                            th,
                            me(cx, |p, v: bool, _| p.startup = autostart::set(v)),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.replace_taskbar,
                        Some(tt.replace_taskbar_hint.into()),
                        th,
                        ui::toggle(
                            "taskbar",
                            s.hide_native_taskbar,
                            th,
                            on(st, |d, v: bool| d.hide_native_taskbar = v),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.reserve,
                        Some(if s.reserve_space { tt.reserve_on } else { tt.reserve_off }.into()),
                        th,
                        ui::toggle("reserve", s.reserve_space, th, on(st, |d, v: bool| d.reserve_space = v)),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.follow,
                        Some(tt.follow_hint.into()),
                        th,
                        ui::toggle("follow", s.follow_screen, th, on(st, |d, v: bool| d.follow_screen = v)),
                    )
                    .into_any_element(),
                    ui::row(
                        t().launcher,
                        Some(tt.hotkey_hint.into()),
                        th,
                        ui::button("open-launcher", t().common.open, Btn::Secondary, th, move |w, cx| {
                            dock.update(cx, |d, cx| d.open(Kind::Launcher, w, cx)).ok();
                        }),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        out.push(self.claude(s, th, cx));

        // Configuration.
        let mut config = vec![
            ui::row(
                tt.export,
                Some(tt.export_hint.into()),
                th,
                ui::button(
                    "config-export",
                    tt.export_button,
                    Btn::Secondary,
                    th,
                    {
                        let f = me(cx, |p, _: (), _| {
                            p.config_note = Some(match config_file::export() {
                                Ok(path) => fmt(t().s.saved_to, &[&path]),
                                Err(e) => e,
                            })
                        });
                        move |w, cx| f((), w, cx)
                    },
                ),
            )
            .into_any_element(),
            ui::row(
                tt.import,
                Some(tt.import_hint.into()),
                th,
                ui::button(
                    "config-import",
                    tt.import_button,
                    Btn::Secondary,
                    th,
                    {
                        let f = me(cx, |p, _: (), _| {
                            p.config_note = Some(match config_file::import() {
                                Ok(()) => t().s.imported.to_string(),
                                Err(e) => e,
                            })
                        });
                        move |w, cx| f((), w, cx)
                    },
                ),
            )
            .into_any_element(),
        ];
        if let Some(note) = &self.config_note {
            config.push(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .child(ui::text(note.clone(), 12.0, th.accent))
                    .into_any_element(),
            );
        }
        out.push(ui::section(tt.config, Some(tt.config_hint.into()), th, config).into_any_element());

        // Updates.
        let status: SharedString = match &self.update {
            Update::Idle => tt.updates_auto.into(),
            Update::Checking => tt.checking.into(),
            Update::Done(updates::Check::UpToDate) => tt.up_to_date.into(),
            Update::Done(updates::Check::Available(v)) => fmt(tt.update_available, &[v]).into(),
            Update::Done(updates::Check::Failed) => "—".into(),
        };
        let action = match &self.update {
            Update::Done(updates::Check::Available(_)) => {
                ui::button("update-install", tt.install, Btn::Primary, th, |_, _| updates::install())
            }
            _ => {
                let this = cx.entity().downgrade();
                ui::button("update-check", tt.check_now, Btn::Secondary, th, move |_, cx| {
                    let this = this.clone();
                    this.update(cx, |p, cx| {
                        p.update = Update::Checking;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(Duration::from_millis(900)).await;
                            this.update(cx, |p, cx| {
                                p.update = Update::Done(updates::check());
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    })
                    .ok();
                })
            }
        };
        out.push(
            ui::section(
                tt.updates,
                None,
                th,
                vec![
                    ui::row(
                        format!("{} {}", fmt(tt.version, &[&updates::VERSION]), tt.preview),
                        Some(status),
                        th,
                        action,
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        // Performance.
        let measured = self.stats.clone();
        out.push(
            ui::section(
                tt.perf,
                Some(tt.perf_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.startup_time,
                        measured.as_ref().map(|m| fmt(tt.on_screen, &[&m.startup_ms]).into()),
                        th,
                        div(),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.perf,
                        measured.as_ref().map(|m| {
                            fmt(
                                tt.perf_line,
                                &[
                                    &format!("{:.0} MB", m.memory_mb),
                                    &format!("{:.1} %", m.cpu * 100.0),
                                    &m.processes,
                                ],
                            )
                            .into()
                        }),
                        th,
                        ui::button("perf-measure", tt.measure, Btn::Secondary, th, {
                            let f = me(cx, |p, _: (), _| p.stats = Some(stats::measure()));
                            move |w, cx| f((), w, cx)
                        }),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        // Diagnostics.
        out.push(
            ui::section(
                tt.diag,
                Some(tt.diag_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.logs,
                        Some(diagnostics::last_crash().map_or(tt.logs_hint.into(), SharedString::from)),
                        th,
                        ui::button("logs", tt.open_folder, Btn::Secondary, th, |_, _| diagnostics::open_logs()),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        out.push(
            div()
                .flex()
                .justify_center()
                .pt(px(4.0))
                .child(ui::button("quit", t().quit, Btn::Danger, th, |_, cx| cx.quit()))
                .into_any_element(),
        );
        out
    }

    /// Settings › General › Claude: the account, connecting (with consent).
    fn claude(&mut self, s: &DockSettings, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let account = ai_usage::account();
        let (status, control): (SharedString, AnyElement) = match account {
            ai_usage::Account::SignedIn { plan } if s.claude_live => {
                let u = ai_usage::claude();
                (
                    fmt(
                        tt.claude_usage,
                        &[
                            &plan,
                            &format!("{:.0} %", u.five_hour * 100.0),
                            &format!("{:.0} %", u.weekly * 100.0),
                        ],
                    )
                    .into(),
                    ui::button(
                        "claude-disconnect",
                        tt.claude_disconnect,
                        Btn::Secondary,
                        th,
                        {
                            let set = on(st, |d, _: ()| d.claude_live = false);
                            move |w, cx| {
                                ai_usage::set_live(false);
                                set((), w, cx)
                            }
                        },
                    )
                    .into_any_element(),
                )
            }
            ai_usage::Account::SignedIn { .. } => (
                tt.claude_connect_to_show.into(),
                ui::button("claude-connect", tt.claude_connect, Btn::Secondary, th, {
                    let f = me(cx, |p, _: (), _| p.consent_open = true);
                    move |w, cx| f((), w, cx)
                })
                .into_any_element(),
            ),
            _ => (
                format!("{} · {}", tt.claude_not_signed, tt.claude_sign_in_once).into(),
                ui::button("claude-sign-in", tt.claude_sign_in, Btn::Secondary, th, |_, _| {
                    ai_usage::sign_in()
                })
                .into_any_element(),
            ),
        };
        let mut rows = vec![ui::row("Claude Code", Some(status), th, control).into_any_element()];
        if self.consent_open {
            let allow = {
                let set = on(st, |d, _: ()| {
                    d.claude_consent = CLAUDE_CONSENT_VERSION;
                    d.claude_live = true;
                });
                let close = me(cx, |p, _: (), _| p.consent_open = false);
                move |w: &mut Window, cx: &mut App| {
                    ai_usage::set_live(true);
                    set((), w, cx);
                    close((), w, cx);
                }
            };
            let cancel = me(cx, |p, _: (), _| p.consent_open = false);
            rows.push(
                div()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(ui::strong(tt.consent_title, 13.0, th.fg))
                    .child(ui::hint(tt.consent_token, th))
                    .child(ui::hint(tt.consent_send, th))
                    .child(ui::hint(tt.consent_never, th))
                    .child(
                        div()
                            .pt(px(6.0))
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(ui::button("consent-cancel", t().common.cancel, Btn::Secondary, th, move |w, cx| {
                                cancel((), w, cx)
                            }))
                            .child(ui::button("consent-allow", tt.allow, Btn::Primary, th, allow)),
                    )
                    .into_any_element(),
            );
        }
        ui::section(tt.claude, Some(tt.claude_hint.into()), th, rows).into_any_element()
    }
}

fn range(min: f32, max: f32, step: f32, default: f32) -> Range {
    Range {
        min,
        max,
        step,
        default,
    }
}

/// The small picture on a theme card (`.thumb`): 86 px wide (a 5-column
/// grid of the page), aspect 1.45, radius 12, three 15 px dots.
fn style_preview(style: DockStyle) -> impl IntoElement {
    let (bg, dot) = match style {
        DockStyle::White => (
            linear_gradient(180.0, linear_color_stop(rgb(0xffffff), 0.0), linear_color_stop(rgb(0xf0f0f3), 1.0)),
            hsla(0.0, 0.0, 0.0, 0.08),
        ),
        DockStyle::Black => (
            linear_gradient(180.0, linear_color_stop(rgb(0x2b2b2e), 0.0), linear_color_stop(rgb(0x141416), 1.0)),
            hsla(0.0, 0.0, 1.0, 0.16),
        ),
        DockStyle::Clear => (
            linear_gradient(160.0, linear_color_stop(rgb(0x4f8fbf), 0.0), linear_color_stop(rgb(0x2c5a8a), 1.0)),
            hsla(0.0, 0.0, 1.0, 0.30),
        ),
    };
    div()
        .w(px(86.0))
        .h(px(86.0 / 1.45))
        .rounded(px(12.0))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .children((0..3).map(move |_| div().size(px(15.0)).rounded(px(4.5)).bg(dot)))
}

/// A layout's picture (`.presetArt`): a small dock on a card. `W` a
/// widget, `a` an app, `|` a separator.
fn preset_preview(p: Preset, th: &Theme) -> impl IntoElement {
    let blocks = match p {
        Preset::Classic => "aaaa",
        Preset::Essentials => "Waaa|WW",
        Preset::Focus => "WWaaa|W",
        Preset::Developer => "Waa|WWW",
        Preset::Music => "Waaa|WW",
        Preset::Monitor => "aa|WWWWW",
    };
    let (accent, grey, line) = (th.accent.opacity(0.7), th.strong, th.line);
    div()
        .w_full()
        .h(px(58.0))
        .px(px(10.0))
        .rounded(px(12.0))
        .bg(th.fill)
        .border(px(0.5))
        .border_color(th.surface_stroke)
        .flex()
        .items_center()
        .child(
            div()
                .w_full()
                .h(px(22.0))
                .py(px(3.0))
                .px(px(4.0))
                .rounded(px(7.0))
                .bg(th.surface)
                .flex()
                .items_center()
                .justify_center()
                .gap(px(2.0))
                .children(blocks.chars().map(move |c| match c {
                    'W' => div().flex_1().max_w(px(34.0)).h_full().rounded(px(3.5)).bg(accent),
                    'a' => div().size(px(11.0)).flex_none().rounded(px(3.0)).bg(grey),
                    _ => div().w(px(1.0)).h(gpui::relative(0.7)).bg(line),
                })),
        )
}
