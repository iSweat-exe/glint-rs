// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Processes: their exe, its name, starting things.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, SW_SHOWNORMAL};
use windows::core::{PCWSTR, PWSTR, w};

use crate::text::{from_wide, pcwstr, wide};

/// No other Glint of this session runs; held until the process ends.
pub fn only_instance() -> bool {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    unsafe {
        // Never closed: it goes with the process.
        let mutex = CreateMutexW(None, false, w!(r"Local\GlintNativeDock"));
        mutex.is_err() || GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// The process of a window (0: none).
pub fn of_window(window: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid
}

/// The full path of a process's exe.
pub fn exe(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// A process: its id, its parent's, its exe's file name.
#[derive(Clone, Debug)]
pub struct Entry {
    pub pid: u32,
    pub parent: u32,
    pub name: String,
}

/// Every process.
pub fn all() -> Vec<Entry> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                out.push(Entry {
                    pid: e.th32ProcessID,
                    parent: e.th32ParentProcessID,
                    name: from_wide(&e.szExeFile),
                });
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// `C:\X\Brave.exe` -> `brave.exe`.
pub fn file_key(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// An exe's name as its maker wrote it ("Visual Studio Code"), else its file
/// name without extension.
pub fn display_name(path: &str) -> String {
    static CACHE: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let Ok(mut cache) = CACHE.lock() else {
        return String::new();
    };
    let cache = cache.get_or_insert_default();
    if let Some(n) = cache.get(path) {
        return n.clone();
    }
    let name = description(path)
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| {
            Path::new(path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
    // Keyed by the full path: updated apps (versioned folders) add new ones.
    if cache.len() >= 512 {
        cache.clear();
    }
    cache.insert(path.to_string(), name.clone());
    name
}

/// `FileDescription` in the exe's version information.
fn description(path: &str) -> Option<String> {
    let file = wide(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(pcwstr(&file), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(pcwstr(&file), None, size, data.as_mut_ptr() as *mut _).ok()?;
        let query = |sub: &str| -> Option<(*const u8, u32)> {
            let w = wide(sub);
            let mut ptr = std::ptr::null_mut();
            let mut len = 0u32;
            VerQueryValueW(data.as_ptr() as *const _, pcwstr(&w), &mut ptr, &mut len)
                .as_bool()
                .then_some((ptr as *const u8, len))
        };
        // The first language, then US English.
        let mut keys = Vec::new();
        if let Some((p, len)) = query("\\VarFileInfo\\Translation")
            && len >= 4
        {
            let lang = u16::from_le_bytes([*p, *p.add(1)]);
            let cp = u16::from_le_bytes([*p.add(2), *p.add(3)]);
            keys.push(format!("{lang:04x}{cp:04x}"));
        }
        keys.push("040904b0".into());
        keys.push("040904e4".into());
        for k in keys {
            if let Some((p, len)) = query(&format!("\\StringFileInfo\\{k}\\FileDescription"))
                && len > 1
            {
                let s = std::slice::from_raw_parts(p as *const u16, len as usize);
                return Some(from_wide(s).trim().to_string());
            }
        }
        None
    }
}

/// Opens a file, a folder, an app or a URI as Explorer would, on a thread of
/// its own: the shell may pump messages, which would draw the dock in the
/// middle of an update.
pub fn open(target: &str) {
    open_with(target, "");
}

pub fn open_with(target: &str, arguments: &str) {
    let (target, arguments) = (target.to_string(), arguments.to_string());
    std::thread::spawn(move || {
        crate::winrt::single_threaded();
        let (t, a) = (wide(&target), wide(&arguments));
        let r = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                pcwstr(&t),
                if arguments.is_empty() {
                    PCWSTR::null()
                } else {
                    pcwstr(&a)
                },
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        // Above 32: started.
        if r.0 as isize <= 32 {
            log::warn!("open: error {}", r.0 as isize);
        }
    });
}

/// Ends every process whose exe is called `name` (case apart), but this one,
/// and waits a little for them to be gone: how many were ended.
pub fn terminate_named(name: &str) -> usize {
    let me = std::process::id();
    let mut ended = 0;
    for p in all() {
        if p.pid == me || !p.name.eq_ignore_ascii_case(name) {
            continue;
        }
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, p.pid) {
                if TerminateProcess(h, 0).is_ok() {
                    let _ = WaitForSingleObject(h, 3000);
                    ended += 1;
                }
                let _ = CloseHandle(h);
            }
        }
    }
    ended
}

/// Whether a process whose exe is called `name` runs (this one apart).
pub fn is_running(name: &str) -> bool {
    let me = std::process::id();
    all()
        .iter()
        .any(|p| p.pid != me && p.name.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_is_known() {
        let me = std::process::id();
        let path = exe(me).unwrap();
        assert!(all().iter().any(|p| p.pid == me));
        assert!(file_key(&path).ends_with(".exe"));
        assert_eq!(exe(0), None);
    }

    #[test]
    fn exes_have_names() {
        let windir = std::env::var("WINDIR").unwrap();
        assert!(!display_name(&format!("{windir}\\explorer.exe")).is_empty());
        assert_eq!(display_name(r"C:\nowhere\Some App.exe"), "Some App");
    }
}
