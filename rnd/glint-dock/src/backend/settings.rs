//! The dock's settings: every key of the Tauri app's `DockSettings`
//! (src/store/layoutModel.ts), with the same defaults, in a GPUI entity.
//! Views read `settings.read(cx).v` and change it with `Settings::set`,
//! which notifies every observer and saves the file 400 ms later (the Tauri
//! store's autosave).
//!
//! Saved to `%APPDATA%\Glint\rnd-dock.json`, apart from the Tauri app's
//! `layout.json`, so the R&D dock never touches the real configuration.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{Context, Task};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockStyle {
    Black,
    White,
    #[default]
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Blue,
    Purple,
    Pink,
    Red,
    Orange,
    Yellow,
    Green,
    Graphite,
}

impl Accent {
    pub const ALL: [Accent; 8] = [
        Accent::Blue,
        Accent::Purple,
        Accent::Pink,
        Accent::Red,
        Accent::Orange,
        Accent::Yellow,
        Accent::Green,
        Accent::Graphite,
    ];

    /// Apple's dark-mode system colours (tokens.ts).
    pub fn rgb(self) -> u32 {
        match self {
            Accent::Blue => 0x0a84ff,
            Accent::Purple => 0xbf5af2,
            Accent::Pink => 0xff375f,
            Accent::Red => 0xff453a,
            Accent::Orange => 0xff9f0a,
            Accent::Yellow => 0xffd60a,
            Accent::Green => 0x30d158,
            Accent::Graphite => 0x8e8e93,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarSize {
    Small,
    #[default]
    Normal,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    #[default]
    Bottom,
    Top,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    En,
    Fr,
    De,
    Es,
    It,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::System,
        Language::En,
        Language::Fr,
        Language::De,
        Language::Es,
        Language::It,
    ];

    /// The language's own name (never translated).
    pub fn native_name(self) -> &'static str {
        match self {
            Language::System => "",
            Language::En => "English",
            Language::Fr => "Français",
            Language::De => "Deutsch",
            Language::Es => "Español",
            Language::It => "Italiano",
        }
    }
}

/// The glass's frame-rate cap (`glassFps`): Auto is the display rate with
/// the GPU, else 30.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GlassFps {
    #[default]
    Auto,
    Fps10,
    Fps30,
    Fps60,
    Display,
}

impl GlassFps {
    pub const ALL: [GlassFps; 5] = [
        GlassFps::Auto,
        GlassFps::Fps10,
        GlassFps::Fps30,
        GlassFps::Fps60,
        GlassFps::Display,
    ];

    /// What `glass::set_fps` takes (0 = every refresh).
    pub fn cap(self) -> u32 {
        match self {
            GlassFps::Auto | GlassFps::Fps60 => 60,
            GlassFps::Fps10 => 10,
            GlassFps::Fps30 => 30,
            GlassFps::Display => 0,
        }
    }
}

/// Dock layouts of Settings › Dock (DOCK_PRESETS in layoutModel.ts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    Classic,
    Essentials,
    Focus,
    Developer,
    Music,
    Monitor,
}

impl Preset {
    pub const ALL: [Preset; 6] = [
        Preset::Classic,
        Preset::Essentials,
        Preset::Focus,
        Preset::Developer,
        Preset::Music,
        Preset::Monitor,
    ];
}

/// Clear Glass sliders (src/glass/settings.ts: ranges and defaults).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Glass {
    /// 0..1, step 0.05.
    pub tint: f32,
    /// 0..2, step 0.05.
    pub refraction: f32,
    /// Blur in px, 0..8, step 0.5.
    pub frost: f32,
    /// Dispersion, 0..0.2, step 0.01.
    pub fringe: f32,
    /// Specular opacity, 0..1, step 0.05.
    pub rim: f32,
}

impl Default for Glass {
    fn default() -> Self {
        Self {
            tint: 0.0,
            refraction: 1.0,
            frost: 0.0,
            fringe: 0.06,
            rim: 0.4,
        }
    }
}

/// The "Tinted" look of the glass section.
pub const TINTED: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Magnification {
    pub enabled: bool,
    /// 1.2..2, step 0.05 (MAGNIFY_DEFAULT 1.6).
    pub size: f32,
}

impl Default for Magnification {
    fn default() -> Self {
        Self {
            enabled: false,
            size: 1.6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DockSettings {
    pub dock_style: DockStyle,
    pub glass: Glass,
    pub glass_fps: GlassFps,
    pub accent_from_wallpaper: bool,
    pub accent: Accent,
    /// The last layout applied (Settings › Dock), for its Undo.
    pub preset: Option<Preset>,
    pub bar_size: BarSize,
    pub position: Position,
    pub magnification: Magnification,
    pub wiggle: bool,
    pub language: Language,
    pub hide_native_taskbar: bool,
    pub reserve_space: bool,
    pub follow_screen: bool,
    pub claude_live: bool,
    /// The consent version accepted (CLAUDE_CONSENT_VERSION = 1), 0 = none.
    pub claude_consent: u32,
    pub weather_location: Option<String>,
    pub media_sources: Vec<String>,
    pub onboarded: bool,
}

impl Default for DockSettings {
    fn default() -> Self {
        Self {
            dock_style: DockStyle::Clear,
            glass: Glass::default(),
            glass_fps: GlassFps::Auto,
            accent_from_wallpaper: false,
            accent: Accent::Blue,
            preset: None,
            bar_size: BarSize::Normal,
            position: Position::Bottom,
            magnification: Magnification::default(),
            wiggle: true,
            language: Language::System,
            hide_native_taskbar: true,
            reserve_space: false,
            follow_screen: true,
            claude_live: false,
            claude_consent: 0,
            weather_location: None,
            media_sources: Vec::new(),
            onboarded: false,
        }
    }
}

pub const CLAUDE_CONSENT_VERSION: u32 = 1;

pub struct Settings {
    pub v: DockSettings,
    save: Option<Task<()>>,
}

impl Settings {
    pub fn load() -> Self {
        let v = path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| match serde_json::from_str(&s) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("settings: unreadable, defaults used: {e}");
                    None
                }
            })
            .unwrap_or_default();
        Self { v, save: None }
    }

    /// Changes the settings, tells every view, saves soon.
    pub fn set(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut DockSettings)) {
        let before = self.v.clone();
        f(&mut self.v);
        if self.v == before {
            return;
        }
        cx.notify();
        let v = self.v.clone();
        self.save = Some(cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            save(&v);
        }));
    }
}

fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Glint").join("rnd-dock.json"))
}

fn save(v: &DockSettings) {
    let Some(p) = path() else { return };
    let result = p
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|_| {
            let json = serde_json::to_string_pretty(v).map_err(std::io::Error::other)?;
            std::fs::write(&p, json)
        });
    if let Err(e) = result {
        log::error!("settings: save to {}: {e}", p.display());
    }
}
