// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint: the executable. It sets up logging, the assets and the fonts, then
//! opens the dock.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

#[cfg(windows)]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    gpui_platform::application()
        .with_assets(glint_assets::Assets)
        .run(|cx| {
            if let Err(e) = cx.text_system().add_fonts(glint_assets::fonts()) {
                log::warn!("fonts: {e:#}");
            }
            if let Err(e) = glint_dock::open(cx) {
                log::error!("dock: {e:#}");
                cx.quit();
            }
        });
}

#[cfg(not(windows))]
compile_error!("Glint runs on Windows only (build with --target x86_64-pc-windows-msvc).");
