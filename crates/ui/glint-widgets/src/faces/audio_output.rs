// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Audio output (small): the volume ring.

use glint_ui::{self as ui, Theme, zpx};
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};

use super::ring::ring;
use glint_media::audio;

/// audio-output, small: a 44 px ring (stroke 4, sys blue) around the speaker.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let output = audio::output();
    let muted = output.as_ref().is_none_or(|o| o.muted);
    let volume = output.map_or(0.0, |o| if o.muted { 0.0 } else { o.volume });
    base.justify_center()
        .child(
            div()
                .relative()
                .size(zpx(44.0))
                .flex()
                .items_center()
                .justify_center()
                .child(ring(volume, ui::zoomed(4.0), th.strong, th.blue))
                .child(ui::glyph(
                    if muted { "speaker-muted" } else { "speaker" },
                    16.0,
                    th.fg,
                )),
        )
        .into_any_element()
}
