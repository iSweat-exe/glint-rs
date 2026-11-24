//! What the dock's menus show: Settings, the widget gallery, the launcher,
//! the system tray, and the large panels widgets open (PANEL_KINDS in
//! src/widgets/types.ts). Each is a GPUI view, in its own file, reading the
//! backend directly. The menu around it (place, size, motion, glass) is
//! menus.rs's.

pub mod ai;
pub mod audio;
pub mod calendar;
pub mod clipboard;
pub mod clock;
pub mod gallery;
pub mod home;
pub mod launcher;
pub mod media;
pub mod osu;
pub mod posthog;
pub mod screen_time;
pub mod settings;
pub mod system;
pub mod tray;
pub mod wallpaper;
pub mod weather;

use gpui::{AnyView, App, AppContext as _, Context, Entity, Render, WeakEntity};

use crate::backend::settings::Settings;
use crate::dock::Dock;
use crate::ui::Theme;

/// The large panels widgets open (PANEL_KINDS), in the order of their
/// titles in strings.rs.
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
    pub fn title(self) -> &'static str {
        crate::strings::t().p.titles[self as usize]
    }

    /// Size at rest, logical px.
    pub fn size(self) -> (f32, f32) {
        match self {
            PanelKind::Calendar => (360.0, 500.0),
            PanelKind::ScreenTime => (360.0, 410.0),
            PanelKind::Media => (340.0, 310.0),
            PanelKind::Clock => (340.0, 390.0),
            PanelKind::Weather => (360.0, 470.0),
            PanelKind::System => (380.0, 560.0),
            PanelKind::Osu => (360.0, 420.0),
            PanelKind::Ai => (360.0, 440.0),
            PanelKind::Wallpaper => (380.0, 370.0),
            PanelKind::Audio => (340.0, 380.0),
            PanelKind::Clipboard => (360.0, 420.0),
            PanelKind::Home => (360.0, 450.0),
            PanelKind::PostHog => (360.0, 330.0),
        }
    }
}

/// What every view gets: the dock (to open or close menus), the settings,
/// and whether the glass is on (for the theme).
#[derive(Clone)]
pub struct Ctx {
    pub dock: WeakEntity<Dock>,
    pub settings: Entity<Settings>,
    pub glass: bool,
}

impl Ctx {
    pub fn theme(&self, cx: &App) -> Theme {
        Theme::new(&self.settings.read(cx).v, self.glass)
    }

    /// Closes every menu (a choice was made).
    pub fn close_menus(&self, cx: &mut App) {
        self.dock.update(cx, |dock, cx| dock.close_menus(cx)).ok();
    }
}

/// A view that redraws when the settings change.
pub fn view<V: Render>(ctx: &Ctx, cx: &mut App, f: impl FnOnce(Ctx, &mut Context<V>) -> V) -> Entity<V> {
    let ctx = ctx.clone();
    cx.new(|cx| {
        cx.observe(&ctx.settings, |_, _, cx| cx.notify()).detach();
        f(ctx, cx)
    })
}

pub fn panel(kind: PanelKind, ctx: &Ctx, cx: &mut App) -> AnyView {
    match kind {
        PanelKind::Calendar => view(ctx, cx, calendar::Panel::new).into(),
        PanelKind::ScreenTime => view(ctx, cx, screen_time::Panel::new).into(),
        PanelKind::Media => view(ctx, cx, media::Panel::new).into(),
        PanelKind::Clock => view(ctx, cx, clock::Panel::new).into(),
        PanelKind::Weather => view(ctx, cx, weather::Panel::new).into(),
        PanelKind::System => view(ctx, cx, system::Panel::new).into(),
        PanelKind::Osu => view(ctx, cx, osu::Panel::new).into(),
        PanelKind::Ai => view(ctx, cx, ai::Panel::new).into(),
        PanelKind::Wallpaper => view(ctx, cx, wallpaper::Panel::new).into(),
        PanelKind::Audio => view(ctx, cx, audio::Panel::new).into(),
        PanelKind::Clipboard => view(ctx, cx, clipboard::Panel::new).into(),
        PanelKind::Home => view(ctx, cx, home::Panel::new).into(),
        PanelKind::PostHog => view(ctx, cx, posthog::Panel::new).into(),
    }
}

/// Minutes as "2h 13m" / "13m".
pub fn duration(min: u32) -> String {
    if min >= 60 {
        crate::strings::fmt(crate::strings::t().common.hours_minutes, &[&(min / 60), &(min % 60)])
    } else {
        format!("{min} min")
    }
}

/// The local time now: (year, month 1..12, day, weekday 0 = Monday, hour, minute).
pub fn local_now() -> (u16, u16, u16, u16, u16, u16) {
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    // SYSTEMTIME's day of week: 0 = Sunday.
    let weekday = (st.wDayOfWeek + 6) % 7;
    (st.wYear, st.wMonth, st.wDay, weekday, st.wHour, st.wMinute)
}

/// A widget panel's frame: padding, its title and the sample-data badge.
pub fn frame(kind: PanelKind, th: &Theme) -> gpui::Div {
    use gpui::{ParentElement as _, Styled as _, div, px};
    // Popover.module.css: body padding 14; title 13/600, centred.
    div()
        .size_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_color(th.fg)
        .child(crate::ui::panel_header(kind.title(), th))
}
