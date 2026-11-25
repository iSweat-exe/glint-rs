// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Recycle Bin, Search, Commands, Screenshot Capture, Wallpaper Gallery.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use glint_apps::{self as apps, App as Installed};
use glint_controls::{self as controls, Capture};
use glint_desktop::wallpaper;
use glint_i18n::fmt;
use glint_platform::{http, process};
use glint_ui::{self as ui, Field, Fit, Photo, zoomed, zpx};
use gpui::{
    AnyElement, App, AppContext as _, Div, Entity, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Styled, StyledImage as _, Window, div,
    prelude::FluentBuilder as _,
};

use crate::face::{Face, num, tr};
use crate::kit::{self, hex};
use crate::metrics::ITEM_R;
use crate::model::Size;

/// "12 items · 48 MB".
fn bin_line(bin: Option<(i64, i64)>) -> String {
    match bin {
        None => tr("Recycle Bin", "Corbeille").into(),
        Some((0, _)) => tr("Empty", "Vide").into(),
        Some((n, bytes)) => {
            let b = bytes as f64;
            let size = if b >= 1e9 {
                format!("{} GB", num(b / 1e9, 1))
            } else {
                format!("{} MB", num((b / 1e6).round().max(1.0), 0))
            };
            let items = if n == 1 {
                tr("{} item", "{} élément")
            } else {
                tr("{} items", "{} éléments")
            };
            format!("{} · {size}", fmt(items, &[&n]))
        }
    }
}

pub fn recycle_bin(f: &mut Face) -> AnyElement {
    let bin = if f.sample {
        Some((12, 48_000_000))
    } else {
        controls::controls().and_then(|c| c.bin)
    };
    let full = bin.is_some_and(|b| b.0 > 0);
    let icon = ui::glyph("trash", 20.0, f.th.fg).into_any_element();
    let name = tr("Recycle Bin", "Corbeille");
    let run: Option<Box<dyn Fn(&mut Window, &mut App)>> = if full {
        Some(Box::new(|_, _| controls::empty_bin()))
    } else {
        None
    };
    kit::icon_tile(f, icon, name, Some(bin_line(bin)), None, run)
}

thread_local! {
    /// What is typed in the widgets.
    static FIELDS: RefCell<HashMap<&'static str, Entity<Field>>> = RefCell::default();
}

fn field(f: &mut Face, hint: &'static str, size: f32) -> Entity<Field> {
    let key = f.at.key;
    let known = FIELDS.with_borrow(|m| m.get(key).cloned());
    let field = known.unwrap_or_else(|| {
        let new = f.cx.new(|cx| Field::new(hint, cx).font_size(size));
        FIELDS.with_borrow_mut(|m| m.insert(key, new.clone()));
        new
    });
    // In the language in use.
    field.update(f.cx, |f, _| f.set_placeholder(hint));
    field
}

/// A field in the bar: a click takes the keyboard, Enter submits, Escape
/// empties it; both give the keyboard back.
fn input(
    f: &mut Face,
    hint: &'static str,
    size: f32,
    submit: impl Fn(&str, &mut App) -> bool + 'static,
) -> (Div, String) {
    if f.sample {
        let el = div()
            .flex_1()
            .min_w_0()
            .child(f.cut(hint, size, 500.0, f.th.dim));
        return (el, String::new());
    }
    let field = field(f, hint, size);
    let typed = field.read(f.cx).text().to_string();
    let view = Field::view(&field, f.th, f.cx);
    if !f.live {
        return (div().flex_1().min_w_0().flex().child(view), typed);
    }
    let (down, keys) = (f.ctx.host.clone(), f.ctx.host.clone());
    let typing = field.clone();
    let el = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            down.take_keyboard(window, cx);
            let field = typing.clone();
            window.defer(cx, move |window, cx| {
                field.update(cx, |f, cx| f.focus(window, cx));
            });
        })
        .on_key_down(move |e: &KeyDownEvent, _, cx| {
            let done = match e.keystroke.key.as_str() {
                "escape" => true,
                "enter" => {
                    let text = field.read(cx).text().trim().to_string();
                    !text.is_empty() && submit(&text, cx)
                }
                _ => return,
            };
            cx.stop_propagation();
            if done {
                field.update(cx, |f, cx| f.set_text("", cx));
                keys.give_keyboard_back(cx);
            }
        })
        .child(view);
    (el, typed)
}

/// A file's path, a web address, or words to search for.
fn target(q: &str, engine: &str) -> String {
    let b = q.as_bytes();
    let drive = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b"\\/".contains(&b[2]);
    let lower = q.to_ascii_lowercase();
    if drive
        || q.starts_with(r"\\")
        || lower.starts_with("https://")
        || lower.starts_with("http://")
    {
        return q.into();
    }
    let host = q.split('/').next().unwrap_or(q);
    let word = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
    };
    if !q.contains(' ') && host.contains('.') && host.split('.').all(word) {
        return format!("https://{q}");
    }
    let engine = match engine {
        "bing" => "https://www.bing.com/search?q=",
        "duckduckgo" => "https://duckduckgo.com/?q=",
        "brave" => "https://search.brave.com/search?q=",
        _ => "https://www.google.com/search?q=",
    };
    format!("{engine}{}", http::encode(q))
}

pub fn search(f: &mut Face) -> AnyElement {
    let engine = f.text("engine");
    let hint = tr("Search or open", "Rechercher ou ouvrir");
    let (el, _) = input(f, hint, 13.5, move |q, _| {
        let to = target(q, &engine);
        // A path is opened if it is there.
        let there = to.starts_with("http") || Path::new(&to).exists();
        if there {
            process::open(&to);
        }
        there
    });
    kit::tile(f.th)
        .gap(zpx(8.0))
        .px(zpx(14.0))
        .child(ui::glyph("lens", 17.0, f.th.dim))
        .child(el)
        .into_any_element()
}

/// What a command does.
enum Command {
    Action(&'static str, fn()),
    App(Installed),
}

impl Command {
    fn name(&self) -> &str {
        match self {
            Command::Action(name, _) => name,
            Command::App(a) => &a.name,
        }
    }

    fn run(&self) {
        match self {
            Command::Action(_, f) => f(),
            Command::App(a) => apps::activate(a, None),
        }
    }
}

/// Windows' actions, found by any of their words, in both languages.
fn actions() -> Vec<(&'static str, &'static [&'static str], fn())> {
    vec![
        (
            tr("Show Desktop", "Afficher le bureau"),
            &["desktop", "hide", "bureau"],
            controls::show_desktop,
        ),
        (tr("Lock", "Verrouiller"), &["lock"], controls::lock),
        (
            tr("Settings", "Paramètres"),
            &["settings", "preferences", "réglages"],
            || process::open("ms-settings:"),
        ),
        (
            tr("Task Manager", "Gestionnaire des tâches"),
            &["taskmgr", "task manager", "processes"],
            || process::open("taskmgr.exe"),
        ),
        (
            tr("File Explorer", "Explorateur de fichiers"),
            &["explorer", "files", "folders", "fichiers", "dossiers"],
            || process::open("explorer.exe"),
        ),
        (
            tr("Notifications", "Notifications"),
            &["notifications", "notification center"],
            controls::notifications,
        ),
        (
            tr("Screenshot", "Capture d'écran"),
            &["screenshot", "snip", "capture"],
            || controls::capture(Capture::Region),
        ),
        (
            tr("On-screen Keyboard", "Clavier visuel"),
            &["keyboard", "osk"],
            controls::on_screen_keyboard,
        ),
        (
            tr("Dark / Light Mode", "Mode sombre / clair"),
            &["theme", "dark", "light", "thème", "sombre", "clair"],
            controls::toggle_theme,
        ),
        (
            tr("Do Not Disturb", "Ne pas déranger"),
            &["dnd", "do not disturb", "quiet"],
            controls::toggle_quiet,
        ),
        (
            tr("Next Wallpaper", "Fond d'écran suivant"),
            &["wallpaper", "fond"],
            wallpaper::next,
        ),
    ]
}

/// The best match of what was typed: an action, then an app.
fn command(q: &str, installed: &[Installed]) -> Option<Command> {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    let all = actions();
    let by_word = all.iter().find(|a| a.1.iter().any(|w| w.starts_with(&q)));
    let action = by_word.or_else(|| all.iter().find(|a| a.0.to_lowercase().starts_with(&q)));
    if let Some((name, _, run)) = action {
        return Some(Command::Action(name, *run));
    }
    let by = |test: &dyn Fn(&str) -> bool| {
        installed
            .iter()
            .find(|a| test(&a.name.to_lowercase()))
            .cloned()
    };
    by(&|n| n.starts_with(&q))
        .or_else(|| by(&|n| n.split_whitespace().any(|w| w.starts_with(&q))))
        .or_else(|| by(&|n| n.contains(&q)))
        .map(Command::App)
}

pub fn commands(f: &mut Face) -> AnyElement {
    let hint = tr("command", "commande");
    let (el, typed) = input(f, hint, 13.0, |q, _| {
        let found = command(q, &apps::installed_apps());
        if let Some(c) = &found {
            c.run();
        }
        found.is_some()
    });
    let th = f.th;
    let found =
        (!typed.trim().is_empty()).then(|| match command(&typed, &apps::installed_apps()) {
            Some(c) => format!("→ {}", c.name()),
            None => tr("no match", "aucun résultat").into(),
        });
    let mono = "Cascadia Mono";
    kit::tile(th)
        .gap(zpx(8.0))
        .px(zpx(14.0))
        .child(
            ui::text("›", 15.0, th.green)
                .font_family(mono)
                .font_weight(gpui::FontWeight::BOLD),
        )
        .child(el.font_family(mono))
        .when_some(found, |d, s| {
            d.child(
                div()
                    .max_w(gpui::relative(0.45))
                    .flex_none()
                    .child(f.cut(s, 10.5, 600.0, th.dim)),
            )
        })
        .into_any_element()
}

pub fn screenshot_capture(f: &mut Face) -> AnyElement {
    let button = |id: &'static str, icon: &str, (bg, alpha): (u32, f32), color: u32, c: Capture| {
        let shade: Hsla = hex(bg).opacity(alpha + 0.12);
        kit::press(
            f,
            id,
            div()
                .size(zpx(36.0))
                .flex_none()
                .rounded_full()
                .bg(hex(bg).opacity(alpha))
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(icon, 18.0, hex(color))),
            move |_, _| controls::capture(c),
        )
        .when(f.live, |d| d.hover(move |s| s.bg(shade)))
    };
    kit::tile(f.th)
        .justify_center()
        .gap(zpx(if f.size == Size::Large { 14.0 } else { 6.0 }))
        .child(button(
            "window",
            "window-stack",
            (0x0a84ff, 0.22),
            0x5aa9ff,
            Capture::Window,
        ))
        .child(button(
            "region",
            "crop",
            (0x30d158, 0.20),
            0x3ddc68,
            Capture::Region,
        ))
        .child(button(
            "screen",
            "screen",
            (0xbf5af2, 0.22),
            0xc77dff,
            Capture::Screen,
        ))
        .into_any_element()
}

/// The desktop's picture, edge to edge.
pub fn wallpaper_gallery(f: &mut Face) -> AnyElement {
    let th = f.th;
    let desktop = if f.sample { None } else { wallpaper::desktop() };
    let engine = desktop.as_ref().is_some_and(|d| d.engine.is_some());
    let picture = desktop.and_then(|d| d.picture.clone());
    let small = f.small();
    let badge = if engine {
        "Wallpaper Engine"
    } else {
        tr("Wallpaper of the day", "Fond d'écran du jour")
    };
    div()
        .relative()
        .size_full()
        .rounded(zpx(ITEM_R))
        .overflow_hidden()
        .bg(th.strong)
        .map(|d| match picture {
            Some((path, at)) => {
                d.child(ui::photo(Photo::File(path, at), Fit::Cover, zoomed(ITEM_R)))
            }
            None if small => d.child(ui::picture("mist", 64.0)),
            None => d.child(
                gpui::img(gpui::SharedString::from("icons/mist.svg"))
                    .size_full()
                    .rounded(zpx(ITEM_R))
                    .object_fit(gpui::ObjectFit::Cover),
            ),
        })
        .when(!small, |d| {
            d.child(
                div()
                    .absolute()
                    .left(zpx(8.0))
                    .bottom(zpx(7.0))
                    .px(zpx(7.0))
                    .py(zpx(3.0))
                    .rounded_full()
                    .bg(gpui::black().opacity(0.45))
                    .child(f.t(badge, 9.0, 600.0, 0.0, gpui::white())),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_is_opened_or_searched() {
        assert_eq!(target(r"C:\Users", "google"), r"C:\Users");
        assert_eq!(target("example.com/a", "google"), "https://example.com/a");
        assert_eq!(target("https://x.y", "google"), "https://x.y");
        assert_eq!(
            target("two words", "bing"),
            "https://www.bing.com/search?q=two%20words"
        );
        assert!(target("3.14 pi", "google").contains("google"));
    }

    #[test]
    fn commands_are_found_by_a_word_or_an_app() {
        let app = Installed::new("Visual Studio Code", "code.exe".into(), vec![]);
        let name = |q: &str| {
            command(q, std::slice::from_ref(&app)).map(|c| match c {
                Command::Action(..) => "action".to_string(),
                Command::App(a) => a.name,
            })
        };
        assert_eq!(name("lock").as_deref(), Some("action"));
        assert_eq!(name("stud").as_deref(), Some("Visual Studio Code"));
        assert_eq!(name("zzz"), None);
        assert_eq!(name(" "), None);
    }
}
