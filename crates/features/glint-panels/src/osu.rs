// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! osu! panel (OsuPanel.tsx): the profile's figures and top plays; connecting
//! with the user's own OAuth application.

use std::rc::Rc;

use gpui::{
    AppContext as _, Context, Div, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Point, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, rgb,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, pick, t};
use glint_online::accounts::{self, OSU_ID, OSU_SECRET};
use glint_online::osu::{self, Play, Player};
use glint_platform::secrets;
use glint_platform::time::unix_ms;
use glint_ui::{self as ui, Btn, Field, Fit, Photo, Theme};
use glint_widgets::face::{count, num};

pub struct Panel {
    ctx: Ctx,
    user: Entity<Field>,
    id: Entity<Field>,
    secret: Entity<Field>,
    error: Option<String>,
    /// The game mode shown (osu, taiko, catch, mania).
    mode: usize,
    /// The day of the rank curve under the pointer, and the pointer.
    hover: Option<(usize, Point<Pixels>)>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        let name = ctx.settings.read(cx).v.osu_user.clone();
        Self {
            ctx,
            user: cx.new(|cx| {
                let mut f = Field::new(x.osu_user, cx);
                f.set_text(&name, cx);
                f
            }),
            id: cx.new(|cx| Field::new(x.osu_id, cx)),
            secret: cx.new(|cx| Field::new(x.osu_secret, cx).secret()),
            error: None,
            mode: 0,
            hover: None,
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let text = |f: &Entity<Field>, cx: &Context<Self>| f.read(cx).text().trim().to_string();
        let (user, id, secret) = (
            text(&self.user, cx),
            text(&self.id, cx),
            text(&self.secret, cx),
        );
        if user.is_empty() || id.is_empty() || secret.is_empty() {
            return;
        }
        let stored = secrets::set(OSU_ID, &id).and_then(|()| secrets::set(OSU_SECRET, &secret));
        self.error = stored.err();
        self.secret.update(cx, |f, cx| f.set_text("", cx));
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |v| v.osu_user = user));
        accounts::keys_changed();
        cx.notify();
    }

    fn form(&self, th: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty("osu!", x.osu_why, th))
            .child(Field::boxed(&self.user, th, cx))
            .child(Field::boxed(&self.id, th, cx))
            .child(Field::boxed(&self.secret, th, cx))
            .child(div().flex().justify_end().child(ui::button(
                "osu-save",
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

/// #1,234 under 100K, then #123K, #1.2M.
fn rank(r: Option<u64>) -> String {
    match r {
        None | Some(0) => "—".into(),
        Some(r) if r < 100_000 => format!("#{}", num(r as f64, 0)),
        Some(r) if r < 1_000_000 => format!("#{:.0}K", r as f64 / 1e3),
        Some(r) => format!("#{:.1}M", r as f64 / 1e6),
    }
}

/// The label and colour of a grade (XH and SH are the silver ones).
fn grade(g: &str, th: &Theme) -> (&'static str, Hsla) {
    let hex = |v: u32| rgb(v).into();
    match g {
        "XH" => ("SS", hex(0xcfd8e6)),
        "X" => ("SS", hex(0xffd84a)),
        "SH" => ("S", hex(0xcfd8e6)),
        "S" => ("S", hex(0xffc53d)),
        "A" => ("A", hex(0x5fd36b)),
        "B" => ("B", hex(0x4aa3ff)),
        "C" => ("C", hex(0xc46bff)),
        "F" => ("F", th.faint),
        _ => ("D", hex(0xff5a5a)),
    }
}

/// "42m ago", "5h ago", "3d ago".
fn ago(at: Option<i64>) -> String {
    let Some(at) = at else { return String::new() };
    let m = ((unix_ms() - at).max(0) + 30_000) / 60_000;
    let h = (m + 30) / 60;
    match m {
        0..60 => fmt(pick("{}m ago", "il y a {} min"), &[&m]),
        _ if h < 48 => fmt(pick("{}h ago", "il y a {} h"), &[&h]),
        _ => fmt(pick("{}d ago", "il y a {} j"), &[&((h + 12) / 24)]),
    }
}

/// The last 90 days of the rank, drawn so that climbing goes up: the
/// values to draw, and the ranks they stand for.
fn curve(ranks: &[u64]) -> (Vec<f32>, f32) {
    let h = &ranks[ranks.len().saturating_sub(90)..];
    if h.len() < 2 {
        return (Vec::new(), 1.0);
    }
    let worst = *h.iter().max().unwrap_or(&1) as f32;
    let best = *h.iter().min().unwrap_or(&1) as f32;
    let span = (worst - best).max(1.0);
    (
        h.iter().map(|r| worst - *r as f32 + span * 0.15).collect(),
        span * 1.3,
    )
}

impl Panel {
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

    fn header(&self, o: &Player, th: &Theme, cx: &mut Context<Self>) -> Div {
        let this = cx.entity().downgrade();
        let avatar = match &o.avatar {
            Some(a) => div()
                .relative()
                .size(px(56.0))
                .flex_none()
                .child(ui::photo(Photo::Bytes(a.clone()), Fit::Cover, 16.0))
                .into_any_element(),
            None => ui::picture("osu-logo", 56.0).into_any_element(),
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(avatar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(ui::strong(o.name.clone(), 17.0, th.fg).truncate())
                            .child(ui::text(o.country.clone(), 11.0, th.dim))
                            .when(o.supporter, |d| d.child(ui::text("♥", 11.0, th.pink))),
                    )
                    .child(ui::text(
                        format!(
                            "{} {} · {:.0} %",
                            pick("Level", "Niveau"),
                            o.level,
                            o.level_progress * 100.0
                        ),
                        11.0,
                        th.dim,
                    ))
                    .child(ui::progress("osu-level", o.level_progress, th.pink, th)),
            )
            .child(ui::segmented(
                "osu-mode",
                ["osu!", "taiko", "catch", "mania"]
                    .map(SharedString::from)
                    .to_vec(),
                Some(self.mode),
                th,
                move |i, _, cx| {
                    this.update(cx, |p, cx| {
                        p.mode = i;
                        p.hover = None;
                        cx.notify();
                    })
                    .ok();
                },
            ))
    }

    fn stats(&self, o: &Player, th: &Theme) -> Div {
        let hours = o.play_time / 3600;
        let cell = |k: &'static str, v: String| {
            div()
                .w(px(112.0))
                .p(px(9.0))
                .rounded(px(10.0))
                .bg(th.fill)
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(ui::text(k, 10.5, th.dim))
                .child(ui::text(v, 13.0, th.fg))
        };
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.0))
            .child(cell(
                pick("Performance", "Performance"),
                format!("{}pp", num(o.pp.round(), 0)),
            ))
            .child(cell(
                t().p.accuracy,
                format!("{} %", num(o.accuracy * 100.0, 2)),
            ))
            .child(cell(
                pick("Play count", "Parties jouées"),
                num(o.play_count as f64, 0),
            ))
            .child(cell(
                pick("Play time", "Temps de jeu"),
                format!("{} h", num(hours as f64, 0)),
            ))
            .child(cell(
                pick("Max combo", "Combo max"),
                format!("{}x", num(o.max_combo as f64, 0)),
            ))
            .child(cell(
                pick("Ranked score", "Score classé"),
                if o.ranked_score >= 1_000_000 {
                    count(o.ranked_score as f64)
                } else {
                    num(o.ranked_score as f64, 0)
                },
            ))
    }

    fn rank_card(&self, o: &Player, th: &Theme, cx: &mut Context<Self>) -> Div {
        let (values, max) = curve(&o.ranks);
        let climbed = match (o.ranks.last(), o.ranks.len().checked_sub(31)) {
            (Some(last), Some(from)) => o.ranks[from] as i64 - *last as i64,
            _ => 0,
        };
        let best = o.ranks.iter().min().copied();
        div()
            .p(px(12.0))
            .rounded(px(14.0))
            .bg(th.fill)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(ui::text(pick("Global rank", "Rang mondial"), 11.0, th.dim))
            .child(ui::strong(rank(o.global_rank), 26.0, th.fg))
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(ui::text(
                        format!("{} {}", o.country, rank(o.country_rank)),
                        11.5,
                        th.dim,
                    ))
                    .when(climbed != 0, |d| {
                        d.child(ui::text(
                            format!(
                                "{} {}",
                                if climbed > 0 { "▲" } else { "▼" },
                                fmt(
                                    pick("{} in 30 days", "{} en 30 jours"),
                                    &[&count(climbed.unsigned_abs() as f64)]
                                )
                            ),
                            11.5,
                            if climbed > 0 { th.green } else { th.red },
                        ))
                    }),
            )
            .child(if values.len() > 1 {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(kit::spark(
                        "osu-rank",
                        &values,
                        304.0,
                        64.0,
                        max,
                        th.pink,
                        self.over(cx),
                    ))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(ui::text(
                                pick("90 days ago", "Il y a 90 jours"),
                                10.5,
                                th.dim,
                            ))
                            .children(best.map(|b| {
                                ui::text(
                                    format!("{} {}", pick("Best", "Meilleur"), rank(Some(b))),
                                    10.5,
                                    th.dim,
                                )
                            }))
                            .child(ui::text(t().common.today, 10.5, th.dim)),
                    )
            } else {
                div().child(ui::text(
                    pick("No rank history yet.", "Pas encore d'historique de rang."),
                    11.5,
                    th.dim,
                ))
            })
    }

    fn grades(&self, o: &Player, th: &Theme) -> Div {
        let items = [
            ("SS", "XH", o.grades[0]),
            ("SS", "X", o.grades[1]),
            ("S", "SH", o.grades[2]),
            ("S", "S", o.grades[3]),
            ("A", "A", o.grades[4]),
        ];
        div()
            .flex()
            .gap(px(6.0))
            .children(items.map(|(label, g, n)| {
                let color = grade(g, th).1;
                div()
                    .flex_1()
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(th.fill)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.0))
                    .child(ui::strong(label, 14.0, color))
                    .child(ui::text(num(n as f64, 0), 11.5, th.fg))
            }))
    }

    fn plays(&self, title: &str, plays: &[Play], best: bool, empty: &str, th: &Theme) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(ui::text(title.to_string(), 12.0, th.dim))
            .when(plays.is_empty(), |d| {
                d.child(ui::text(empty.to_string(), 11.5, th.dim))
            })
            .children(plays.iter().map(|p| {
                let (label, color) = grade(&p.grade, th);
                let mods = if p.mods.is_empty() {
                    String::new()
                } else {
                    format!(" +{}", p.mods)
                };
                div()
                    .p(px(8.0))
                    .rounded(px(10.0))
                    .bg(th.fill)
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(ui::strong(label, 14.0, color).w(px(24.0)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(ui::text(p.title.clone(), 12.5, th.fg).truncate())
                            .child(
                                ui::text(
                                    format!("{} · ★{:.2} {}{mods}", p.artist, p.stars, p.version),
                                    10.5,
                                    th.dim,
                                )
                                .truncate(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .child(ui::strong(
                                p.pp.map_or("—".into(), |v| format!("{}pp", num(v.round(), 0))),
                                12.5,
                                th.fg,
                            ))
                            .child(ui::text(
                                if best {
                                    format!("{} %", num(p.accuracy * 100.0, 2))
                                } else {
                                    format!("{} % · {}", num(p.accuracy * 100.0, 2), ago(p.at))
                                },
                                10.5,
                                th.dim,
                            )),
                    )
            }))
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let x = &t().x;
        let f = frame(PanelKind::Osu, th).id("osu").overflow_y_scroll();
        if !accounts::osu_configured() {
            return f.child(self.form(th, cx)).into_any_element();
        }
        let this = cx.entity().downgrade();
        let leave = div().flex().justify_center().child(kit::link(
            "osu-forget",
            x.disconnect,
            th.accent,
            th,
            move |_, cx| {
                secrets::delete(OSU_ID);
                secrets::delete(OSU_SECRET);
                accounts::keys_changed();
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        ));
        let user = self.ctx.settings.read(cx).v.osu_user.clone();
        let reading = osu::player(&user, osu::MODES[self.mode]);
        let Some(o) = reading.value else {
            let state = match reading.error {
                Some(e) => format!("{} ({e})", x.failed),
                None => x.loading.into(),
            };
            return f.child(ui::hint(state, th)).child(leave).into_any_element();
        };
        let tip = self.hover.and_then(|(i, at)| {
            let h = &o.ranks[o.ranks.len().saturating_sub(90)..];
            let r = *h.get(i)?;
            let title = if i + 1 == h.len() {
                t().common.today.to_string()
            } else {
                fmt(
                    pick("{} days ago", "Il y a {} jours"),
                    &[&(h.len() - 1 - i)],
                )
            };
            let value = fmt(pick("Rank {}", "Rang {}"), &[&rank(Some(r))]);
            Some(kit::tip(
                at,
                kit::tip_text(title, &value, th, window),
                th,
                window,
            ))
        });
        f.child(self.header(&o, th, cx))
            .child(self.rank_card(&o, th, cx))
            .child(self.stats(&o, th))
            .child(self.grades(&o, th))
            .child(self.plays(
                t().p.top_plays,
                &o.best,
                true,
                pick(
                    "No ranked plays yet",
                    "Aucune partie classée pour l'instant",
                ),
                th,
            ))
            .child(self.plays(
                pick("Recent plays", "Parties récentes"),
                &o.recent,
                false,
                pick(
                    "No plays in the last 24 hours",
                    "Aucune partie ces dernières 24 heures",
                ),
                th,
            ))
            .child(leave)
            .children(tip)
            .into_any_element()
    }
}
