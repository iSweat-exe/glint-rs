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
use glint_i18n::{Language, fmt, t};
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
                fmt(tt.language_system, &[&glint_i18n::system().native_name()]).into()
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
        if let Some((summary, _)) = &self.pending_import {
            let apply = me(cx, |p, _: (), cx| {
                if let Some((_, new)) = p.pending_import.take() {
                    let now = p.ctx.settings.read(cx).v.clone();
                    glint_settings::storage::back_up(&now);
                    p.ctx.settings.update(cx, |s, cx| s.set(cx, |v| *v = new));
                    p.config_note = Some(t().s.imported.to_string());
                }
                cx.notify();
            });
            let cancel = me(cx, |p, _: (), cx| {
                p.pending_import = None;
                cx.notify();
            });
            config.push(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(ui::text(summary.clone(), 12.0, th.fg))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(ui::button(
                                "config-apply",
                                glint_i18n::pick("Apply", "Appliquer"),
                                Btn::Primary,
                                th,
                                move |w, cx| apply((), w, cx),
                            ))
                            .child(ui::button(
                                "config-cancel",
                                t().common.cancel,
                                Btn::Secondary,
                                th,
                                move |w, cx| cancel((), w, cx),
                            )),
                    )
                    .into_any_element(),
            );
        }
        if self.pending_import.is_none() && glint_settings::storage::backup().is_some() {
            let restore = me(cx, |p, _: (), cx| {
                if let Some(old) = glint_settings::storage::backup() {
                    let now = p.ctx.settings.read(cx).v.clone();
                    // The configuration left becomes the one that can be restored.
                    glint_settings::storage::back_up(&now);
                    p.ctx.settings.update(cx, |s, cx| s.set(cx, |v| *v = old));
                    p.config_note = Some(
                        glint_i18n::pick(
                            "The previous configuration is back.",
                            "La configuration précédente est de retour.",
                        )
                        .to_string(),
                    );
                }
                cx.notify();
            });
            config.push(
                ui::row(
                    glint_i18n::pick("Previous configuration", "Configuration précédente"),
                    Some(
                        glint_i18n::pick(
                            "Kept when you import a file or restore it.",
                            "Gardée quand vous importez un fichier ou la restaurez.",
                        )
                        .into(),
                    ),
                    th,
                    ui::button(
                        "config-restore",
                        glint_i18n::pick("Restore", "Restaurer"),
                        Btn::Secondary,
                        th,
                        move |w, cx| restore((), w, cx),
                    ),
                )
                .into_any_element(),
            );
        }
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

        out.push(ui::section(tt.updates, None, th, vec![self.updates_row(th)]).into_any_element());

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

    /// The version, what the last check found, and its button.
    fn updates_row(&self, th: &Theme) -> AnyElement {
        use updates::Status;
        let tt = &t().s;
        let status = updates::status();
        let line: SharedString = match &status {
            Status::Checking => tt.checking.into(),
            Status::Available(i) => fmt(tt.update_available, &[&i.version]).into(),
            Status::Downloading(None) => tt.downloading.into(),
            Status::Downloading(Some(f)) => fmt(
                tt.downloading_pct,
                &[&glint_i18n::percent((f * 100.0).round())],
            )
            .into(),
            Status::Installing => tt.installing.into(),
            Status::UpToDate => tt.up_to_date.into(),
            Status::Error(_) => tt.update_failed.into(),
            Status::Idle => tt.updates_auto.into(),
        };
        let button = match &status {
            Status::Available(_) => {
                ui::button("update-install", tt.install, Btn::Primary, th, |_, _| {
                    updates::install(|| {
                        // Windows of other apps get their animations back first.
                        glint_genie::shutdown();
                        glint_desktop::shell::restore();
                    })
                })
            }
            s => ui::button(
                "update-check",
                if s.busy() {
                    tt.checking_short
                } else {
                    tt.check_now
                },
                Btn::Secondary,
                th,
                |_, _| updates::check(true),
            )
            .opacity(if s.busy() { 0.5 } else { 1.0 }),
        };
        let notes = match &status {
            Status::Available(i) => i.notes.clone(),
            _ => None,
        };
        let colour = match &status {
            Status::Error(_) => th.red,
            Status::Available(_) => th.accent,
            _ => th.dim,
        };
        let progress = match status {
            Status::Downloading(f) => Some(f.unwrap_or(0.3)),
            Status::Installing => Some(1.0),
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .min_h(px(44.0))
                    .py(px(6.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(ui::text(fmt(tt.version, &[&updates::VERSION]), 13.0, th.fg))
                            .child(ui::text(line, 12.0, colour).mt(px(2.0))),
                    )
                    .child(button),
            )
            .children(progress.map(|f| ui::progress(f, th.accent, th)))
            .children(notes.map(|n| ui::hint(n, th).mt(px(6.0))))
            .into_any_element()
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
                    Ok(Some(config_file::import(&text, &now)?))
                })
                .await;
            // Nothing changes before the user says yes.
            this.update(cx, |p, cx| {
                match read {
                    Ok(None) => return,
                    Ok(Some(new)) => {
                        let widgets = new
                            .slots
                            .iter()
                            .flatten()
                            .filter(|s| !s.starts_with("apps") && *s != glint_settings::SEPARATOR)
                            .count();
                        let apps = new.pins.as_ref().map_or(0, Vec::len);
                        let summary = fmt(
                            glint_i18n::pick(
                                "This file holds {} widgets and {} apps. It replaces the dock you have now.",
                                "Ce fichier contient {} widgets et {} apps. Il remplace le dock actuel.",
                            ),
                            &[&widgets, &apps],
                        );
                        p.pending_import = Some((summary, new));
                        p.config_note = None;
                    }
                    Err(e) => p.config_note = Some(e),
                }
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
