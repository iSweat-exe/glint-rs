// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows' UTF-16 text.

use windows::core::PCWSTR;

/// Null-terminated UTF-16, for Win32 calls.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The buffer must outlive the call it is passed to.
pub fn pcwstr(buf: &[u16]) -> PCWSTR {
    debug_assert!(buf.contains(&0));
    PCWSTR(buf.as_ptr())
}

/// The text of a buffer, up to its first zero.
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}
