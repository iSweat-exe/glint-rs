// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What each widget draws, by family.

mod ai;
mod apps;
mod battery;
mod home;
mod media;
mod online;
mod productivity;
mod switches;
mod system;
mod time;
mod timers;
mod weather;

pub(crate) use ai::*;
pub(crate) use apps::*;
pub(crate) use battery::*;
pub(crate) use home::*;
pub(crate) use media::*;
pub(crate) use online::*;
pub use productivity::stack_page;
pub(crate) use productivity::*;
pub(crate) use switches::*;
pub(crate) use system::*;
pub(crate) use time::*;
pub(crate) use timers::*;
pub(crate) use weather::*;

use glint_host::Ctx;
use glint_ui::{Theme, motion, paint, zoomed, zpx};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div};

use crate::face::Face;
use crate::metrics::{ITEM_R, UNIT};
use crate::model::Instance;

/// The tile under a widget: its fill and its hairline.
pub fn surface(th: &Theme) -> impl IntoElement {
    let (fill, stroke) = if th.tiles {
        (th.surface, Some(th.surface_stroke))
    } else {
        (gpui::transparent_black(), None)
    };
    paint::continuous(zoomed(ITEM_R), fill, stroke)
}

/// A widget. `live`: its own buttons work. `sample`: an example of it, for
/// the gallery.
pub fn widget(
    at: Instance,
    (live, sample): (bool, bool),
    th: &Theme,
    ctx: &Ctx,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut face = Face {
        at,
        size: at.size,
        live: live && !sample,
        sample,
        th,
        ctx,
        window,
        cx,
    };
    // Its gauges glide, but not an example's.
    let el = if sample {
        (at.widget.face)(&mut face)
    } else {
        motion::scope(at.key, || (at.widget.face)(&mut face))
    };
    div()
        .relative()
        .w(zpx(at.width()))
        .h(zpx(UNIT))
        .flex_none()
        .text_color(th.fg)
        .child(el)
        .into_any_element()
}
