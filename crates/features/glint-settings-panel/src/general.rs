// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › General.

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use glint_desktop::autostart;
use glint_host::MenuKind;
use glint_i18n::{Language, fmt, system_is_french, t};
use glint_settings::DockSettings;
use glint_settings::transfer as config_file;
use glint_system::diagnostics;
use glint_system::stats;
use glint_ui::{self as ui, Btn, Theme};
use glint_update as updates;

use super::{SettingsPanel, Update, me, on};

impl SettingsPanel {
    pub(super) fn general(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Language: a popup button, its list under it once open.
        let lang_name = |l: Language| -> SharedString {
            if l == Language::System {
                fmt(
                    tt.language_system,
                    &[&if system_is_french() {
                        "Français"
                    } else {
                        "English"
                    }],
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
        out.push(
            ui::section(tt.language, Some(tt.language_hint.into()), th, rows).into_any_element(),
        );

        let host = self.ctx.host.clone();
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
                        Some(
                            if s.reserve_space {
                                tt.reserve_on
                            } else {
                                tt.reserve_off
                            }
                            .into(),
                        ),
                        th,
                        ui::toggle(
                            "reserve",
                            s.reserve_space,
                            th,
                            on(st, |d, v: bool| d.reserve_space = v),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.follow,
                        Some(tt.follow_hint.into()),
                        th,
                        ui::toggle(
                            "follow",
                            s.follow_screen,
                            th,
                            on(st, |d, v: bool| d.follow_screen = v),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        t().launcher,
                        Some(tt.hotkey_hint.into()),
                        th,
                        ui::button(
                            "open-launcher",
                            t().common.open,
                            Btn::Secondary,
                            th,
                            move |w, cx| {
                                host.open(MenuKind::Launcher, w, cx);
                            },
                        ),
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
                ui::button("config-export", tt.export_button, Btn::Secondary, th, {
                    let f = me(cx, |p, _: (), _| {
                        p.config_note = Some(match config_file::export() {
                            Ok(path) => fmt(t().s.saved_to, &[&path]),
                            Err(e) => e,
                        })
                    });
                    move |w, cx| f((), w, cx)
                }),
            )
            .into_any_element(),
            ui::row(
                tt.import,
                Some(tt.import_hint.into()),
                th,
                ui::button("config-import", tt.import_button, Btn::Secondary, th, {
                    let f = me(cx, |p, _: (), _| {
                        p.config_note = Some(match config_file::import() {
                            Ok(()) => t().s.imported.to_string(),
                            Err(e) => e,
                        })
                    });
                    move |w, cx| f((), w, cx)
                }),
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
        out.push(
            ui::section(tt.config, Some(tt.config_hint.into()), th, config).into_any_element(),
        );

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
                ui::button("update-install", tt.install, Btn::Primary, th, |_, _| {
                    updates::install()
                })
            }
            _ => {
                let this = cx.entity().downgrade();
                ui::button(
                    "update-check",
                    tt.check_now,
                    Btn::Secondary,
                    th,
                    move |_, cx| {
                        let this = this.clone();
                        this.update(cx, |p, cx| {
                            p.update = Update::Checking;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(900))
                                    .await;
                                this.update(cx, |p, cx| {
                                    p.update = Update::Done(updates::check());
                                    cx.notify();
                                })
                                .ok();
                            })
                            .detach();
                        })
                        .ok();
                    },
                )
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
                        measured
                            .as_ref()
                            .map(|m| fmt(tt.on_screen, &[&m.startup_ms]).into()),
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
                        Some(
                            diagnostics::last_crash()
                                .map_or(tt.logs_hint.into(), SharedString::from),
                        ),
                        th,
                        ui::button("logs", tt.open_folder, Btn::Secondary, th, |_, _| {
                            diagnostics::open_logs()
                        }),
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
                .child(ui::button("quit", t().quit, Btn::Danger, th, |_, cx| {
                    cx.quit()
                }))
                .into_any_element(),
        );
        out
    }
}
