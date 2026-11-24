//! Per-app volume (the Volume Mixer), behind the Audio Output panel.
//!
//! Every app that opened an audio stream on the default output has a
//! session (`IAudioSessionManager2`). The list follows the Windows volume
//! mixer:
//! - same order: System sounds first, then apps in the order Windows lists
//!   their sessions (no reordering while something plays, rows never jump);
//! - one row per app: sessions are grouped by executable (a browser's
//!   processes are one row) and a change applies to all of them;
//! - WebView2 helper processes count as the app that hosts them;
//! - Windows' own processes (anything under %WINDIR%: audiodg, svchost,
//!   shell hosts) are left out, as they are not apps the user runs.
//!
//! Each row carries the current peak level (`IAudioMeterInformation`) so the
//! panel shows who is actually playing.

use std::collections::HashMap;

use serde::Serialize;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eConsole,
    eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::Interface;

use crate::win;

/// The key of the Windows "System sounds" session.
const SYSTEM: &str = "system-sounds";

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppVolume {
    /// Exe key (`spotify.exe`), or `system-sounds`.
    pub key: String,
    pub name: String,
    /// Exe path, for the icon (empty for system sounds).
    pub path: String,
    /// 0..100.
    pub volume: f64,
    pub muted: bool,
    /// Current output level, 0..1.
    pub peak: f64,
    /// A stream is open right now (not only a session left from earlier).
    pub active: bool,
}

/// One session, as read from Windows.
struct Session {
    key: String,
    name: String,
    path: String,
    volume: ISimpleAudioVolume,
    level: f32,
    muted: bool,
    peak: f32,
    active: bool,
}

fn sessions() -> Result<Vec<Session>, String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| e.to_string())?;
        let dev = en
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|_| "no audio output".to_string())?;
        let manager = dev
            .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
            .map_err(|e| e.to_string())?;
        let list = manager.GetSessionEnumerator().map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for i in 0..list.GetCount().unwrap_or(0) {
            let Ok(control) = list.GetSession(i) else {
                continue;
            };
            if let Some(s) = read(&control) {
                out.push(s);
            }
        }
        Ok(out)
    }
}

unsafe fn read(control: &IAudioSessionControl) -> Option<Session> {
    unsafe {
        let state = control.GetState().ok()?;
        if state == AudioSessionStateExpired {
            return None;
        }
        let c2: IAudioSessionControl2 = control.cast().ok()?;
        let volume: ISimpleAudioVolume = control.cast().ok()?;
        let peak = control
            .cast::<IAudioMeterInformation>()
            .ok()
            .and_then(|m| m.GetPeakValue().ok())
            .unwrap_or(0.0);
        let level = volume.GetMasterVolume().ok()?;
        let muted = volume.GetMute().ok()?.as_bool();
        let active = state == AudioSessionStateActive;

        // S_OK (0) means "this is the system sounds session"; S_FALSE (1) means not.
        if c2.IsSystemSoundsSession().0 == 0 {
            return Some(Session {
                key: SYSTEM.into(),
                name: "System sounds".into(),
                path: String::new(),
                volume,
                level,
                muted,
                peak,
                active,
            });
        }
        let pid = c2.GetProcessId().ok()?;
        let path = host_exe(pid)?;
        if is_windows_process(&path) {
            return None;
        }
        let display = control.GetDisplayName().ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as _));
            // Some apps set an indirect resource string ("@%SystemRoot%\..."): not a name.
            s.filter(|s| !s.is_empty() && !s.starts_with('@'))
        });
        Some(Session {
            key: win::file_key(&path),
            name: display.unwrap_or_else(|| win::exe_display_name(&path)),
            path,
            volume,
            level,
            muted,
            peak,
            active,
        })
    }
}

/// Under the Windows folder: a part of Windows, not an app.
pub fn is_windows_process(path: &str) -> bool {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let p = path.to_ascii_lowercase();
    let w = windir.trim_end_matches('\\').to_ascii_lowercase();
    p.starts_with(&format!("{w}\\"))
}

/// The exe whose sound this is: a WebView2 helper's sound belongs to the app
/// that started it (walking up past nested helpers).
fn host_exe(pid: u32) -> Option<String> {
    let path = win::process_exe(pid)?;
    if !is_webview(&path) {
        return Some(path);
    }
    let parents = parent_map();
    let mut cur = pid;
    for _ in 0..8 {
        let Some(&parent) = parents.get(&cur) else {
            break;
        };
        let Some(p) = win::process_exe(parent) else {
            break;
        };
        if !is_webview(&p) {
            return Some(p);
        }
        cur = parent;
    }
    Some(path)
}

fn is_webview(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with("msedgewebview2.exe")
}

fn parent_map() -> HashMap<u32, u32> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    let mut map = HashMap::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return map;
        };
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                map.insert(e.th32ProcessID, e.th32ParentProcessID);
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    map
}

/// Rows from sessions, in Windows' order: one per exe, kept where its first
/// session is, System sounds first.
fn group(list: Vec<(String, String, String, f32, bool, f32, bool)>) -> Vec<AppVolume> {
    let mut order: Vec<String> = Vec::new();
    let mut by_key: HashMap<String, AppVolume> = HashMap::new();
    for (key, name, path, level, muted, peak, active) in list {
        if !by_key.contains_key(&key) {
            order.push(key.clone());
        }
        let row = by_key.entry(key.clone()).or_insert_with(|| AppVolume {
            key,
            name,
            path,
            volume: (level as f64 * 100.0).round(),
            muted,
            peak: 0.0,
            active: false,
        });
        // Several sessions: the row is muted only if all are, shows the loudest setting and peak.
        row.muted &= muted;
        row.volume = row.volume.max((level as f64 * 100.0).round());
        row.peak = row.peak.max(peak as f64);
        row.active |= active;
    }
    let mut rows: Vec<AppVolume> = order
        .into_iter()
        .filter_map(|k| by_key.remove(&k))
        .collect();
    // Stable: only moves System sounds to the top.
    rows.sort_by_key(|r| r.key != SYSTEM);
    rows
}

#[tauri::command]
pub async fn audio_apps() -> Result<Vec<AppVolume>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let list = sessions()?;
        Ok(group(
            list.into_iter()
                .map(|s| (s.key, s.name, s.path, s.level, s.muted, s.peak, s.active))
                .collect(),
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Sets the volume (0..100) and/or mute of every session of one app.
#[tauri::command]
pub async fn audio_app_set(
    key: String,
    volume: Option<f64>,
    muted: Option<bool>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut found = false;
        for s in sessions()?.into_iter().filter(|s| s.key == key) {
            found = true;
            unsafe {
                if let Some(v) = volume {
                    s.volume
                        .SetMasterVolume((v / 100.0).clamp(0.0, 1.0) as f32, std::ptr::null())
                        .map_err(|e| e.to_string())?;
                    // Raising a muted app's volume unmutes it, like the Windows mixer.
                    if v > 0.0 && muted.is_none() && s.muted {
                        let _ = s.volume.SetMute(false, std::ptr::null());
                    }
                }
                if let Some(m) = muted {
                    s.volume
                        .SetMute(m, std::ptr::null())
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        if found {
            Ok(())
        } else {
            Err(format!("{key} is no longer playing"))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(
        key: &str,
        level: f32,
        muted: bool,
        peak: f32,
        active: bool,
    ) -> (String, String, String, f32, bool, f32, bool) {
        (
            key.into(),
            key.trim_end_matches(".exe").into(),
            format!("C:\\{key}"),
            level,
            muted,
            peak,
            active,
        )
    }

    #[test]
    fn one_row_per_app_even_with_several_processes() {
        let rows = group(vec![
            s("chrome.exe", 0.5, false, 0.1, true),
            s("chrome.exe", 0.8, false, 0.4, false),
            s("spotify.exe", 1.0, false, 0.0, true),
        ]);
        assert_eq!(rows.len(), 2);
        let chrome = rows.iter().find(|r| r.key == "chrome.exe").unwrap();
        assert_eq!(chrome.volume, 80.0);
        assert!((chrome.peak - 0.4).abs() < 1e-6);
        assert!(chrome.active);
    }

    #[test]
    fn muted_only_when_every_session_is() {
        let rows = group(vec![
            s("chrome.exe", 1.0, true, 0.0, true),
            s("chrome.exe", 1.0, false, 0.0, true),
        ]);
        assert!(!rows[0].muted);
        let rows = group(vec![
            s("discord.exe", 1.0, true, 0.0, true),
            s("discord.exe", 1.0, true, 0.0, false),
        ]);
        assert!(rows[0].muted);
    }

    #[test]
    fn windows_order_with_system_sounds_first() {
        let rows = group(vec![
            s("zoom.exe", 1.0, false, 0.0, false),
            s("spotify.exe", 1.0, false, 0.2, true),
            s(SYSTEM, 1.0, false, 0.0, true),
            s("zoom.exe", 1.0, false, 0.5, true),
            s("brave.exe", 1.0, false, 0.0, true),
        ]);
        let keys: Vec<_> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(
            keys,
            [SYSTEM, "zoom.exe", "spotify.exe", "brave.exe"],
            "no reordering when an app starts playing"
        );
    }

    #[test]
    fn windows_own_processes_are_not_apps() {
        // No set_var (unsafe in Rust 2024, and tests run in parallel): WINDIR
        // is set on every Windows, and C:\Windows is the fallback anyway.
        assert!(is_windows_process(r"C:\Windows\System32\audiodg.exe"));
        assert!(is_windows_process(
            r"c:\windows\SystemApps\ShellExperienceHost_cw5n1h2txyewy\ShellExperienceHost.exe"
        ));
        assert!(!is_windows_process(
            r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic\Spotify.exe"
        ));
        assert!(
            !is_windows_process(r"C:\WindowsTools\app.exe"),
            "only the Windows folder itself"
        );
    }

    /// Lists the real sessions: `cargo test --lib mixer -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_sessions() {
        for r in tauri::async_runtime::block_on(audio_apps()).unwrap() {
            println!(
                "{:<24} {:>3}% muted={} active={} peak={:.2}",
                r.name, r.volume, r.muted, r.active, r.peak
            );
        }
    }
}
