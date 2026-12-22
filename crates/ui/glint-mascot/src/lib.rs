// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A small pixel-art companion that walks on top of the dock: `pack.rs`
//! reads the mascots, `life.rs` says what it does, `window.rs` draws it. See
//! docs/MASCOTS.md to add one.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod life;
mod pack;
mod portrait;
mod window;

pub use pack::{Run, packs, user_folder};
pub use portrait::Portrait;
pub use window::{Mascot, Perch, engaged, open, set_perch};
