// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! PostHog panel (PostHogPanel.tsx): the last 7 days; connecting with a
//! personal API key.

use std::rc::Rc;

use gpui::{
    AppContext as _, Context, Div, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Point, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, pick, t};
use glint_online::accounts::{self, POSTHOG_KEY};
use glint_online::posthog::{self, Query, Saved, Stats};
use glint_platform::secrets;
use glint_platform::time::{civil_from_days, days_from_civil, local_now};
use glint_ui::{self as ui, Btn, Field, Theme};
use glint_widgets::face::{count, month_day, num};

pub struct Panel {
    ctx: Ctx,
    project: Entity<Field>,
    key: Entity<Field>,
    error: Option<String>,
    /// The period (24 h, 7 d, 30 d, all) and the measure (users, events,
    /// users so far) shown, and what is counted.
    period: usize,
    metric: usize,
    event: Entity<Field>,
    /// The event asked for (what was typed when Enter was pressed).
    applied: String,
    /// A saved insight picked from the list (none: the event), the list open.
    insight: Option<String>,
    picking: bool,
    /// The point of the curve under the pointer.
    hover: Option<(usize, Point<Pixels>)>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        let project = ctx.settings.read(cx).v.posthog_project.clone();
        Self {
            ctx,
            project: cx.new(|cx| {
                let mut f = Field::new(x.posthog_project, cx);
                f.set_text(&project, cx);
                f
            }),
            key: cx.new(|cx| Field::new(x.posthog_key, cx).secret()),
            error: None,
            period: 1,
            metric: 0,
            event: cx.new(|cx| {
                let mut f = Field::new(pick("Event (empty: all)", "Événement (vide : tous)"), cx);
                f.set_text("$pageview", cx);
                f
            }),
            applied: "$pageview".into(),
            insight: None,
            picking: false,
            hover: None,
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let project = self.project.read(cx).text().trim().to_string();
        let key = self.key.read(cx).text().trim().to_string();
        if project.is_empty() || key.is_empty() {
            return;
        }
        self.error = secrets::set(POSTHOG_KEY, &key).err();
        self.key.update(cx, |f, cx| f.set_text("", cx));
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |v| v.posthog_project = project));
        accounts::keys_changed();
        cx.notify();
    }

    fn form(&self, th: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        let settings = self.ctx.settings.clone();
        let eu = settings.read(cx).v.posthog_eu;
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty("PostHog", x.posthog_why, th))
            .child(Field::boxed(&self.project, th, cx))
            .child(Field::boxed(&self.key, th, cx))
            .child(ui::row(
                x.posthog_eu,
                None,
                th,
                ui::toggle("posthog-eu", eu, th, move |on, _, cx| {
                    settings.update(cx, |s, cx| s.set(cx, |v| v.posthog_eu = on));
                }),
            ))
            .child(div().flex().justify_end().child(ui::button(
                "posthog-save",
                t().p.connect,
                Btn::Primary,
                th,
                move |_, cx| {
                    this.update(cx, |p, cx| p.save(cx)).ok();
                },
            )))
            .children(self.error.clone().map(|e| ui::text(e, 11.5, th.red)))
    }
}

/// "FR" as "France" for the countries people use most; any other as is.
fn country(code: &str) -> String {
    const NAMES: [(&str, &str, &str); 40] = [
        ("US", "United States", "États-Unis"),
        ("FR", "France", "France"),
        ("DE", "Germany", "Allemagne"),
        ("GB", "United Kingdom", "Royaume-Uni"),
        ("CA", "Canada", "Canada"),
        ("ES", "Spain", "Espagne"),
        ("IT", "Italy", "Italie"),
        ("NL", "Netherlands", "Pays-Bas"),
        ("BE", "Belgium", "Belgique"),
        ("CH", "Switzerland", "Suisse"),
        ("PT", "Portugal", "Portugal"),
        ("IE", "Ireland", "Irlande"),
        ("SE", "Sweden", "Suède"),
        ("NO", "Norway", "Norvège"),
        ("DK", "Denmark", "Danemark"),
        ("FI", "Finland", "Finlande"),
        ("PL", "Poland", "Pologne"),
        ("AT", "Austria", "Autriche"),
        ("CZ", "Czechia", "Tchéquie"),
        ("RO", "Romania", "Roumanie"),
        ("UA", "Ukraine", "Ukraine"),
        ("RU", "Russia", "Russie"),
        ("TR", "Türkiye", "Turquie"),
        ("IN", "India", "Inde"),
        ("CN", "China", "Chine"),
        ("JP", "Japan", "Japon"),
        ("KR", "South Korea", "Corée du Sud"),
        ("SG", "Singapore", "Singapour"),
        ("AU", "Australia", "Australie"),
        ("NZ", "New Zealand", "Nouvelle-Zélande"),
        ("BR", "Brazil", "Brésil"),
        ("AR", "Argentina", "Argentine"),
        ("MX", "Mexico", "Mexique"),
        ("CL", "Chile", "Chili"),
        ("CO", "Colombia", "Colombie"),
        ("ZA", "South Africa", "Afrique du Sud"),
        ("MA", "Morocco", "Maroc"),
        ("DZ", "Algeria", "Algérie"),
        ("TN", "Tunisia", "Tunisie"),
        ("IL", "Israel", "Israël"),
    ];
    NAMES
        .iter()
        .find(|(c, ..)| *c == code)
        .map_or(code.to_string(), |(_, en, fr)| pick(en, fr).to_string())
}

/// 12,400 / 1.2M.
fn big(v: f64) -> String {
    if v.abs() >= 1e6 {
        count(v)
    } else {
        num(v.round(), 0)
    }
}

/// "Nov 20" or "Nov 20, 14:00" of PostHog's "2026-11-20" / "2026-11-20 14:00:00".
fn insight_day(raw: &str) -> String {
    let n = |r: std::ops::Range<usize>| raw.get(r).and_then(|v| v.parse::<u32>().ok());
    let (Some(m), Some(d)) = (n(5..7), n(8..10)) else {
        return raw.to_string();
    };
    let day = month_day(m, d);
    match (n(11..13), n(14..16)) {
        (Some(h), Some(mi)) if h != 0 || mi != 0 => format!("{day}, {h:02}:{mi:02}"),
        _ => day,
    }
}

/// What the point `back` steps before now is called.
fn point_label(unit: &str, back: usize) -> String {
    let now = local_now();
    match unit {
        "hour" if back == 0 => pick("Now", "Maintenant").to_string(),
        "hour" => {
            let h = (now.4 as i64 - back as i64).rem_euclid(24);
            format!(
                "{h:02}:00 · {}",
                fmt(pick("{}h ago", "il y a {} h"), &[&back])
            )
        }
        "day" if back == 0 => t().common.today.to_string(),
        "day" => fmt(pick("{} days ago", "Il y a {} jours"), &[&back]),
        _ => {
            let today = days_from_civil(i64::from(now.0), i64::from(now.1), i64::from(now.2));
            let (_, m, d) = civil_from_days(today - back as i64 * 7);
            fmt(
                pick("Week of {}", "Semaine du {}"),
                &[&month_day(m as u32, d as u32)],
            )
        }
    }
}

const PERIODS: [&str; 4] = ["24h", "7d", "30d", "all"];
const METRICS: [&str; 3] = ["users", "events", "cumulative"];

impl Panel {
    fn query(&self, cx: &Context<Self>) -> Query {
        let v = &self.ctx.settings.read(cx).v;
        Query {
            eu: v.posthog_eu,
            project: v.posthog_project.clone(),
            event: self.applied.clone(),
            metric: METRICS[self.metric].into(),
            period: PERIODS[self.period].into(),
            insight: self.insight.clone().unwrap_or_default(),
            detail: true,
        }
    }

    fn over(&self, cx: &mut Context<Self>) -> kit::OverChart {
        let this = cx.entity().downgrade();
        Rc::new(move |at, cx| {
            this.update(cx, |p, cx| {
                if p.hover != at {
                    p.hover = at;
                    cx.notify();
                }
            })
            .ok();
        })
    }

    fn picker(&self, saved: &[Saved], th: &Theme, cx: &mut Context<Self>) -> Div {
        let this = cx.entity().downgrade();
        let mut rows = vec![(
            String::new(),
            pick("From the widget", "Selon le widget").to_string(),
        )];
        rows.extend(saved.iter().map(|s| (s.id.clone(), s.name.clone())));
        div().flex().flex_col().gap(px(2.0)).max_h(px(150.0)).child(
            div()
                .id("posthog-insights")
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(rows.into_iter().enumerate().map(|(i, (id, name))| {
                    let on = self.insight.clone().unwrap_or_default() == id;
                    let this = this.clone();
                    ui::list_row(("insight", i), th)
                        .child(ui::text(name, 12.0, if on { th.accent } else { th.fg }).truncate())
                        .on_click(move |_, _, cx| {
                            let id = id.clone();
                            this.update(cx, |p, cx| {
                                p.insight = (!id.is_empty()).then_some(id);
                                p.picking = false;
                                cx.notify();
                            })
                            .ok();
                        })
                })),
        )
    }

    fn figures(&self, s: &Stats, th: &Theme) -> Div {
        let curve = &s.curve;
        let peak =
            curve
                .iter()
                .copied()
                .enumerate()
                .fold(None::<(usize, f32)>, |m, (i, v)| match m {
                    Some((_, b)) if b >= v => m,
                    _ => Some((i, v)),
                });
        let steps: Vec<f32> = if s.cumulative {
            curve.windows(2).map(|w| w[1] - w[0]).collect()
        } else {
            curve.clone()
        };
        let avg = if steps.is_empty() {
            0.0
        } else {
            f64::from(steps.iter().sum::<f32>()) / steps.len() as f64
        };
        let label_of = |i: usize| -> String {
            if s.labels.is_empty() {
                point_label(s.unit, curve.len() - 1 - i)
            } else {
                insight_day(&s.labels[i])
            }
        };
        let per = match s.unit {
            "hour" => pick("per hour", "par heure"),
            "week" => pick("per week", "par semaine"),
            _ => pick("per day", "par jour"),
        };
        let cell = |k: &'static str, v: String, note: Option<String>, color: Hsla| {
            div()
                .flex_1()
                .min_w_0()
                .p(px(9.0))
                .rounded(px(10.0))
                .bg(th.fill)
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(ui::text(k, 10.5, th.dim).truncate())
                .child(ui::strong(v, 15.0, color))
                .children(note.map(|n| ui::text(n, 10.0, th.dim).truncate()))
        };
        let mut cells = vec![cell(pick("Total", "Total"), big(s.value), None, th.fg)];
        if let Some(c) = s.change {
            cells.push(cell(
                pick("Change", "Évolution"),
                format!("{} {:.0} %", if c >= 0.0 { "▲" } else { "▼" }, c.abs()),
                (!s.cumulative && s.insight.is_none()).then(|| {
                    if self.period == 3 {
                        pick("growth over 30 days", "croissance sur 30 jours").to_string()
                    } else {
                        pick("vs the period before", "vs la période précédente").to_string()
                    }
                }),
                if c >= 0.0 { th.green } else { th.red },
            ));
        }
        if let Some(g) = s.gained {
            cells.push(cell(pick("New users", "Nouveaux"), big(g), None, th.fg));
        }
        if let (false, Some((i, v)), true) = (s.cumulative, peak, curve.len() > 1) {
            cells.push(cell(
                pick("Peak", "Pic"),
                big(f64::from(v)),
                Some(label_of(i)),
                th.fg,
            ));
        }
        if steps.len() > 1 {
            cells.push(cell(
                pick("Average", "Moyenne"),
                if avg >= 10.0 { big(avg) } else { num(avg, 1) },
                Some(per.to_string()),
                th.fg,
            ));
        }
        div().flex().flex_wrap().gap(px(6.0)).children(cells)
    }
}

/// A list of values with their share (Breakdown).
fn breakdown(title: &str, rows: &Option<Vec<(String, f64)>>, named: bool, th: &Theme) -> Div {
    let top: Vec<_> = rows.iter().flatten().take(8).collect();
    let total: f64 = rows.iter().flatten().map(|r| r.1).sum();
    let max = top.iter().map(|r| r.1).fold(1.0, f64::max);
    div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(ui::text(title.to_string(), 12.0, th.dim))
        .when(top.is_empty(), |d| {
            d.child(ui::text(
                if rows.is_some() {
                    pick("Nothing to show", "Rien à afficher")
                } else {
                    t().x.loading
                },
                11.5,
                th.dim,
            ))
        })
        .children(top.into_iter().map(|(k, v)| {
            let label = match (k.as_str(), named) {
                ("", _) | ("$$_posthog_breakdown_null_$$", _) => {
                    pick("Unknown", "Inconnu").to_string()
                }
                (code, true) => country(code),
                (other, false) => other.to_string(),
            };
            div()
                .h(px(22.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    ui::text(label, 12.0, th.fg)
                        .w(px(110.0))
                        .flex_none()
                        .truncate(),
                )
                .child(div().flex_1().child(ui::progress(
                    SharedString::from(format!("{title}-{k}")),
                    (*v / max) as f32,
                    th.blue,
                    th,
                )))
                .child(
                    div()
                        .w(px(46.0))
                        .flex()
                        .justify_end()
                        .child(ui::text(big(*v), 11.5, th.fg)),
                )
                .child(div().w(px(38.0)).flex().justify_end().child(ui::text(
                    if total > 0.0 {
                        format!("{:.0} %", v / total * 100.0)
                    } else {
                        String::new()
                    },
                    10.5,
                    th.dim,
                )))
        }))
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let x = &t().x;
        let f = frame(PanelKind::PostHog, th)
            .id("posthog")
            .on_key_down(cx.listener(|p, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "enter" && p.event.read(cx).text().trim() != p.applied {
                    p.applied = p.event.read(cx).text().trim().to_string();
                    cx.notify();
                }
            }))
            .overflow_y_scroll();
        if !accounts::posthog_configured() {
            return f.child(self.form(th, cx)).into_any_element();
        }
        let this = cx.entity().downgrade();
        let leave = div().flex().justify_center().child(kit::link(
            "posthog-forget",
            x.disconnect,
            th.accent,
            th,
            move |_, cx| {
                secrets::delete(POSTHOG_KEY);
                accounts::keys_changed();
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        ));
        let q = self.query(cx);
        let reading = posthog::stats(&q);
        let Some(s) = reading.value else {
            let state = match reading.error {
                Some(e) => format!("{} ({e})", x.failed),
                None => x.loading.into(),
            };
            return f.child(ui::hint(state, th)).child(leave).into_any_element();
        };
        let is_insight = s.insight.is_some();
        let title = s.insight.clone().unwrap_or_else(|| {
            if q.event.is_empty() {
                pick("All events", "Tous les événements").to_string()
            } else {
                q.event.clone()
            }
        });
        let sub = if is_insight {
            pick("Insight", "Analyse").to_string()
        } else {
            match q.metric.as_str() {
                "cumulative" => pick("Users in total", "Utilisateurs au total").to_string(),
                "users" => format!(
                    "{} · {}",
                    pick("Unique users", "Utilisateurs uniques"),
                    period_name(self.period)
                ),
                _ => format!(
                    "{} · {}",
                    pick("Events", "Événements"),
                    period_name(self.period)
                ),
            }
        };
        let this = cx.entity().downgrade();
        let header = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(ui::picture("logo-posthog", 36.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(ui::strong(title, 15.0, th.fg).truncate())
                    .child(ui::text(sub, 11.0, th.dim).truncate()),
            )
            .when(!is_insight, |d| {
                d.child(ui::segmented(
                    "posthog-period",
                    (0..4).map(|i| SharedString::from(period_name(i))).collect(),
                    Some(self.period),
                    th,
                    move |i, _, cx| {
                        this.update(cx, |p, cx| {
                            p.period = i;
                            p.hover = None;
                            cx.notify();
                        })
                        .ok();
                    },
                ))
            });
        let this = cx.entity().downgrade();
        let controls = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(ui::segmented(
                "posthog-metric",
                [
                    pick("Users", "Utilisateurs"),
                    pick("Events", "Événements"),
                    pick("Total", "Total"),
                ]
                .map(SharedString::from)
                .to_vec(),
                Some(self.metric),
                th,
                move |i, _, cx| {
                    this.update(cx, |p, cx| {
                        p.metric = i;
                        p.hover = None;
                        cx.notify();
                    })
                    .ok();
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Field::boxed(&self.event, th, cx)),
            );
        let curve = &s.curve;
        let chart = if curve.len() > 1 && curve.iter().any(|v| *v > 0.0) {
            let max = curve.iter().copied().fold(1.0, f32::max) * 1.08;
            let first = if s.labels.is_empty() {
                point_label(s.unit, curve.len() - 1)
            } else {
                insight_day(&s.labels[0])
            };
            let last = if s.labels.is_empty() {
                point_label(s.unit, 0)
            } else {
                insight_day(&s.labels[s.labels.len() - 1])
            };
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(kit::spark(
                    "posthog-curve",
                    curve,
                    332.0,
                    120.0,
                    max,
                    th.blue,
                    self.over(cx),
                ))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(ui::text(first, 10.5, th.dim))
                        .child(ui::text(last, 10.5, th.dim)),
                )
        } else {
            div().child(ui::text(
                pick(
                    "No data for this period.",
                    "Aucune donnée sur cette période.",
                ),
                11.5,
                th.dim,
            ))
        };
        let tip = self.hover.and_then(|(i, at)| {
            let v = *curve.get(i)?;
            let title = if s.labels.is_empty() {
                point_label(s.unit, curve.len() - 1 - i)
            } else {
                insight_day(s.labels.get(i)?)
            };
            Some(kit::tip(
                at,
                kit::tip_text(title, &num(f64::from(v).round(), 0), th, window),
                th,
                window,
            ))
        });
        let saved = posthog::insights(&q).value;
        let this = cx.entity().downgrade();
        let pick_link = kit::link(
            "posthog-pick",
            pick("Show an insight…", "Afficher une analyse…"),
            th.accent,
            th,
            move |_, cx| {
                this.update(cx, |p, cx| {
                    p.picking = !p.picking;
                    cx.notify();
                })
                .ok();
            },
        );
        f.child(header)
            .when(!is_insight, |d| d.child(controls))
            .child(self.figures(&s, th))
            .child(chart)
            .when(is_insight, |d| {
                d.when(!s.slices.is_empty(), |d| {
                    d.child(breakdown(
                        pick("Breakdown", "Répartition"),
                        &Some(s.slices.clone()),
                        false,
                        th,
                    ))
                })
            })
            .when(!is_insight, |d| {
                d.child(breakdown(pick("Countries", "Pays"), &s.countries, true, th))
                    .child(breakdown(
                        pick("Operating systems", "Systèmes d'exploitation"),
                        &s.systems,
                        false,
                        th,
                    ))
            })
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap(px(16.0))
                    .child(pick_link)
                    .child(leave),
            )
            .when(self.picking, |d| {
                d.child(self.picker(saved.as_deref().map_or(&[][..], |v| v.as_slice()), th, cx))
            })
            .children(tip)
            .into_any_element()
    }
}

fn period_name(i: usize) -> &'static str {
    match i {
        0 => pick("24 hours", "24 heures"),
        1 => pick("7 days", "7 jours"),
        2 => pick("30 days", "30 jours"),
        _ => pick("All time", "Depuis toujours"),
    }
}
