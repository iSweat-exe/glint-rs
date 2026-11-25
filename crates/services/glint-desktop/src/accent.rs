// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The wallpaper's main colour, for "Accent from wallpaper".
//! TODO(port): OLD/src-tauri/src/accent.rs (`wallpaper_accent`).

/// None: the picture has no clear colour (the chosen accent is used).
pub fn wallpaper_accent() -> Option<u32> {
    Some(0xe8743b)
}
