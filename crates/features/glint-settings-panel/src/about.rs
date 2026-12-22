// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › About: the version and its updates, what each version brought,
//! Glint's footprint and its logs.

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use glint_i18n::{fmt, t};
use glint_system::diagnostics;
use glint_system::stats;
use glint_ui::{self as ui, Btn, Theme};
use glint_update::{self as updates, Block};

use super::{SettingsPanel, me};
use crate::catalog::Key;
use crate::kit::Item;

impl SettingsPanel {
    pub(super) fn about(&mut self, th: &Theme, cx: &mut Context<Self>) -> Vec<Item> {
        let tt = &t().s;
        let mut out = Vec::new();

        out.push(Item::new(
            Key::Updates,
            ui::section(
                tt.updates,
                Some(Key::Updates.hint().into()),
                th,
                vec![self.updates_row(th)],
            ),
        ));

        out.push(Item::new(
            Key::WhatsNew,
            ui::section(
                t().whats_new.eyebrow,
                Some(Key::WhatsNew.hint().into()),
                th,
                self.notes(th, cx),
            ),
        ));

        // Performance.
        let measure = if self.measuring {
            t().x.measuring
        } else {
            tt.measure
        };
        let measured = self.stats.clone();
        out.push(Item::new(
            Key::Performance,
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
            ),
        ));

        // Diagnostics.
        out.push(Item::new(
            Key::Diagnostics,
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
            ),
        ));
        out
    }

    /// Every version's notes, one open at a time.
    fn notes(&self, th: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        for (i, (version, blocks)) in updates::history().into_iter().enumerate() {
            let open = self.notes_open == Some(i);
            let toggle = me(cx, move |p, _: (), _| {
                p.notes_open = (p.notes_open != Some(i)).then_some(i);
            });
            rows.push(
                ui::list_row(("version", i), th)
                    .mx(px(6.0))
                    .min_h(px(32.0))
                    .justify_between()
                    .child(ui::strong(version, 13.0, th.fg))
                    .child(ui::icon(
                        if open { "\u{E70E}" } else { "\u{E70D}" },
                        10.0,
                        th.dim,
                    ))
                    .on_click(move |_, w, cx| toggle((), w, cx))
                    .into_any_element(),
            );
            if open {
                rows.push(
                    div()
                        .px(px(12.0))
                        .py(px(8.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .children(blocks.into_iter().map(|b| {
                            match b {
                                Block::Heading(s) => ui::strong(s, 12.5, th.fg),
                                Block::Item(s) => div()
                                    .flex()
                                    .gap(px(8.0))
                                    .child(ui::text("•", 12.0, th.dim))
                                    .child(ui::text(s, 12.0, th.fg).flex_1().min_w_0()),
                                Block::Paragraph(s) => ui::text(s, 12.0, th.fg),
                            }
                        }))
                        .into_any_element(),
                );
            }
        }
        rows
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
            .children(progress.map(|f| ui::progress("update", f, th.accent, th)))
            .children(notes.map(|n| ui::hint(n, th).mt(px(6.0))))
            .into_any_element()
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
