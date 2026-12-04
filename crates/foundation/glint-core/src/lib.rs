// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What every Glint crate shares: the product's identity, its folders on
//! disk, live data.

#![forbid(unsafe_code)]

pub mod feed;
pub mod migrate;
pub mod paths;
pub mod polls;
pub mod product;
