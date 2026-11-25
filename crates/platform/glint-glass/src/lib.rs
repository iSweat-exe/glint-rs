// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The Clear Glass engine: captures what is under the dock and draws the
//! glass in a window of its own (`window.rs`), on a thread of its own.
//!
//! Derived from the previous app's native renderer
//! (OLD/src-tauri/src/glass). The scene comes straight from the dock,
//! in-process:
//! - `set_target`: where the dock window is (screen px), or `None` while hidden;
//! - `set_surfaces` / `set_look` / `set_slide`: the scene (the pill, open
//!   menus and panels, each with its motion).
//!
//! Capture backends (`capture/`): `composite` is the desktop window plus each
//! window under the dock, stacked on the GPU; `GLINT_GLASS` = desktop /
//! monitor / gdi selects the others. The composite backend skips every
//! window of this process, so neither the dock nor the glass window is ever
//! part of the picture.

#![cfg(windows)]

mod capture;
mod engine;
pub mod optics;
mod pacing;
mod renderer;
mod scene;
mod shaders;
mod target;
mod uniforms;
mod window;
mod windows_pair;

pub use engine::{start, stop};
pub use pacing::set_fps;
pub use scene::{Look, Shadow, Surface, set_look, set_slide, set_surfaces};
pub use target::{Target, set_target};
pub use window::{GlassWindow, take_focus_hotkey, take_launcher_hotkey};
