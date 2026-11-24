//! What's playing (Windows media sessions, SMTC) and its controls.
//! TODO(port): src-tauri/src/providers/media.rs (`media_control`,
//! `media_artwork`, `media_set_sources`).

use super::mock;

#[derive(Clone, Debug)]
pub struct NowPlaying {
    pub title: &'static str,
    pub artist: &'static str,
    pub album: &'static str,
    pub app: &'static str,
    pub playing: bool,
    pub position_s: u32,
    pub duration_s: u32,
    /// Placeholder artwork colour until `media_artwork` is ported.
    pub artwork: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Previous,
    PlayPause,
    Next,
}

pub fn now_playing() -> Option<NowPlaying> {
    Some(NowPlaying {
        title: "Midnight City",
        artist: "M83",
        album: "Hurry Up, We're Dreaming",
        app: "Spotify",
        playing: true,
        position_s: 97,
        duration_s: 243,
        artwork: 0x6d3bd8,
    })
}

/// Apps whose sessions the dock may show (none = all).
pub fn sources() -> Vec<&'static str> {
    vec!["Spotify", "Brave", "Media Player"]
}

pub fn control(c: Control) {
    mock(format_args!("media {c:?}"));
}

pub fn seek(position_s: u32) {
    mock(format_args!("media seek to {position_s} s"));
}
