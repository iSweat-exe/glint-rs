// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows, behind small safe functions: the rest of the interface calls
//! these instead of Win32.

#![cfg(windows)]

pub mod frame_clock;
mod input;
pub mod locale;
mod monitor;
mod region;
pub mod taskbar;
pub mod time;
mod window;

pub use input::{animations_enabled, cursor, mouse_button_down};
pub use monitor::{Monitor, monitor_at, monitor_by_handle};
pub use region::{region, set_region};
pub use window::{
    client_rect, contains, foreground, hwnd, move_to, prepare_overlay, set_visible, window_rect,
};
pub use windows::Win32::Foundation::{HWND, POINT, RECT};
