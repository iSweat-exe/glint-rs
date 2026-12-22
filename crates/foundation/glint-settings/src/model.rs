// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings' keys, their values and defaults.

use glint_i18n::Language;
use std::collections::BTreeMap;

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
            // The screen's own rate.
            GlassFps::Auto | GlassFps::Display => 0,
            GlassFps::Fps10 => 10,
            GlassFps::Fps30 => 30,
            GlassFps::Fps60 => 60,
        }
    }
}

/// Frames a second at most for what Glint animates, the glass included:
/// the screen's (VSync), or a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameRate {
    #[default]
    Vsync,
    Fps60,
    Fps120,
    Fps144,
    Fps200,
    Fps240,
}

impl FrameRate {
    pub const ALL: [FrameRate; 6] = [
        FrameRate::Vsync,
        FrameRate::Fps60,
        FrameRate::Fps120,
        FrameRate::Fps144,
        FrameRate::Fps200,
        FrameRate::Fps240,
    ];

    /// Frames a second at most; 0: the screen's.
    pub fn cap(self) -> u32 {
        match self {
            FrameRate::Vsync => 0,
            FrameRate::Fps60 => 60,
            FrameRate::Fps120 => 120,
            FrameRate::Fps144 => 144,
            FrameRate::Fps200 => 200,
            FrameRate::Fps240 => 240,
        }
    }
}

/// The room between the icons of the dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Spacing {
    Compact,
    #[default]
    Normal,
    Large,
}

impl Spacing {
    pub const ALL: [Spacing; 3] = [Spacing::Compact, Spacing::Normal, Spacing::Large];
}

/// The dock's usual distance from the screen's edge, and the farthest.
pub const EDGE_GAP: u32 = 8;
pub const EDGE_GAP_MAX: u32 = 100;

/// The margin between the dock's content and its edge (Settings › Dock).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DockPadding {
    Small,
    #[default]
    Normal,
    Spacious,
}

impl DockPadding {
    pub const ALL: [Self; 3] = [Self::Small, Self::Normal, Self::Spacious];
}

/// Where the content of a full-width dock is gathered; with the widgets
/// apart, where the apps are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FullAlign {
    Left,
    #[default]
    Center,
    Right,
}

impl FullAlign {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];
}

/// The look of the top bar's drop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BarTheme {
    #[default]
    Dark,
    White,
    Glass,
    Transparent,
}

impl BarTheme {
    pub const ALL: [Self; 4] = [Self::Dark, Self::White, Self::Glass, Self::Transparent];
}

/// What can hang in the top bar's drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DropWidget {
    Music,
    Ai,
    Clock,
    Weather,
    Timer,
    System,
    Switches,
    Calendar,
}

impl DropWidget {
    pub const ALL: [Self; 8] = [
        Self::Music,
        Self::Ai,
        Self::Clock,
        Self::Weather,
        Self::Timer,
        Self::System,
        Self::Switches,
        Self::Calendar,
    ];
}

/// How big the mascot is on the dock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MascotSize {
    Small,
    Medium,
    #[default]
    Large,
    Huge,
}

impl MascotSize {
    pub const ALL: [Self; 4] = [Self::Small, Self::Medium, Self::Large, Self::Huge];

    /// The width of one of its art pixels, logical px.
    pub fn pixel(self) -> f32 {
        match self {
            Self::Small => 2.0,
            Self::Medium => 3.0,
            Self::Large => 4.0,
            Self::Huge => 5.0,
        }
    }
}

/// How the genie hears of a minimize.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GenieMethod {
    /// A DLL loaded into other programs: no flash, but anti-cheat and
    /// antivirus software may object.
    #[default]
    Dll,
    /// Nothing outside Glint: a short flash may show.
    Standard,
}

impl GenieMethod {
    pub const ALL: [Self; 2] = [Self::Dll, Self::Standard];
}

/// The genie animation of minimized windows, and its speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Genie {
    #[default]
    Off,
    Fast,
    Normal,
    Slow,
}

impl Genie {
    pub const ALL: [Genie; 4] = [Genie::Off, Genie::Fast, Genie::Normal, Genie::Slow];

    /// How long the animation lasts; none when off.
    pub fn duration_ms(self) -> Option<u64> {
        match self {
            Genie::Off => None,
            Genie::Fast => Some(280),
            Genie::Normal => Some(450),
            Genie::Slow => Some(800),
        }
    }
}

/// How fast the dock comes and goes, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DockTiming {
    /// Coming into view.
    pub rise_ms: u32,
    /// Going away.
    pub sink_ms: u32,
    /// Waited after the cursor left, before going away.
    pub hide_delay_ms: u32,
}

impl DockTiming {
    pub const MAX_SLIDE_MS: u32 = 800;
    pub const MAX_DELAY_MS: u32 = 2000;
}

impl Default for DockTiming {
    fn default() -> Self {
        Self {
            rise_ms: 280,
            sink_ms: 170,
            hide_delay_ms: 450,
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

    /// The widgets before and after the apps, at their size.
    fn widgets(self) -> [&'static [(&'static str, &'static str)]; 2] {
        match self {
            Preset::Classic => [&[], &[]],
            Preset::Essentials => [
                &[("clock-weather", "small")],
                &[("weather-status", "small"), ("battery", "small")],
            ],
            Preset::Focus => [
                &[("calendar", "large")],
                &[
                    ("pomodoro", "medium"),
                    ("day-progress", "medium"),
                    ("clock-weather", "small"),
                ],
            ],
            Preset::Developer => [
                &[("github-activity", "large")],
                &[("ai-limits", "large"), ("cpu", "small"), ("ram", "small")],
            ],
            Preset::Music => [
                &[("now-playing-compact", "large")],
                &[("weather-status", "small"), ("clock-weather", "small")],
            ],
            Preset::Monitor => [
                &[],
                &[
                    ("cpu", "small"),
                    ("ram", "small"),
                    ("temperature", "large"),
                    ("network", "large"),
                    ("storage", "medium"),
                ],
            ],
        }
    }

    /// The bar's slots: its widgets around the apps, the tray at the end.
    pub fn slots(self) -> Vec<String> {
        let [before, after] = self.widgets();
        let ids = |w: &'static [(&str, &str)]| w.iter().map(|w| w.0);
        ids(before)
            .chain([APPS, SEPARATOR])
            .chain(ids(after))
            .chain(["tray"])
            .map(String::from)
            .collect()
    }

    /// Puts its widgets in the bar.
    pub fn apply(self, settings: &mut DockSettings) {
        settings.preset = Some(self);
        settings.slots = Some(self.slots());
        for (id, size) in self.widgets().into_iter().flatten() {
            settings.set_widget_size(id, size);
        }
    }
}

/// Clear Glass sliders.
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

/// A setting of a widget.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<String>),
}

/// A widget of the bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetSettings {
    /// None: its size at first.
    pub size: Option<String>,
    pub values: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DockSettings {
    pub dock_style: DockStyle,
    pub glass: Glass,
    pub glass_fps: GlassFps,
    pub frame_rate: FrameRate,
    pub accent_from_wallpaper: bool,
    pub accent: Accent,
    /// The last layout applied (Settings › Dock), for its Undo.
    pub preset: Option<Preset>,
    /// What the bar holds, left to right (ids); none: the first-run layout.
    pub slots: Option<Vec<String>>,
    /// The widgets' sizes and settings, by their slot's id.
    pub widgets: BTreeMap<String, WidgetSettings>,
    /// The accounts the widgets of a service share ("github.user").
    pub shared: BTreeMap<String, Value>,
    /// The apps kept in the dock, in order; none: the first-run ones.
    pub pins: Option<Vec<Pin>>,
    pub bar_size: BarSize,
    pub position: Position,
    pub magnification: Magnification,
    pub spacing: Spacing,
    pub padding: DockPadding,
    /// Between the dock and the screen's edge, px, up to `EDGE_GAP_MAX`. A
    /// bar of the full width stays against it.
    pub edge_gap: u32,
    pub full_align: FullAlign,
    /// A full-width dock puts its widgets away from its apps.
    pub full_split: bool,
    /// The widgets of the dock are drawn on tiles.
    pub widget_backgrounds: bool,
    pub timing: DockTiming,
    pub genie: Genie,
    pub genie_method: GenieMethod,
    /// The bar at the top of the screen, as macOS has one.
    pub menu_bar: bool,
    pub menu_bar_theme: BarTheme,
    /// The top bar's own ground, across the screen.
    pub menu_bar_background: BarTheme,
    /// The cards of the open drop, in order.
    pub drop_widgets: Vec<DropWidget>,
    /// What the closed drop shows, in order: chosen apart from the cards.
    pub drop_quick: Vec<DropWidget>,
    /// The mascot on the dock, by folder name; empty: none.
    pub mascot: String,
    pub mascot_size: MascotSize,
    pub wiggle: bool,
    pub language: Language,
    pub hide_native_taskbar: bool,
    pub reserve_space: bool,
    pub follow_screen: bool,
    /// Win+S opens the launcher instead of Windows' search.
    pub win_s_launcher: bool,
    pub claude_live: bool,
    /// The consent version accepted (CLAUDE_CONSENT_VERSION = 1), 0 = none.
    pub claude_consent: u32,
    /// Asks the installed `claude` for `/usage` (unofficial reading).
    pub claude_usage_command: bool,
    /// Reads the usage in Claude Desktop's cache (no sign-in, no request).
    pub claude_desktop_cache: bool,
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

impl DockSettings {
    /// How often the glass captures what is behind it (0 = every refresh):
    /// its own setting, within the frame rate's limit.
    pub fn capture_fps(&self) -> u32 {
        match (self.glass_fps.cap(), self.frame_rate.cap()) {
            (0, limit) => limit,
            (glass, 0) => glass,
            (glass, limit) => glass.min(limit),
        }
    }
}

impl Default for DockSettings {
    fn default() -> Self {
        Self {
            dock_style: DockStyle::Clear,
            glass: Glass::default(),
            glass_fps: GlassFps::Auto,
            frame_rate: FrameRate::Vsync,
            accent_from_wallpaper: false,
            accent: Accent::Blue,
            preset: None,
            slots: None,
            // As small as in the first bars, whose settings had no sizes.
            widgets: ["claude-cost", "audio-output"]
                .map(|id| {
                    let size = Some("small".to_string());
                    let values = BTreeMap::new();
                    (id.to_string(), WidgetSettings { size, values })
                })
                .into(),
            shared: BTreeMap::new(),
            pins: None,
            bar_size: BarSize::Normal,
            position: Position::Bottom,
            magnification: Magnification::default(),
            spacing: Spacing::Normal,
            padding: DockPadding::Normal,
            edge_gap: EDGE_GAP,
            full_align: FullAlign::Center,
            full_split: true,
            widget_backgrounds: true,
            timing: DockTiming::default(),
            genie: Genie::Off,
            genie_method: GenieMethod::default(),
            menu_bar: false,
            menu_bar_theme: BarTheme::default(),
            // As the bar always was: floating on the wallpaper.
            menu_bar_background: BarTheme::Transparent,
            drop_widgets: vec![DropWidget::Music, DropWidget::Ai, DropWidget::Clock],
            drop_quick: vec![DropWidget::Music, DropWidget::Ai, DropWidget::Clock],
            mascot: String::new(),
            mascot_size: MascotSize::default(),
            wiggle: true,
            language: Language::System,
            hide_native_taskbar: true,
            reserve_space: false,
            follow_screen: true,
            win_s_launcher: true,
            claude_live: false,
            claude_consent: 0,
            claude_usage_command: false,
            claude_desktop_cache: true,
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

    /// Adds a slot: at `at`, else before the tray at the end. The apps, the
    /// wallpaper and the tray are there once; a second widget gets an id of
    /// its own ("cpu#2").
    pub fn add_slot(&mut self, id: &str, at: Option<usize>) {
        let mut id = id.to_string();
        if id != SEPARATOR && self.has_slot(&id) {
            if [APPS, "wallpaper", "tray"].contains(&id.as_str()) {
                return;
            }
            let base = id.clone();
            let free = (2..).find(|n| !self.has_slot(&format!("{base}#{n}")));
            id = format!("{base}#{}", free.unwrap_or_default());
        }
        let mut slots = self.bar_slots();
        let end = match slots.last() {
            Some(last) if last == "tray" => slots.len() - 1,
            _ => slots.len(),
        };
        slots.insert(at.unwrap_or(end).min(slots.len()), id);
        self.slots = Some(slots);
    }

    /// A setting the widgets of a service share. The accounts the panels use
    /// too have settings of their own.
    pub fn shared_value(&self, name: &str) -> Option<Value> {
        match name {
            "osu.user" => Some(Value::Text(self.osu_user.clone())),
            "posthog.project" => Some(Value::Text(self.posthog_project.clone())),
            "posthog.host" => Some(Value::Text(
                if self.posthog_eu { "eu" } else { "us" }.into(),
            )),
            _ => self.shared.get(name).cloned(),
        }
    }

    pub fn set_shared(&mut self, name: &str, value: Value) {
        match (name, &value) {
            ("osu.user", Value::Text(t)) => self.osu_user = t.clone(),
            ("posthog.project", Value::Text(t)) => self.posthog_project = t.clone(),
            ("posthog.host", Value::Text(t)) => self.posthog_eu = t == "eu",
            _ => {
                self.shared.insert(name.into(), value);
            }
        }
    }

    pub fn set_widget_value(&mut self, slot: &str, key: &str, value: Value) {
        let w = self.widgets.entry(slot.into()).or_default();
        w.values.insert(key.into(), value);
    }

    pub fn set_widget_size(&mut self, slot: &str, size: &str) {
        self.widgets.entry(slot.into()).or_default().size = Some(size.into());
    }

    pub fn remove_slot(&mut self, at: usize) {
        let mut slots = self.bar_slots();
        if slots.get(at).is_some_and(|s| s != APPS) {
            // Its settings go with it.
            let gone = slots.remove(at);
            if gone != SEPARATOR {
                self.widgets.remove(&gone);
            }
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
        let t = &mut self.timing;
        t.rise_ms = t.rise_ms.min(DockTiming::MAX_SLIDE_MS);
        t.sink_ms = t.sink_ms.min(DockTiming::MAX_SLIDE_MS);
        t.hide_delay_ms = t.hide_delay_ms.min(DockTiming::MAX_DELAY_MS);
        if !self.claude_consented() {
            self.claude_live = false;
        }
    }
}

pub const CLAUDE_CONSENT_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_saved_before_keep_a_see_through_top_bar() {
        let s: DockSettings = serde_json::from_str(r#"{"menuBarTheme":"white"}"#).unwrap();
        assert_eq!(s.menu_bar_theme, BarTheme::White);
        assert_eq!(s.menu_bar_background, BarTheme::Transparent);
    }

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
        s.add_slot("tray", None);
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
    fn a_second_widget_has_its_own_id_and_settings() {
        let mut s = DockSettings {
            slots: Some(vec!["apps".into()]),
            widgets: BTreeMap::new(),
            ..DockSettings::default()
        };
        for _ in 0..3 {
            s.add_slot("cpu", None);
        }
        assert_eq!(s.bar_slots(), ["apps", "cpu", "cpu#2", "cpu#3"]);
        s.set_widget_size("cpu#2", "medium");
        s.set_widget_value("cpu#2", "a", Value::List(vec!["x".into()]));
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<DockSettings>(&json).unwrap(), s);
        s.remove_slot(2);
        assert!(s.widgets.is_empty(), "they go with it");
        s.add_slot("cpu", None);
        assert_eq!(s.bar_slots()[3], "cpu#2");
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

    #[test]
    fn timings_are_kept_within_bounds() {
        let mut s = DockSettings {
            timing: DockTiming {
                rise_ms: 100_000,
                sink_ms: 0,
                hide_delay_ms: 100_000,
            },
            ..DockSettings::default()
        };
        s.sanitize();
        assert_eq!(s.timing.rise_ms, DockTiming::MAX_SLIDE_MS);
        assert_eq!(s.timing.sink_ms, 0);
        assert_eq!(s.timing.hide_delay_ms, DockTiming::MAX_DELAY_MS);
    }

    #[test]
    fn the_glass_captures_within_both_limits() {
        let mut s = DockSettings::default();
        assert_eq!(s.capture_fps(), 0);
        s.frame_rate = FrameRate::Fps120;
        assert_eq!(s.capture_fps(), 120);
        s.glass_fps = GlassFps::Fps30;
        assert_eq!(s.capture_fps(), 30);
        s.frame_rate = FrameRate::Vsync;
        assert_eq!(s.capture_fps(), 30);
    }
}
