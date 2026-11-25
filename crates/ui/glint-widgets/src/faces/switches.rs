// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows' switches: radios, brightness, theme, notifications, keyboard,
//! tray, Bluetooth devices.

use glint_controls::bluetooth::{self, Device, Devices, Kind};
use glint_controls::radios::{self, Radios, Switch};
use glint_controls::{self as controls};
use glint_desktop::tray;
use glint_platform::process;
use glint_ui::{self as ui, Fit, Photo, zpx};
use gpui::{
    AnyElement, App, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Stateful, Styled,
    Window, div, prelude::FluentBuilder as _,
};

use crate::face::{Face, tr};
use crate::kit;
use crate::model::Size;

type Run = Box<dyn Fn(&mut Window, &mut App)>;

fn run(f: impl Fn() + 'static) -> Option<Run> {
    Some(Box::new(move |_, _| f()))
}

pub fn quick_toggles(f: &mut Face) -> AnyElement {
    let state = if f.sample {
        Radios {
            wifi: Some(true),
            bluetooth: Some(false),
            airplane: false,
        }
    } else {
        radios::state().map(|r| (*r).clone()).unwrap_or_default()
    };
    let th = f.th;
    let wide = f.size != Size::Medium;
    let circle = |id: &'static str, icon: &str, on: bool, go: Box<dyn Fn()>| {
        let strong = th.strong;
        kit::press(
            f,
            id,
            div()
                .size(zpx(40.0))
                .flex_none()
                .rounded_full()
                .bg(if on { th.accent } else { th.hover })
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(icon, 18.0, kit::on_disc(on, th))),
            move |_, _| go(),
        )
        .when(!on && f.live, |d| d.hover(move |s| s.bg(strong)))
    };
    let pill = |ids: (&'static str, &'static str),
                icon: &str,
                on: Option<bool>,
                go: Box<dyn Fn()>,
                page: &'static str|
     -> Div {
        let lit = on == Some(true);
        let color: Hsla = if lit { th.accent } else { th.fg };
        let shade = color.opacity(0.1);
        let hover = move |d: Stateful<Div>| d.hover(move |s| s.bg(shade));
        div()
            .h(zpx(40.0))
            .flex_none()
            .flex()
            .items_center()
            .rounded_full()
            .map(|d| {
                if lit {
                    d.bg(th.accent.opacity(0.16))
                        .border(zpx(1.5))
                        .border_color(th.accent)
                } else {
                    d.bg(th.hover)
                }
            })
            .when(on.is_none(), |d| d.opacity(0.5))
            .child(hover(kit::press(
                f,
                ids.0,
                div()
                    .h_full()
                    .pl(zpx(15.0))
                    .pr(zpx(11.0))
                    .rounded_l_full()
                    .flex()
                    .items_center()
                    .child(ui::glyph(icon, 18.0, color)),
                move |_, _| go(),
            )))
            .child(div().w(zpx(1.0)).h(zpx(18.0)).bg(color.opacity(0.25)))
            .child(hover(kit::press(
                f,
                ids.1,
                div()
                    .h_full()
                    .pl(zpx(9.0))
                    .pr(zpx(12.0))
                    .rounded_r_full()
                    .flex()
                    .items_center()
                    .child(ui::glyph("chevron-more", 14.0, color)),
                move |_, _| process::open(page),
            )))
    };
    let (wifi, bt, plane) = (state.wifi, state.bluetooth, state.airplane);
    let set_wifi = move || {
        if let Some(on) = wifi {
            radios::switch(Switch::Wifi, !on);
        }
    };
    let set_bt = move || {
        if let Some(on) = bt {
            radios::switch(Switch::Bluetooth, !on);
        }
    };
    let base = kit::tile(th).px(zpx(8.0));
    let base = if wide {
        base.justify_center()
            .gap(zpx(8.0))
            .child(pill(
                ("wifi", "wifi-more"),
                "wifi",
                wifi,
                Box::new(set_wifi),
                "ms-settings:network-wifi",
            ))
            .child(pill(
                ("bt", "bt-more"),
                "bluetooth",
                bt,
                Box::new(set_bt),
                "ms-settings:bluetooth",
            ))
    } else {
        base.justify_around()
            .child(
                circle("wifi", "wifi", wifi == Some(true), Box::new(set_wifi))
                    .when(wifi.is_none(), |d| d.opacity(0.5)),
            )
            .child(
                circle("bt", "bluetooth", bt == Some(true), Box::new(set_bt))
                    .when(bt.is_none(), |d| d.opacity(0.5)),
            )
    };
    base.child(circle(
        "hotspot",
        "share",
        false,
        Box::new(|| process::open("ms-settings:network-mobilehotspot")),
    ))
    .child(circle(
        "plane",
        "plane",
        plane,
        Box::new(move || radios::switch(Switch::Airplane, !plane)),
    ))
    .into_any_element()
}

pub fn brightness(f: &mut Face) -> AnyElement {
    let value = if f.sample {
        Some(0.7)
    } else {
        controls::controls().and_then(|c| c.brightness)
    };
    let icon = ui::glyph("sun-outline", 15.0, f.th.dim).into_any_element();
    kit::slider_card(
        f,
        icon,
        tr("Brightness", "Luminosité"),
        value,
        kit::hex(0xf2f2f7),
        |v, _, _| controls::set_brightness(v),
    )
}

pub fn theme_toggle(f: &mut Face) -> AnyElement {
    let light = f.sample || controls::controls().is_some_and(|c| c.light_theme);
    let th = f.th;
    let small = f.small();
    let knob = |icon: &str, size: f32, on: bool| {
        div()
            .size(zpx(24.0))
            .rounded_full()
            .when(on, |d| d.bg(th.strong))
            .flex()
            .items_center()
            .justify_center()
            .child(ui::glyph(icon, size, if on { th.fg } else { th.dim }))
    };
    let pill = kit::press(
        f,
        "theme",
        div()
            .flex_none()
            .flex()
            .gap(zpx(2.0))
            .p(zpx(3.0))
            .rounded_full()
            .bg(th.hover)
            .child(knob("sun", 16.0, light))
            .child(knob("moon", 15.0, !light)),
        |_, _| controls::toggle_theme(),
    );
    kit::tile(th)
        .gap(zpx(10.0))
        .when(small, |d| d.justify_center())
        .when(!small, |d| d.px(zpx(10.0)))
        .child(pill)
        .when(!small, |d| {
            let name = if light {
                tr("Light", "Clair")
            } else {
                tr("Dark", "Sombre")
            };
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(3.0))
                    .child(f.fg(name, 12.0, 700.0, 0.0))
                    .child(f.cut(tr("Windows theme", "Thème Windows"), 10.0, 400.0, th.dim)),
            )
        })
        .into_any_element()
}

pub fn do_not_disturb(f: &mut Face) -> AnyElement {
    let on = !f.sample && controls::controls().is_some_and(|c| c.quiet);
    let icon = if on { "moon-filled" } else { "moon" };
    let icon = ui::glyph(icon, 20.0, kit::on_disc(on, f.th)).into_any_element();
    let status = if on {
        tr("On", "Activé")
    } else {
        tr("Off", "Désactivé")
    };
    kit::icon_tile(
        f,
        icon,
        tr("Do Not Disturb", "Ne pas déranger"),
        Some(status.into()),
        on.then_some(f.th.indigo),
        run(controls::toggle_quiet),
    )
}

/// A button of Windows'.
fn action(f: &Face, icon: &str, label: &str, status: &str, go: fn()) -> AnyElement {
    let icon = ui::glyph(icon, 20.0, f.th.fg).into_any_element();
    kit::icon_tile(f, icon, label, Some(status.into()), None, run(go))
}

pub fn notifications(f: &mut Face) -> AnyElement {
    action(
        f,
        "bell",
        tr("Notifications", "Notifications"),
        tr("Notification Center", "Centre de notifications"),
        controls::notifications,
    )
}

pub fn show_desktop(f: &mut Face) -> AnyElement {
    action(
        f,
        "monitor",
        tr("Show Desktop", "Afficher le bureau"),
        tr("Hide all windows", "Masquer toutes les fenêtres"),
        controls::show_desktop,
    )
}

pub fn keyboard(f: &mut Face) -> AnyElement {
    action(
        f,
        "keyboard",
        tr("Keyboard", "Clavier"),
        tr("On-screen keyboard", "Clavier visuel"),
        controls::on_screen_keyboard,
    )
}

pub fn language(f: &mut Face) -> AnyElement {
    let (code, name) = if f.sample {
        (
            tr("ENG", "FRA").to_string(),
            tr("English (United States)", "Français (France)").to_string(),
        )
    } else {
        controls::controls()
            .and_then(|c| c.language.clone())
            .unwrap_or_else(|| ("—".into(), String::new()))
    };
    let small = f.small();
    let el = kit::tile(f.th)
        .flex_col()
        .justify_center()
        .gap(zpx(3.0))
        .when(!small, |d| d.items_start().px(zpx(14.0)))
        .child(f.fg(code, if small { 17.0 } else { 19.0 }, 700.0, 0.03))
        .when(!small, |d| {
            d.child(f.cut(name, 10.0, 500.0, f.th.dim).w_full())
        });
    kit::press_tile(f, el, |_, _| controls::next_language()).into_any_element()
}

/// A chevron; wider, with two icons of the tray.
pub fn tray(f: &mut Face) -> AnyElement {
    let th = f.th;
    let items = if f.sample || f.small() {
        Default::default()
    } else {
        tray::items().unwrap_or_default()
    };
    kit::tile(th)
        .justify_center()
        .gap(zpx(10.0))
        .children(items.iter().take(2).map(|item| {
            let side = div()
                .relative()
                .size(zpx(26.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center();
            match &item.icon {
                Some(png) => side.child(ui::photo(Photo::Bytes(png.clone()), Fit::Contain, 0.0)),
                None => side.child(ui::app_tile(&item.path, &item.name, 26.0)),
            }
        }))
        .child(ui::glyph("tray-chevron", 20.0, th.dim))
        .into_any_element()
}

fn device_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Headphones => "headphones",
        Kind::Speaker => "speaker",
        Kind::Keyboard => "keyboard",
        Kind::Computer => "monitor",
        Kind::Mouse => "device-mouse",
        Kind::Gamepad => "device-gamepad",
        Kind::Phone => "device-phone",
        Kind::Watch => "device-watch",
        Kind::Other => "device-wireless",
    }
}

/// The connected devices worth a place: one, the emptiest battery; several,
/// those that say their level first.
fn pick(devices: &[Device], slots: usize) -> Vec<&Device> {
    let on = || devices.iter().filter(|d| d.connected);
    if slots == 1 {
        let emptiest = on()
            .filter(|d| d.battery.is_some())
            .min_by_key(|d| d.battery);
        return emptiest.or(on().next()).into_iter().collect();
    }
    on().filter(|d| d.battery.is_some())
        .chain(on().filter(|d| d.battery.is_none()))
        .take(slots)
        .collect()
}

const LOW: u8 = 20;

pub fn bluetooth_devices(f: &mut Face) -> AnyElement {
    let th = f.th;
    let state = if f.sample {
        let d = |name: &str, kind, battery| Device {
            name: name.into(),
            kind,
            connected: true,
            battery: Some(battery),
        };
        Some(Devices {
            radio: Some(true),
            devices: vec![
                d("Headphones", Kind::Headphones, 72),
                d("Mouse", Kind::Mouse, 18),
                d("Controller", Kind::Gamepad, 45),
            ],
        })
    } else {
        bluetooth::devices().map(|d| (*d).clone())
    };
    let small = f.small();
    let empty = match &state {
        None => Some(tr("Reading…", "Lecture…")),
        Some(s) if s.radio == Some(false) => Some(tr("Turned off", "Désactivé")),
        Some(s) if s.radio.is_none() && s.devices.is_empty() => {
            Some(tr("No adapter", "Aucun adaptateur"))
        }
        Some(s) if s.devices.is_empty() => Some(tr("No devices paired", "Aucun appareil associé")),
        Some(s) if !s.devices.iter().any(|d| d.connected) => {
            Some(tr("Nothing connected", "Rien de connecté"))
        }
        _ => None,
    };
    if let Some(line) = empty {
        let off = state.as_ref().is_some_and(|s| s.radio == Some(false));
        let icon = if off {
            "device-wireless-off"
        } else {
            "device-wireless"
        };
        let icon = ui::glyph(icon, 20.0, th.fg).into_any_element();
        return kit::icon_tile(
            f,
            icon,
            "Bluetooth",
            Some(line.into()),
            None,
            run(bluetooth::open_settings),
        );
    }
    let devices = state.map(|s| s.devices).unwrap_or_default();
    let shown = pick(&devices, if small { 1 } else { 3 });
    let level = |d: &Device| d.battery.map_or("—".into(), |b| format!("{b}%"));
    let ring = |d: &Device, side: f32, glyph: f32, stroke: f32, inside: bool| {
        let low = d.battery.is_some_and(|b| b <= LOW);
        kit::ring(
            f32::from(d.battery.unwrap_or(0)) / 100.0,
            side,
            stroke,
            th.strong,
            if low { th.red } else { th.green },
        )
        .flex_col()
        .gap(zpx(2.0))
        .child(ui::glyph(device_icon(d.kind), glyph, th.fg))
        .when(inside, |e| e.child(f.fg(level(d), 10.5, 700.0, -0.02)))
    };
    let el = kit::tile(th);
    let el = match shown.as_slice() {
        [d] => el
            .gap(zpx(10.0))
            .when(small, |e| e.justify_center())
            .when(!small, |e| e.px(zpx(10.0)))
            .child(ring(d, 50.0, if small { 14.0 } else { 18.0 }, 5.0, small))
            .when(!small, |e| {
                let line = if d.battery.is_some_and(|b| b <= LOW) {
                    tr("Low battery", "Batterie faible")
                } else {
                    tr("Connected", "Connecté")
                };
                e.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(zpx(3.0))
                        .child(f.fg(level(d), 17.0, 700.0, 0.0))
                        .child(f.cut(d.name.clone(), 10.0, 600.0, th.fg))
                        .child(f.cut(line, 10.0, 500.0, th.dim)),
                )
            }),
        all => el
            .justify_around()
            .px(zpx(4.0))
            .children(all.iter().map(|d| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(zpx(4.0))
                    .child(ring(d, 36.0, 15.0, 4.0, false))
                    .child(f.fg(level(d), 10.0, 700.0, 0.0))
            })),
    };
    kit::press_tile(f, el, |_, _| bluetooth::open_settings()).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, connected: bool, battery: Option<u8>) -> Device {
        Device {
            name: name.into(),
            kind: Kind::Other,
            connected,
            battery,
        }
    }

    #[test]
    fn the_emptiest_comes_first_alone() {
        let all = [
            device("a", true, None),
            device("b", true, Some(70)),
            device("c", true, Some(20)),
            device("d", false, Some(5)),
        ];
        let names = |n| {
            pick(&all, n)
                .iter()
                .map(|d| d.name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(1), ["c"]);
        assert_eq!(names(3), ["b", "c", "a"]);
    }
}
