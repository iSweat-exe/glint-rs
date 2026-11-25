// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The Windows desktop: taskbar, tray, wallpaper, accent, start-up.

#![cfg(windows)]

pub mod accent;
pub mod autostart;
pub mod shell;
pub mod tray;
mod tray_spy;
pub mod wallpaper;
mod wallpaper_engine;
