// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What's playing (Windows media sessions, SMTC) and its controls.
//! TODO(port): OLD/src-tauri/src/providers/media.rs (`media_control`,
//! `media_artwork`, `media_set_sources`).

use glint_core::mock;

#[derive(Clone, Debug)]
pub struct NowPlaying {
    pub title: &'static str,
    pub artist: &'static str,
    pub album: &'static str,
    pub app: &'static str,
    pub playing: bool,
    pub position_s: u32,
    pub duration_s: u32,
    /// Previous and next work.
    pub can_skip: bool,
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
        title: "i can confirm and gta 6 run but only missing the shaders to compile",
        artist: "Miroslav Georgiev",
        album: "",
        app: "Brave",
        playing: true,
        position_s: 155,
        duration_s: 238,
        can_skip: false,
        artwork: 0x1f5fd0,
    })
}

/// The apps playing media now.
pub fn players() -> Vec<NowPlaying> {
    now_playing().into_iter().collect()
}

pub fn control(c: Control) {
    mock(format_args!("media {c:?}"));
}

pub fn seek(position_s: u32) {
    mock(format_args!("media seek to {position_s} s"));
}
