// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Where the cards of the open drop go: two columns, each card in the shorter
//! one; a wide card takes both.

use glint_settings::DropWidget;

/// The open drop's body, without its shoulders.
pub(crate) const BODY: f32 = 400.0;
/// Between the body's sides and its cards.
pub(crate) const PAD: f32 = 12.0;
pub(crate) const GAP: f32 = 8.0;
/// The room of the cards.
pub(crate) const INNER: f32 = BODY - 2.0 * PAD;
/// A card of one column.
pub(crate) const HALF: f32 = (INNER - GAP) / 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub widget: DropWidget,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub(crate) fn wide(widget: DropWidget) -> bool {
    matches!(
        widget,
        DropWidget::Music | DropWidget::Ai | DropWidget::Switches
    )
}

/// The cards, each with its height, in order; and the height they take.
pub(crate) fn arrange(cards: &[(DropWidget, f32)]) -> (Vec<Placed>, f32) {
    // The next free line of each column.
    let mut columns = [0.0f32; 2];
    let placed: Vec<_> = cards
        .iter()
        .map(|&(widget, h)| {
            let (x, y, w) = if wide(widget) {
                (0.0, columns[0].max(columns[1]), INNER)
            } else if columns[0] <= columns[1] {
                (0.0, columns[0], HALF)
            } else {
                (HALF + GAP, columns[1], HALF)
            };
            if x == 0.0 {
                columns[0] = y + h + GAP;
            }
            if x > 0.0 || w == INNER {
                columns[1] = y + h + GAP;
            }
            Placed { widget, x, y, w, h }
        })
        .collect();
    let height = (columns[0].max(columns[1]) - GAP).max(0.0);
    (placed, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_cards_pair_up_and_wide_ones_take_a_row() {
        use DropWidget::{Calendar, Clock, Music, Timer, Weather};
        let (at, height) = arrange(&[
            (Clock, 70.0),
            (Weather, 70.0),
            (Music, 100.0),
            (Calendar, 160.0),
            (Timer, 100.0),
        ]);
        assert_eq!((at[0].x, at[0].y), (0.0, 0.0));
        assert_eq!((at[1].x, at[1].y), (HALF + GAP, 0.0));
        assert_eq!((at[2].x, at[2].y, at[2].w), (0.0, 70.0 + GAP, INNER));
        let under_music = 70.0 + GAP + 100.0 + GAP;
        assert_eq!((at[3].x, at[3].y), (0.0, under_music));
        assert_eq!((at[4].x, at[4].y), (HALF + GAP, under_music));
        assert_eq!(height, under_music + 160.0);
        assert_eq!(arrange(&[]).1, 0.0);
    }
}
