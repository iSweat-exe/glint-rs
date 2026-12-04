// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint: the executable. It sets up logging, the assets and the fonts, then
//! opens the dock.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

#[cfg(windows)]
fn main() {
    // The uninstaller runs this: the taskbar comes back, the dock does not start.
    if std::env::args().any(|a| a == "--restore-taskbar") {
        glint_desktop::shell::restore_taskbar_from_marker();
        return;
    }
    glint_system::stats::mark_boot();
    glint_system::diagnostics::init();
    // What an earlier Glint left on this PC, taken over once.
    for line in glint_core::migrate::run() {
        log::info!("migrate: {line}");
    }
    let moved = glint_platform::secrets::migrate_prefix("OpenDock/");
    if moved > 0 {
        log::info!("migrate: {moved} key(s) moved from OpenDock/ to Glint/");
    }
    // Two docks would fight over the taskbar, the tray and the hotkeys.
    // GLINT_SECOND=1: this one knows (development).
    let first = glint_platform::process::only_instance();
    if !first && std::env::var("GLINT_SECOND").is_err() {
        log::warn!("another Glint is running: this one ends");
        return;
    }
    if first {
        glint_desktop::tray::start();
    }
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
