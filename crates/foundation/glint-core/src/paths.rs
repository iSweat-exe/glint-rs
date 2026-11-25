// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint's folders on disk.

use std::path::PathBuf;

/// `%APPDATA%\Glint`: the settings. `None` when Windows does not say where.
pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(crate::product::NAME))
}

/// `%LOCALAPPDATA%\Glint\data`: logs, what is measured on this PC, downloads.
/// Its own folder: the installed previous app lives in `%LOCALAPPDATA%\Glint`.
pub fn local_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join(crate::product::NAME).join("data"))
}
