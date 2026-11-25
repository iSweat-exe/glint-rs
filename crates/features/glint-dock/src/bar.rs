// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar shows besides widgets: the wallpaper, the apps, separators
//! and the tray chevron.

use crate::dock::sort_as;
use glint_desktop::wallpaper;
use glint_ui::{self as ui, Theme};
use glint_widgets::metrics::{APP_ICON, APP_SLOT, ITEM_R, UNIT};
use glint_widgets::{BarWidget, surface};
use gpui::{
    AnyElement, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, px,
    rgb,
};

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

/// The apps in the bar: pinned (in the saved order), then running ones not pinned.
pub fn bar_apps(order: &[String]) -> Vec<glint_apps::App> {
    let mut v = glint_apps::pinned();
    sort_as(&mut v, order, |a| &a.path);
    v.extend(glint_apps::running_unpinned());
    v
}

pub fn separator_width() -> f32 {
    SEPARATOR
}

pub fn tray_width() -> f32 {
    UNIT
}

/// The wallpaper widget: the picture in use, edge to edge in its tile.
pub fn wallpaper() -> AnyElement {
    let pics = wallpaper::gallery();
    let current = wallpaper::current();
    let (a, b) = pics
        .iter()
        .find(|p| p.index == current)
        .map_or((0x444444, 0x888888), |p| p.colors);
    div()
        .size(px(UNIT))
        .rounded(px(ITEM_R))
        .bg(linear_gradient(
            150.0,
            linear_color_stop(rgb(a), 0.0),
            linear_color_stop(rgb(b), 1.0),
        ))
        .into_any_element()
}

/// An app's slot (AppIcon.module.css): the 46 px lens 4 px above the
/// bottom of the 64 px item, the running dot (4 px) 1 px from the bottom.
/// Magnification (`scale`) grows the picture only, from its base edge.
pub fn app(a: &glint_apps::App, scale: f32, th: &Theme) -> AnyElement {
    div()
        .relative()
        .size_full()
        .flex()
        .items_end()
        .justify_center()
        .pb(px(9.0))
        .child(ui::app_tile(&a.path, &a.name, APP_ICON * scale))
        .child(
            div()
                .absolute()
                .bottom(px(1.0))
                .left(px(APP_SLOT * scale / 2.0 - 2.0))
                .size(px(4.0))
                .rounded_full()
                .bg(if a.running {
                    th.dot
                } else {
                    gpui::transparent_black()
                }),
        )
        .into_any_element()
}

/// The separator item: 1.5 px, 56 % of the item's height.
pub fn separator(th: &Theme) -> AnyElement {
    div()
        .w(px(SEPARATOR))
        .h(px(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(1.5))
                .h(px(UNIT * 0.56))
                .rounded(px(1.0))
                .bg(th.line),
        )
        .into_any_element()
}

/// The tray widget: its chevron (20 px, stroke 2), secondary, on its tile.
pub fn chevron(th: &Theme) -> AnyElement {
    div()
        .relative()
        .size(px(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(surface(th))
        .child(ui::glyph("tray-chevron", 20.0, th.dim))
        .into_any_element()
}
