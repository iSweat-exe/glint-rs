// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows' switches behind the system widgets: theme, notifications,
//! keyboard layout, microphone, brightness, Recycle Bin, radios, the paired
//! Bluetooth devices, ping (OLD/src-tauri/src/controls.rs, radios.rs,
//! bluetooth.rs, ping.rs).

#![cfg(windows)]

pub mod bluetooth;
mod controls;
pub mod ping;
pub mod radios;

pub use controls::*;
