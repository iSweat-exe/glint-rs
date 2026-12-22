// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The menus the dock can open.

use glint_i18n::t;

use crate::PanelKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuKind {
    /// Right-click on the dock.
    Context,
    /// Win+S, Alt+Space or the launcher button: search, centred near the top.
    Launcher,
    /// The system tray grid, above its button.
    Tray,
    /// A widget's large panel, above the widget (the clock's), or above the
    /// dock's middle (opened from the gallery).
    Panel(PanelKind),
    /// Settings, above the dock's middle.
    Settings,
    /// The widget gallery, above the dock's middle.
    Gallery,
    /// The gallery, on the widgets of the top bar's drop.
    DropGallery,
    /// A folder's apps, above it.
    Folder,
    /// The live previews of an app's windows, above its icon.
    Preview,
    /// A widget's settings, above it.
    Widget,
    /// The first launch's three steps, above the dock's middle.
    Welcome,
    /// The notes of the version just installed, above the dock's middle.
    WhatsNew,
}

impl MenuKind {
    /// It takes the keyboard while it is open.
    pub fn takes_keyboard(self) -> bool {
        !matches!(self, MenuKind::Preview | MenuKind::Tray)
    }
}

impl MenuKind {
    /// `GLINT_DOCK_OPEN`'s value: `settings[/page]`, `gallery`, `drop-gallery`, `launcher`,
    /// `tray`, `menu`, `welcome`, `whats-new`, `panel:<kind>` (calendar, screen-time, media, clock,
    /// weather, system, osu, ai, wallpaper, audio, clipboard, home, posthog).
    pub fn parse(s: &str) -> Option<MenuKind> {
        use PanelKind as P;
        let s = s.trim().to_ascii_lowercase();
        Some(match s.split('/').next()? {
            "settings" => MenuKind::Settings,
            "gallery" => MenuKind::Gallery,
            "drop-gallery" => MenuKind::DropGallery,
            "launcher" => MenuKind::Launcher,
            "tray" => MenuKind::Tray,
            "menu" => MenuKind::Context,
            "welcome" => MenuKind::Welcome,
            "whats-new" => MenuKind::WhatsNew,
            p => MenuKind::Panel(match p.strip_prefix("panel:")? {
                "calendar" => P::Calendar,
                "screen-time" => P::ScreenTime,
                "media" => P::Media,
                "clock" => P::Clock,
                "weather" => P::Weather,
                "system" => P::System,
                "osu" => P::Osu,
                "ai" => P::Ai,
                "wallpaper" => P::Wallpaper,
                "audio" => P::Audio,
                "clipboard" => P::Clipboard,
                "home" => P::Home,
                "posthog" => P::PostHog,
                _ => return None,
            }),
        })
    }

    pub fn title(self) -> &'static str {
        let t = t();
        match self {
            MenuKind::Context => t.dock,
            MenuKind::Launcher => t.launcher,
            MenuKind::Tray => t.system_tray,
            MenuKind::Panel(k) => k.title(),
            MenuKind::Settings => t.s.title,
            MenuKind::Gallery | MenuKind::DropGallery => t.gallery.title,
            MenuKind::Folder => t.gallery.folder,
            MenuKind::Preview => t.dock,
            MenuKind::Widget => t.settings,
            MenuKind::Welcome => t.welcome.title,
            MenuKind::WhatsNew => t.whats_new.eyebrow,
        }
    }
}
