//! System tray for the dock: the notification-area icons of running apps.
//!
//! Windows 11 records every tray icon under
//! `HKCU\Control Panel\NotifyIconSettings\<id>` with the owning executable
//! (`ExecutablePath`, sometimes prefixed by a known-folder GUID), its tooltip
//! and a PNG snapshot of the icon (`IconSnapshot`). We keep the entries whose
//! executable is running. Clicking one focuses that app's window, or starts the
//! executable again, which makes single-instance tray apps (Discord, Steam,
//! Spotify, OneDrive...) show their window.

use std::collections::HashSet;

use base64::Engine;
use serde::Serialize;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::ProcessStatus::EnumProcesses;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::GUID;

use crate::win;

#[derive(Serialize, Clone)]
pub struct TrayItem {
    pub name: String,
    pub path: String,
    /// PNG data URL of the icon as the tray shows it, when Windows has one.
    pub icon: Option<String>,
}

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open(parent: HKEY, sub: &str) -> Option<Key> {
    let w = win::wide(sub);
    let mut out = HKEY::default();
    let r = unsafe { RegOpenKeyExW(parent, win::pcwstr(&w), Some(0), KEY_READ, &mut out) };
    (r == ERROR_SUCCESS).then_some(Key(out))
}

fn value(key: &Key, name: &str) -> Option<Vec<u8>> {
    let w = win::wide(name);
    let mut len = 0u32;
    let mut ty = REG_VALUE_TYPE::default();
    unsafe {
        if RegQueryValueExW(
            key.0,
            win::pcwstr(&w),
            None,
            Some(&mut ty),
            None,
            Some(&mut len),
        ) != ERROR_SUCCESS
            || len == 0
        {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        if RegQueryValueExW(
            key.0,
            win::pcwstr(&w),
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr()),
            Some(&mut len),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        buf.truncate(len as usize);
        Some(buf)
    }
}

fn string(key: &Key, name: &str) -> Option<String> {
    let raw = value(key, name)?;
    let wide: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&c| c != 0)
        .collect();
    let s = String::from_utf16_lossy(&wide);
    (!s.is_empty()).then_some(s)
}

/// `{6D809377-...}\App\app.exe` -> `C:\Program Files\App\app.exe`.
fn expand_known_folder(path: &str) -> String {
    let Some(rest) = path.strip_prefix('{') else {
        return path.to_string();
    };
    let Some(end) = rest.find('}') else {
        return path.to_string();
    };
    let Ok(guid) = GUID::try_from(&rest[..end]) else {
        return path.to_string();
    };
    unsafe {
        let Ok(p) = SHGetKnownFolderPath(&guid, KF_FLAG_DEFAULT, None) else {
            return path.to_string();
        };
        let base = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        format!("{base}{}", &rest[end + 1..])
    }
}

/// Lower-cased full paths of every running process we can query.
fn running_exes() -> HashSet<String> {
    let mut pids = vec![0u32; 4096];
    let mut bytes = 0u32;
    let ok = unsafe { EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut bytes) };
    if ok.is_err() {
        return HashSet::new();
    }
    pids.truncate(bytes as usize / 4);
    pids.into_iter()
        .filter_map(win::process_exe)
        .map(|p| p.to_lowercase())
        .collect()
}

fn read_items() -> Vec<TrayItem> {
    let Some(root) = open(HKEY_CURRENT_USER, r"Control Panel\NotifyIconSettings") else {
        return vec![];
    };
    let running = running_exes();
    let own = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().to_lowercase());
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for i in 0.. {
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        let r = unsafe {
            RegEnumKeyExW(
                root.0,
                i,
                Some(windows::core::PWSTR(name.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if r != ERROR_SUCCESS {
            break;
        }
        let sub = String::from_utf16_lossy(&name[..len as usize]);
        let Some(key) = open(root.0, &sub) else {
            continue;
        };
        let Some(exe) = string(&key, "ExecutablePath").map(|p| expand_known_folder(&p)) else {
            continue;
        };
        let lower = exe.to_lowercase();
        if !running.contains(&lower)
            || own.as_deref() == Some(lower.as_str())
            || !seen.insert(lower)
        {
            continue;
        }
        let tooltip = string(&key, "InitialTooltip")
            .map(|t| t.lines().next().unwrap_or("").trim().to_string());
        let name = tooltip.filter(|t| !t.is_empty()).unwrap_or_else(|| {
            std::path::Path::new(&exe)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        let icon = value(&key, "IconSnapshot")
            .filter(|b| b.starts_with(b"\x89PNG"))
            .map(|png| {
                format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(png)
                )
            });
        out.push(TrayItem {
            name,
            path: exe,
            icon,
        });
    }
    out.sort_by_key(|t| t.name.to_lowercase());
    out
}

#[tauri::command]
pub async fn tray_items() -> Vec<TrayItem> {
    tauri::async_runtime::spawn_blocking(read_items)
        .await
        .unwrap_or_default()
}
