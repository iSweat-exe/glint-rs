// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The design system: the theme's colours, text, icons, layouts and
//! controls, drawn the same way everywhere. Metrics follow the previous
//! app's widget kit (OLD/src/components/widget-kit, Settings.module.css).

#![forbid(unsafe_code)]

pub mod access;
mod app_tile;
pub mod bubble;
mod controls;
mod layout;
pub mod paint;
mod photo;
mod text;
mod theme;
mod tracked;
mod zoom;

pub use app_tile::{app_tile, drop_unseen_icons, icons_frame};
pub use controls::*;
pub use layout::*;
pub use photo::{Fit, Photo, drop_unseen_photos, photo};
pub use text::*;
pub use theme::Theme;
pub use tracked::*;
pub use zoom::{zoom, zoomed, zpx};
