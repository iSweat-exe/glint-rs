// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar shows besides widgets: the wallpaper, the apps and folders,
//! separators and the tray chevron.

use std::time::Instant;

use glint_apps::App;
use glint_desktop::wallpaper;
use glint_settings::{Pin, PinnedApp};
use glint_ui::{self as ui, Fit, Photo, Theme, paint, zoomed, zpx};
use glint_widgets::metrics::{APP_ICON, ITEM_R, UNIT};
use glint_widgets::{BarWidget, surface};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};

/// DockItemView.tsx `SEPARATOR_WIDTH`.
const SEPARATOR: f32 = 8.0;

/// Something of the bar that opens or does something (its anchor and hover).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Wallpaper,
    App(usize),
    Widget(BarWidget),
    Tray,
}

/// An app of the bar, or a folder of them.
#[derive(Clone, Debug, PartialEq)]
pub struct BarApp {
    /// A folder's: its id as path, its apps' exes.
    pub app: App,
    /// What a folder holds.
    pub folder: Option<Vec<PinnedApp>>,
}

/// An app as the settings keep it.
pub fn pinned(a: &App) -> PinnedApp {
    PinnedApp {
        name: a.name.clone(),
        path: a.path.clone(),
        matches: a.matches.clone(),
    }
}

/// The apps in the bar: pinned, then running ones not pinned.
pub fn bar_apps(pins: &[Pin]) -> Vec<BarApp> {
    let running = glint_apps::running_now();
    let app = |a: &PinnedApp| App::new(&a.name, a.path.clone(), a.matches.clone());
    let mut out: Vec<BarApp> = pins
        .iter()
        .map(|p| match p {
            Pin::App(a) => BarApp {
                app: app(a),
                folder: None,
            },
            Pin::Folder(f) => {
                let matches = f.apps.iter().flat_map(|a| app(a).matches).collect();
                BarApp {
                    app: App::new(&f.name, f.id.clone(), matches),
                    folder: Some(f.apps.clone()),
                }
            }
        })
        .collect();
    let exes: Vec<String> = out.iter().flat_map(|a| a.app.matches.clone()).collect();
    for a in &mut out {
        a.app = glint_apps::marked(vec![a.app.clone()], &running).remove(0);
    }
    out.extend(
        glint_apps::running_unpinned(&running, &exes)
            .into_iter()
            .map(|app| BarApp { app, folder: None }),
    );
    out
}

pub fn separator_width(k: f32) -> f32 {
    SEPARATOR * k
}

/// The wallpaper widget: the picture in use, edge to edge in its tile.
pub fn wallpaper(th: &Theme) -> AnyElement {
    let picture = wallpaper::desktop().and_then(|d| d.picture.clone());
    div()
        .relative()
        .size(zpx(UNIT))
        .rounded(zpx(ITEM_R))
        .bg(th.strong)
        .when_some(picture, |d, (path, at)| {
            d.child(ui::photo(Photo::File(path, at), Fit::Cover, zoomed(ITEM_R)))
        })
        .into_any_element()
}

/// How far an icon bounces `since` it asked for attention (px up).
pub fn bounce(since: Instant, at: Instant) -> f32 {
    const TIME: f32 = 1.3;
    let t = at.saturating_duration_since(since).as_secs_f32();
    if t >= TIME {
        return 0.0;
    }
    (t / TIME * std::f32::consts::PI * 3.0).sin().abs() * 12.0 * (1.0 - t / TIME)
}

/// An app's slot (AppIcon.module.css): the 46 px lens 4 px above the bottom of
/// the 64 px item, the running dot (4 px) 1 px from the bottom. Magnification
/// (`scale`) grows the picture only, from its base edge (`top`: the bar is at
/// the top, the base is the upper edge). `attention`: the badge.
pub fn app(
    a: &BarApp,
    scale: f32,
    slot: f32,
    top: bool,
    attention: bool,
    th: &Theme,
) -> AnyElement {
    let icon = match &a.folder {
        Some(apps) => folder(apps, scale, th),
        None => ui::app_tile(&a.app.path, &a.app.name, APP_ICON * scale),
    };
    div()
        .relative()
        .size_full()
        .flex()
        .justify_center()
        .map(|d| {
            if top {
                d.items_start().pt(zpx(9.0))
            } else {
                d.items_end().pb(zpx(9.0))
            }
        })
        .child(div().relative().child(icon).when(attention, |d| {
            d.child(
                div()
                    .absolute()
                    .top(zpx(-2.0))
                    .right(zpx(-2.0))
                    .size(zpx(13.0))
                    .rounded_full()
                    .bg(th.red)
                    .border(px(1.5))
                    .border_color(gpui::white()),
            )
        }))
        .child(
            div()
                .absolute()
                .map(|d| {
                    if top {
                        d.top(px(1.0))
                    } else {
                        d.bottom(px(1.0))
                    }
                })
                .left(px(slot * scale / 2.0 - 2.0))
                .size(px(4.0))
                .rounded_full()
                .bg(if a.app.running {
                    th.dot
                } else {
                    gpui::transparent_black()
                }),
        )
        .into_any_element()
}

/// FolderTile.tsx: the first four apps in a 2x2 grid on a frosted squircle.
fn folder(apps: &[PinnedApp], scale: f32, th: &Theme) -> AnyElement {
    let side = APP_ICON * scale;
    let mini = side * 0.36;
    div()
        .relative()
        .size(zpx(side))
        .p(zpx(side * 0.11))
        .child(paint::continuous(
            zoomed(side * 0.26),
            th.strong,
            Some(th.surface_stroke),
        ))
        .flex()
        .flex_wrap()
        .content_start()
        .gap(zpx(side * 0.06))
        .children(
            apps.iter()
                .take(4)
                .map(|a| ui::app_tile(&a.path, &a.name, mini)),
        )
        .into_any_element()
}

/// The separator item: 1.5 px, 56 % of the item's height.
pub fn separator(th: &Theme) -> AnyElement {
    div()
        .w(zpx(SEPARATOR))
        .h(zpx(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(1.5))
                .h(zpx(UNIT * 0.56))
                .rounded(px(1.0))
                .bg(th.line),
        )
        .into_any_element()
}

/// The tray widget: its chevron (20 px, stroke 2), secondary, on its tile.
pub fn chevron(th: &Theme) -> AnyElement {
    div()
        .relative()
        .size(zpx(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(surface(th))
        .child(ui::glyph("tray-chevron", 20.0, th.dim))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn icons_bounce_then_rest() {
        let now = Instant::now();
        assert_eq!(bounce(now, now), 0.0);
        assert!(bounce(now, now + Duration::from_millis(220)) > 5.0);
        assert_eq!(bounce(now, now + Duration::from_secs(2)), 0.0);
    }
}
