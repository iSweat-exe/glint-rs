// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar shows besides widgets: the apps and folders, separators.

use std::time::{Duration, Instant};

use glint_apps::App;
use glint_settings::{Pin, PinnedApp};
use glint_ui::{self as ui, Theme, paint, zoomed, zpx};
use glint_widgets::Instance;
use glint_widgets::metrics::{APP_ICON, UNIT};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};

/// DockItemView.tsx `SEPARATOR_WIDTH`.
const SEPARATOR: f32 = 8.0;

/// Something of the bar that opens or does something (its anchor and hover).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    App(usize),
    Widget(Instance),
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

/// One jump of an icon asking for attention.
pub(crate) const JUMP: f32 = 0.72;
/// How high it goes, px.
pub const JUMP_HEIGHT: f32 = 20.0;

/// How far up an icon is, `since` it asked for attention: it jumps as on
/// macOS, one jump after the other under gravity, until the app is opened.
pub fn bounce(since: Instant, at: Instant) -> f32 {
    let t = at.saturating_duration_since(since).as_secs_f32();
    let u = (t / JUMP).fract();
    4.0 * u * (1.0 - u) * JUMP_HEIGHT
}

/// How long an icon moves after a window landed in it.
pub const SWALLOW: Duration = Duration::from_millis(450);

/// How far an icon is pushed (px down) `at`, a window having landed in it at
/// `landed`: it sinks, comes up past its place, and settles.
pub fn swallow(landed: Instant, at: Instant) -> f32 {
    let Some(t) = at.checked_duration_since(landed) else {
        return 0.0;
    };
    let t = t.as_secs_f32() / SWALLOW.as_secs_f32();
    if t >= 1.0 {
        return 0.0;
    }
    (t * std::f32::consts::PI * 3.0).sin() * 11.0 * (1.0 - t) * (1.0 - t)
}

/// An app's slot (AppIcon.module.css): the 46 px lens 4 px above the bottom of
/// the 64 px item, the running dot (4 px) 1 px from the bottom. Magnification
/// (`scale`) and an arrival (`grow`, up to 1) grow the picture only, from its base edge (`top`: the bar is at
/// the top, the base is the upper edge). `attention`: the badge.
pub fn app(
    a: &BarApp,
    (scale, grow): (f32, f32),
    slot: f32,
    top: bool,
    attention: bool,
    th: &Theme,
) -> AnyElement {
    let icon = match &a.folder {
        Some(apps) => folder(apps, scale * grow, th),
        None => ui::app_tile(&a.app.path, &a.app.name, APP_ICON * scale * grow),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_landing_pushes_the_icon_down_then_up_then_rests() {
        let now = Instant::now();
        let after = |ms| swallow(now, now + Duration::from_millis(ms));
        assert_eq!(swallow(now + Duration::from_millis(10), now), 0.0);
        assert!(after(75) > 4.0);
        assert!(after(220) < -1.0);
        assert_eq!(after(450), 0.0);
    }

    #[test]
    fn an_icon_asking_for_attention_keeps_jumping() {
        let now = Instant::now();
        let after = |ms| bounce(now, now + Duration::from_millis(ms));
        assert_eq!(after(0), 0.0);
        assert!(after(360) > JUMP_HEIGHT - 0.1);
        assert!(after(720) < 0.5);
        // Still at it a minute later.
        assert!(after(60_120) > 1.0);
    }
}
