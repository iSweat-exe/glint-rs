// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The language of Windows.

use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// Windows' display language is French.
pub fn system_is_french() -> bool {
    // Primary language of the Windows display language (LANG_FRENCH = 0x0C).
    let lang = unsafe { GetUserDefaultUILanguage() };
    lang & 0x3ff == 0x0c
}
