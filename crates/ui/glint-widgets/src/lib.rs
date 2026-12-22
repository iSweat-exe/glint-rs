// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's widgets: their catalog, their metrics, and what each draws, in
//! the bar and in the gallery.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod face;
mod faces;
pub mod kit;
pub mod metrics;
mod model;
mod probe;

pub use face::{next_redraw, take_claimed_press};
pub use faces::{stack_page, surface, widget};
pub use model::{Category, Field, Instance, Kind, Size, T, Widget, set_value, value};
