//! `media` provider: what is playing, from the Windows system media transport
//! controls (SMTC) — the same source as the volume flyout. Works with any app
//! that publishes a media session: Spotify, browsers (YouTube…), media players.
//!
//! Snapshots stay small: the cover art is fetched once per track and served
//! by `media_artwork`, keyed by `artKey` in the snapshot.

use std::sync::OnceLock;
use std::time::Duration;

use base64::Engine;
use parking_lot::Mutex;
use serde_json::{Value, json};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::Interface;
use windows_future::IAsyncOperation;

use super::Provider;

type R<T> = windows::core::Result<T>;

/// FILETIME epoch (1601) → Unix epoch, in 100 ns ticks.
const EPOCH_DIFF: i64 = 116_444_736_000_000_000;

fn manager() -> R<Manager> {
    static M: OnceLock<Mutex<Option<Manager>>> = OnceLock::new();
    let cell = M.get_or_init(|| Mutex::new(None));
    let mut m = cell.lock();
    if let Some(existing) = m.as_ref() {
        return Ok(existing.clone());
    }
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let fresh = Manager::RequestAsync()?.get()?;
    // Windows tells us when the current app or the set of apps changes;
    // each session tells us about its track, play state and position.
    let wake = || super::wake("media");
    let _ = fresh.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        wake();
        Ok(())
    }));
    let _ = fresh.SessionsChanged(&TypedEventHandler::new(
        move |m: windows_core::Ref<Manager>, _| {
            if let Some(m) = m.as_ref() {
                hook_sessions(m);
            }
            wake();
            Ok(())
        },
    ));
    hook_sessions(&fresh);
    *m = Some(fresh.clone());
    Ok(fresh)
}

/// A session and its three handler tokens.
type Hooked = (Session, i64, i64, i64);

/// Sessions we listen to, with their handler tokens (dropped when they go).
fn hooked() -> &'static Mutex<Vec<Hooked>> {
    static H: OnceLock<Mutex<Vec<Hooked>>> = OnceLock::new();
    H.get_or_init(|| Mutex::new(Vec::new()))
}

fn hook_sessions(m: &Manager) {
    let mut h = hooked().lock();
    for (s, a, b, c) in h.drain(..) {
        let _ = s.RemoveMediaPropertiesChanged(a);
        let _ = s.RemovePlaybackInfoChanged(b);
        let _ = s.RemoveTimelinePropertiesChanged(c);
    }
    for s in all_sessions(m) {
        let w = || super::wake("media");
        let a = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            w();
            Ok(())
        }));
        let b = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            w();
            Ok(())
        }));
        let c = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
            w();
            Ok(())
        }));
        if let (Ok(a), Ok(b), Ok(c)) = (a, b, c) {
            h.push((s, a, b, c));
        }
    }
}

/// Apps the user locked Now Playing to (lower-cased friendly names, as in
/// `app_key`); empty = whatever Windows considers current.
fn sources() -> &'static Mutex<Vec<String>> {
    static S: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new()))
}

fn aumid(s: &Session) -> String {
    s.SourceAppUserModelId()
        .map(|a| a.to_string())
        .unwrap_or_default()
}

/// Stable key for an app across sessions: "spotify", "brave", "vlc".
fn app_key(aumid: &str) -> String {
    app_name(aumid).to_lowercase()
}

fn is_playing(s: &Session) -> bool {
    s.GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .map(|p| p == Status::Playing)
        .unwrap_or(false)
}

fn all_sessions(m: &Manager) -> Vec<Session> {
    let Ok(list) = m.GetSessions() else {
        return Vec::new();
    };
    (0..list.Size().unwrap_or(0))
        .filter_map(|i| list.GetAt(i).ok())
        .collect()
}

/// The session the widgets show and control: Windows' current one, or, when
/// the user locked Now Playing to some apps, the first of those playing (else
/// the first of those open). None if none of them has a session.
fn session() -> Option<Session> {
    let m = manager().ok()?;
    let allowed = sources().lock().clone();
    if allowed.is_empty() {
        return m.GetCurrentSession().ok();
    }
    let mine: Vec<Session> = all_sessions(&m)
        .into_iter()
        .filter(|s| allowed.contains(&app_key(&aumid(s))))
        .collect();
    if let Ok(cur) = m.GetCurrentSession()
        && allowed.contains(&app_key(&aumid(&cur)))
        && is_playing(&cur)
    {
        return Some(cur);
    }
    mine.iter()
        .find(|s| is_playing(s))
        .cloned()
        .or_else(|| mine.into_iter().next())
}

/// Every app with a media session right now, for the Now Playing panel.
fn players() -> Value {
    let Ok(m) = manager() else { return json!([]) };
    let mut seen = std::collections::HashSet::new();
    let list: Vec<Value> = all_sessions(&m)
        .iter()
        .filter_map(|s| {
            let id = aumid(s);
            let key = app_key(&id);
            if !seen.insert(key.clone()) {
                return None;
            }
            let props = s.TryGetMediaPropertiesAsync().ok()?.get().ok();
            Some(json!({
                "key": key,
                "app": app_name(&id),
                "title": props.as_ref().and_then(|p| p.Title().ok()).map(|t| t.to_string()).unwrap_or_default(),
                "artist": props.as_ref().and_then(|p| p.Artist().ok()).map(|t| t.to_string()).unwrap_or_default(),
                "playing": is_playing(s),
            }))
        })
        .collect();
    Value::Array(list)
}

/// Cover art of the current track.
struct Art {
    key: String,
    url: Option<String>,
    /// Reads that found no cover yet for this track.
    misses: u32,
}

/// Apps publish the title first and the cover a moment later (Spotify,
/// browsers): a track without a cover is asked again a few times.
const ART_RETRIES: u32 = 8;

fn art() -> &'static Mutex<Art> {
    static A: OnceLock<Mutex<Art>> = OnceLock::new();
    A.get_or_init(|| {
        Mutex::new(Art {
            key: String::new(),
            url: None,
            misses: 0,
        })
    })
}

fn read_thumbnail(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> R<Option<String>> {
    let Ok(thumb) = props.Thumbnail() else {
        return Ok(None);
    };
    let stream = thumb.OpenReadAsync()?.get()?;
    let size = stream.Size()? as u32;
    if size == 0 || size > 8 * 1024 * 1024 {
        return Ok(None);
    }
    let mime = stream
        .ContentType()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let reader = DataReader::CreateDataReader(&stream)?;
    reader
        .LoadAsync(size)?
        .cast::<IAsyncOperation<u32>>()?
        .get()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf)?;
    let mime = if mime.starts_with("image/") {
        mime
    } else {
        "image/png".into()
    };
    Ok(Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(buf)
    )))
}

/// "Spotify.exe" → "Spotify", "Chrome" → "Chrome", AUMIDs → last readable part.
fn app_name(aumid: &str) -> String {
    let lower = aumid.to_lowercase();
    for (needle, name) in [
        ("spotify", "Spotify"),
        ("brave", "Brave"),
        ("chrome", "Chrome"),
        ("msedge", "Edge"),
        ("firefox", "Firefox"),
        ("vlc", "VLC"),
        ("zunemusic", "Media Player"),
        ("music", "Music"),
    ] {
        if lower.contains(needle) {
            return name.into();
        }
    }
    let base = aumid.rsplit(['\\', '!']).next().unwrap_or(aumid);
    base.trim_end_matches(".exe").to_string()
}

fn snapshot_session(s: &Session) -> R<Value> {
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    let title = props.Title()?.to_string();
    let artist = props.Artist()?.to_string();
    let album = props
        .AlbumTitle()
        .map(|a| a.to_string())
        .unwrap_or_default();
    let app = s
        .SourceAppUserModelId()
        .map(|a| a.to_string())
        .unwrap_or_default();

    let info = s.GetPlaybackInfo()?;
    let playing = info.PlaybackStatus()? == Status::Playing;
    let controls = info.Controls()?;

    let tl = s.GetTimelineProperties()?;
    let start = tl.StartTime()?.Duration;
    let position = (tl.Position()?.Duration - start).max(0) / 10_000;
    let duration = (tl.EndTime()?.Duration - start).max(0) / 10_000;
    let updated = (tl.LastUpdatedTime()?.UniversalTime - EPOCH_DIFF) / 10_000;

    let key = format!("{app}|{title}|{artist}|{album}");
    let needs_art = {
        let a = art().lock();
        a.key != key || (a.url.is_none() && a.misses < ART_RETRIES)
    };
    if needs_art {
        let url = read_thumbnail(&props).unwrap_or(None);
        let mut a = art().lock();
        a.misses = if a.key == key && url.is_none() {
            a.misses + 1
        } else {
            u32::from(url.is_none())
        };
        a.key = key.clone();
        a.url = url;
    }
    // The UI fetches the cover once per artKey: a cover that arrives later
    // changes the key, so it is fetched then.
    let art_key = if art().lock().url.is_some() {
        format!("{key}|art")
    } else {
        key
    };

    Ok(json!({
        "session": {
            "title": title,
            "artist": artist,
            "album": album,
            "app": app_name(&app),
            "playing": playing,
            "positionMs": position,
            "durationMs": duration,
            "updatedAt": updated,
            "artKey": art_key,
            "canPlayPause": controls.IsPlayPauseToggleEnabled().unwrap_or(false),
            "canNext": controls.IsNextEnabled().unwrap_or(false),
            "canPrevious": controls.IsPreviousEnabled().unwrap_or(false),
            "canSeek": controls.IsPlaybackPositionEnabled().unwrap_or(false),
        }
    }))
}

pub struct MediaProvider;

impl Provider for MediaProvider {
    fn id(&self) -> &'static str {
        "media"
    }

    /// A slow safety net: changes arrive as Windows events (see `manager`).
    fn default_interval(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let mut out = match session() {
            None => json!({ "session": null }),
            Some(s) => snapshot_session(&s).map_err(|e| e.message().to_string())?,
        };
        out["players"] = players();
        out["sources"] = json!(sources().lock().clone());
        Ok(out)
    }
}

// ---------------------------------------------------------------- commands

/// Cover art of the current track (data URL), or null.
#[tauri::command]
pub fn media_artwork() -> Option<String> {
    art().lock().url.clone()
}

/// Locks Now Playing to these apps (keys from `players`); empty = any app.
#[tauri::command]
pub fn media_set_sources(apps: Vec<String>) {
    let clean: Vec<String> = apps
        .into_iter()
        .map(|a| a.trim().to_lowercase())
        .filter(|a| !a.is_empty() && a.len() <= 64)
        .take(32)
        .collect();
    *sources().lock() = clean;
}

/// play-pause | next | previous | seek (with `positionMs`).
#[tauri::command]
pub async fn media_control(action: String, position_ms: Option<u64>) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || -> R<bool> {
        let Some(s) = session() else { return Ok(false) };
        let op = match action.as_str() {
            "play-pause" => s.TryTogglePlayPauseAsync()?,
            "next" => s.TrySkipNextAsync()?,
            "previous" => s.TrySkipPreviousAsync()?,
            "seek" => s.TryChangePlaybackPositionAsync(position_ms.unwrap_or(0) as i64 * 10_000)?,
            _ => return Ok(false),
        };
        op.get()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_names_are_friendly() {
        assert_eq!(app_name("Spotify.exe"), "Spotify");
        assert_eq!(app_name("Brave"), "Brave");
        assert_eq!(
            app_name("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"),
            "Media Player"
        );
        assert_eq!(app_name(r"C:\Apps\foobar2000.exe"), "foobar2000");
    }

    /// Reads the real session of this machine: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_snapshot() {
        let v = MediaProvider.snapshot().expect("snapshot");
        let s = &v["session"];
        if s.is_null() {
            println!("no media session");
        } else {
            println!(
                "app={} playing={} title={:?} pos={}ms/{}ms art={}",
                s["app"],
                s["playing"],
                s["title"],
                s["positionMs"],
                s["durationMs"],
                media_artwork().map(|a| a.len()).unwrap_or(0)
            );
        }
    }
}
