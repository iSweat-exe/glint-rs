// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The output's volume and each app's (the volume mixer):
//! OLD/src-tauri/src/mixer.rs and controls.rs.
//!
//! The list follows Windows' mixer: System sounds first, then the apps in
//! Windows' order (rows never jump); one row per exe (a browser's processes
//! are one row), a WebView2 helper counting as the app that hosts it; without
//! Windows' own processes.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::{process, winrt};
use parking_lot::Mutex;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_DeviceDesc;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
    eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::Interface;

#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// "Speakers", "Headphones"; empty when Windows does not say.
    pub device: String,
    /// 0..1.
    pub volume: f32,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppVolume {
    /// Its exe (lowercase file name), or `SYSTEM_SOUNDS`.
    pub id: String,
    pub name: String,
    /// Its exe, for its icon.
    pub path: String,
    /// 0..1.
    pub volume: f32,
    pub muted: bool,
    /// What is heard from it right now, 0..1.
    pub peak: f32,
    /// Playing something (it is dimmed otherwise).
    pub active: bool,
}

/// The id of Windows' own sounds.
pub const SYSTEM_SOUNDS: &str = "system-sounds";

/// Inside: none when the PC has no output.
static OUTPUT: Feed<Option<Output>> = Feed::new("audio", Duration::from_millis(1000), || {
    winrt::multithreaded();
    let change = std::mem::take(&mut *MASTER.lock());
    Ok(read_output(change))
});

static APPS: Feed<Vec<AppVolume>> = Feed::new("audio-apps", Duration::from_millis(400), || {
    winrt::multithreaded();
    let changes = std::mem::take(&mut *APP_CHANGES.lock());
    Ok(read_apps(&changes.unwrap_or_default()))
});

/// What the user asked for, applied by the feed's next read: never on the
/// interface's thread, and only the last of a drag's many values.
#[derive(Clone, Copy, Default)]
struct Change {
    volume: Option<f32>,
    muted: Option<bool>,
}

static MASTER: Mutex<Change> = Mutex::new(Change {
    volume: None,
    muted: None,
});
static APP_CHANGES: Mutex<Option<HashMap<String, Change>>> = Mutex::new(None);

pub fn output() -> Option<Output> {
    OUTPUT.get().and_then(|o| (*o).clone())
}

pub fn apps() -> Option<Arc<Vec<AppVolume>>> {
    APPS.get()
}

/// Raising the volume unmutes, as in Windows' mixer.
pub fn set_master(volume: f32) {
    {
        let mut c = MASTER.lock();
        c.volume = Some(volume);
        if volume > 0.0 {
            c.muted = Some(false);
        }
    }
    OUTPUT.update(|o| {
        if let Some(o) = o {
            o.volume = volume;
            o.muted &= volume <= 0.0;
        }
    });
    OUTPUT.refresh();
}

pub fn mute_master(muted: bool) {
    MASTER.lock().muted = Some(muted);
    OUTPUT.update(|o| {
        if let Some(o) = o {
            o.muted = muted;
        }
    });
    OUTPUT.refresh();
}

pub fn set_app(id: &str, volume: f32) {
    change_app(id, |c, a| {
        c.volume = Some(volume);
        a.volume = volume;
        if volume > 0.0 {
            c.muted = Some(false);
            a.muted = false;
        }
    });
}

pub fn mute_app(id: &str, muted: bool) {
    change_app(id, |c, a| {
        c.muted = Some(muted);
        a.muted = muted;
    });
}

fn change_app(id: &str, f: impl Fn(&mut Change, &mut AppVolume)) {
    APPS.update(|apps| {
        if let Some(a) = apps.iter_mut().find(|a| a.id == id) {
            let mut changes = APP_CHANGES.lock();
            let c = changes
                .get_or_insert_default()
                .entry(id.to_string())
                .or_default();
            f(c, a);
        }
    });
    APPS.refresh();
}

/// Opens Windows' volume mixer.
pub fn open_settings() {
    process::open("ms-settings:apps-volume");
}

fn device() -> Option<IMMDevice> {
    unsafe {
        let all: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        all.GetDefaultAudioEndpoint(eRender, eConsole).ok()
    }
}

fn read_output(change: Change) -> Option<Output> {
    let device = device()?;
    unsafe {
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        if let Some(v) = change.volume {
            let _ = volume.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null());
        }
        if let Some(m) = change.muted {
            let _ = volume.SetMute(m, std::ptr::null());
        }
        let name = device
            .OpenPropertyStore(STGM_READ)
            .and_then(|s| s.GetValue(&PKEY_Device_DeviceDesc))
            .map(|v| v.to_string())
            .unwrap_or_default();
        Some(Output {
            device: name,
            // To the percent: Windows' own rounding must not look like a change.
            volume: (volume.GetMasterVolumeLevelScalar().ok()? * 100.0).round() / 100.0,
            muted: volume.GetMute().ok()?.as_bool(),
        })
    }
}

/// One app's stream, as read from Windows.
struct Session {
    app: AppVolume,
    volume: ISimpleAudioVolume,
}

fn sessions() -> Vec<Session> {
    let list = || unsafe {
        let manager: IAudioSessionManager2 = device()?.Activate(CLSCTX_ALL, None).ok()?;
        manager.GetSessionEnumerator().ok()
    };
    let Some(list) = list() else {
        return Vec::new();
    };
    let count = unsafe { list.GetCount() }.unwrap_or(0);
    // Asked once for all the sessions, and only if one needs it.
    let mut parents = None;
    (0..count)
        .filter_map(|i| unsafe { list.GetSession(i) }.ok())
        .filter_map(|c| session(&c, &mut parents))
        .collect()
}

type Parents = Option<HashMap<u32, u32>>;

fn session(control: &IAudioSessionControl, parents: &mut Parents) -> Option<Session> {
    unsafe {
        let state = control.GetState().ok()?;
        if state == AudioSessionStateExpired {
            return None;
        }
        let more: IAudioSessionControl2 = control.cast().ok()?;
        let volume: ISimpleAudioVolume = control.cast().ok()?;
        let mut app = AppVolume {
            id: SYSTEM_SOUNDS.into(),
            name: String::new(),
            path: String::new(),
            volume: (volume.GetMasterVolume().ok()? * 100.0).round() / 100.0,
            muted: volume.GetMute().ok()?.as_bool(),
            peak: control
                .cast::<IAudioMeterInformation>()
                .and_then(|m| m.GetPeakValue())
                .unwrap_or(0.0),
            active: state == AudioSessionStateActive,
        };
        // S_OK: the session is Windows' sounds; S_FALSE: it is not.
        if more.IsSystemSoundsSession().0 != 0 {
            app.path = host_exe(more.GetProcessId().ok()?, parents)?;
            if is_windows_process(&app.path) {
                return None;
            }
            app.id = process::file_key(&app.path);
            let display = control.GetDisplayName().ok().and_then(|p| {
                let s = p.to_string().ok();
                CoTaskMemFree(Some(p.0 as _));
                // A resource ("@%SystemRoot%\..."): not a name.
                s.filter(|s| !s.is_empty() && !s.starts_with('@'))
            });
            app.name = display.unwrap_or_else(|| process::display_name(&app.path));
        }
        Some(Session { app, volume })
    }
}

/// In the Windows folder: a part of Windows, not an app.
fn is_windows_process(path: &str) -> bool {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let folder = windir.trim_end_matches('\\').to_ascii_lowercase();
    path.to_ascii_lowercase()
        .starts_with(&format!("{folder}\\"))
}

/// The exe whose sound this is: a WebView2 helper's belongs to the app that
/// started it (past nested helpers).
fn host_exe(pid: u32, parents: &mut Parents) -> Option<String> {
    let webview = |p: &str| p.to_ascii_lowercase().ends_with("msedgewebview2.exe");
    let path = process::exe(pid)?;
    if !webview(&path) {
        return Some(path);
    }
    let parents = parents.get_or_insert_with(|| {
        process::all()
            .into_iter()
            .map(|p| (p.pid, p.parent))
            .collect()
    });
    let mut at = pid;
    for _ in 0..8 {
        let Some(&parent) = parents.get(&at) else {
            break;
        };
        let Some(p) = process::exe(parent) else { break };
        if !webview(&p) {
            return Some(p);
        }
        at = parent;
    }
    Some(path)
}

fn read_apps(changes: &HashMap<String, Change>) -> Vec<AppVolume> {
    let mut list = sessions();
    for s in &mut list {
        let Some(c) = changes.get(&s.app.id) else {
            continue;
        };
        unsafe {
            if let Some(v) = c.volume {
                let _ = s
                    .volume
                    .SetMasterVolume(v.clamp(0.0, 1.0), std::ptr::null());
                s.app.volume = v;
            }
            if let Some(m) = c.muted {
                let _ = s.volume.SetMute(m, std::ptr::null());
                s.app.muted = m;
            }
        }
    }
    group(list.into_iter().map(|s| s.app))
}

/// One row per exe, where its first session is; System sounds first.
fn group(list: impl Iterator<Item = AppVolume>) -> Vec<AppVolume> {
    let mut rows: Vec<AppVolume> = Vec::new();
    for a in list {
        match rows.iter_mut().find(|r| r.id == a.id) {
            // Muted only if all are; the loudest setting and peak.
            Some(row) => {
                row.muted &= a.muted;
                row.volume = row.volume.max(a.volume);
                row.peak = row.peak.max(a.peak);
                row.active |= a.active;
            }
            None => rows.push(a),
        }
    }
    rows.sort_by_key(|r| r.id != SYSTEM_SOUNDS);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, volume: f32, muted: bool, peak: f32, active: bool) -> AppVolume {
        AppVolume {
            id: id.into(),
            name: id.into(),
            path: format!("C:\\{id}"),
            volume,
            muted,
            peak,
            active,
        }
    }

    #[test]
    fn one_row_per_app_even_with_several_processes() {
        let rows = group(
            [
                app("chrome.exe", 0.5, false, 0.1, true),
                app("chrome.exe", 0.8, false, 0.4, false),
                app("spotify.exe", 1.0, false, 0.0, true),
            ]
            .into_iter(),
        );
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].volume, rows[0].peak), (0.8, 0.4));
        assert!(rows[0].active);
    }

    #[test]
    fn muted_only_when_every_session_is() {
        let two = |m| [app("a", 1.0, true, 0.0, true), app("a", 1.0, m, 0.0, true)];
        assert!(!group(two(false).into_iter())[0].muted);
        assert!(group(two(true).into_iter())[0].muted);
    }

    #[test]
    fn windows_order_with_system_sounds_first() {
        let rows = group(
            [
                "zoom.exe",
                "spotify.exe",
                SYSTEM_SOUNDS,
                "zoom.exe",
                "brave.exe",
            ]
            .map(|id| app(id, 1.0, false, 0.0, true))
            .into_iter(),
        );
        let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, [SYSTEM_SOUNDS, "zoom.exe", "spotify.exe", "brave.exe"]);
    }

    #[test]
    fn windows_own_processes_are_not_apps() {
        assert!(is_windows_process(r"C:\Windows\System32\audiodg.exe"));
        assert!(!is_windows_process(r"C:\WindowsTools\app.exe"));
        assert!(!is_windows_process(
            r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic\Spotify.exe"
        ));
    }

    /// Reads this PC: `cargo test -p glint-media -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        winrt::multithreaded();
        println!("{:?}", read_output(Change::default()));
        for a in read_apps(&HashMap::new()) {
            println!("{a:?}");
        }
    }
}
