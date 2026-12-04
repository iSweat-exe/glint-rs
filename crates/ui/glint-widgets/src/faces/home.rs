// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart Home, Ping.

use glint_controls::ping::{self, Pings};
use glint_home::{self as home, Device, Kind, Source};
use glint_i18n::{fmt, percent};
use glint_system::hardware;
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, App, Hsla, InteractiveElement, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _,
};

use crate::face::{Face, speed, tr};
use crate::kit;
use crate::model::Size;
use crate::probe;

fn icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Light => "home-light",
        Kind::Plug => "home-plug",
        Kind::Switch => "home-switch",
        Kind::Sensor => "home-sensor",
        Kind::Binary => "home-binary",
    }
}

/// A device's state in a word.
fn state(d: &Device) -> String {
    if !d.reachable {
        return tr("Offline", "Hors ligne").into();
    }
    if matches!(d.kind, Kind::Sensor | Kind::Binary) {
        return d.value.clone().unwrap_or_else(|| "—".into());
    }
    match (d.on, d.level) {
        (Some(true), Some(l)) => percent((l * 100.0).round() as i64),
        (Some(true), None) => tr("On", "Allumé").into(),
        (Some(false), _) => tr("Off", "Éteint").into(),
        (None, _) => tr("Unknown", "Inconnu").into(),
    }
}

/// "21.46" -> "21.5": the disc has room for four characters.
fn short(v: &str) -> String {
    match v.parse::<f64>() {
        Ok(n) if n.abs() >= 100.0 => format!("{n:.0}"),
        Ok(n) => {
            let s = format!("{n:.1}");
            s.strip_suffix(".0").unwrap_or(&s).into()
        }
        Err(_) if v.chars().count() > 4 => v.chars().take(3).chain(['…']).collect(),
        Err(_) => v.into(),
    }
}

fn examples() -> Vec<Device> {
    let d = |name: &str, kind, on, level, value: Option<&str>| Device {
        id: name.into(),
        source: Source::HomeAssistant,
        name: name.into(),
        kind,
        on,
        level,
        dimmable: level.is_some(),
        controllable: value.is_none(),
        value: value.map(String::from),
        reachable: true,
    };
    vec![
        d(
            tr("Desk", "Bureau"),
            Kind::Light,
            Some(true),
            Some(0.64),
            None,
        ),
        d(
            tr("Living room", "Salon"),
            Kind::Light,
            Some(false),
            None,
            None,
        ),
        d(
            tr("Coffee maker", "Cafetière"),
            Kind::Plug,
            Some(true),
            None,
            None,
        ),
        d(
            tr("Bedroom", "Chambre"),
            Kind::Sensor,
            None,
            None,
            Some("20.5 °C"),
        ),
        d(
            tr("Front door", "Porte d'entrée"),
            Kind::Binary,
            Some(false),
            None,
            Some(tr("Closed", "Fermée")),
        ),
    ]
}

/// One cell per device: a round button, its name, its state. Scrolling dims.
pub fn smart_home(f: &mut Face) -> AnyElement {
    let th = f.th;
    let slots = match f.size {
        Size::Small => 1,
        Size::Medium => 2,
        Size::Large => 3,
        Size::XLarge => 5,
    };
    let devices: Vec<Device> = if f.sample {
        examples()
    } else {
        let logo = || {
            kit::logo_at(
                kit::down(kit::hex(0xffb340), kit::hex(0xff9500)),
                ui::glyph("house", 22.0, gpui::white()).into_any_element(),
                40.0,
                9.0,
            )
        };
        let title = tr("Smart Home", "Maison connectée");
        if !home::any_connected() {
            let hint = tr(
                "Click to connect Home Assistant or Hue",
                "Cliquez pour connecter Home Assistant ou Hue",
            );
            return kit::setup(f, logo(), title, hint);
        }
        let Some(all) = home::devices() else {
            let hint = match home::error() {
                Some(_) => tr(
                    "Offline · retrying soon",
                    "Hors ligne · nouvel essai bientôt",
                ),
                None => tr("Loading…", "Chargement…"),
            };
            return kit::setup(f, logo(), title, hint);
        };
        // Those chosen in its settings; else what can be switched, first.
        let chosen = f.kept_list("devices");
        if chosen.is_empty() {
            let on = all.iter().filter(|d| d.controllable);
            let rest = all.iter().filter(|d| !d.controllable);
            on.chain(rest).cloned().collect()
        } else {
            chosen
                .iter()
                .filter_map(|id| all.iter().find(|d| d.id == *id).cloned())
                .collect()
        }
    };
    let cell = |i: usize, d: &Device| {
        let on = d.on == Some(true) && d.reachable;
        let (bg, ink): (Hsla, Hsla) = match (on, d.kind) {
            (true, Kind::Light) => (th.yellow, gpui::black().opacity(0.78)),
            (true, _) => (th.accent, gpui::white()),
            _ => (th.hover, th.fg),
        };
        // A reading is shown in the disc, its unit under it.
        let reading = (d.kind == Kind::Sensor && d.reachable)
            .then_some(d.value.as_deref())
            .flatten()
            .map(|v| v.split_once(' ').unwrap_or((v, "")));
        let disc = div()
            .size(zpx(32.0))
            .flex_none()
            .mb(zpx(1.0))
            .rounded_full()
            .bg(bg)
            .flex()
            .items_center()
            .justify_center()
            .child(match reading {
                Some((v, _)) => f.t(short(v), 10.5, 700.0, -0.02, ink).into_any_element(),
                None => ui::glyph(icon(d.kind), 16.0, ink).into_any_element(),
            });
        let (id, live) = (d.id.clone(), f.live && d.controllable && d.reachable);
        let disc = if live {
            kit::press(f, ("device", i), disc, move |_, _| home::set(&id, !on)).into_any_element()
        } else {
            disc.into_any_element()
        };
        let under = match reading {
            Some((_, unit)) if !unit.is_empty() => unit.to_string(),
            _ => state(d),
        };
        let dims = live && d.dimmable;
        let (id, level) = (d.id.clone(), if on { d.level.unwrap_or(1.0) } else { 0.0 });
        div()
            .id(("cell", i))
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .gap(zpx(3.0))
            .when(!d.reachable, |e| e.opacity(0.5))
            .when(dims, |e| {
                e.on_scroll(move |e, window: &mut Window, cx: &mut App| {
                    cx.stop_propagation();
                    let y = f32::from(e.delta.pixel_delta(window.line_height()).y);
                    let step = if y > 0.0 { 0.1 } else { -0.1 };
                    home::set_level(&id, (level + step).clamp(0.0, 1.0));
                })
            })
            .child(disc)
            .child(f.cut(d.name.clone(), 9.5, 600.0, th.fg).max_w_full())
            .child(f.cut(under, 8.5, 500.0, th.dim).max_w_full())
    };
    kit::tile(th)
        .justify_around()
        .px(zpx(4.0))
        .children(
            devices
                .iter()
                .take(slots)
                .enumerate()
                .map(|(i, d)| cell(i, d)),
        )
        .into_any_element()
}

/// How far the chart goes back, and its scale at least (ms).
const KEEP: usize = 180;
const MIN_SCALE: f32 = 50.0;

fn received(samples: &[Option<u32>]) -> Vec<f32> {
    samples.iter().flatten().map(|v| *v as f32).collect()
}

/// The mean change from one answer to the next.
fn jitter(samples: &[Option<u32>]) -> Option<f32> {
    let r = received(samples);
    if r.len() < 2 {
        return None;
    }
    let sum: f32 = r.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
    Some(sum / (r.len() - 1) as f32)
}

/// Percent.
fn loss(samples: &[Option<u32>]) -> Option<f32> {
    if samples.is_empty() {
        return None;
    }
    let lost = samples.iter().filter(|s| s.is_none()).count();
    Some(lost as f32 / samples.len() as f32 * 100.0)
}

/// 0 good, 1 fair, 2 poor: what a player would feel; the worst decides.
fn grade(latency: Option<f32>, jitter: f32, loss: f32) -> u8 {
    match latency {
        Some(l) if l < 60.0 && jitter < 15.0 && loss < 1.0 => 0,
        Some(l) if l < 120.0 && jitter < 30.0 && loss < 5.0 => 1,
        _ => 2,
    }
}

fn ms(v: f32) -> String {
    if v < 1.0 {
        "<1 ms".into()
    } else {
        format!("{v:.0} ms")
    }
}

pub fn ping(f: &mut Face) -> AnyElement {
    let th = f.th;
    let mut net = None;
    let mut name = String::new();
    let (pings, error) = if f.sample {
        net = Some((2_400_000.0, 310_000.0));
        let samples = (0..120u32)
            .map(|i| {
                let spike = if (97..102).contains(&i) { 14 } else { 0 };
                (i != 87).then_some(17 + i * 7 % 5 + spike)
            })
            .collect();
        (
            Some(Pings {
                address: String::new(),
                samples,
                sent: 0,
            }),
            None,
        )
    } else {
        let target = match f.text("target").as_str() {
            "gateway" => "gateway".to_string(),
            "cloudflare" => "1.1.1.1".into(),
            _ => f.text("host").trim().to_string(),
        };
        name = target.clone();
        if f.xlarge() {
            net = hardware::snapshot().map(|s| {
                (
                    f64::from(s.net_down_kbps) * 1024.0,
                    f64::from(s.net_up_kbps) * 1024.0,
                )
            });
        }
        if target.is_empty() {
            let e = tr(
                "Set a host in settings",
                "Indiquez un hôte dans les réglages",
            );
            (None, Some(e.to_string()))
        } else {
            let r = ping::pings(&target);
            let error = r.error.map(|e| match e.as_str() {
                "no gateway" => tr("No router found", "Aucun routeur trouvé").into(),
                "invalid host" => tr("Check the host", "Vérifiez l'hôte").into(),
                "host not found" => tr("Host not found", "Hôte introuvable").into(),
                "host has no IPv4 address" => {
                    tr("Host has no IPv4", "L'hôte n'a pas d'IPv4").into()
                }
                _ => e,
            });
            (r.value.map(|v| (*v).clone()), error)
        }
    };
    let samples = pings.map(|p| p.samples).unwrap_or_default();
    let heard = samples.clone();
    let recent = &samples[samples.len().saturating_sub(60)..];
    let last10 = received(&samples[samples.len().saturating_sub(10)..]);
    let latency = (!last10.is_empty()).then(|| last10.iter().sum::<f32>() / last10.len() as f32);
    let (jit, lost) = (jitter(recent), loss(recent));
    let color = if samples.is_empty() {
        th.dim
    } else {
        match grade(latency, jit.unwrap_or(0.0), lost.unwrap_or(0.0)) {
            0 => th.green,
            1 => th.orange,
            _ => th.red,
        }
    };
    let value = match samples.last() {
        None => error.clone().unwrap_or_else(|| "—".into()),
        Some(None) => tr("Lost", "Perdu").into(),
        Some(Some(v)) => ms(*v as f32),
    };
    let failed = samples.is_empty() && error.is_some();
    let lost_text = lost.map_or("—".into(), |v| {
        if v == 0.0 || v >= 10.0 {
            format!("{v:.0} %")
        } else {
            format!("{v:.1} %")
        }
    });
    let wide = f.xlarge();
    let red = th.red;
    kit::tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(8.0))
        .px(zpx(14.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(zpx(8.0))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(zpx(6.0))
                        .child(div().size(zpx(8.0)).flex_none().rounded_full().bg(color))
                        .child(if failed {
                            f.cut(value, 12.0, 700.0, th.dim).into_any_element()
                        } else {
                            f.fg(value, 14.0, 700.0, 0.0).into_any_element()
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(8.0))
                        .when(f.size != Size::Medium, |d| {
                            let j = jit.map_or("—".into(), |v| ms(v).replace(" ms", ""));
                            d.child(f.dim(format!("±{j}"), 12.0, 600.0))
                        })
                        .when(!failed, |d| {
                            let text = if f.size == Size::Medium {
                                lost_text
                            } else {
                                fmt(tr("{} loss", "{} de perte"), &[&lost_text])
                            };
                            d.child(f.dim(text, 12.0, 600.0))
                        })
                        .when_some(net.filter(|_| wide), |d, (down, up)| {
                            d.child(f.fg(
                                format!("↓ {} ↑ {}", speed(down), speed(up)),
                                12.0,
                                600.0,
                                0.0,
                            ))
                        }),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(zpx(22.0))
                .child(kit::draw_over(move |p, w, h| {
                    let n = samples.len();
                    let top = received(&samples).into_iter().fold(MIN_SCALE, f32::max) * 1.15;
                    let step = w / (KEEP - 1) as f32;
                    let x = |i: usize| w - (n - 1 - i) as f32 * step;
                    let mut part: Vec<(f32, f32)> = Vec::new();
                    for (i, s) in samples.iter().enumerate() {
                        match s {
                            Some(v) => {
                                let y = h - 1.5 - (*v as f32).min(top) / top * (h - 3.0);
                                part.push((x(i), y));
                            }
                            None => {
                                p.stroke(
                                    &[(x(i), 0.0), (x(i), h)],
                                    1.5,
                                    red.opacity(0.55),
                                    false,
                                    false,
                                );
                                p.line(&std::mem::take(&mut part), 2.0, color);
                            }
                        }
                    }
                    p.line(&part, 2.0, color);
                }))
                .children(probe::probe(f, "pings", move |x| {
                    let n = heard.len();
                    if n == 0 {
                        return None;
                    }
                    // The newest sample is at the right edge; older ones go left.
                    let back = ((1.0 - x) * (KEEP - 1) as f32).round() as usize;
                    let i = n.checked_sub(1 + back)?;
                    let ago = match back {
                        0 => tr("Now", "Maintenant").to_string(),
                        1..=59 => fmt(tr("{}s ago", "il y a {} s"), &[&back]),
                        _ => fmt(tr("{} min ago", "il y a {} min"), &[&(back / 60)]),
                    };
                    let title = if name.is_empty() {
                        ago
                    } else {
                        format!("{name} · {ago}")
                    };
                    let said = match heard[i] {
                        Some(v) => ms(v as f32),
                        None => tr("Lost", "Perdu").to_string(),
                    };
                    Some((Some(title), said))
                })),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worst_decides_the_grade() {
        assert_eq!(grade(Some(20.0), 2.0, 0.0), 0);
        assert_eq!(grade(Some(20.0), 20.0, 0.0), 1);
        assert_eq!(grade(Some(20.0), 2.0, 8.0), 2);
        assert_eq!(grade(None, 0.0, 0.0), 2);
    }

    #[test]
    fn lost_echoes_are_not_jitter() {
        let s = [Some(10), None, Some(14), Some(12)];
        assert_eq!(jitter(&s), Some(3.0));
        assert_eq!(loss(&s), Some(25.0));
    }

    #[test]
    fn readings_fit_the_disc() {
        assert_eq!(short("21.46"), "21.5");
        assert_eq!(short("1234.5"), "1234");
        assert_eq!(short("humid"), "hum…");
    }
}
