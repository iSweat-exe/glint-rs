// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's shapes and their motion: pure arithmetic, shared by the
//! interface and the glass so that both draw the same thing at the same time.

#![forbid(unsafe_code)]

pub mod corner;
pub mod genie;
pub mod magnify;
pub mod motion;
pub mod scroll;
pub mod spread;
