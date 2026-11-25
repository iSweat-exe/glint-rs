// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › General.

use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use glint_desktop::autostart;
use glint_host::MenuKind;
use glint_i18n::{Language, fmt, system_is_french, t};
use glint_platform::dialog::{self, Files};
use glint_settings::DockSettings;
use glint_settings::transfer as config_file;
use glint_system::diagnostics;
use glint_system::stats;
use glint_ui::{self as ui, Btn, Theme};
use glint_update as updates;

use super::{SettingsPanel, me, on};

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
                    let f = me(cx, |p, _: (), cx| p.export(cx));
                    move |w, cx| f((), w, cx)
                }),
            )
            .into_any_element(),
            ui::row(
                tt.import,
                Some(tt.import_hint.into()),
                th,
                ui::button("config-import", tt.import_button, Btn::Secondary, th, {
                    let f = me(cx, |p, _: (), cx| p.import(cx));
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

        out.push(
            ui::section(
                tt.updates,
                None,
                th,
                vec![
                    ui::row(
                        format!("{} {}", fmt(tt.version, &[&updates::VERSION]), tt.preview),
                        Some(t().x.updates_soon.into()),
                        th,
                        div(),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        // Performance.
        let measure = if self.measuring {
            t().x.measuring
        } else {
            tt.measure
        };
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
                            .and_then(|m| m.startup_ms)
                            .map(|ms| fmt(tt.on_screen, &[&ms]).into()),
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
                        ui::button("perf-measure", measure, Btn::Secondary, th, {
                            let f = me(cx, |p, _: (), cx| p.measure(cx));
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
                                .map_or(tt.logs_hint.into(), |c| fmt(t().x.crashed, &[&c]).into()),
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

    fn files(title: &str) -> Files {
        Files {
            title: title.into(),
            kind: t().x.config_kind.into(),
            extension: "glint".into(),
        }
    }

    /// Asks where, and writes the configuration there.
    fn export(&mut self, cx: &mut Context<Self>) {
        let text = config_file::export(&self.ctx.settings.read(cx).v);
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move {
                    let Some(path) = dialog::save(Self::files(t().x.export_title), "Glint.glint")?
                    else {
                        return Ok(None);
                    };
                    std::fs::write(&path, text).map_err(|e| e.to_string())?;
                    Ok::<_, String>(Some(path.display().to_string()))
                })
                .await;
            let note = match saved {
                Ok(None) => return,
                Ok(Some(path)) => fmt(t().s.saved_to, &[&path]),
                Err(e) => e,
            };
            this.update(cx, |p, cx| {
                p.config_note = Some(note);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Asks which file, and takes its configuration (the one before is kept
    /// next to the settings).
    fn import(&mut self, cx: &mut Context<Self>) {
        let settings = self.ctx.settings.clone();
        let now = settings.read(cx).v.clone();
        // Settings closes when the dialog comes to the front: the change goes on.
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    let Some(path) = dialog::open(Self::files(t().x.import_title))? else {
                        return Ok(None);
                    };
                    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
                    if size > config_file::MAX_BYTES {
                        return Err("too large".to_string());
                    }
                    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                    let new = config_file::import(&text, &now)?;
                    glint_settings::storage::back_up(&now);
                    Ok(Some(new))
                })
                .await;
            let note = match read {
                Ok(None) => return,
                Ok(Some(new)) => {
                    settings.update(cx, |s, cx| s.set(cx, |v| *v = new));
                    t().s.imported.to_string()
                }
                Err(e) => e,
            };
            this.update(cx, |p, cx| {
                p.config_note = Some(note);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Measures Glint's footprint, for a second.
    fn measure(&mut self, cx: &mut Context<Self>) {
        if self.measuring {
            return;
        }
        self.measuring = true;
        cx.spawn(async move |this, cx| {
            let stats = cx
                .background_executor()
                .spawn(async { stats::measure() })
                .await;
            this.update(cx, |p, cx| {
                p.measuring = false;
                p.stats = Some(stats);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
