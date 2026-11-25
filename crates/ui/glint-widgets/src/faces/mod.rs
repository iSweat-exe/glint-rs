// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The widgets' faces in the bar, one file each.

mod app_usage;
mod audio_output;
mod cost;
mod now_playing;
mod ring;
mod session;

use glint_ui::{Theme, paint, zoomed, zpx};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div};

use crate::metrics::{ITEM_R, UNIT};
use crate::{BarWidget, Clock};

/// The tile under a widget: its fill and its hairline.
pub fn surface(th: &Theme) -> impl IntoElement {
    paint::continuous(zoomed(ITEM_R), th.surface, Some(th.surface_stroke))
}

/// A widget's face in the bar, over its tile.
/// `live`: its own buttons work.
pub fn widget(w: BarWidget, live: bool, th: &Theme, clock: &Entity<Clock>) -> AnyElement {
    let base = div()
        .relative()
        .w(zpx(w.width()))
        .h(zpx(UNIT))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(surface(th));
    match w {
        BarWidget::Session => session::face(base, th),
        BarWidget::Cost => cost::face(base, th),
        BarWidget::Usage => app_usage::face(base, th),
        BarWidget::Today => base.child(clock.clone()).into_any_element(),
        BarWidget::Audio => audio_output::face(base, th),
        BarWidget::Media => now_playing::face(base, live, th),
    }
}
