//! "Launch at startup" (Settings › General): the per-user Run key, which is
//! what Windows' Settings › Apps › Startup page and Task Manager's Startup
//! apps list and toggle. No admin rights, nothing outside HKCU.

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
    RegSetKeyValueW,
};

use crate::win;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Windows records a startup entry the user turned off in Task Manager or Settings.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "Glint";
/// The entry's name before the app was renamed: moved to `NAME` on first read.
const OLD_NAME: &str = "Open Dock";

/// The command Windows runs at sign-in: this executable, quoted.
fn command() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\"", exe.display()))
}

fn read_string(key: &str, name: &str) -> Option<String> {
    let (k, n) = (win::wide(key), win::wide(name));
    let mut size = 0u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            win::pcwstr(&k),
            win::pcwstr(&n),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .ok()
        .ok()?;
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        RegGetValueW(
            HKEY_CURRENT_USER,
            win::pcwstr(&k),
            win::pcwstr(&n),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
        .ok()
        .ok()?;
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

/// Task Manager keeps 12 bytes per entry; an odd first byte means "Disabled".
fn turned_off_by_user(name: &str) -> bool {
    let (k, n) = (win::wide(APPROVED), win::wide(name));
    let mut buf = [0u8; 12];
    let mut size = buf.len() as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            win::pcwstr(&k),
            win::pcwstr(&n),
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    read.is_ok() && size > 0 && buf[0] & 1 == 1
}

fn delete(key: &str, name: &str) {
    let (k, n) = (win::wide(key), win::wide(name));
    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, win::pcwstr(&k), win::pcwstr(&n)) };
}

/// On when Windows will start this executable at sign-in (and the user did
/// not turn it off in Task Manager since).
#[tauri::command]
pub fn autostart_get() -> bool {
    let Ok(cmd) = command() else { return false };
    if read_string(RUN, OLD_NAME).is_some() {
        // Turned off in Task Manager under the old name: it stays off.
        let wanted = !turned_off_by_user(OLD_NAME);
        delete(RUN, OLD_NAME);
        delete(APPROVED, OLD_NAME);
        if wanted && read_string(RUN, NAME).is_none() {
            let _ = autostart_set(true);
        }
    }
    read_string(RUN, NAME).is_some_and(|v| v.eq_ignore_ascii_case(&cmd))
        && !turned_off_by_user(NAME)
}

#[tauri::command]
pub fn autostart_set(enabled: bool) -> Result<bool, String> {
    if enabled {
        let cmd = win::wide(&command()?);
        let (k, n) = (win::wide(RUN), win::wide(NAME));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                win::pcwstr(&k),
                win::pcwstr(&n),
                REG_SZ.0,
                Some(cmd.as_ptr() as *const _),
                (cmd.len() * 2) as u32,
            )
            .ok()
            .map_err(|e| e.to_string())?;
        }
        // Turned off in Task Manager earlier: switching it on here means on.
        delete(APPROVED, NAME);
    } else {
        delete(RUN, NAME);
    }
    Ok(autostart_get())
}
