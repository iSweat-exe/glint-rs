// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The contract between the dock and the views it shows: the menus and
//! panels that exist, what a view receives (`Ctx`), what it can ask for
//! (`DockHost`), and the live settings.

#![forbid(unsafe_code)]

mod context;
mod menu_kind;
mod panel_kind;
mod settings;

pub use context::{Ctx, DockHost, Dragged, view};
pub use menu_kind::MenuKind;
pub use panel_kind::PanelKind;
pub use settings::Settings;
