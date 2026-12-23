// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows, behind small safe functions: the rest of the interface calls
//! these instead of Win32.

#![cfg(windows)]

pub mod access;
pub mod cover;
pub mod dialog;
pub mod frame_clock;
pub mod gpu;
pub mod http;
mod input;
pub mod locale;
pub mod memory;
mod memory_report;
mod monitor;
pub mod picture;
pub mod process;
mod region;
pub mod registry;
pub mod search_key;
pub mod secrets;
pub mod shortcut;
pub mod sqlite;
pub mod taskbar;
pub mod text;
pub mod time;
mod window;
pub mod winrt;

pub use input::{animations_enabled, cursor, idle_time, mouse_button_down};
pub use monitor::{Monitor, monitor_at, monitor_by_handle};
pub use region::{region, set_region};
pub use window::{
    activate, client_rect, contains, foreground, hwnd, move_to, prepare_overlay,
    resize_and_repaint, set_visible, window_rect,
};
pub use window::{close_window, minimize_window, show_window};
pub use window::{set_topmost, window_dragged};
pub use windows::Win32::Foundation::{HWND, POINT, RECT};
