// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar's metrics: a widget is N units of
//! 64 px with 8 px between (`N*64 + (N-1)*8`) on a tile of radius 18; apps sit
//! in 52 px slots with 46 px icons; the bar is 80 px tall with 26 px corners,
//! 8 px around its content (4 or 14 by the padding setting).

pub const UNIT: f32 = 64.0;
pub const GAP: f32 = 8.0;
pub const APP_ICON: f32 = 46.0;
/// A widget's tile (`--r-item`).
pub const ITEM_R: f32 = 18.0;

/// The width of a widget of `units`.
pub fn width(units: u32) -> f32 {
    let n = units as f32;
    n * UNIT + (n - 1.0) * GAP
}

/// The bar's metrics at a size (Settings › Dock): `normal` as above; `small`
/// at 75 %; `full` from edge to edge, against the screen's, square, and as
/// low as `small`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// What everything in the bar is multiplied by.
    pub k: f32,
    pub full: bool,
    pub unit: f32,
    pub gap: f32,
    pub pad: f32,
    pub app_slot: f32,
    pub app_icon: f32,
    pub height: f32,
    pub radius: f32,
    /// Between the bar and the screen's edge.
    pub margin: f32,
}

impl Metrics {
    /// `room`: the space between icons, -1 compact, 0 normal, 1 large.
    /// `margin_in`: between the content and the bar's edge, -1 small,
    /// 0 normal, 1 spacious.
    pub fn new(small: bool, full: bool, room: i8, margin_in: i8) -> Self {
        let k = if small || full { 0.75 } else { 1.0 };
        let (gap, slot) = match room.signum() {
            -1 => (4.0, 48.0),
            1 => (14.0, 62.0),
            _ => (GAP, 52.0),
        };
        // A full-width bar is lower: less above and below.
        let pad = match (margin_in.signum(), full) {
            (-1, false) => 4.0,
            (1, false) => 14.0,
            (_, false) => GAP,
            (-1, true) => 3.0,
            (1, true) => 10.0,
            (_, true) => 6.0,
        };
        Self {
            k,
            full,
            unit: UNIT * k,
            gap: gap * k,
            pad: pad * k,
            app_slot: slot * k,
            app_icon: APP_ICON * k,
            height: (UNIT + 2.0 * pad) * k,
            // Concentric with the widgets' tiles.
            radius: if full { 0.0 } else { (ITEM_R + pad) * k },
            margin: if full { 0.0 } else { 8.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_padding_goes_all_round() {
        let sizes = [-1, 0, 1].map(|p| {
            let m = Metrics::new(false, false, 0, p);
            (m.pad, m.height, m.radius)
        });
        assert_eq!(
            sizes,
            [(4.0, 72.0, 22.0), (8.0, 80.0, 26.0), (14.0, 92.0, 32.0)]
        );
        // Smaller with the small bar, square at full width.
        assert_eq!(Metrics::new(true, false, 0, 0).height, 60.0);
        assert_eq!(Metrics::new(false, true, 0, 1).radius, 0.0);
        // And lower there.
        assert_eq!(Metrics::new(false, true, 0, 0).height, 57.0);
    }
}
