// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drop's widgets: each one's line while the drop is closed, and its card
//! while it is open.

use glint_controls::radios::{self, Switch};
use glint_controls::{self as controls};
use glint_i18n::{pick, t};
use glint_media::playback::{self, Control};
use glint_platform::time::{days_in, first_weekday, local_now, local_time_text};
use glint_settings::DropWidget;
use glint_ui::{self as ui, motion, zpx};
use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, WeakEntity, div, px,
};

use super::layout::{GAP, HALF, INNER};
use super::timer::{Phase, Timer};
use super::{Data, Look, cover, usage_head, usage_panel};
use crate::View;

/// Between a card's edge and what it holds.
const IN: f32 = 8.0;

pub(crate) fn name(widget: DropWidget) -> &'static str {
    match widget {
        DropWidget::Music => pick("Music", "Musique"),
        DropWidget::Ai => pick("AI usage", "Usage IA"),
        DropWidget::Clock => pick("Time", "Heure"),
        DropWidget::Weather => pick("Weather", "Météo"),
        DropWidget::Timer => pick("Timer", "Minuteur"),
        DropWidget::System => pick("System", "Système"),
        DropWidget::Switches => pick("Quick switches", "Interrupteurs rapides"),
        DropWidget::Calendar => pick("Calendar", "Calendrier"),
    }
}

pub(crate) fn icon(widget: DropWidget) -> &'static str {
    match widget {
        DropWidget::Music => "cat-media-audio",
        DropWidget::Ai => "cat-ai",
        DropWidget::Clock => "cat-clocks",
        DropWidget::Weather => "cat-weather",
        DropWidget::Timer => "watch",
        DropWidget::System => "cat-system",
        DropWidget::Switches => "sliders",
        DropWidget::Calendar => "calendar-glyph",
    }
}

fn apps(data: &Data) -> usize {
    data.usage.as_ref().map_or(0, |u| {
        usize::from(u.claude.is_some()) + usize::from(u.codex.is_some())
    })
}

/// How wide its line is in the closed drop; `None`: nothing to say for now.
/// `alone`: nothing else shows with it.
pub(crate) fn compact_width(widget: DropWidget, data: &Data, alone: bool) -> Option<f32> {
    match widget {
        DropWidget::Music => data
            .media
            .as_ref()
            .map(|_| if alone { 272.0 } else { 138.0 }),
        DropWidget::Ai => {
            let n = apps(data) as f32;
            (n > 0.0).then_some(66.0 * n + 14.0 * (n - 1.0))
        }
        DropWidget::Clock => Some(56.0),
        DropWidget::Weather => data.forecast.as_ref().map(|_| 52.0),
        DropWidget::Timer => (data.timer != Timer::Idle).then_some(58.0),
        DropWidget::System => data.machine.as_ref().map(|_| 126.0),
        DropWidget::Switches => Some(62.0),
        DropWidget::Calendar => Some(52.0),
    }
}

/// Its card's height; `None`: no card for now.
pub(crate) fn card_height(widget: DropWidget, data: &Data) -> Option<f32> {
    Some(match widget {
        DropWidget::Music => {
            data.media.as_ref()?;
            128.0
        }
        DropWidget::Ai => {
            let n = apps(data);
            if n == 0 {
                return None;
            }
            let unknown = data
                .usage
                .as_ref()
                .is_some_and(|u| u.claude.as_ref().is_some_and(|c| c.limits.is_none()));
            2.0 * IN + 28.0 + 72.0 * n as f32 + if unknown { 38.0 } else { 0.0 }
        }
        DropWidget::Clock | DropWidget::Weather => 78.0,
        DropWidget::Timer => 104.0,
        DropWidget::System => {
            // Two bars, or three with a battery; a device's line under them.
            let battery = data.machine.as_ref().is_some_and(|m| m.battery.is_some());
            let bars = if battery { 3.0 } else { 2.0 };
            let line = if device(data).is_some() { 21.0 } else { 0.0 };
            2.0 * IN + 28.0 * bars - 5.0 + line
        }
        DropWidget::Switches => 72.0,
        DropWidget::Calendar => 164.0,
    })
}

/// The first device that tells its battery: "Buds 80%".
fn device(data: &Data) -> Option<String> {
    data.bluetooth
        .iter()
        .flat_map(|d| &d.devices)
        .find_map(|d| Some(format!("{} {}%", d.name, d.battery?)))
}

/// Its width on the open drop.
fn card_width(widget: DropWidget) -> f32 {
    if super::layout::wide(widget) {
        INNER
    } else {
        HALF
    }
}

fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

fn degrees(v: f32) -> String {
    format!("{:.0}°", v.round() + 0.0)
}

/// Today, "Tue 22 December", and its parts.
fn today() -> (u16, u16, u16, u16) {
    let (year, month, day, weekday, _, _) = local_now();
    (year, month, day, weekday)
}

/// The line a widget writes in the closed drop.
pub(crate) fn compact(
    widget: DropWidget,
    data: &Data,
    alone: bool,
    look: &Look,
    accent: Hsla,
    act: &Act,
) -> AnyElement {
    let line = || div().flex().items_center().justify_center().gap(px(6.0));
    match widget {
        DropWidget::Music => match &data.media {
            Some(np) => line()
                .child(cover(np, 20.0, look))
                .child(super::clipped(
                    np.title.clone(),
                    if alone { 210.0 } else { 80.0 },
                    12.5,
                    look.fg,
                ))
                .child(media_button(
                    "drop-play",
                    super::play_glyph(np),
                    Control::PlayPause,
                    look,
                    act,
                ))
                .into_any_element(),
            None => line().into_any_element(),
        },
        DropWidget::Ai => match &data.usage {
            Some(u) => usage_head(u, look).into_any_element(),
            None => line().into_any_element(),
        },
        DropWidget::Clock => line()
            .child(ui::strong(local_time_text(), 12.5, look.fg))
            .into_any_element(),
        DropWidget::Weather => match &data.forecast {
            Some(f) => line()
                .child(ui::picture(f.sky.icon(f.day), 15.0))
                .child(ui::strong(degrees(f.temp), 12.5, look.fg))
                .into_any_element(),
            None => line().into_any_element(),
        },
        DropWidget::Timer => {
            let done = matches!(data.timer, Timer::Done { .. });
            let color = if done { accent } else { look.fg };
            line()
                .child(ui::glyph("watch", 12.0, color))
                .child(ui::strong(data.timer.text(data.now), 12.5, color))
                .into_any_element()
        }
        DropWidget::System => match &data.machine {
            Some(m) => line()
                .child(ui::text("CPU", 10.5, look.dim))
                .child(ui::strong(percent(m.cpu), 12.0, look.fg))
                .child(ui::text("RAM", 10.5, look.dim))
                .child(ui::strong(
                    percent(m.memory_used_gb / m.memory_total_gb.max(0.1)),
                    12.0,
                    look.fg,
                ))
                .into_any_element(),
            None => line().into_any_element(),
        },
        DropWidget::Switches => {
            let lit = |on: bool| if on { look.fg } else { look.dim.opacity(0.35) };
            let wifi = data.radios.as_ref().and_then(|r| r.wifi) == Some(true);
            let bluetooth = data.radios.as_ref().and_then(|r| r.bluetooth) == Some(true);
            let sound = data.audio.as_ref().is_some_and(|a| !a.muted);
            line()
                .child(ui::glyph("wifi", 12.0, lit(wifi)))
                .child(ui::glyph("bluetooth", 12.0, lit(bluetooth)))
                .child(ui::glyph(
                    if sound { "speaker" } else { "speaker-muted" },
                    12.0,
                    lit(sound),
                ))
                .into_any_element()
        }
        DropWidget::Calendar => {
            let (_, _, day, weekday) = today();
            line()
                .child(ui::strong(
                    format!("{} {day}", t().common.weekdays[weekday as usize]),
                    12.5,
                    look.fg,
                ))
                .into_any_element()
        }
    }
}

/// Who answers a card's controls: none in a gallery's preview, where a click
/// is the gallery's.
pub(crate) type Act = Option<WeakEntity<View>>;

fn press<F>(
    id: &'static str,
    content: Div,
    look: &Look,
    act: &Act,
    run: F,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut View, &mut Context<View>) + 'static,
{
    let hover = look.hover;
    let act = act.clone();
    content
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(move |_, _, cx| {
            let Some(view) = &act else {
                return;
            };
            cx.stop_propagation();
            view.update(cx, |bar, cx| {
                run(bar, cx);
                cx.notify();
            })
            .ok();
        })
}

fn media_button(
    id: &'static str,
    glyph: &'static str,
    control: Control,
    look: &Look,
    act: &Act,
) -> impl IntoElement + use<> {
    let shown = match glyph {
        "media-play" | "media-pause" => motion::swap(
            id,
            glyph == "media-pause",
            ("media-play", "media-pause"),
            13.0,
            look.fg,
        )
        .into_any_element(),
        _ => ui::glyph(glyph, 13.0, look.fg).into_any_element(),
    };
    press(
        id,
        div().size(zpx(26.0)).rounded_full().child(shown),
        look,
        act,
        move |_, _| playback::control(control),
    )
}

fn pill(
    id: &'static str,
    text: impl Into<gpui::SharedString>,
    look: &Look,
    act: &Act,
    run: impl Fn(&mut View, &mut Context<View>) + 'static,
) -> impl IntoElement {
    press(
        id,
        div()
            .h(zpx(24.0))
            .px(zpx(8.0))
            .rounded_full()
            .border(px(1.0))
            .border_color(look.track)
            .child(ui::strong(text.into(), 11.5, look.fg)),
        look,
        act,
        run,
    )
}

/// A round switch, lit in the accent when on.
fn switch(
    id: &'static str,
    glyph: &'static str,
    on: Option<bool>,
    look: &Look,
    accent: Hsla,
    act: &Act,
    run: impl Fn(&mut View, &mut Context<View>) + 'static,
) -> impl IntoElement {
    let lit = on == Some(true);
    let ink = if lit { gpui::white() } else { look.fg };
    div()
        .rounded_full()
        .bg(if lit { accent } else { look.track })
        // No such thing on this PC.
        .opacity(if on.is_none() { 0.4 } else { 1.0 })
        .child(press(
            id,
            div()
                .size(zpx(42.0))
                .rounded_full()
                .child(ui::glyph(glyph, 17.0, ink)),
            look,
            act,
            run,
        ))
}

fn bar(name: String, value: String, filled: f32, color: Hsla, look: &Look) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(zpx(3.0))
        .child(
            div()
                .flex()
                .justify_between()
                .child(ui::text(name, 10.5, look.dim))
                .child(ui::strong(value, 10.5, look.fg)),
        )
        .child(
            div()
                .h(zpx(3.0))
                .w_full()
                .rounded_full()
                .bg(look.track)
                .child(
                    div()
                        .h_full()
                        .w(zpx((HALF - 2.0 * IN) * filled.clamp(0.0, 1.0)))
                        .rounded_full()
                        .bg(color),
                ),
        )
}

fn note(text: &'static str, look: &Look) -> Div {
    ui::text(text, 11.0, look.dim).whitespace_normal()
}

fn music(data: &Data, look: &Look, act: &Act) -> Div {
    let body = div().flex().flex_col().gap(zpx(8.0));
    let Some(np) = &data.media else {
        return body;
    };
    let inner = INNER - 2.0 * IN;
    let done = if np.duration_s > 0 {
        np.position_s() as f32 / np.duration_s as f32
    } else {
        0.0
    };
    let clock = |s: u32| format!("{}:{:02}", s / 60, s % 60);
    body.child(
        div()
            .flex()
            .gap(zpx(12.0))
            .child(cover(np, 52.0, look))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(zpx(2.0))
                    .child(super::clipped(
                        np.title.clone(),
                        inner - 64.0,
                        13.0,
                        look.fg,
                    ))
                    .child(super::clipped(
                        np.artist.clone(),
                        inner - 64.0,
                        11.5,
                        look.dim,
                    ))
                    .child(ui::text(np.app.clone(), 10.5, look.dim)),
            ),
    )
    .child(
        div()
            .h(zpx(4.0))
            .w_full()
            .rounded_full()
            .bg(look.track)
            .child(
                div()
                    .h_full()
                    .w(zpx(inner * done.clamp(0.0, 1.0)))
                    .rounded_full()
                    .bg(look.fg),
            ),
    )
    .child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(ui::text(clock(np.position_s()), 10.5, look.dim))
            .child(
                div()
                    .flex()
                    .gap(zpx(10.0))
                    .child(media_button(
                        "panel-prev",
                        "media-previous",
                        Control::Previous,
                        look,
                        act,
                    ))
                    .child(media_button(
                        "panel-play",
                        super::play_glyph(np),
                        Control::PlayPause,
                        look,
                        act,
                    ))
                    .child(media_button(
                        "panel-next",
                        "media-next",
                        Control::Next,
                        look,
                        act,
                    )),
            )
            .child(ui::text(clock(np.duration_s), 10.5, look.dim)),
    )
}

fn clock(look: &Look) -> Div {
    let (_, month, day, weekday) = today();
    let c = &t().common;
    div()
        .flex()
        .flex_col()
        .justify_center()
        .h_full()
        .child(ui::strong(local_time_text(), 24.0, look.fg))
        .child(ui::text(
            format!(
                "{} {day} {}",
                c.weekdays_long[weekday as usize],
                c.months[usize::from(month.clamp(1, 12)) - 1]
            ),
            10.5,
            look.dim,
        ))
}

fn weather(data: &Data, look: &Look) -> Div {
    let body = div()
        .flex()
        .flex_col()
        .justify_center()
        .h_full()
        .gap(zpx(3.0));
    let Some(f) = &data.forecast else {
        return body.child(note(
            if data.weather_placed {
                pick("Loading…", "Chargement…")
            } else {
                pick(
                    "Choose your city in the dock's weather widget.",
                    "Choisissez votre ville dans le widget météo du dock.",
                )
            },
            look,
        ));
    };
    body.child(
        div()
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .child(ui::picture(f.sky.icon(f.day), 30.0))
            .child(ui::strong(degrees(f.temp), 24.0, look.fg)),
    )
    .child(
        ui::text(
            format!("{} · {} / {}", f.city, degrees(f.high), degrees(f.low)),
            10.5,
            look.dim,
        )
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis(),
    )
}

fn timer(data: &Data, look: &Look, accent: Hsla, act: &Act) -> Div {
    let body = div()
        .flex()
        .flex_col()
        .justify_between()
        .items_center()
        .h_full();
    let row = || div().flex().justify_center().gap(zpx(4.0));
    let title = |text: &'static str| ui::text(text, 10.5, look.dim);
    let phase_name = |phase: Phase| match phase {
        Phase::Plain => pick("Timer", "Minuteur"),
        Phase::Focus => pick("Focus", "Concentration"),
        Phase::Break => pick("Break", "Pause"),
    };
    match data.timer {
        Timer::Idle => body
            .child(title(pick("Timer", "Minuteur")))
            .child(
                row()
                    .child(pill("timer-5", "5 min", look, act, |v, _| v.start_timer(5)))
                    .child(pill("timer-15", "15 min", look, act, |v, _| {
                        v.start_timer(15);
                    })),
            )
            .child(pill("timer-pomodoro", "Pomodoro", look, act, |v, _| {
                v.start_pomodoro();
            })),
        Timer::Done { phase } => body
            .child(title(phase_name(phase)))
            .child(ui::strong(pick("Time's up", "Terminé"), 17.0, accent))
            .child(pill("timer-ok", "OK", look, act, |v, _| v.stop_timer())),
        Timer::Running { phase, .. } | Timer::Paused { phase, .. } => {
            let held = matches!(data.timer, Timer::Paused { .. });
            body.child(title(phase_name(phase)))
                .child(ui::strong(data.timer.text(data.now), 24.0, look.fg))
                .child(
                    row()
                        .child(pill(
                            "timer-pause",
                            if held {
                                pick("Resume", "Reprendre")
                            } else {
                                pick("Pause", "Pause")
                            },
                            look,
                            act,
                            |v, _| v.toggle_timer(),
                        ))
                        .child(pill(
                            "timer-stop",
                            pick("Stop", "Arrêter"),
                            look,
                            act,
                            |v, _| v.stop_timer(),
                        )),
                )
        }
    }
}

fn system(data: &Data, look: &Look, accent: Hsla) -> Div {
    let body = div()
        .flex()
        .flex_col()
        .justify_center()
        .h_full()
        .gap(zpx(5.0));
    let Some(m) = &data.machine else {
        return body.child(note(pick("Loading…", "Chargement…"), look));
    };
    let memory = m.memory_used_gb / m.memory_total_gb.max(0.1);
    body.child(bar("CPU".into(), percent(m.cpu), m.cpu, accent, look))
        .child(bar("RAM".into(), percent(memory), memory, accent, look))
        .children(m.battery.as_ref().map(|b| {
            bar(
                pick("Battery", "Batterie").into(),
                percent(b.level),
                b.level,
                accent,
                look,
            )
        }))
        .children(device(data).map(|d| {
            ui::text(d, 10.0, look.dim)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
        }))
}

fn switches(data: &Data, look: &Look, accent: Hsla, act: &Act) -> Div {
    let wifi = data.radios.as_ref().and_then(|r| r.wifi);
    let bluetooth = data.radios.as_ref().and_then(|r| r.bluetooth);
    let sound = data.audio.as_ref().map(|a| !a.muted);
    let mic = data
        .controls
        .as_ref()
        .and_then(|c| c.mic_muted)
        .map(|muted| !muted);
    let dark = data.controls.as_ref().map(|c| !c.light_theme);
    div()
        .flex()
        .items_center()
        .justify_between()
        .h_full()
        .px(zpx(10.0))
        .child(switch(
            "sw-wifi",
            "wifi",
            wifi,
            look,
            accent,
            act,
            move |_, _| {
                if let Some(on) = wifi {
                    radios::switch(Switch::Wifi, !on);
                }
            },
        ))
        .child(switch(
            "sw-bluetooth",
            "bluetooth",
            bluetooth,
            look,
            accent,
            act,
            move |_, _| {
                if let Some(on) = bluetooth {
                    radios::switch(Switch::Bluetooth, !on);
                }
            },
        ))
        .child(switch(
            "sw-sound",
            if sound == Some(false) {
                "speaker-muted"
            } else {
                "speaker"
            },
            sound,
            look,
            accent,
            act,
            move |_, _| {
                if let Some(on) = sound {
                    glint_media::audio::mute_master(on);
                }
            },
        ))
        .child(switch(
            "sw-mic",
            if mic == Some(false) { "mic-off" } else { "mic" },
            mic,
            look,
            accent,
            act,
            |_, _| controls::toggle_mic(),
        ))
        .child(switch(
            "sw-dark",
            "moon",
            dark,
            look,
            accent,
            act,
            |_, _| {
                controls::toggle_theme();
            },
        ))
}

/// The month, today lit.
fn calendar(look: &Look, accent: Hsla) -> Div {
    let (year, month, day, _) = today();
    let c = &t().common;
    let first = first_weekday(i32::from(year), u32::from(month));
    let days = days_in(i32::from(year), u32::from(month));
    let cell = (HALF - 2.0 * IN) / 7.0;
    let square = || {
        div()
            .w(zpx(cell))
            .h(zpx(18.0))
            .flex()
            .items_center()
            .justify_center()
    };
    let blanks = (0..first).map(|_| square().into_any_element());
    let numbers = (1..=days).map(|d| {
        let now = d == u32::from(day);
        square()
            .child(
                div()
                    .size(zpx(17.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(if now { accent } else { accent.opacity(0.0) })
                    .child(ui::text(
                        d.to_string(),
                        10.0,
                        if now { gpui::white() } else { look.fg },
                    )),
            )
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .child(
            ui::text(c.months[usize::from(month.clamp(1, 12)) - 1], 11.5, look.fg)
                .font_weight(FontWeight::BOLD),
        )
        .child(div().flex().children(c.weekdays.iter().map(|w| {
            let initial: String = w.chars().take(1).collect();
            square().child(ui::text(initial, 9.5, look.dim))
        })))
        .child(div().flex().flex_wrap().children(blanks.chain(numbers)))
}

/// In a gallery, a widget with nothing to show for now.
pub(crate) fn placeholder(widget: DropWidget, look: &Look) -> Div {
    div()
        .w(zpx(card_width(widget)))
        .h(zpx(78.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(zpx(6.0))
        .rounded(zpx(GAP + 2.0))
        .bg(look.hover.opacity(0.6))
        .child(ui::glyph(icon(widget), 20.0, look.fg))
        .child(ui::text(
            pick(
                "Nothing to show for now.",
                "Rien à afficher pour l'instant.",
            ),
            10.5,
            look.dim,
        ))
}

/// A widget's card, of the open drop.
pub(crate) fn card(
    widget: DropWidget,
    h: f32,
    data: &Data,
    look: &Look,
    accent: Hsla,
    act: &Act,
) -> Div {
    let content: Div = match widget {
        DropWidget::Music => music(data, look, act),
        DropWidget::Ai => match &data.usage {
            Some(u) => div().child(usage_panel(u, look)),
            None => div(),
        },
        DropWidget::Clock => clock(look),
        DropWidget::Weather => weather(data, look),
        DropWidget::Timer => timer(data, look, accent, act),
        DropWidget::System => system(data, look, accent),
        DropWidget::Switches => switches(data, look, accent, act),
        DropWidget::Calendar => calendar(look, accent),
    };
    div()
        .w(zpx(card_width(widget)))
        .h(zpx(h))
        .p(zpx(IN))
        .overflow_hidden()
        // Concentric with the drop's corner, `GAP` and the body's margin in.
        .rounded(zpx(GAP + 2.0))
        .bg(look.hover.opacity(0.6))
        .child(content)
}
