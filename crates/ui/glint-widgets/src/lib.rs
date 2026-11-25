// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's widgets: the catalog of the gallery, their metrics, and the
//! faces of those the bar can hold.

#![forbid(unsafe_code)]

mod bar_widget;
pub mod catalog;
mod clock;
mod faces;
pub mod metrics;

pub use bar_widget::BarWidget;
pub use clock::Clock;
pub use faces::{surface, widget};

/// The Claude app, whose icon the usage widget shows.
pub const CLAUDE_APP: &str = "shell:AppsFolder\\Claude_pzs8sxrjxfjjc!Claude";
