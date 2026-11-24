//! Glint dock, R&D: the dock without Tauri or WebView2.
//!
//! - UI: GPUI (Zed's GPU UI framework, D3D11 + DirectComposition on Windows).
//! - Clear Glass: the Tauri app's native renderer, in a window of its own
//!   right under the dock window (see glass/window.rs for why).
//!
//! Windows only. `cargo run --release` on Windows; see README.md.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Elsewhere only the pure modules build, for their tests.
#![cfg_attr(not(windows), allow(dead_code))]

mod clock;
mod corner;
mod look;
#[cfg(windows)]
mod menus;
#[cfg(windows)]
mod paint;
mod slide;
#[cfg(windows)]
mod strings;

#[cfg(windows)]
mod dock;
#[cfg(windows)]
mod glass;
#[cfg(windows)]
mod widgets;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    gpui_platform::application().run(|cx| {
        if let Err(e) = dock::open(cx) {
            log::error!("dock: {e:#}");
            cx.quit();
        }
    });
}

#[cfg(not(windows))]
fn main() {
    eprintln!("glint-dock runs on Windows only (build with --target x86_64-pc-windows-msvc).");
}
