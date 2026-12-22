// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's settings: the keys of
//! `DockSettings`, their defaults and their file. The live copy the views observe is
//! `glint_host::Settings`.

#![forbid(unsafe_code)]

mod model;
pub mod storage;
pub mod transfer;

pub use glint_i18n::Language;
pub use model::*;
