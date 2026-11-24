//! Wallpaper Engine (Steam app 431960), for the Wallpaper Gallery widget.
//!
//! While `wallpaper32.exe`/`wallpaper64.exe` runs it covers the desktop
//! picture, so the widget shows its wallpaper instead: the one selected for
//! the first monitor in `config.json` (next to the running exe), with the
//! title and preview from that wallpaper's `project.json`. Pause and mute go
//! through its command line (`wallpaper64.exe -control pause`).
//!
//! Wallpaper Engine does not tell anyone whether it is paused or muted, so
//! that state is what Glint last asked for, forgotten when it restarts.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use parking_lot::Mutex;
use serde_json::Value;

const NO_WINDOW: u32 = 0x0800_0000;
/// Longest side of a still preview (physical px), like the desktop picture's.
const PREVIEW_SIZE: i32 = 640;
/// A preview file up to this size is sent as it is (GIFs stay animated);
/// larger ones become a still shell thumbnail.
const PREVIEW_RAW_MAX: u64 = 3 * 1024 * 1024;

/// The running Wallpaper Engine: its process id and executable.
fn running() -> Option<(u32, PathBuf)> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    let mut found = None;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                let end = e
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(e.szExeFile.len());
                let name = String::from_utf16_lossy(&e.szExeFile[..end]).to_ascii_lowercase();
                if name == "wallpaper64.exe" || name == "wallpaper32.exe" {
                    found = Some(e.th32ProcessID);
                    break;
                }
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    let pid = found?;
    Some((pid, PathBuf::from(crate::win::process_exe(pid)?)))
}

/// A JSON file, without the byte-order mark some editors leave.
fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// The main file of the wallpaper on the first monitor, from `config.json`:
/// `{ "<user>": { "general": { "wallpaperconfig": { "selectedwallpapers":
/// { "Monitor0": { "file": "…" } } } } } }`. Entries are per Windows user,
/// next to settings such as `?installdirectory`.
fn selected(config: &Value) -> Option<PathBuf> {
    let users = config.as_object()?;
    let me = std::env::var("USERNAME").ok();
    let mine = me.as_deref().and_then(|u| users.get(u));
    for user in mine.into_iter().chain(users.values()) {
        let Some(monitors) = user
            .pointer("/general/wallpaperconfig/selectedwallpapers")
            .and_then(Value::as_object)
        else {
            continue;
        };
        let mut names: Vec<&String> = monitors.keys().collect();
        names.sort();
        if let Some(file) = names
            .into_iter()
            .find_map(|n| monitors[n]["file"].as_str().filter(|f| !f.is_empty()))
        {
            return Some(PathBuf::from(file));
        }
    }
    None
}

struct Project {
    /// The selected file, which names the wallpaper.
    file: PathBuf,
    title: String,
    /// "scene", "video", "web"… (lower case; empty when unknown).
    kind: String,
    preview: Option<PathBuf>,
}

/// The wallpaper's folder holds its `project.json` (title, type, preview).
fn project(file: PathBuf) -> Option<Project> {
    let dir = if file.is_dir() {
        file.clone()
    } else {
        file.parent()?.to_path_buf()
    };
    let p = read_json(&dir.join("project.json")).unwrap_or(Value::Null);
    let title = p["title"]
        .as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
        .or_else(|| file.file_stem().map(|s| s.to_string_lossy().into_owned()))?;
    // Only a file name in that folder, never a path out of it.
    let named = p["preview"]
        .as_str()
        .filter(|n| {
            Path::new(n)
                .file_name()
                .is_some_and(|f| f == std::ffi::OsStr::new(n))
        })
        .map(|n| dir.join(n));
    let preview = named
        .into_iter()
        .chain(["preview.gif", "preview.jpg", "preview.png"].map(|n| dir.join(n)))
        .find(|p| p.is_file());
    Some(Project {
        file,
        title,
        kind: p["type"].as_str().unwrap_or("").to_ascii_lowercase(),
        preview,
    })
}

fn current() -> Option<(u32, PathBuf, Project)> {
    let (pid, exe) = running()?;
    let dir = exe.parent()?;
    let file = selected(&read_json(&dir.join("config.json"))?)?;
    Some((pid, exe, project(file)?))
}

/// What Glint last asked the running Wallpaper Engine (by process id) to do.
struct Playback {
    pid: u32,
    paused: bool,
    muted: bool,
}
static PLAYBACK: Mutex<Playback> = Mutex::new(Playback {
    pid: 0,
    paused: false,
    muted: false,
});

/// A new Wallpaper Engine process starts playing, with its own sound setting.
fn playback(pid: u32) -> (bool, bool) {
    let mut p = PLAYBACK.lock();
    if p.pid != pid {
        *p = Playback {
            pid,
            paused: false,
            muted: false,
        };
    }
    (p.paused, p.muted)
}

#[derive(serde::Serialize)]
pub struct WallpaperEngine {
    /// Changes with the wallpaper (its file path).
    id: String,
    title: String,
    kind: String,
    paused: bool,
    muted: bool,
}

/// The Wallpaper Engine wallpaper on the desktop, or nothing when it is not
/// running (or shows nothing): the widget then shows the desktop picture.
#[tauri::command]
pub async fn wallpaper_engine_current() -> Option<WallpaperEngine> {
    tauri::async_runtime::spawn_blocking(|| {
        let (pid, _, p) = current()?;
        let (paused, muted) = playback(pid);
        Some(WallpaperEngine {
            id: p.file.to_string_lossy().into_owned(),
            title: p.title,
            kind: p.kind,
            paused,
            muted,
        })
    })
    .await
    .ok()
    .flatten()
}

/// The wallpaper's preview as a data URL, kept until its file changes.
#[tauri::command]
pub async fn wallpaper_engine_preview() -> Option<String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (_, _, p) = current()?;
        preview(&p)
    })
    .await
    .ok()
    .flatten()
}

fn preview(p: &Project) -> Option<String> {
    use base64::Engine;
    type Stamped = Option<((PathBuf, u64, SystemTime), String)>;
    static LAST: Mutex<Stamped> = Mutex::new(None);
    // Without a preview, the shell's thumbnail of the file (a video's frame).
    let path = p.preview.clone().unwrap_or_else(|| p.file.clone());
    let meta = std::fs::metadata(&path).ok()?;
    let stamp = (path.clone(), meta.len(), meta.modified().ok()?);
    if let Some((at, url)) = LAST.lock().as_ref()
        && *at == stamp
    {
        return Some(url.clone());
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "gif" => Some("image/gif"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        _ => None,
    };
    let url = match mime {
        Some(mime) if p.preview.is_some() && meta.len() <= PREVIEW_RAW_MAX => {
            let bytes = std::fs::read(&path).ok()?;
            format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(&bytes)
            )
        }
        _ => crate::apps::thumbnail(&path.to_string_lossy(), PREVIEW_SIZE)?,
    };
    *LAST.lock() = Some((stamp, url.clone()));
    Some(url)
}

/// Pauses or plays the wallpaper, or mutes or unmutes its sound.
#[tauri::command]
pub async fn wallpaper_engine_control(action: String) -> Result<(), String> {
    if !matches!(action.as_str(), "pause" | "play" | "mute" | "unmute") {
        return Err(format!("unknown action '{action}'"));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let (pid, exe) = running().ok_or("Wallpaper Engine is not running")?;
        // A second instance hands the command to the running one and exits.
        Command::new(&exe)
            .args(["-control", &action])
            .creation_flags(NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
        playback(pid);
        let mut p = PLAYBACK.lock();
        match action.as_str() {
            "pause" => p.paused = true,
            "play" => p.paused = false,
            "mute" => p.muted = true,
            _ => p.muted = false,
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn picks_the_first_monitor_of_a_user() {
        let config = json!({
            "?installdirectory": "C:/Steam/steamapps/common/wallpaper_engine",
            "someone": { "general": { "wallpaperconfig": { "selectedwallpapers": {
                "Monitor1": { "file": "C:/w/2/b.mp4" },
                "Monitor0": { "file": "C:/w/1/a.mp4" }
            } } } }
        });
        assert_eq!(selected(&config), Some(PathBuf::from("C:/w/1/a.mp4")));
    }

    #[test]
    fn nothing_selected() {
        let config = json!({ "someone": { "general": { "wallpaperconfig": { "selectedwallpapers": { "Monitor0": { "file": "" } } } } } });
        assert_eq!(selected(&config), None);
        assert_eq!(selected(&json!({})), None);
    }
}
