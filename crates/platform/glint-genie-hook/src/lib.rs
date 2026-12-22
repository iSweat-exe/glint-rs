// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.
//
// Adapted from Muelle's `muelle-hook` (MIT, see THIRD_PARTY_NOTICES.md).

//! A `WH_CBT` hook procedure Glint installs for the whole desktop when the
//! genie's "DLL" method is chosen. It is the one notice of a minimize that
//! comes before the window is hidden, inside the minimizing program: it asks
//! Glint to put the window's picture up, and waits for that, briefly.
//!
//! Windows loads it into other programs, so it must never panic: it
//! allocates nothing and only calls Win32, whose errors it ignores.

#![cfg(windows)]

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, FindWindowW, GA_ROOT, GetAncestor, GetWindowThreadProcessId, HCBT_MINMAX,
    IsIconic, IsWindowVisible, RegisterWindowMessageW, SMTO_ABORTIFHUNG, SMTO_NORMAL,
    SW_FORCEMINIMIZE, SW_MINIMIZE, SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE, SendMessageTimeoutW,
};
use windows::core::{PCWSTR, w};

/// Glint's window for this: `glint_genie`'s `LINK_CLASS`.
const LINK_CLASS: PCWSTR = w!("GlintGenieLink");
/// The message it waits for: `glint_genie`'s `PRE_MINIMIZE`.
const PRE_MINIMIZE: PCWSTR = w!("Glint.PreMinimize");
/// The longest a minimize waits for Glint, ms: longer than the end of a
/// flight, so that one asked right then still gets its turn.
const TIMEOUT: u32 = 250;

/// The `WH_CBT` hook procedure.
///
/// # Safety
///
/// Called by Windows as a hook procedure, with the arguments it documents.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn glint_cbt_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    // `lParam`'s low word is the `SW_` command, `wParam` the window.
    if u32::try_from(code) == Ok(HCBT_MINMAX) && minimizes((l.0 & 0xFFFF) as i32) {
        // SAFETY: a window handle from Windows; every call takes a stale one.
        unsafe { tell_glint(HWND(w.0 as *mut _)) };
    }
    // SAFETY: passes the call on unchanged.
    unsafe { CallNextHookEx(None, code, w, l) }
}

fn minimizes(command: i32) -> bool {
    [
        SW_MINIMIZE,
        SW_SHOWMINIMIZED,
        SW_SHOWMINNOACTIVE,
        SW_FORCEMINIMIZE,
    ]
    .iter()
    .any(|c| c.0 == command)
}

unsafe fn tell_glint(window: HWND) {
    // SAFETY: read-only window queries and one bounded message.
    unsafe {
        // Only an app window on screen can flash.
        if GetAncestor(window, GA_ROOT) != window
            || IsIconic(window).as_bool()
            || !IsWindowVisible(window).as_bool()
        {
            return;
        }
        let Ok(glint) = FindWindowW(LINK_CLASS, PCWSTR::null()) else {
            return;
        };
        let (mut theirs, mut ours) = (0, 0);
        GetWindowThreadProcessId(glint, Some(&raw mut theirs));
        GetWindowThreadProcessId(window, Some(&raw mut ours));
        // Glint's own windows never fly.
        if theirs == 0 || theirs == ours {
            return;
        }
        let message = RegisterWindowMessageW(PRE_MINIMIZE);
        if message == 0 {
            return;
        }
        let _ = SendMessageTimeoutW(
            glint,
            message,
            WPARAM(window.0 as usize),
            LPARAM(0),
            SMTO_NORMAL | SMTO_ABORTIFHUNG,
            TIMEOUT,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_minimize_commands_ask_glint() {
        assert!(minimizes(SW_MINIMIZE.0));
        assert!(minimizes(SW_SHOWMINNOACTIVE.0));
        // SW_HIDE, SW_SHOWNORMAL, SW_RESTORE.
        assert!(![0, 1, 9].into_iter().any(minimizes));
    }
}
