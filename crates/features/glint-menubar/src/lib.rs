// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar at the top of the screen: Glint's menu and the app in front on the
//! left; the notification icons, the network, the sound, the battery, the
//! keyboard's language and the clock on the right; in the middle, a drop
//! (`drop.rs`). Behind them, its ground (`ground.rs`), or the wallpaper.
//!
//! Its window is taller than the bar, clipped to what it shows: the bar, and
//! the menu while it is open. Its strip of the screen is reserved, so that
//! maximized windows stop under it; a full screen app hides it.

#![forbid(unsafe_code)]

mod drop;
mod glass;
mod ground;

use std::time::{Duration, Instant};

use glint_desktop::shell::{self, Edge};
use glint_desktop::tray;
use glint_geometry::motion::{LINEAR, RISE, Slide};
use glint_host::{MenuKind, Settings};
use glint_i18n::pick;
use glint_platform::{self as win, HWND, RECT};
use glint_settings::{BarTheme, DockSettings, DropWidget};
use glint_ui as ui;
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Entity, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, Point, Render, ScrollDelta, ScrollEvent, SharedString,
    StatefulInteractiveElement, Styled, Task, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, div, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// The bar's height, logical px: the closed drop's.
pub const HEIGHT: f32 = 34.0;
/// The drop stays open this long after the pointer left it.
const LINGER: Duration = Duration::from_millis(250);
const OPEN_TIME: Duration = Duration::from_millis(240);
/// The window's: the bar and the room of its menu and of the open drop, no
/// more than the screen.
const WINDOW_HEIGHT: f32 = 640.0;
/// And at rest: the bar and a little under it. GPUI's buffers and the glass's
/// are as big as their windows, which are tall only while something is open.
const BAND_HEIGHT: f32 = 80.0;
/// The window stays tall this long after nothing needs it.
const SHRINK_AFTER: Duration = Duration::from_secs(3);
/// Where the menu ends at most.
const MENU_BOTTOM: f32 = 300.0;
/// The drop stays open this long when the countdown ends.
const RANG: Duration = Duration::from_secs(6);
const MENU_WIDTH: f32 = 240.0;
const MENU_ROW: f32 = 30.0;
/// Notification icons shown.
const TRAY: usize = 8;
/// Device batteries shown.
const DEVICES: usize = 3;
const TICK: Duration = Duration::from_millis(100);
/// The volume stays written this long after the wheel.
const VOLUME_SHOWN: Duration = Duration::from_millis(1200);
/// A notification icon's room in the bar, and the gap between two.
const TRAY_ICON: f32 = 28.0;
const TRAY_GAP: f32 = 2.0;

/// The names of the drop's widgets.
pub use drop::widget_name;

/// A widget of the drop as it would show now, for a gallery.
pub fn preview(widget: DropWidget, settings: &DockSettings) -> AnyElement {
    drop::preview(widget, settings)
}

/// Opens one of the dock's menus (Settings).
type OpenMenu = Box<dyn Fn(MenuKind, &mut App)>;

/// The open bar; dropped by `close`.
pub struct MenuBar(WindowHandle<View>);

/// Opens the bar on the primary screen.
pub fn open(settings: Entity<Settings>, menus: OpenMenu, cx: &mut App) -> Option<MenuBar> {
    let display = cx.primary_display()?;
    let mut bounds: Bounds<gpui::Pixels> = display.bounds();
    bounds.size.height = px(WINDOW_HEIGHT);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: Some(display.id()),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            focus: false,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            // Never active: the chosen frame rate limits it (ui::frames), not
            // GPUI's 30 a second.
            inactive_frame_interval: None,
            low_power_frame_interval: None,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| View::new(settings, menus, window, cx)),
    )
    .map_err(|e| log::warn!("menu bar: {e:#}"))
    .ok()
    .map(MenuBar)
}

impl MenuBar {
    pub fn close(self, cx: &mut App) {
        shell::reserve_top(None);
        let _ = self.0.update(cx, |_, window, _| window.remove_window());
    }
}

/// What the tick watches: the bar is drawn again when it changes.
#[derive(Clone, PartialEq, Default)]
struct Seen {
    app: String,
    /// Its program, for its icon; empty on the desktop.
    path: String,
    minute: (u16, u16),
    data: u64,
    /// Seconds left of the countdown.
    countdown: u64,
}

struct View {
    hwnd: HWND,
    settings: Entity<Settings>,
    menus: OpenMenu,
    /// Glint's menu is open.
    menu: bool,
    /// The button was down at the last tick.
    pressed: bool,
    seen: Seen,
    hidden: bool,
    /// Behind the topmost windows while a window is dragged: Windows' snap
    /// layouts open at the top of the screen.
    behind: bool,
    /// The drop's panel: 0 closed, 1 open.
    open: Slide,
    /// The pointer left the open drop.
    left: Option<Instant>,
    /// The drop's cards and its quick lines, as the settings have them.
    widgets: Vec<DropWidget>,
    quick: Vec<DropWidget>,
    /// The drop's right-click menu, while it is out.
    context: Option<drop::menu::Open>,
    timer: drop::Timer,
    /// The drop stays open till then, wherever the pointer is.
    held: Option<Instant>,
    /// The most the drop's panel may take, px.
    room: f32,
    /// The window's width and height at its tallest, px.
    size: (f32, f32),
    /// The window is tall now, and since when nothing needs that.
    tall: bool,
    low_since: Option<Instant>,
    /// The notification icons are out from under the chevron.
    tray_open: bool,
    /// The volume the wheel just set, written beside the speaker.
    volume: Option<(f32, Instant)>,
    /// The drop's pane of glass, in the Glass theme.
    glass: glass::Pane,
    /// The region last given to the window.
    region: Vec<(RECT, i32)>,
    _tick: Task<()>,
}

/// The app in front, its name and program; `None` for Glint's own windows.
fn front_app() -> Option<(String, String)> {
    let front = win::foreground();
    if front == 0 {
        return Some(Default::default());
    }
    let pid = win::process::of_window(win::hwnd(front));
    if pid == std::process::id() {
        return None;
    }
    let path = win::process::exe(pid)?;
    let name = if path.to_lowercase().ends_with("\\explorer.exe") {
        pick("File Explorer", "Explorateur de fichiers").to_string()
    } else {
        win::process::display_name(&path)
    };
    Some((name, path))
}

/// The battery, on a PC that has one: none is read otherwise.
fn battery() -> Option<glint_system::hardware::Battery> {
    glint_system::hardware::has_battery()
        .then(glint_system::hardware::snapshot)
        .flatten()
        .and_then(|s| s.battery.clone())
}

fn minute() -> (u16, u16) {
    let (.., hour, minute) = win::time::local_now();
    (hour, minute)
}

impl View {
    fn new(
        settings: Entity<Settings>,
        menus: OpenMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hwnd = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
            _ => HWND::default(),
        };
        win::prepare_overlay(hwnd);
        cx.observe(&settings, |bar, settings, cx| {
            let v = &settings.read(cx).v;
            bar.widgets = drop::list::cleaned(&v.drop_widgets);
            bar.quick = drop::list::cleaned(&v.drop_quick);
            cx.notify();
        })
        .detach();
        let v = &settings.read(cx).v;
        let widgets = drop::list::cleaned(&v.drop_widgets);
        let quick = drop::list::cleaned(&v.drop_quick);
        let tick = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if this
                    .update_in(cx, |bar, window, cx| bar.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let mut bar = Self {
            hwnd,
            settings,
            menus,
            menu: false,
            pressed: false,
            seen: Seen::default(),
            hidden: false,
            behind: false,
            open: Slide::new(0.0, 0.0, Instant::now(), Duration::ZERO, LINEAR),
            left: None,
            widgets,
            quick,
            context: None,
            timer: drop::Timer::Idle,
            held: None,
            room: WINDOW_HEIGHT - HEIGHT - 28.0,
            size: (0.0, WINDOW_HEIGHT),
            tall: false,
            low_since: None,
            tray_open: false,
            volume: None,
            glass: glass::Pane::default(),
            region: Vec::new(),
            _tick: tick,
        };
        bar.place(window, cx);
        bar
    }

    /// The window is to be tall: at once when the drop or a menu reaches under
    /// the band, and a while after nothing does. `GLINT_BAND=0`: always.
    fn wants_tall(&mut self, shows: &drop::Shows) -> bool {
        let to = self.open.target().max(self.open.at(Instant::now()));
        let needed = self.menu
            || self.context.is_some()
            || drop::size(shows, to).1 > BAND_HEIGHT
            || std::env::var("GLINT_BAND").is_ok_and(|v| v == "0");
        if needed {
            (self.tall, self.low_since) = (true, None);
        } else if self.tall
            && self.low_since.get_or_insert_with(Instant::now).elapsed() >= SHRINK_AFTER
        {
            (self.tall, self.low_since) = (false, None);
        }
        self.tall
    }

    /// At the top of its screen, its strip reserved and its window clipped.
    fn place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(now) = win::window_rect(self.hwnd) else {
            return;
        };
        let Some(monitor) = win::monitor_at((now.left + now.right) / 2, now.top + 1) else {
            return;
        };
        let k = window.scale_factor();
        let screen = monitor.rect;
        let tall = (WINDOW_HEIGHT * k)
            .round()
            .min((screen.bottom - screen.top) as f32);
        self.room = tall / k - HEIGHT - 28.0;
        self.size = ((screen.right - screen.left) as f32 / k, tall / k);
        let shows = self.shows();
        // Anchored at the top: what is drawn stays in place as it changes.
        let height = if self.wants_tall(&shows) {
            tall
        } else {
            (BAND_HEIGHT * k).round().min(tall)
        };
        let wanted = RECT {
            bottom: screen.top + height as i32,
            ..screen
        };
        // The client area goes to the screen's edges: the window has an
        // invisible frame around it.
        let client = win::client_rect(self.hwnd).unwrap_or(now);
        let (dx, dy) = (client.left - now.left, client.top - now.top);
        if (client.left, client.top, client.right, client.bottom)
            != (wanted.left, wanted.top, wanted.right, wanted.bottom)
        {
            let to = RECT {
                left: wanted.left - dx,
                top: wanted.top - dy,
                right: wanted.right + (now.right - client.right),
                bottom: wanted.bottom + (now.bottom - client.bottom),
            };
            // After this update: moved from inside it, GPUI would hear of its
            // new place while the app is borrowed, and drop it.
            let hwnd = self.hwnd;
            cx.foreground_executor()
                .spawn(async move { win::move_to(hwnd, to) })
                .detach();
            self.region.clear();
            // Drawn again at its new width.
            window.refresh();
        }
        let bar = RECT {
            bottom: screen.top + (HEIGHT * k).round() as i32,
            ..screen
        };
        shell::reserve_top(Some(shell::strip(Edge::Top, screen, bar)));

        // In the window's own coordinates.
        let width = screen.right - screen.left;
        let mut region = vec![(
            RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: (HEIGHT * k).round() as i32,
            },
            0,
        )];
        {
            // Where it is going, so that the region is not made each frame.
            let (w, h) = drop::size(&shows, self.open.target().max(self.open.at(Instant::now())));
            let logical = width as f32 / k;
            region.push((
                RECT {
                    left: ((logical - w) / 2.0 * k) as i32,
                    top: 0,
                    right: ((logical + w) / 2.0 * k) as i32,
                    bottom: (h * k).round() as i32 + 1,
                },
                0,
            ));
        }
        if let Some(menu) = &self.context {
            let (area, sub) = drop::menu::areas(menu, self.size);
            for (x, y, w, h) in [Some(area), sub].into_iter().flatten() {
                region.push((
                    RECT {
                        left: (x * k) as i32,
                        top: (y * k) as i32,
                        right: ((x + w) * k).ceil() as i32,
                        bottom: ((y + h) * k).ceil() as i32,
                    },
                    (13.0 * k) as i32,
                ));
            }
        }
        if self.menu {
            region.push((
                RECT {
                    left: (6.0 * k) as i32,
                    top: (HEIGHT * k).round() as i32,
                    right: ((6.0 + MENU_WIDTH) * k) as i32,
                    bottom: (MENU_BOTTOM * k) as i32,
                },
                (10.0 * k) as i32,
            ));
        }
        // The region is the window's, frame included.
        for (part, _) in &mut region {
            part.left += dx;
            part.right += dx;
            part.top += dy;
            part.bottom += dy;
        }
        if region != self.region {
            win::set_region(self.hwnd, win::region(&region));
            self.region = region;
        }
        let (theme, bar_theme) = {
            let v = &self.settings.read(cx).v;
            (v.menu_bar_theme, v.menu_bar_background)
        };
        let drop = {
            let to = self.open.target().max(self.open.at(Instant::now()));
            Some(drop::size(&shows, to))
        };
        let opened = self
            .glass
            .follow(theme, bar_theme, self.hwnd, wanted, monitor.rect, k, drop);
        if opened {
            cx.notify();
        }
    }

    /// The cursor is on the bar or on its open menu.
    fn under_cursor(&self, window: &Window) -> bool {
        let (Some(p), Some(w)) = (win::cursor(), win::client_rect(self.hwnd)) else {
            return false;
        };
        let k = window.scale_factor();
        let (x, y) = ((p.x - w.left) as f32 / k, (p.y - w.top) as f32 / k);
        (x >= 0.0 && (0.0..HEIGHT).contains(&y))
            || (self.menu && (6.0..6.0 + MENU_WIDTH).contains(&x) && y < MENU_BOTTOM)
    }

    /// The pointer is on the drop as it is now.
    fn on_drop_shape(&self, window: &Window) -> bool {
        let (Some(p), Some(w)) = (win::cursor(), win::client_rect(self.hwnd)) else {
            return false;
        };
        let shows = self.shows();
        let k = window.scale_factor();
        let (x, y) = ((p.x - w.left) as f32 / k, (p.y - w.top) as f32 / k);
        let width = (w.right - w.left) as f32 / k;
        let (dw, dh) = drop::size(&shows, self.open.at(Instant::now()));
        y >= 0.0 && y <= dh && (x - width / 2.0).abs() <= dw / 2.0
    }

    /// What the drop shows now.
    fn shows(&self) -> drop::Shows {
        drop::Shows::new(&self.widgets, &self.quick, self.timer, self.room)
    }

    fn list(&self, zone: drop::Zone) -> &[DropWidget] {
        match zone {
            drop::Zone::Panel => &self.widgets,
            drop::Zone::Quick => &self.quick,
        }
    }

    /// Changes one of the drop's lists, in the settings too.
    fn set_list(&mut self, zone: drop::Zone, list: Vec<DropWidget>, cx: &mut Context<Self>) {
        let field: fn(&mut DockSettings) -> &mut Vec<DropWidget> = match zone {
            drop::Zone::Panel => {
                self.widgets.clone_from(&list);
                |v| &mut v.drop_widgets
            }
            drop::Zone::Quick => {
                self.quick.clone_from(&list);
                |v| &mut v.drop_quick
            }
        };
        self.settings
            .update(cx, |s, cx| s.set(cx, |v| *field(v) = list));
        cx.notify();
    }

    /// A widget dragged to `zone`, onto another one or onto its empty room.
    pub(crate) fn dropped(
        &mut self,
        moved: drop::Moved,
        onto: Option<DropWidget>,
        zone: drop::Zone,
        cx: &mut Context<Self>,
    ) {
        // Dropped on the room of where it already is: it stays put.
        if onto.is_none() && moved.from == zone {
            return;
        }
        let list = drop::list::placed(self.list(zone), moved.widget, onto);
        self.set_list(zone, list, cx);
    }

    pub(crate) fn remove_widget(
        &mut self,
        widget: DropWidget,
        zone: drop::Zone,
        cx: &mut Context<Self>,
    ) {
        if self.list(zone).contains(&widget) {
            let list = drop::list::toggled(self.list(zone), widget);
            self.set_list(zone, list, cx);
        }
    }

    pub(crate) fn toggle_quick(
        &mut self,
        widget: DropWidget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let list = drop::list::toggled(&self.quick, widget);
        self.set_list(drop::Zone::Quick, list, cx);
        self.place(window, cx);
    }

    pub(crate) fn open_context(
        &mut self,
        at: Point<Pixels>,
        on: Option<(DropWidget, drop::Zone)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = false;
        self.context = Some(drop::menu::Open {
            at: (f32::from(at.x), f32::from(at.y)),
            on,
            sub: false,
        });
        // This press must not close what it opens; the window's region grows.
        self.pressed = true;
        self.place(window, cx);
        cx.notify();
    }

    pub(crate) fn set_submenu(&mut self, sub: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.context
            && menu.sub != sub
        {
            menu.sub = sub;
            self.place(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn close_context(&mut self, cx: &mut Context<Self>) {
        self.context = None;
        cx.notify();
    }

    /// The dock's gallery, on the drop's widgets.
    pub(crate) fn open_gallery(&mut self, cx: &mut Context<Self>) {
        self.context = None;
        self.slide_drop(0.0, cx);
        (self.menus)(MenuKind::DropGallery, cx);
    }

    pub(crate) fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.context = None;
        (self.menus)(MenuKind::Settings, cx);
        cx.notify();
    }

    /// The pointer is on the right-click menu or its submenu.
    fn on_context(&self, window: &Window) -> bool {
        let (Some(menu), Some(p), Some(w)) =
            (&self.context, win::cursor(), win::client_rect(self.hwnd))
        else {
            return false;
        };
        let k = window.scale_factor();
        let (x, y) = ((p.x - w.left) as f32 / k, (p.y - w.top) as f32 / k);
        let (area, sub) = drop::menu::areas(menu, self.size);
        [Some(area), sub]
            .into_iter()
            .flatten()
            .any(|(l, t, w, h)| x >= l && x <= l + w && y >= t && y <= t + h)
    }

    pub(crate) fn start_timer(&mut self, minutes: u64) {
        self.timer = drop::Timer::plain(Instant::now(), minutes);
    }

    pub(crate) fn start_pomodoro(&mut self) {
        self.timer = drop::Timer::pomodoro(Instant::now());
    }

    pub(crate) fn toggle_timer(&mut self) {
        self.timer = self.timer.toggled(Instant::now());
    }

    pub(crate) fn stop_timer(&mut self) {
        self.timer = drop::Timer::Idle;
    }

    fn slide_drop(&mut self, to: f32, cx: &mut Context<Self>) {
        if self.open.target() != to {
            self.open = self.open.retarget(Instant::now(), to, OPEN_TIME, RISE);
            cx.notify();
        }
    }

    /// The pointer moved on the drop.
    pub(crate) fn hover_drop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.left = None;
        if self.open.target() < 1.0 {
            self.slide_drop(1.0, cx);
            // The window's region grows before the drop does.
            self.place(window, cx);
        }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let screen = win::window_rect(self.hwnd)
            .and_then(|w| win::monitor_at((w.left + w.right) / 2, w.top + 1));
        let full_screen = screen.is_some_and(|m| win::cover::full_screen(m.rect));
        if full_screen != self.hidden {
            self.hidden = full_screen;
            self.menu = false;
            win::set_visible(self.hwnd, !full_screen);
            if full_screen {
                self.glass.hide();
            }
        }
        if self.hidden {
            return;
        }
        let dragged = win::window_dragged();
        if dragged != self.behind {
            self.behind = dragged;
            self.menu &= !dragged;
            self.glass.set_topmost(!dragged);
            win::set_topmost(self.hwnd, !dragged);
            cx.notify();
        }
        // A press elsewhere closes the menu.
        let pressed = win::mouse_button_down();
        let clicked = pressed && !self.pressed;
        if self.menu && clicked && !self.under_cursor(window) {
            self.menu = false;
            cx.notify();
        }
        self.pressed = pressed;
        if self
            .volume
            .is_some_and(|(_, at)| at.elapsed() >= VOLUME_SHOWN)
        {
            self.volume = None;
            cx.notify();
        }
        // The countdown is over: the drop comes down to say it.
        let now = Instant::now();
        if self.timer.step(now).is_some() {
            self.held = Some(now + RANG);
            self.slide_drop(1.0, cx);
        }
        self.held = self.held.filter(|till| now < *till);
        if self.context.is_some() && clicked && !self.on_context(window) {
            self.context = None;
            cx.notify();
        }
        // Open under the pointer, closed a moment after it left; not while its
        // menu is out or a widget is dragged.
        if self.open.target() > 0.0 {
            let stays = self.context.is_some() || self.held.is_some() || cx.has_active_drag();
            if stays || self.on_drop_shape(window) {
                self.left = None;
            } else if self.left.get_or_insert(now).elapsed() >= LINGER {
                self.left = None;
                self.slide_drop(0.0, cx);
            }
        }
        self.place(window, cx);
        // The dock gives the memory back once nothing moves, here either.
        if self.open.target() > 0.0 || self.menu || self.context.is_some() {
            win::memory::busy();
        }
        // Asked for, the services keep reading; a change is then seen below.
        let _ = (
            glint_media::audio::output(),
            battery(),
            glint_controls::controls(),
            glint_controls::bluetooth::devices(),
            tray::items(),
        );
        let (app, path) =
            front_app().unwrap_or_else(|| (self.seen.app.clone(), self.seen.path.clone()));
        let seen = Seen {
            app,
            path,
            minute: minute(),
            data: glint_core::feed::version(),
            countdown: self.timer.left(now).as_millis().div_ceil(1000) as u64,
        };
        // The open panel's playing time goes on.
        let playing = self.open.target() > 0.0 && win::time::unix_ms() % 1000 < 100;
        if seen != self.seen || playing {
            self.seen = seen;
            cx.notify();
        }
    }

    /// Glint's menu, under its button.
    fn menu_list(&self, look: &drop::Look, cx: &mut Context<Self>) -> AnyElement {
        type Run = fn(&mut View, &mut App);
        let fg = look.fg;
        let entries: [(&'static str, Run); 5] = [
            (
                pick("Glint Settings…", "Réglages de Glint…"),
                |bar, cx| {
                    (bar.menus)(MenuKind::Settings, cx);
                },
            ),
            (pick("Show desktop", "Afficher le bureau"), |_, _| {
                glint_controls::show_desktop();
            }),
            (
                pick("Notification centre", "Centre de notifications"),
                |_, _| {
                    glint_controls::notifications();
                },
            ),
            (pick("Task Manager", "Gestionnaire des tâches"), |_, _| {
                win::process::open("taskmgr.exe");
            }),
            (pick("Lock", "Verrouiller"), |_, _| {
                glint_controls::lock();
            }),
        ];
        let hover = look.hover;
        div()
            .absolute()
            .left(px(6.0))
            .top(px(HEIGHT + 2.0))
            .w(px(MENU_WIDTH))
            .p(px(6.0))
            .rounded(px(10.0))
            .bg(look.fill)
            .border_1()
            .border_color(look.stroke)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(MENU_ROW))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .child(ui::text(
                        format!("Glint {}", glint_core::product::VERSION),
                        12.0,
                        look.dim,
                    )),
            )
            .children(entries.into_iter().enumerate().map(|(i, (label, run))| {
                div()
                    .id(("menu-bar-entry", i))
                    .h(px(MENU_ROW))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(ui::text(label, 13.0, fg))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.menu = false;
                        run(bar, cx);
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }
}

/// What the bar's text and icons are drawn with, on its ground.
#[derive(Clone, Copy)]
struct Ink {
    fg: Hsla,
    hover: Hsla,
    /// On the wallpaper: white, with a shadow for the light ones.
    floating: bool,
}

impl Ink {
    fn on(bar: BarTheme, glass: &ui::Theme) -> Self {
        if bar == BarTheme::Transparent {
            return Self {
                fg: gpui::white(),
                hover: gpui::white().opacity(0.16),
                floating: true,
            };
        }
        let look = drop::look(bar, 0.0, glass);
        Self {
            fg: look.fg,
            hover: look.hover,
            floating: false,
        }
    }
}

/// A clickable part of the bar.
fn item(id: impl Into<SharedString>, ink: Ink) -> gpui::Stateful<gpui::Div> {
    let hover = ink.hover;
    div()
        .id(id.into())
        .h(px(HEIGHT - 10.0))
        .px(px(6.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
}

/// The bar's text.
fn label(text: impl Into<SharedString>, size: f32, ink: Ink) -> AnyElement {
    let text = text.into();
    let draw = move |color| ui::strong(text.clone(), size, color).into_any_element();
    if ink.floating {
        drop::floating(draw)
    } else {
        draw(ink.fg)
    }
}

fn icon(name: &'static str, size: f32, ink: Ink) -> AnyElement {
    let draw = move |color| ui::glyph(name, size, color).into_any_element();
    if ink.floating {
        drop::floating(draw)
    } else {
        draw(ink.fg)
    }
}

fn device_icon(kind: glint_controls::bluetooth::Kind) -> &'static str {
    use glint_controls::bluetooth::Kind;
    match kind {
        Kind::Headphones => "headphones",
        Kind::Mouse => "device-mouse",
        Kind::Keyboard => "keyboard",
        Kind::Gamepad => "device-gamepad",
        Kind::Phone => "device-phone",
        Kind::Watch => "device-watch",
        Kind::Speaker => "speaker",
        Kind::Computer | Kind::Other => "bluetooth",
    }
}

/// The PC's battery: filled to its level, green and with a bolt on the mains.
fn battery_icon(level: f32, plugged: bool, ink: Ink) -> impl IntoElement {
    let fill: Hsla = if plugged {
        gpui::rgb(0x34c759).into()
    } else if level <= 0.2 {
        gpui::rgb(0xff453a).into()
    } else {
        ink.fg
    };
    div()
        .flex()
        .items_center()
        .gap(px(1.0))
        .child(
            div()
                .relative()
                .w(px(22.0))
                .h(px(11.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(ink.fg.opacity(0.85))
                .child(
                    div()
                        .absolute()
                        .left(px(1.0))
                        .top(px(1.0))
                        .h(px(7.0))
                        .w(px(18.0 * level.clamp(0.0, 1.0)))
                        .rounded(px(1.0))
                        .bg(fill),
                )
                .children(plugged.then(|| {
                    div()
                        .absolute()
                        .left(px(6.0))
                        .top(px(0.0))
                        .child(ui::glyph("bolt", 9.0, ink.fg))
                })),
        )
        .child(
            div()
                .w(px(2.0))
                .h(px(4.0))
                .rounded(px(1.0))
                .bg(ink.fg.opacity(0.85)),
        )
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui::frame_starts(window);
        let (theme, bar_theme) = {
            let v = &self.settings.read(cx).v;
            (v.menu_bar_theme, v.menu_bar_background)
        };
        let glassy = ui::Theme::new(&self.settings.read(cx).v, self.glass.is_on());
        let ink = Ink::on(bar_theme, &glassy);
        let at = glint_platform::frame_clock::next_vblank();
        let open = self.open.at(at);
        if !self.open.done(at) {
            ui::frames::next_frame(window);
        }
        let width = win::client_rect(self.hwnd)
            .map_or(0.0, |w| (w.right - w.left) as f32 / window.scale_factor());
        let audio = glint_media::audio::output();
        let battery = battery();
        let controls = glint_controls::controls();
        let language = controls
            .as_ref()
            .filter(|c| c.layouts > 1)
            .and_then(|c| c.language.clone());
        let quiet = controls.as_ref().is_some_and(|c| c.quiet);
        let bluetooth = glint_controls::bluetooth::devices();

        let tray = tray::items().unwrap_or_default();
        let icons = tray.iter().take(TRAY).enumerate().map(|(i, icon)| {
            let (left, right) = (icon.path.clone(), icon.path.clone());
            item(format!("menu-bar-tray-{i}"), ink)
                .aria_label(SharedString::from(icon.name.clone()))
                .child(match &icon.icon {
                    Some(png) => div()
                        .relative()
                        .size(px(16.0))
                        .child(ui::photo(
                            ui::Photo::Bytes(png.clone()),
                            ui::Fit::Contain,
                            0.0,
                        ))
                        .into_any_element(),
                    None => ui::app_tile(&icon.path, &icon.name, 16.0),
                })
                .on_click(move |_, _, _| glint_apps::activate_path(&left))
                .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                    cx.stop_propagation();
                    tray::menu(&right);
                })
        });

        // The icons slide out of the chevron, and back.
        let icons: Vec<_> = icons
            .map(|icon| div().flex_none().child(icon).into_any_element())
            .collect();
        let count = icons.len() as f32;
        let tray_width = count * TRAY_ICON + (count - 1.0).max(0.0) * TRAY_GAP;
        let icons = (count > 0.0).then(|| {
            ui::motion::glide(
                "menu-bar-tray",
                f32::from(u8::from(self.tray_open)),
                ui::motion::SOFT,
                move |v| {
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(TRAY_GAP))
                        .overflow_hidden()
                        .w(px(tray_width * v))
                        // Away, it does not count in the row's gaps.
                        .ml(px(-TRAY_GAP * (1.0 - v)))
                        .opacity(v)
                        .children(if v > 0.0 { icons } else { Vec::new() })
                },
            )
        });

        let written = self.volume.map(|(v, _)| v);
        let sound = audio.map(|out| {
            let (volume, muted) = (out.volume, out.muted);
            let glyph = if muted || volume <= 0.0 {
                "speaker-muted"
            } else {
                "speaker"
            };
            // A click mutes, the wheel changes the volume.
            item("menu-bar-sound", ink)
                .child(icon(glyph, 14.0, ink))
                .children(written.map(|v| {
                    let text = format!("{:.0}%", v * 100.0);
                    ui::motion::glide("menu-bar-volume", 1.0, ui::motion::SOFT, move |t| {
                        div().opacity(t).child(label(text, 12.0, ink))
                    })
                    .from(0.0)
                }))
                .aria_label(SharedString::from(format!("{:.0}%", volume * 100.0)))
                .on_click(move |_, _, _| glint_media::audio::mute_master(!muted))
                .on_scroll(cx.listener(move |bar, e: &ScrollEvent, _, cx| {
                    let y = match e.delta {
                        ScrollDelta::Lines(p) => p.y,
                        ScrollDelta::Pixels(p) => f32::from(p.y),
                    };
                    if y != 0.0 {
                        let step = 0.02 * y.signum();
                        // From what was just set: the service may not say it yet.
                        let from = bar.volume.map_or(volume, |(v, _)| v);
                        let to = (from + step).clamp(0.0, 1.0);
                        glint_media::audio::set_master(to);
                        bar.volume = Some((to, Instant::now()));
                        cx.notify();
                    }
                }))
        });

        let chevron = (!tray.is_empty()).then(|| {
            item("menu-bar-chevron", ink)
                .child(icon(
                    if self.tray_open {
                        "chevron-right"
                    } else {
                        "tray-chevron"
                    },
                    13.0,
                    ink,
                ))
                .on_click(cx.listener(|bar, _, _, cx| {
                    bar.tray_open = !bar.tray_open;
                    cx.notify();
                }))
        });

        // The batteries of the Bluetooth devices that tell theirs.
        let devices = bluetooth
            .iter()
            .flat_map(|d| &d.devices)
            .filter_map(|d| Some((d, d.battery?)))
            .take(DEVICES)
            .enumerate()
            .map(|(i, (device, level))| {
                item(format!("menu-bar-device-{i}"), ink)
                    .aria_label(SharedString::from(device.name.clone()))
                    .child(icon(device_icon(device.kind), 14.0, ink))
                    .child(label(format!("{level}%"), 12.0, ink))
                    .on_click(|_, _, _| glint_controls::bluetooth::open_settings())
            });

        let right = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(icons)
            .children(chevron)
            .children(devices)
            .children(battery.map(|b| {
                item("menu-bar-battery", ink)
                    .aria_label(SharedString::from(format!("{:.0}%", b.level * 100.0)))
                    .child(battery_icon(b.level, b.plugged, ink))
                    .on_click(|_, _, _| win::process::open("ms-settings:batterysaver"))
            }))
            .children(sound)
            .child(
                item("menu-bar-network", ink)
                    .child(icon("wifi", 14.0, ink))
                    .on_click(|_, _, _| win::process::open("ms-availablenetworks:")),
            )
            .children(bluetooth.as_ref().and_then(|d| d.radio).map(|on| {
                item("menu-bar-bluetooth", ink)
                    .opacity(if on { 1.0 } else { 0.45 })
                    .child(icon("bluetooth", 14.0, ink))
                    .on_click(|_, _, _| glint_controls::bluetooth::open_settings())
            }))
            .children(language.map(|(code, _)| {
                item("menu-bar-language", ink)
                    .child(label(code, 12.0, ink))
                    .on_click(|_, _, _| glint_controls::next_language())
            }))
            .child(
                item("menu-bar-quick-settings", ink)
                    .child(icon("quick-settings", 14.0, ink))
                    .on_click(|_, _, _| glint_controls::quick_settings()),
            )
            .child(
                item("menu-bar-clock", ink)
                    .child(label(win::time::local_time_text(), 12.5, ink))
                    .on_click(|_, _, _| glint_controls::notifications()),
            )
            .child(
                item("menu-bar-bell", ink)
                    .child(icon(if quiet { "bell-off" } else { "bell" }, 14.0, ink))
                    .on_click(|_, _, _| glint_controls::notifications()),
            );

        let left = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                item("menu-bar-glint", ink)
                    .child(icon("command", 15.0, ink))
                    .on_click(cx.listener(|bar, _, window, cx| {
                        bar.menu = !bar.menu;
                        // This press must not close what it opens.
                        bar.pressed = true;
                        bar.place(window, cx);
                        cx.notify();
                    })),
            )
            .children((!self.seen.path.is_empty()).then(|| {
                div()
                    .pl(px(4.0))
                    .child(ui::app_tile(&self.seen.path, &self.seen.app, 18.0))
            }))
            .child(
                div()
                    .px(px(6.0))
                    .child(label(self.seen.app.clone(), 13.0, ink)),
            );

        let shows = self.shows();
        let under_drop = drop::worn(theme, bar_theme) == BarTheme::Glass;
        self.glass.draw(
            bar_theme == BarTheme::Glass,
            under_drop.then(|| (drop::size(&shows, open), open)),
            width,
            !self.open.done(at),
            window.scale_factor(),
        );
        // The bar's ground, not tinting a see-through drop a second time.
        let ground = (bar_theme != BarTheme::Transparent).then(|| {
            let look = drop::look(bar_theme, 0.0, &glassy);
            let hole = under_drop.then(|| {
                let (w, h) = drop::size(&shows, open);
                ground::Hole {
                    x: (width - w) / 2.0,
                    w,
                    h,
                    r: drop::radius(open, w, h),
                }
            });
            // The glass has a highlight of its own along the bottom.
            let line = if bar_theme == BarTheme::Glass {
                gpui::transparent_black()
            } else {
                look.stroke
            };
            ground::ground(look.fill, line, hole)
        });
        let drop = self.drop_view(&shows, theme, bar_theme, &glassy, open, width, cx);
        // The menu keeps a ground of its own in every theme (no glass under
        // it): the bar's, else the drop's.
        let opaque = ui::Theme::new(&self.settings.read(cx).v, false);
        let menu_theme = if bar_theme == BarTheme::Transparent {
            theme
        } else {
            bar_theme
        };
        let look = drop::look(menu_theme, 1.0, &opaque);

        div()
            .size_full()
            .relative()
            .font_family(ui::FONT)
            .children(ground)
            .child(
                div()
                    .w_full()
                    .h(px(HEIGHT))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(left)
                    .child(right),
            )
            .child(drop)
            .children(
                self.context
                    .map(|open| {
                        let accent = glassy.accent;
                        drop::menu::view(&open, &self.quick, self.size, &look, accent, cx)
                    })
                    .into_iter()
                    .flatten(),
            )
            .children(self.menu.then(|| {
                // It comes down as it fades in.
                let menu = self.menu_list(&look, cx);
                ui::motion::glide("menu-bar-menu", 1.0, ui::motion::SOFT, move |t| {
                    div()
                        .absolute()
                        .left_0()
                        .top(px(-6.0 * (1.0 - t)))
                        .size_full()
                        .opacity(t)
                        .child(menu)
                })
                .from(0.0)
            }))
    }
}
