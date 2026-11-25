// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The product's identity.

/// The product, as shown to the user and used for its folders.
pub const NAME: &str = "Glint";
/// The company that publishes it.
pub const COMPANY: &str = "Glint";
/// The version of this build (the workspace's).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
