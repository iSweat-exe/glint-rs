// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The large panels widgets open, and the system tray's popover. Each is a
//! GPUI view, in its own file. The menu around it (place, size, motion,
//! glass) is glint-dock's.

#![forbid(unsafe_code)]
#![cfg(windows)]

mod ai;
mod audio;
mod calendar;
mod clipboard;
mod clock;
mod home;
mod kit;
mod media;
mod osu;
mod posthog;
mod screen_time;
mod scrollbar;
mod system;
mod tray;
mod wallpaper;
mod weather;
mod welcome;
mod whats_new;

use glint_host::{Ctx, PanelKind, view};
use glint_ui::Theme;
use gpui::{AnyView, App, ParentElement as _, Styled as _, div, px};

pub use tray::Tray;
pub use welcome::{SIZE as WELCOME_SIZE, Welcome};
pub use whats_new::{WhatsNew, size as whats_new_size};

/// The view of a panel.
pub fn panel(kind: PanelKind, ctx: &Ctx, cx: &mut App) -> AnyView {
    match kind {
        PanelKind::Calendar => view(ctx, cx, calendar::Panel::new).into(),
        PanelKind::ScreenTime => view(ctx, cx, screen_time::Panel::new).into(),
        PanelKind::Media => view(ctx, cx, media::Panel::new).into(),
        PanelKind::Clock => view(ctx, cx, clock::Panel::new).into(),
        PanelKind::Weather => view(ctx, cx, weather::Panel::new).into(),
        PanelKind::System => view(ctx, cx, system::Panel::new).into(),
        PanelKind::Osu => view(ctx, cx, osu::Panel::new).into(),
        PanelKind::Ai => view(ctx, cx, ai::Panel::new).into(),
        PanelKind::Wallpaper => view(ctx, cx, wallpaper::Panel::new).into(),
        PanelKind::Audio => view(ctx, cx, audio::Panel::new).into(),
        PanelKind::Clipboard => view(ctx, cx, clipboard::Panel::new).into(),
        PanelKind::Home => view(ctx, cx, home::Panel::new).into(),
        PanelKind::PostHog => view(ctx, cx, posthog::Panel::new).into(),
    }
}

/// A widget panel's frame: padding, its title.
fn frame(kind: PanelKind, th: &Theme) -> gpui::Div {
    // Popover.module.css: body padding 14; title 13/600, centred.
    div()
        .size_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_color(th.fg)
        .child(glint_ui::panel_header(kind.title(), th))
}
