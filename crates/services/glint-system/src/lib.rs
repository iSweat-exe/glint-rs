// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The PC and this process: hardware, usage, footprint, logs.

#![cfg(windows)]

pub mod diagnostics;
pub mod hardware;
pub mod processes;
pub mod screen_time;
mod sensors;
pub mod stats;
