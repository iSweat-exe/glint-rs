// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The Clear Glass engine: captures what is under the dock and draws the
//! glass in a window of its own (`window.rs`), on a thread of its own.
//!
//! The scene comes straight
//! from the dock, in-process:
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

/// The top bar's pane of glass, beside the dock's: the same glass (`set_look`
/// is for both), its own window and thread.
pub mod bar {
    use glint_platform::HWND;

    use crate::windows_pair::BAR;
    use crate::{Surface, Target};

    pub fn start(ui: HWND, glass: HWND, on_error: impl Fn(String) + Send + 'static) {
        crate::engine::start_of(BAR, ui, glass, on_error);
    }

    pub fn stop() {
        crate::engine::stop_of(BAR);
    }

    pub fn set_surfaces(surfaces: Vec<Surface>, dpr: f32) {
        crate::scene::set_surfaces_of(BAR, surfaces, dpr);
    }

    pub fn set_target(target: Option<Target>) {
        crate::target::set_target_of(BAR, target);
    }
}
pub use pacing::{set_fps, set_motion_fps};
pub use scene::{Look, Shadow, Surface, set_look, set_slide, set_surfaces};
pub use target::{Target, set_target};
pub use window::{GlassWindow, take_focus_hotkey, take_launcher_hotkey};
