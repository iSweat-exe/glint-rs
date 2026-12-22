// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar's metrics: a widget is N units of
//! 64 px with 8 px between (`N*64 + (N-1)*8`) on a tile of radius 18; apps sit
//! in 52 px slots with 46 px icons; the bar is 80 px tall with 26 px corners.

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
/// at 75 %; `full` from edge to edge, against the screen's, square.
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
    pub fn new(small: bool, full: bool, room: i8) -> Self {
        let k = if small { 0.75 } else { 1.0 };
        let (gap, slot) = match room.signum() {
            -1 => (4.0, 48.0),
            1 => (14.0, 62.0),
            _ => (GAP, 52.0),
        };
        Self {
            k,
            full,
            unit: UNIT * k,
            gap: gap * k,
            pad: 8.0 * k,
            app_slot: slot * k,
            app_icon: APP_ICON * k,
            height: 80.0 * k,
            radius: if full { 0.0 } else { 26.0 * k },
            margin: if full { 0.0 } else { 8.0 },
        }
    }
}
