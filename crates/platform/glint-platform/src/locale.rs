// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The language of Windows.

use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// The primary language of Windows' display language: "fr", "de", "es" or
/// "it", else "en".
pub fn system_language() -> &'static str {
    let lang = unsafe { GetUserDefaultUILanguage() };
    match lang & 0x3ff {
        0x0c => "fr",
        0x07 => "de",
        0x0a => "es",
        0x10 => "it",
        _ => "en",
    }
}
