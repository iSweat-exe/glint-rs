// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! System panel (SystemPanel.tsx): CPU, GPU, memory and network with their
//! last minute (a tip names each sample), the drives, the battery, and the
//! apps using the most CPU and memory.

use std::rc::Rc;

use gpui::{
    Context, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Point, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{duration, fmt, pick, t};
use glint_system::hardware::{self, SAMPLE_SECS};
use glint_system::processes::{self, Process};
use glint_ui::{self as ui, Theme};

/// The charts, by what the tip says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chart {
    Cpu,
    Gpu,
    Memory,
    Network,
}

pub struct Panel {
    ctx: Ctx,
    /// The sample under the pointer: the chart, its index, the pointer.
    hover: Option<(Chart, usize, Point<Pixels>)>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx, hover: None }
    }
}

/// KB per second, in the unit that reads best.
fn rate(kbps: f32) -> String {
    if kbps >= 1024.0 {
        format!("{:.1} MB/s", kbps / 1024.0)
    } else {
        format!("{kbps:.0} KB/s")
    }
}

/// Gigabytes, as "7.8 GB" (or "512 MB").
fn gb(v: f32) -> String {
    if v < 1.0 {
        format!("{:.0} MB", v * 1024.0)
    } else {
        format!("{v:.1} GB")
    }
}

fn pc(v: f32) -> String {
    fmt(t().common.percent, &[&format!("{:.0}", v * 100.0)])
}

/// A card: a label, a value, then what `body` adds.
fn card(label: String, value: String, th: &Theme) -> Div {
    div()
        .w(px(177.0))
        .p(px(12.0))
        .rounded(px(14.0))
        .bg(th.fill)
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(ui::text(label, 11.0, th.dim).truncate())
        .child(ui::strong(value, 20.0, th.fg))
}

fn sub(text: String, th: &Theme) -> Div {
    div().child(ui::text(text, 11.0, th.dim).truncate())
}

impl Panel {
    /// A card with a sparkline of the last minute.
    #[allow(clippy::too_many_arguments)]
    fn metric(
        &self,
        chart: Chart,
        label: String,
        value: String,
        note: String,
        history: &[f32],
        max: f32,
        color: Hsla,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let this = cx.entity().downgrade();
        let over: kit::OverChart = Rc::new(move |at, cx| {
            this.update(cx, |p, cx| {
                let next = at.map(|(i, at)| (chart, i, at));
                let same = match (p.hover, next) {
                    (Some((c, i, a)), Some((c2, i2, a2))) => c == c2 && i == i2 && a == a2,
                    (None, None) => true,
                    _ => false,
                };
                if !same {
                    p.hover = next;
                    cx.notify();
                }
            })
            .ok();
        });
        let id = match chart {
            Chart::Cpu => "spark-cpu",
            Chart::Gpu => "spark-gpu",
            Chart::Memory => "spark-memory",
            Chart::Network => "spark-network",
        };
        card(label, value, th)
            .child(kit::spark(id, history, 153.0, 34.0, max, color, over))
            .child(sub(note, th))
    }

    /// What the sample under the pointer says.
    fn tip(&self, th: &Theme, window: &Window) -> Option<impl IntoElement + use<>> {
        let (chart, i, at) = self.hover?;
        let s = hardware::snapshot()?;
        let history = match chart {
            Chart::Cpu => &s.cpu_minute,
            Chart::Gpu => &s.gpu_minute,
            Chart::Memory => &s.memory_minute,
            Chart::Network => &s.net_minute,
        };
        let v = *history.get(i)?;
        let ago = (history.len() - 1 - i) as u32 * SAMPLE_SECS;
        let title = if ago == 0 {
            pick("Now", "Maintenant").to_string()
        } else {
            fmt(pick("{}s ago", "il y a {} s"), &[&ago])
        };
        let value = match chart {
            Chart::Network => rate(v),
            _ => pc(v),
        };
        Some(kit::tip(
            at,
            kit::tip_text(title, &value, th, window),
            th,
            window,
        ))
    }
}

fn processes_list(title: &str, rows: &[Process], memory: bool, total_mb: f32, th: &Theme) -> Div {
    let empty = ui::text(pick("Measuring…", "Mesure…"), 11.5, th.dim);
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(ui::text(title.to_string(), 12.0, th.dim))
        .when_empty(rows.is_empty(), empty)
        .children(rows.iter().take(6).map(|r| {
            let (frac, value) = if memory {
                (r.memory_mb / total_mb.max(1.0), gb(r.memory_mb / 1024.0))
            } else {
                (r.cpu, format!("{:.1} %", r.cpu * 100.0))
            };
            div()
                .h(px(22.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(ui::app_tile(&r.path, &r.name, 16.0))
                .child(
                    ui::text(r.name.clone(), 12.0, th.fg)
                        .w(px(104.0))
                        .flex_none()
                        .truncate(),
                )
                .child(div().flex_1().child(ui::progress(
                    SharedString::from(format!("process-{memory}-{}", r.path)),
                    frac,
                    th.accent,
                    th,
                )))
                .child(
                    div()
                        .w(px(58.0))
                        .flex()
                        .justify_end()
                        .child(ui::text(value, 11.5, th.fg)),
                )
        }))
}

/// `when_empty`: the child only when there is nothing else to show.
trait WhenEmpty: ParentElement + Sized {
    fn when_empty(self, empty: bool, child: impl IntoElement) -> Self {
        if empty { self.child(child) } else { self }
    }
}
impl WhenEmpty for Div {}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let p = &t().p;
        hardware::want_gpu();
        hardware::want_temperatures();
        let Some(s) = hardware::snapshot() else {
            return frame(PanelKind::System, &th)
                .child(ui::hint(t().x.loading, &th))
                .into_any_element();
        };
        let temp = |c: Option<f32>| c.map(|c| format!("{c:.0} °C"));
        let of =
            |used: f32, total: f32| fmt(pick("{} of {}", "{} sur {}"), &[&gb(used), &gb(total)]);

        let mut cards = vec![
            self.metric(
                Chart::Cpu,
                p.cpu.to_string(),
                pc(s.cpu),
                temp(s.cpu_temp)
                    .unwrap_or_else(|| pick("Processor load", "Charge du processeur").into()),
                &s.cpu_minute,
                1.0,
                th.blue,
                &th,
                cx,
            ),
        ];
        if let Some(g) = &s.gpu {
            let note = [
                Some(match g.memory_gb {
                    Some((used, total)) => of(used, total),
                    None => g.name.clone(),
                }),
                temp(g.temp),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
            cards.push(self.metric(
                Chart::Gpu,
                p.gpu.to_string(),
                pc(g.load),
                note,
                &s.gpu_minute,
                1.0,
                th.orange,
                &th,
                cx,
            ));
        }
        let memory = s.memory_used_gb / s.memory_total_gb.max(0.1);
        cards.push(self.metric(
            Chart::Memory,
            p.memory.to_string(),
            pc(memory),
            of(s.memory_used_gb, s.memory_total_gb),
            &s.memory_minute,
            1.0,
            th.purple,
            &th,
            cx,
        ));
        let peak = s.net_minute.iter().copied().fold(1.0, f32::max) * 1.1;
        cards.push(self.metric(
            Chart::Network,
            p.network.to_string(),
            rate(s.net_down_kbps),
            format!("↑ {}", rate(s.net_up_kbps)),
            &s.net_minute,
            peak,
            th.green,
            &th,
            cx,
        ));
        for d in &s.disks {
            let used = d.used_gb / d.total_gb.max(0.1);
            cards.push(
                card(
                    fmt(pick("Disk {}", "Disque {}"), &[&d.name]),
                    fmt(
                        pick("{} free", "{} libres"),
                        &[&gb((d.total_gb - d.used_gb).max(0.0))],
                    ),
                    &th,
                )
                .child(ui::progress(
                    SharedString::from(format!("disk-{}", d.name)),
                    used,
                    if used > 0.9 { th.red } else { th.orange },
                    &th,
                ))
                .child(sub(
                    fmt(
                        pick("{} used of {}", "{} utilisés sur {}"),
                        &[&gb(d.used_gb), &gb(d.total_gb)],
                    ),
                    &th,
                )),
            );
        }
        if let Some(b) = &s.battery {
            let state = if b.charging {
                p.charging.to_string()
            } else if b.plugged {
                pick("Plugged in", "Branché").to_string()
            } else if let Some(m) = b.minutes_left {
                fmt(p.left, &[&duration(m)])
            } else {
                pick("On battery", "Sur batterie").to_string()
            };
            let saver = if b.saver {
                pick(" · Saver on", " · Économiseur activé")
            } else {
                ""
            };
            cards.push(
                card(p.battery.to_string(), pc(b.level), &th)
                    .child(ui::progress(
                        "battery",
                        b.level,
                        if !b.charging && b.level <= 0.2 {
                            th.red
                        } else {
                            th.green
                        },
                        &th,
                    ))
                    .child(sub(format!("{state}{saver}"), &th)),
            );
        }

        let top = processes::top();
        let (cpu_rows, memory_rows): (&[Process], &[Process]) =
            top.as_deref().map_or((&[], &[]), |t| (&t.cpu, &t.memory));
        let total_mb = s.memory_total_gb * 1024.0;
        frame(PanelKind::System, &th)
            .id("system")
            .overflow_y_scroll()
            .child(div().flex().flex_wrap().gap(px(8.0)).children(cards))
            .child(processes_list(
                pick("Using the most CPU", "Les plus gourmandes en processeur"),
                cpu_rows,
                false,
                total_mb,
                &th,
            ))
            .child(processes_list(
                pick("Using the most memory", "Les plus gourmandes en mémoire"),
                memory_rows,
                true,
                total_mb,
                &th,
            ))
            .children(self.tip(&th, window))
            .into_any_element()
    }
}
