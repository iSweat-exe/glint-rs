// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings' keys, their values and defaults.

use glint_i18n::Language;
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

    /// The bar's slots: the widgets the bar can hold, around the apps.
    pub fn slots(self) -> Vec<String> {
        let ids: &[&str] = match self {
            Preset::Classic => &["apps", "separator", "tray"],
            Preset::Essentials => &["today", "apps", "separator", "audio-output", "tray"],
            Preset::Focus => &["today", "apps", "separator", "screen-time", "tray"],
            Preset::Developer => &["apps", "separator", "claude-usage", "claude-cost", "tray"],
            Preset::Music => &[
                "today",
                "apps",
                "separator",
                "now-playing",
                "audio-output",
                "tray",
            ],
            Preset::Monitor => &[
                "wallpaper",
                "apps",
                "separator",
                "screen-time",
                "audio-output",
                "tray",
            ],
        };
        ids.iter().map(|s| s.to_string()).collect()
    }
}

/// Clear Glass sliders (OLD/src/glass/settings.ts: ranges and defaults).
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

/// An app kept in the dock.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedApp {
    pub name: String,
    /// An .exe, a .lnk, or `shell:AppsFolder\\<id>`; `start:` for Start.
    pub path: String,
    /// Exe file names (lowercase) whose windows are this app's.
    #[serde(default)]
    pub matches: Vec<String>,
}

/// Apps behind one icon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub apps: Vec<PinnedApp>,
}

/// What the apps' part of the dock holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Pin {
    App(PinnedApp),
    Folder(Folder),
}

impl Pin {
    /// What it is moved and removed by.
    pub fn id(&self) -> &str {
        match self {
            Pin::App(a) => &a.path,
            Pin::Folder(f) => &f.id,
        }
    }

    /// The apps it holds.
    pub fn apps(&self) -> &[PinnedApp] {
        match self {
            Pin::App(a) => std::slice::from_ref(a),
            Pin::Folder(f) => &f.apps,
        }
    }
}

/// Where the weather is asked for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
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
    /// What the bar holds, left to right (ids); none: the first-run layout.
    pub slots: Option<Vec<String>>,
    /// The apps kept in the dock, in order; none: the first-run ones.
    pub pins: Option<Vec<Pin>>,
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
    pub weather_place: Option<Place>,
    pub media_sources: Vec<String>,
    /// The clock panel's cities (IANA zones).
    pub world_clocks: Vec<String>,
    pub osu_user: String,
    pub posthog_project: String,
    /// PostHog's European servers.
    pub posthog_eu: bool,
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
            slots: None,
            pins: None,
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
            weather_place: None,
            media_sources: Vec::new(),
            world_clocks: ["America/New_York", "Europe/London", "Asia/Tokyo"]
                .map(String::from)
                .to_vec(),
            osu_user: String::new(),
            posthog_project: String::new(),
            posthog_eu: false,
            onboarded: false,
        }
    }
}

/// The first-run bar.
pub const DEFAULT_SLOTS: [&str; 10] = [
    "wallpaper",
    "apps",
    "separator",
    "claude-usage",
    "claude-cost",
    "screen-time",
    "today",
    "audio-output",
    "now-playing",
    "tray",
];

pub const SEPARATOR: &str = "separator";
const APPS: &str = "apps";

impl DockSettings {
    /// What the bar holds, left to right. The apps are always there.
    pub fn bar_slots(&self) -> Vec<String> {
        let mut slots = self
            .slots
            .clone()
            .unwrap_or_else(|| DEFAULT_SLOTS.map(String::from).to_vec());
        if !slots.iter().any(|s| s == APPS) {
            slots.insert(0, APPS.into());
        }
        slots
    }

    pub fn has_slot(&self, id: &str) -> bool {
        self.bar_slots().iter().any(|s| s == id)
    }

    /// Adds a slot: at `at`, else before the tray at the end. Only separators
    /// may be there twice.
    pub fn add_slot(&mut self, id: &str, at: Option<usize>) {
        if id != SEPARATOR && self.has_slot(id) {
            return;
        }
        let mut slots = self.bar_slots();
        let end = match slots.last() {
            Some(last) if last == "tray" => slots.len() - 1,
            _ => slots.len(),
        };
        slots.insert(at.unwrap_or(end).min(slots.len()), id.into());
        self.slots = Some(slots);
    }

    pub fn remove_slot(&mut self, at: usize) {
        let mut slots = self.bar_slots();
        if slots.get(at).is_some_and(|s| s != APPS) {
            slots.remove(at);
            self.slots = Some(slots);
        }
    }

    /// The apps kept in the dock, in folders or not.
    pub fn pinned_apps(&self) -> impl Iterator<Item = &PinnedApp> {
        self.pins.iter().flatten().flat_map(Pin::apps)
    }

    pub fn is_pinned(&self, path: &str) -> bool {
        self.pinned_apps()
            .any(|a| a.path.eq_ignore_ascii_case(path))
    }

    /// This app is kept in the dock, under this path or another (an exe, its
    /// Start shortcut): the same exes are the same app.
    pub fn holds(&self, path: &str, matches: &[String]) -> bool {
        self.pinned_apps().any(|a| {
            a.path.eq_ignore_ascii_case(path) || a.matches.iter().any(|m| matches.contains(m))
        })
    }

    /// Takes an app out of the dock, out of its folder if it is in one.
    pub fn release(&mut self, path: &str, matches: &[String]) {
        let is = |a: &PinnedApp| {
            a.path.eq_ignore_ascii_case(path) || a.matches.iter().any(|m| matches.contains(m))
        };
        let Some(pins) = &mut self.pins else { return };
        pins.retain(|p| !matches!(p, Pin::App(a) if is(a)));
        for p in pins {
            if let Pin::Folder(f) = p {
                f.apps.retain(|a| !is(a));
            }
        }
    }

    /// Keeps an app in the dock: at `at`, else last.
    pub fn pin(&mut self, app: PinnedApp, at: Option<usize>) {
        if self.holds(&app.path, &app.matches) {
            return;
        }
        let pins = self.pins.get_or_insert_default();
        let at = at.unwrap_or(pins.len()).min(pins.len());
        pins.insert(at, Pin::App(app));
    }

    /// Takes a pin out of the dock; a folder's apps stay, where it was.
    pub fn unpin(&mut self, id: &str) {
        let Some(pins) = &mut self.pins else { return };
        let Some(at) = pins.iter().position(|p| p.id() == id) else {
            return;
        };
        if let Pin::Folder(f) = pins.remove(at) {
            for (i, a) in f.apps.into_iter().enumerate() {
                pins.insert(at + i, Pin::App(a));
            }
        }
    }

    /// Adds an empty folder, last.
    pub fn add_folder(&mut self, name: &str) {
        let pins = self.pins.get_or_insert_default();
        let id = (1..)
            .map(|n| format!("folder:{n}"))
            .find(|id| pins.iter().all(|p| p.id() != id))
            .unwrap_or_default();
        pins.push(Pin::Folder(Folder {
            id,
            name: name.into(),
            apps: Vec::new(),
        }));
    }

    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.pins.iter().flatten().find_map(|p| match p {
            Pin::Folder(f) if f.id == id => Some(f),
            _ => None,
        })
    }

    pub fn rename_folder(&mut self, id: &str, name: &str) {
        if let Some(f) = self.folder_mut(id) {
            f.name = name.into();
        }
    }

    fn folder_mut(&mut self, id: &str) -> Option<&mut Folder> {
        self.pins.iter_mut().flatten().find_map(|p| match p {
            Pin::Folder(f) if f.id == id => Some(f),
            _ => None,
        })
    }

    /// Moves a pinned app into a folder.
    pub fn move_into_folder(&mut self, path: &str, folder: &str) {
        if self.folder(folder).is_none() {
            return;
        }
        let Some(pins) = &mut self.pins else { return };
        let Some(at) = pins
            .iter()
            .position(|p| matches!(p, Pin::App(a) if a.path == path))
        else {
            return;
        };
        if let Pin::App(a) = pins.remove(at)
            && let Some(f) = self.folder_mut(folder)
        {
            f.apps.push(a);
        }
    }

    /// Takes an app out of a folder, next to it.
    pub fn take_from_folder(&mut self, path: &str, folder: &str) {
        let Some(f) = self.folder_mut(folder) else {
            return;
        };
        let Some(i) = f.apps.iter().position(|a| a.path == path) else {
            return;
        };
        let app = f.apps.remove(i);
        if let Some(pins) = &mut self.pins
            && let Some(at) = pins.iter().position(|p| p.id() == folder)
        {
            pins.insert(at + 1, Pin::App(app));
        }
    }

    /// The user agreed to Glint reading Claude Code's sign-in.
    pub fn claude_consented(&self) -> bool {
        self.claude_consent >= CLAUDE_CONSENT_VERSION
    }

    /// Puts back in their range the values a file may hold.
    pub fn sanitize(&mut self) {
        let within = |v: &mut f32, min: f32, max: f32, default: f32| {
            *v = if v.is_finite() {
                v.clamp(min, max)
            } else {
                default
            };
        };
        let d = Glass::default();
        within(&mut self.glass.tint, 0.0, 1.0, d.tint);
        within(&mut self.glass.refraction, 0.0, 2.0, d.refraction);
        within(&mut self.glass.frost, 0.0, 8.0, d.frost);
        within(&mut self.glass.fringe, 0.0, 0.2, d.fringe);
        within(&mut self.glass.rim, 0.0, 1.0, d.rim);
        within(&mut self.magnification.size, 1.2, 2.0, 1.6);
        if !self.claude_consented() {
            self.claude_live = false;
        }
    }
}

pub const CLAUDE_CONSENT_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    fn app(path: &str) -> PinnedApp {
        PinnedApp {
            name: path.into(),
            path: path.into(),
            matches: Vec::new(),
        }
    }

    fn ids(s: &DockSettings) -> Vec<&str> {
        s.pins.iter().flatten().map(Pin::id).collect()
    }

    #[test]
    fn slots_are_added_once_before_the_tray() {
        let mut s = DockSettings {
            slots: Some(vec!["apps".into(), "tray".into()]),
            ..DockSettings::default()
        };
        s.add_slot("today", None);
        s.add_slot("today", None);
        s.add_slot(SEPARATOR, Some(0));
        s.add_slot(SEPARATOR, None);
        assert_eq!(
            s.bar_slots(),
            ["separator", "apps", "today", "separator", "tray"]
        );
        s.remove_slot(1);
        assert!(s.has_slot("apps"), "the apps stay");
        s.remove_slot(0);
        assert_eq!(s.bar_slots()[0], "apps");
    }

    #[test]
    fn apps_go_in_and_out_of_folders() {
        let mut s = DockSettings::default();
        for p in ["a", "b", "c"] {
            s.pin(app(p), None);
        }
        s.pin(app("A"), None);
        s.add_folder("Work");
        assert_eq!(ids(&s), ["a", "b", "c", "folder:1"]);
        s.move_into_folder("b", "folder:1");
        s.move_into_folder("a", "folder:1");
        assert_eq!(ids(&s), ["c", "folder:1"]);
        assert!(s.is_pinned("b"));
        s.take_from_folder("b", "folder:1");
        assert_eq!(ids(&s), ["c", "folder:1", "b"]);
        s.rename_folder("folder:1", "Play");
        assert_eq!(s.folder("folder:1").unwrap().name, "Play");
        s.unpin("folder:1");
        assert_eq!(ids(&s), ["c", "a", "b"], "a folder leaves its apps");
        s.unpin("c");
        assert_eq!(ids(&s), ["a", "b"]);
    }

    #[test]
    fn an_app_is_the_same_by_its_exe() {
        let mut s = DockSettings::default();
        let exe = |path: &str| PinnedApp {
            matches: vec!["brave.exe".into()],
            ..app(path)
        };
        s.pin(exe(r"C:rave.exe"), None);
        s.pin(exe(r"shell:AppsFolder\Brave"), None);
        assert_eq!(ids(&s).len(), 1);
        s.add_folder("F");
        s.move_into_folder(r"C:rave.exe", "folder:1");
        s.release(r"shell:AppsFolder\Brave", &["brave.exe".into()]);
        assert_eq!(s.pinned_apps().count(), 0);
        assert_eq!(ids(&s), ["folder:1"]);
    }

    #[test]
    fn pins_survive_the_file() {
        let mut s = DockSettings::default();
        s.pin(app("a"), None);
        s.add_folder("F");
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<DockSettings>(&json).unwrap(), s);
    }
}
