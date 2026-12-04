// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The large panels widgets open.

use glint_i18n::t;

/// The large panels widgets open (PANEL_KINDS), in the order of their
/// titles in glint-i18n.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanelKind {
    Calendar,
    ScreenTime,
    Media,
    Clock,
    Weather,
    System,
    Osu,
    Ai,
    Wallpaper,
    Audio,
    Clipboard,
    Home,
    PostHog,
}

impl PanelKind {
    pub const ALL: [PanelKind; 13] = [
        PanelKind::Calendar,
        PanelKind::ScreenTime,
        PanelKind::Media,
        PanelKind::Clock,
        PanelKind::Weather,
        PanelKind::System,
        PanelKind::Osu,
        PanelKind::Ai,
        PanelKind::Wallpaper,
        PanelKind::Audio,
        PanelKind::Clipboard,
        PanelKind::Home,
        PanelKind::PostHog,
    ];

    pub fn title(self) -> &'static str {
        t().p.titles[self as usize]
    }

    /// Size at rest, logical px.
    pub fn size(self) -> (f32, f32) {
        match self {
            PanelKind::Calendar => (360.0, 560.0),
            PanelKind::ScreenTime => (808.0, 432.0),
            PanelKind::Media => (560.0, 357.0),
            PanelKind::Clock => (660.0, 281.0),
            PanelKind::Weather => (380.0, 560.0),
            PanelKind::System => (380.0, 560.0),
            PanelKind::Osu => (360.0, 420.0),
            PanelKind::Ai => (700.0, 661.0),
            PanelKind::Wallpaper => (380.0, 400.0),
            PanelKind::Audio => (380.0, 346.0),
            PanelKind::Clipboard => (360.0, 420.0),
            PanelKind::Home => (360.0, 450.0),
            PanelKind::PostHog => (380.0, 620.0),
        }
    }
}
