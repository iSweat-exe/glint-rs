// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A chart the pointer can read (ChartTip.tsx `useChartTip`, `samplePos`): over
//! it, a bubble beside the pointer says what the point under it says.

use std::cell::Cell;
use std::rc::Rc;

use glint_ui::bubble::{self, Bubble};
use gpui::{
    App, Bounds, Div, ElementId, InteractiveElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, Window, canvas, div, px,
};

use crate::face::Face;

/// What a chart says at a place across it (0..1): a dim title and the text,
/// or nothing there.
pub type Said = Option<(Option<String>, String)>;

/// Fractional position (0..n-1) at `t` across a chart of `n` samples.
pub fn sample_pos(t: f32, n: usize) -> f32 {
    t.clamp(0.0, 1.0) * n.saturating_sub(1) as f32
}

/// The value at fractional position `pos`, between its two neighbours
/// (ChartTip.tsx `lerpAt`).
pub fn lerp_at(values: &[f32], pos: f32) -> f32 {
    match values {
        [] => 0.0,
        [only] => *only,
        _ => {
            let lo = (pos.floor().max(0.0) as usize).min(values.len() - 2);
            values[lo] + (values[lo + 1] - values[lo]) * (pos - lo as f32).clamp(0.0, 1.0)
        }
    }
}

/// The layer to put over a chart (a child of the box that holds it, which is
/// `relative`): it reads the pointer. Only in the bar and out of the edit mode.
pub fn probe(f: &Face, chart: &str, read: impl Fn(f32) -> Said + 'static) -> Option<Stateful<Div>> {
    if !f.live {
        return None;
    }
    let owner = format!("{}:{chart}", f.at.key);
    let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let seen = bounds.clone();
    let (moving, leaving) = (owner.clone(), owner.clone());
    Some(
        div()
            .id(ElementId::Name(format!("probe-{owner}").into()))
            .absolute()
            // The pointer is read a little above and below the chart too.
            .top(px(-6.0))
            .bottom(px(-6.0))
            .left_0()
            .right_0()
            .cursor_crosshair()
            .child(
                canvas(move |b: Bounds<Pixels>, _, _| seen.set(b), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .on_mouse_move(move |e, window: &mut Window, _: &mut App| {
                let b = bounds.get();
                let w = f32::from(b.size.width);
                if w <= 0.0 {
                    return;
                }
                let t = (f32::from(e.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                let changed = match read(t) {
                    Some((title, text)) => bubble::show(Bubble {
                        owner: moving.clone(),
                        at: e.position,
                        t,
                        title,
                        text,
                        small: false,
                    }),
                    None => bubble::clear_of(&moving),
                };
                if changed {
                    window.refresh();
                }
            })
            .on_hover(move |on, window, _| {
                if !*on && bubble::clear_of(&leaving) {
                    window.refresh();
                }
            }),
    )
}

/// Where the pointer is over the chart (0..1), if it is.
pub fn hot(f: &Face, chart: &str) -> Option<f32> {
    if !f.live {
        return None;
    }
    bubble::hot(&format!("{}:{chart}", f.at.key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_between_samples() {
        assert_eq!(sample_pos(0.0, 5), 0.0);
        assert_eq!(sample_pos(1.0, 5), 4.0);
        assert_eq!(sample_pos(0.5, 5), 2.0);
        assert_eq!(sample_pos(2.0, 5), 4.0, "clamped");
        assert_eq!(sample_pos(0.5, 0), 0.0);
    }

    #[test]
    fn a_value_is_read_between_neighbours() {
        let v = [0.0, 10.0, 30.0];
        assert_eq!(lerp_at(&v, 0.0), 0.0);
        assert_eq!(lerp_at(&v, 0.5), 5.0);
        assert_eq!(lerp_at(&v, 1.5), 20.0);
        assert_eq!(lerp_at(&v, 2.0), 30.0);
        assert_eq!(lerp_at(&v, 9.0), 30.0, "past the end");
        assert_eq!(lerp_at(&[7.0], 0.4), 7.0);
        assert_eq!(lerp_at(&[], 0.4), 0.0);
    }
}
