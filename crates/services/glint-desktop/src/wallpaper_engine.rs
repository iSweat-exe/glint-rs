// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Wallpaper Engine (Steam), which covers the desktop's picture while it
//! runs (OLD/src-tauri/src/wallpaper_engine.rs): its wallpaper's title and
//! preview, and pausing or muting it through its command line. It does not
//! tell whether it is paused or muted: that is what Glint last asked for,
//! forgotten when it restarts.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use glint_platform::process;
use parking_lot::Mutex;
use serde_json::Value;

const NO_WINDOW: u32 = 0x0800_0000;

/// The running Wallpaper Engine: its process, its exe.
fn running() -> Option<(u32, PathBuf)> {
    let found = process::all().into_iter().find(|p| {
        p.name.eq_ignore_ascii_case("wallpaper64.exe")
            || p.name.eq_ignore_ascii_case("wallpaper32.exe")
    })?;
    Some((found.pid, PathBuf::from(process::exe(found.pid)?)))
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
    title: String,
    /// "scene", "video", "web"… (empty when unknown).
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
        title,
        kind: p["type"].as_str().unwrap_or("").to_ascii_lowercase(),
        preview,
    })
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

#[derive(Clone, Debug, PartialEq)]
pub struct Engine {
    pub title: String,
    pub kind: String,
    /// The picture that stands for it.
    pub preview: Option<PathBuf>,
    pub paused: bool,
    pub muted: bool,
}

/// What Wallpaper Engine shows; none when it does not run, or shows nothing.
pub(crate) fn current() -> Option<Engine> {
    let (pid, exe) = running()?;
    let file = selected(&read_json(&exe.parent()?.join("config.json"))?)?;
    let p = project(file)?;
    let (paused, muted) = playback(pid);
    Some(Engine {
        title: p.title,
        kind: p.kind,
        preview: p.preview,
        paused,
        muted,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Pause(bool),
    Mute(bool),
}

pub(crate) fn control(c: Control) {
    let Some((pid, exe)) = running() else { return };
    let word = match c {
        Control::Pause(true) => "pause",
        Control::Pause(false) => "play",
        Control::Mute(true) => "mute",
        Control::Mute(false) => "unmute",
    };
    // A second instance hands the command to the running one, and exits.
    if let Err(e) = Command::new(&exe)
        .args(["-control", word])
        .creation_flags(NO_WINDOW)
        .spawn()
    {
        log::warn!("wallpaper engine: {e}");
        return;
    }
    playback(pid);
    let mut p = PLAYBACK.lock();
    match c {
        Control::Pause(on) => p.paused = on,
        Control::Mute(on) => p.muted = on,
    }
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
