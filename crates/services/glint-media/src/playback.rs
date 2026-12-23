// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What is playing (Windows' media sessions, as the volume flyout shows), and
//! its controls.

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::time::unix_ms;
use glint_platform::winrt::{self, wait};
use parking_lot::Mutex;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::core::Interface;
use windows_future::IAsyncOperation;

#[derive(Clone, Debug, PartialEq)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// "Spotify", "Brave".
    pub app: String,
    pub playing: bool,
    /// The position when Windows was last told it, and when that was.
    position_ms: i64,
    updated: i64,
    pub duration_s: u32,
    pub can_skip_next: bool,
    pub can_skip_previous: bool,
    pub can_seek: bool,
    /// The cover's file, as the app published it.
    pub artwork: Option<Arc<Vec<u8>>>,
}

impl NowPlaying {
    /// Where playing is now (Windows is told only now and then).
    pub fn position_s(&self) -> u32 {
        let since = if self.playing {
            (unix_ms() - self.updated).max(0)
        } else {
            0
        };
        let s = ((self.position_ms + since) / 1000) as u32;
        if self.duration_s > 0 {
            s.min(self.duration_s)
        } else {
            s
        }
    }
}

/// An app with a media session.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    /// Its name in lowercase: what the settings keep.
    pub key: String,
    pub app: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    pub playing: Option<NowPlaying>,
    pub players: Vec<Player>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Previous,
    PlayPause,
    Next,
}

/// A slow safety net: the changes come as Windows' events.
static FEED: Feed<Media> = Feed::new("media", Duration::from_secs(5), || {
    read().map_err(|e| e.message())
})
.releasing(release);

/// What is playing, and the apps that can.
pub fn media() -> Option<Arc<Media>> {
    FEED.get()
}

/// The apps to follow (their `Player::key`s); none: whatever Windows picks.
static SOURCES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn set_sources(apps: &[String]) {
    let mut sources = SOURCES.lock();
    if *sources != apps {
        *sources = apps.to_vec();
        drop(sources);
        FEED.refresh();
    }
}

pub fn control(c: Control) {
    FEED.update(|m| {
        if let (Some(np), Control::PlayPause) = (&mut m.playing, c) {
            np.position_ms = i64::from(np.position_s()) * 1000;
            np.updated = unix_ms();
            np.playing = !np.playing;
        }
    });
    act(move |s| match c {
        Control::Previous => s.TrySkipPreviousAsync(),
        Control::PlayPause => s.TryTogglePlayPauseAsync(),
        Control::Next => s.TrySkipNextAsync(),
    });
}

pub fn seek(position_s: u32) {
    FEED.update(|m| {
        if let Some(np) = &mut m.playing {
            np.position_ms = i64::from(position_s) * 1000;
            np.updated = unix_ms();
        }
    });
    act(move |s| s.TryChangePlaybackPositionAsync(i64::from(position_s) * 10_000_000));
}

/// Asks the session something, in the background.
fn act(f: impl FnOnce(&Session) -> R<IAsyncOperation<bool>> + Send + 'static) {
    std::thread::spawn(move || {
        winrt::multithreaded();
        let done = session()
            .and_then(|s| f(&s))
            .map_err(|e| e.message())
            .and_then(|op| wait(&op, LIMIT));
        if let Err(e) = done {
            log::warn!("media: {e}");
        }
        FEED.refresh();
    });
}

type R<T> = windows::core::Result<T>;

const LIMIT: Duration = Duration::from_secs(5);
/// From 1601 (Windows' clock) to 1970, in 100 ns.
const EPOCH: i64 = 116_444_736_000_000_000;

fn failed(e: String) -> windows::core::Error {
    windows::core::Error::new(windows::Win32::Foundation::E_FAIL, e)
}

/// Windows' list of sessions, and what stops listening to it.
static MANAGER: Mutex<Option<(Manager, i64, i64)>> = Mutex::new(None);

/// Nothing shows what plays: Windows stops telling.
fn release() {
    if let Some((m, current, sessions)) = MANAGER.lock().take() {
        let _ = m.RemoveCurrentSessionChanged(current);
        let _ = m.RemoveSessionsChanged(sessions);
    }
    unlisten(&mut LISTENED.lock());
}

fn manager() -> R<Manager> {
    let mut m = MANAGER.lock();
    if let Some((m, ..)) = m.as_ref() {
        return Ok(m.clone());
    }
    winrt::multithreaded();
    let new = wait(&Manager::RequestAsync()?, LIMIT).map_err(failed)?;
    // Windows tells when the current app or the apps change; each session
    // tells about its track, whether it plays, and where.
    let current = new.CurrentSessionChanged(&TypedEventHandler::new(|_, _| {
        FEED.refresh();
        Ok(())
    }));
    let changed = new.SessionsChanged(&TypedEventHandler::new(
        |m: windows::core::Ref<Manager>, _| {
            if let Some(m) = m.as_ref() {
                listen(m);
            }
            FEED.refresh();
            Ok(())
        },
    ));
    listen(&new);
    *m = Some((
        new.clone(),
        current.unwrap_or_default(),
        changed.unwrap_or_default(),
    ));
    Ok(new)
}

/// The sessions listened to, and what stops it.
type Listened = (Session, i64, i64, i64);
static LISTENED: Mutex<Vec<Listened>> = Mutex::new(Vec::new());

fn unlisten(listened: &mut Vec<Listened>) {
    for (s, a, b, c) in listened.drain(..) {
        let _ = s.RemoveMediaPropertiesChanged(a);
        let _ = s.RemovePlaybackInfoChanged(b);
        let _ = s.RemoveTimelinePropertiesChanged(c);
    }
}

fn listen(m: &Manager) {
    let mut listened = LISTENED.lock();
    unlisten(&mut listened);
    for s in sessions(m) {
        let a = s.MediaPropertiesChanged(&TypedEventHandler::new(|_, _| {
            FEED.refresh();
            Ok(())
        }));
        let b = s.PlaybackInfoChanged(&TypedEventHandler::new(|_, _| {
            FEED.refresh();
            Ok(())
        }));
        let c = s.TimelinePropertiesChanged(&TypedEventHandler::new(|_, _| {
            FEED.refresh();
            Ok(())
        }));
        if let (Ok(a), Ok(b), Ok(c)) = (a, b, c) {
            listened.push((s, a, b, c));
        }
    }
}

fn sessions(m: &Manager) -> Vec<Session> {
    let Ok(list) = m.GetSessions() else {
        return Vec::new();
    };
    (0..list.Size().unwrap_or(0))
        .filter_map(|i| list.GetAt(i).ok())
        .collect()
}

fn app_of(s: &Session) -> String {
    s.SourceAppUserModelId()
        .map(|id| app_name(&id.to_string()))
        .unwrap_or_default()
}

fn is_playing(s: &Session) -> bool {
    s.GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .is_ok_and(|p| p == Status::Playing)
}

/// The session shown: Windows' current one or, among the apps followed, the
/// first playing (else the first open).
fn session() -> R<Session> {
    let m = manager()?;
    let followed = SOURCES.lock().clone();
    let current = m.GetCurrentSession();
    if followed.is_empty() {
        return current;
    }
    let mine = |s: &Session| followed.contains(&app_of(s).to_lowercase());
    if let Ok(s) = &current
        && mine(s)
        && is_playing(s)
    {
        return current;
    }
    let list: Vec<Session> = sessions(&m).into_iter().filter(mine).collect();
    list.iter()
        .find(|s| is_playing(s))
        .or(list.first())
        .cloned()
        .ok_or_else(windows::core::Error::empty)
}

fn read() -> R<Media> {
    let m = manager()?;
    let playing = match session() {
        Ok(s) => Some(now_playing(&s)?),
        Err(_) => None,
    };
    Ok(Media {
        // A session says nothing until something was played.
        playing: playing.filter(|np| !np.title.is_empty() || np.playing),
        players: players(&m),
    })
}

fn properties(s: &Session) -> R<Properties> {
    wait(&s.TryGetMediaPropertiesAsync()?, LIMIT).map_err(failed)
}

fn players(m: &Manager) -> Vec<Player> {
    let mut out: Vec<Player> = Vec::new();
    for s in sessions(m) {
        let app = app_of(&s);
        let key = app.to_lowercase();
        if out.iter().any(|p| p.key == key) {
            continue;
        }
        let p = properties(&s).ok();
        let text = |f: fn(&Properties) -> R<windows::core::HSTRING>| {
            p.as_ref()
                .and_then(|p| f(p).ok())
                .map(|s| s.to_string())
                .unwrap_or_default()
        };
        out.push(Player {
            key,
            title: text(Properties::Title),
            artist: text(Properties::Artist),
            playing: is_playing(&s),
            app,
        });
    }
    out
}

fn now_playing(s: &Session) -> R<NowPlaying> {
    let p = properties(s)?;
    let info = s.GetPlaybackInfo()?;
    let controls = info.Controls()?;
    let timeline = s.GetTimelineProperties()?;
    let start = timeline.StartTime()?.Duration;
    let end = timeline.EndTime()?.Duration;
    let mut np = NowPlaying {
        title: p.Title()?.to_string(),
        artist: p.Artist()?.to_string(),
        album: p.AlbumTitle().unwrap_or_default().to_string(),
        app: app_of(s),
        playing: info.PlaybackStatus()? == Status::Playing,
        position_ms: (timeline.Position()?.Duration - start).max(0) / 10_000,
        updated: (timeline.LastUpdatedTime()?.UniversalTime - EPOCH) / 10_000,
        duration_s: ((end - start).max(0) / 10_000_000) as u32,
        can_skip_next: controls.IsNextEnabled().unwrap_or(false),
        can_skip_previous: controls.IsPreviousEnabled().unwrap_or(false),
        can_seek: controls.IsPlaybackPositionEnabled().unwrap_or(false),
        artwork: None,
    };
    np.artwork = artwork(&np, &p);
    Ok(np)
}

/// A track's cover.
struct Artwork {
    track: String,
    file: Option<Arc<Vec<u8>>>,
    /// Reads that found none yet.
    misses: u32,
}

/// Apps publish the title first and the cover a moment later: a track
/// without one is asked again a few times.
const RETRIES: u32 = 8;

fn artwork(np: &NowPlaying, p: &Properties) -> Option<Arc<Vec<u8>>> {
    static LAST: Mutex<Artwork> = Mutex::new(Artwork {
        track: String::new(),
        file: None,
        misses: 0,
    });
    let track = format!("{}|{}|{}|{}", np.app, np.title, np.artist, np.album);
    let mut last = LAST.lock();
    if last.track != track {
        *last = Artwork {
            track,
            file: None,
            misses: 0,
        };
    }
    if last.file.is_none() && last.misses < RETRIES {
        last.file = thumbnail(p).ok().flatten().map(Arc::new);
        last.misses += u32::from(last.file.is_none());
    }
    last.file.clone()
}

fn thumbnail(p: &Properties) -> R<Option<Vec<u8>>> {
    let Ok(file) = p.Thumbnail() else {
        return Ok(None);
    };
    let stream = wait(&file.OpenReadAsync()?, LIMIT).map_err(failed)?;
    let size = stream.Size()? as u32;
    if size == 0 || size > 8 * 1024 * 1024 {
        return Ok(None);
    }
    let reader = DataReader::CreateDataReader(&stream)?;
    let load = reader.LoadAsync(size)?.cast::<IAsyncOperation<u32>>()?;
    wait(&load, LIMIT).map_err(failed)?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(Some(bytes))
}

/// "Spotify.exe" -> "Spotify"; a packaged app's id -> its last readable part.
fn app_name(id: &str) -> String {
    let lower = id.to_lowercase();
    for (part, name) in [
        ("spotify", "Spotify"),
        ("brave", "Brave"),
        ("chrome", "Chrome"),
        ("msedge", "Edge"),
        ("firefox", "Firefox"),
        ("vlc", "VLC"),
        ("zunemusic", "Media Player"),
        ("music", "Music"),
    ] {
        if lower.contains(part) {
            return name.into();
        }
    }
    let base = id.rsplit(['\\', '!']).next().unwrap_or(id);
    base.trim_end_matches(".exe").to_string()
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

    #[test]
    fn the_position_moves_while_playing_and_stays_in_the_track() {
        let mut np = NowPlaying {
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            app: String::new(),
            playing: true,
            position_ms: 10_000,
            updated: unix_ms() - 5_000,
            duration_s: 200,
            can_skip_next: false,
            can_skip_previous: false,
            can_seek: true,
            artwork: None,
        };
        assert!((15..=16).contains(&np.position_s()));
        np.duration_s = 12;
        assert_eq!(np.position_s(), 12);
        np.playing = false;
        assert_eq!(np.position_s(), 10);
    }

    /// Reads this PC: `cargo test -p glint-media -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let m = read().unwrap();
        println!("{:?}", m.players);
        println!(
            "{:?}",
            m.playing.map(|mut p| {
                let art = p.artwork.take().map(|a| a.len());
                (p, art)
            })
        );
    }
}
