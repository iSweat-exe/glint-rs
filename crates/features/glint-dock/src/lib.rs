// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock: its window, the bar, its menus and their motion.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod bar;
mod dock;
mod folder;
mod menus;
mod preview;
mod widget_settings;

pub use dock::open;
