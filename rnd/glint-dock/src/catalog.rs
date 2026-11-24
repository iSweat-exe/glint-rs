//! The widget catalog the gallery lists: every widget of the Tauri app
//! (src/widgets/*/manifest.ts), its category and the panel it opens. The
//! widgets themselves are not ported; their panels are (as mocks), and the
//! gallery opens them.

use crate::panels::PanelKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Clocks,
    Productivity,
    System,
    AppsFiles,
    MediaAudio,
    Ai,
    Analytics,
    Social,
    Stocks,
    Finance,
    Weather,
    OnlineMail,
}

impl Category {
    /// In the gallery sidebar's order (categories.ts).
    pub const ALL: [Category; 12] = [
        Category::Clocks,
        Category::Productivity,
        Category::System,
        Category::AppsFiles,
        Category::MediaAudio,
        Category::Ai,
        Category::Analytics,
        Category::Social,
        Category::Stocks,
        Category::Finance,
        Category::Weather,
        Category::OnlineMail,
    ];

    pub fn name(self) -> &'static str {
        crate::strings::t().gallery.categories[self as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Widget {
    /// The manifest's id: the key the dock layout will store.
    #[allow(dead_code)]
    pub id: &'static str,
    /// The manifest's name (the Tauri app translates few of them).
    pub name: &'static str,
    pub category: Category,
    pub panel: Option<PanelKind>,
    /// Its default size in units (manifest `defaultSize`: small 1, medium
    /// 2, large 3 (the calendar's 4), extra large 5).
    pub units: u32,
}

const fn w(
    id: &'static str,
    units: u32,
    name: &'static str,
    category: Category,
    panel: Option<PanelKind>,
) -> Widget {
    Widget {
        id,
        name,
        category,
        panel,
        units,
    }
}

pub const WIDGETS: &[Widget] = &[
    w("ai-limits", 5, "AI Limits", Category::Ai, Some(PanelKind::Ai)),
    w("audio-output", 3, "Audio Output", Category::MediaAudio, Some(PanelKind::Audio)),
    w("battery-core", 1, "Battery Core", Category::System, Some(PanelKind::System)),
    w("battery-dots", 1, "Battery Dots", Category::System, Some(PanelKind::System)),
    w("battery-gauge", 1, "Battery Gauge", Category::System, Some(PanelKind::System)),
    w("battery-ring", 1, "Battery Ring", Category::System, Some(PanelKind::System)),
    w("battery", 1, "Battery", Category::System, Some(PanelKind::System)),
    w("bluetooth-devices", 1, "Bluetooth Devices", Category::System, None),
    w("brightness", 3, "Brightness", Category::System, None),
    w("calendar", 4, "Calendar", Category::Productivity, Some(PanelKind::Calendar)),
    w("claude-cost", 3, "Claude API Cost", Category::Ai, Some(PanelKind::Ai)),
    w("claude-usage", 3, "Claude Usage", Category::Ai, Some(PanelKind::Ai)),
    w("clipboard-history", 2, "Clipboard History", Category::Productivity, Some(PanelKind::Clipboard)),
    w("clock-weather", 1, "Clock & Weather", Category::Clocks, Some(PanelKind::Clock)),
    w("codex-usage", 3, "Codex Usage", Category::Ai, Some(PanelKind::Ai)),
    w("commands", 3, "Commands", Category::AppsFiles, None),
    w("cpu", 1, "CPU", Category::System, Some(PanelKind::System)),
    w("crypto", 3, "Crypto", Category::Stocks, None),
    w("datafast-chart", 3, "DataFast Chart", Category::Analytics, None),
    w("day-progress", 2, "Day Progress", Category::System, None),
    w("day-timeline", 5, "Day Timeline", Category::Productivity, None),
    w("do-not-disturb", 1, "Do Not Disturb", Category::System, None),
    w("dub", 3, "Dub", Category::Analytics, None),
    w("github-activity", 3, "GitHub Activity", Category::Analytics, None),
    w("github-overview", 3, "GitHub Overview", Category::Analytics, None),
    w("github", 3, "GitHub", Category::Analytics, None),
    w("gmail", 3, "Gmail", Category::OnlineMail, None),
    w("instagram", 3, "Instagram", Category::Social, None),
    w("keyboard", 1, "Keyboard", Category::System, None),
    w("language", 1, "Language", Category::System, None),
    w("leetcode-stats", 3, "LeetCode Stats", Category::Analytics, None),
    w("microphone", 2, "Microphone", Category::MediaAudio, None),
    w("month-progress", 2, "Month Progress", Category::System, None),
    w("network", 3, "Network", Category::System, Some(PanelKind::System)),
    w("notes", 3, "Notes", Category::Productivity, None),
    w("notifications", 1, "Notifications", Category::System, None),
    w("now-playing-bar", 5, "Now Playing Bar", Category::MediaAudio, Some(PanelKind::Media)),
    w("now-playing-compact", 3, "Now Playing Compact", Category::MediaAudio, Some(PanelKind::Media)),
    w("now-playing-mini", 1, "Now Playing Mini", Category::MediaAudio, Some(PanelKind::Media)),
    w("now-playing", 5, "Now Playing", Category::MediaAudio, Some(PanelKind::Media)),
    w("osu-best", 3, "osu! Top Plays", Category::Analytics, Some(PanelKind::Osu)),
    w("osu-profile", 3, "osu! Profile", Category::Analytics, Some(PanelKind::Osu)),
    w("osu-rank", 2, "osu! Rank", Category::Analytics, Some(PanelKind::Osu)),
    w("osu-recent", 3, "osu! Recent Plays", Category::Analytics, Some(PanelKind::Osu)),
    w("ping", 3, "Ping", Category::System, Some(PanelKind::System)),
    w("plausible", 3, "Plausible", Category::Analytics, None),
    w("pomodoro", 3, "Focus Timer", Category::Productivity, None),
    w("posthog-chart", 3, "PostHog Chart", Category::Analytics, Some(PanelKind::PostHog)),
    w("posthog", 3, "PostHog", Category::Analytics, Some(PanelKind::PostHog)),
    w("quick-toggles", 3, "Quick Toggles", Category::System, None),
    w("ram", 1, "RAM", Category::System, Some(PanelKind::System)),
    w("recycle-bin", 1, "Recycle Bin", Category::AppsFiles, None),
    w("screen-time", 3, "App Usage", Category::Productivity, Some(PanelKind::ScreenTime)),
    w("screenshot-capture", 2, "Screenshot Capture", Category::AppsFiles, None),
    w("search-console", 3, "Search Console", Category::Analytics, None),
    w("search", 3, "Search", Category::AppsFiles, None),
    w("show-desktop", 1, "Show Desktop", Category::System, None),
    w("smart-home", 3, "Smart Home", Category::System, Some(PanelKind::Home)),
    w("smart-stack", 3, "Widget Stack", Category::Productivity, None),
    w("steam", 3, "Steam", Category::Social, None),
    w("stopwatch", 3, "Stopwatch", Category::Productivity, None),
    w("storage", 2, "Storage", Category::AppsFiles, Some(PanelKind::System)),
    w("sunrise-sunset", 3, "Sunrise & Sunset", Category::Weather, Some(PanelKind::Weather)),
    w("temperature", 3, "Temperature", Category::System, Some(PanelKind::System)),
    w("theme-toggle", 1, "Theme Toggle", Category::System, None),
    w("tiktok", 3, "TikTok", Category::Social, None),
    w("timer", 3, "Timer", Category::Productivity, None),
    w("today", 3, "Today", Category::Clocks, Some(PanelKind::Clock)),
    w("todos", 3, "Todos", Category::Productivity, None),
    w("top-cpu", 3, "Top CPU", Category::System, Some(PanelKind::System)),
    w("top-ram", 3, "Top RAM", Category::System, Some(PanelKind::System)),
    w("tray", 1, "Tray", Category::System, None),
    w("wallpaper-gallery", 1, "Wallpaper Gallery", Category::AppsFiles, Some(PanelKind::Wallpaper)),
    w("weather-details", 3, "Weather Details", Category::Weather, Some(PanelKind::Weather)),
    w("weather-hourly", 5, "Weather Hourly", Category::Weather, Some(PanelKind::Weather)),
    w("weather-status", 1, "Weather Status", Category::Weather, Some(PanelKind::Weather)),
    w("weather-today-forecast", 5, "Weather Today & Forecast", Category::Weather, Some(PanelKind::Weather)),
    w("weather", 2, "Weather", Category::Weather, Some(PanelKind::Weather)),
    w("x-profile", 3, "X Profile", Category::Social, None),
    w("year-progress", 2, "Year Progress", Category::System, None),
    w("youtube", 3, "YouTube", Category::Social, None),
];
