// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What every Glint crate shares: the product's identity, its folders on
//! disk, live data, and the marker of services that are not ported yet.

#![forbid(unsafe_code)]

pub mod feed;
pub mod paths;
pub mod product;

/// Logs an action that a service does not perform yet (`TODO(port)`).
pub fn mock(what: impl std::fmt::Display) {
    log::info!("service (mock): {what}");
}
