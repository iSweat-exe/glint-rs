//! Small Win32 helpers shared by the shell, apps and providers modules.

use std::path::Path;

use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::{CloseHandle, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::{PCWSTR, PWSTR};

/// Null-terminated UTF-16 buffer for Win32 calls.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn pcwstr(buf: &[u16]) -> PCWSTR {
    PCWSTR(buf.as_ptr())
}

/// Converts a raw handle (as stored in `isize`, which is `Send`) back to an HWND.
pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub handle: isize,
    /// Full monitor rectangle, physical pixels.
    pub rect: RECT,
    /// Work area (monitor minus a visible taskbar), physical pixels.
    pub work: RECT,
}

fn monitor_info(h: HMONITOR) -> Option<Monitor> {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(h, &mut mi) }
        .as_bool()
        .then_some(Monitor {
            handle: h.0 as isize,
            rect: mi.rcMonitor,
            work: mi.rcWork,
        })
}

/// The primary monitor. Multi-monitor support would select by id here.
pub fn primary_monitor() -> Option<Monitor> {
    monitor_info(unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) })
}

/// Monitor by handle; `None` if it was unplugged.
pub fn monitor_by_handle(handle: isize) -> Option<Monitor> {
    if handle == 0 {
        return None;
    }
    monitor_info(HMONITOR(handle as *mut core::ffi::c_void))
}

/// Monitor under a screen point (the nearest one if the point is off-screen).
pub fn monitor_at(x: i32, y: i32) -> Option<Monitor> {
    use windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST;
    monitor_info(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
}

/// Effective DPI scale of a monitor (1.0 = 96 dpi): the scale the dock will
/// render at once it sits on that monitor.
pub fn scale_of_monitor(handle: isize) -> f64 {
    let (mut x, mut y) = (0u32, 0u32);
    let ok = unsafe {
        GetDpiForMonitor(
            HMONITOR(handle as *mut core::ffi::c_void),
            MDT_EFFECTIVE_DPI,
            &mut x,
            &mut y,
        )
    };
    if ok.is_ok() && x > 0 {
        x as f64 / 96.0
    } else {
        1.0
    }
}

/// DPI scale of a window (1.0 = 96 dpi).
pub fn scale_of(window: HWND) -> f64 {
    let dpi = unsafe { GetDpiForWindow(window) };
    if dpi == 0 { 1.0 } else { dpi as f64 / 96.0 }
}

/// Full executable path of the process that owns a window.
pub fn window_exe(window: HWND) -> Option<String> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }
    process_exe(pid)
}

pub fn process_exe(pid: u32) -> Option<String> {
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

/// Friendly name of an executable: its version-info FileDescription
/// ("Visual Studio Code"), else the file name without extension. Cached.
pub fn exe_display_name(path: &str) -> String {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static CACHE: OnceLock<parking_lot::Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(n) = cache.lock().get(path) {
        return n.clone();
    }
    let name = file_description(path)
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| {
            Path::new(path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
    let mut cache = cache.lock();
    // Keyed by full path: updated apps (versioned folders) add new ones forever.
    if cache.len() >= 512 {
        cache.clear();
    }
    cache.insert(path.to_string(), name.clone());
    name
}

fn file_description(path: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
    };
    let wpath = wide(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(pcwstr(&wpath), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(pcwstr(&wpath), None, size, data.as_mut_ptr() as *mut _).ok()?;
        let query = |sub: &str| -> Option<(*const u8, u32)> {
            let w = wide(sub);
            let mut ptr = std::ptr::null_mut();
            let mut len = 0u32;
            VerQueryValueW(data.as_ptr() as *const _, pcwstr(&w), &mut ptr, &mut len)
                .as_bool()
                .then_some((ptr as *const u8, len))
        };
        // First language/codepage pair, then the common US-English fallback.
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
                let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
                return Some(String::from_utf16_lossy(&s[..end]).trim().to_string());
            }
        }
        None
    }
}

/// Lower-cased file name of a path, used to match windows to pinned apps.
pub fn file_key(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Windows build number ("26100"), for log headers.
pub fn os_build() -> Option<String> {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let (k, n) = (
        wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
        wide("CurrentBuild"),
    );
    let mut buf = vec![0u16; 32];
    let mut size = (buf.len() * 2) as u32;
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            pcwstr(&k),
            pcwstr(&n),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
        .ok()
        .ok()?;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}
