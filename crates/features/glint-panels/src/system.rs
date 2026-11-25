// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! System panel (SystemPanel.tsx): CPU, memory, GPU, battery, network,
//! storage, and the processes using the most.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::frame;
use glint_host::{Ctx, PanelKind};
use glint_i18n::duration;
use glint_i18n::{fmt, t};
use glint_system::hardware as system;
use glint_ui::{self as ui, Theme};

pub struct Panel {
    ctx: Ctx,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

fn meter(label: &str, value: String, detail: String, frac: f32, th: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .justify_between()
                .child(ui::text(label.to_string(), 12.5, th.fg))
                .child(ui::text(value, 12.5, th.fg)),
        )
        .child(ui::progress(frac, th.accent, th))
        .child(ui::text(detail, 11.0, th.dim))
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let s = system::snapshot();
        let p = &t().p;
        let mut f = frame(PanelKind::System, &th)
            .child(meter(
                p.cpu,
                format!("{:.0} %", s.cpu * 100.0),
                match s.cpu_temp {
                    Some(c) => format!("{} · {c:.0} °C", s.cpu_name),
                    None => s.cpu_name.to_string(),
                },
                s.cpu,
                &th,
            ))
            .child(meter(
                p.memory,
                format!("{:.1} / {:.0} GB", s.memory_used_gb, s.memory_total_gb),
                format!("{:.0} %", s.memory_used_gb / s.memory_total_gb * 100.0),
                s.memory_used_gb / s.memory_total_gb,
                &th,
            ))
            .child(meter(
                p.gpu,
                format!("{:.0} %", s.gpu * 100.0),
                s.gpu_name.to_string(),
                s.gpu,
                &th,
            ));
        if let Some(b) = &s.battery {
            let detail = if b.charging {
                p.charging.to_string()
            } else {
                b.minutes_left
                    .map_or(String::new(), |m| fmt(p.left, &[&duration(m)]))
            };
            f = f.child(meter(
                p.battery,
                format!("{:.0} %", b.level * 100.0),
                detail,
                b.level,
                &th,
            ));
        }
        f.child(
            div()
                .flex()
                .gap(px(8.0))
                .child(ui::stat(
                    format!("{} ↓", p.network),
                    format!("{:.1} MB/s", s.net_down_kbps / 1024.0),
                    &th,
                ))
                .child(ui::stat(
                    format!("{} ↑", p.network),
                    format!("{:.0} KB/s", s.net_up_kbps),
                    &th,
                ))
                .children(s.disks.iter().take(1).map(|d| {
                    ui::stat(
                        format!("{} {}", p.storage, d.name),
                        format!("{:.0} %", d.used_gb / d.total_gb * 100.0),
                        &th,
                    )
                })),
        )
        .child(ui::text(p.processes, 12.0, th.dim))
        .child(div().flex().flex_col().gap(px(2.0)).children(
            system::top_processes().into_iter().map(|pr| {
                div()
                    .h(px(22.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(ui::text(pr.name, 12.0, th.fg).flex_1())
                    .child(ui::text(format!("{:.0} %", pr.cpu * 100.0), 11.5, th.dim).w(px(40.0)))
                    .child(ui::text(format!("{:.0} MB", pr.memory_mb), 11.5, th.dim).w(px(64.0)))
            }),
        ))
    }
}
