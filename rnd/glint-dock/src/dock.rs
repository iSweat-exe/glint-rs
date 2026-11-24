//! The dock: a GPUI window over the screen's work area, clipped by a window
//! region to what it shows (the pill, open menus), with the glass window
//! right under it, clipped the same way. Clicks anywhere else reach the apps
//! behind. (The Tauri dock does the same with its window strip.)
//!
//! - Shapes and their motion are the dock's own: the pill (which slides),
//!   menus (which grow, `menus.rs`). Each render hands them to the glass,
//!   which evaluates the same motion for the same vblank.
//! - The dock slides away when the cursor has left it for `LINGER` and no
//!   menu is open, and comes back when the cursor touches the bottom edge
//!   under it. Once away, both windows are hidden.
//! - Menus close on a click outside them (any app), when another app comes
//!   to the front, or when what opened them is clicked again.
//! - `GLINT_DOCK_PEEK=0` keeps the dock up.
//! - The settings (backend/settings.rs) are the dock's: it applies what is
//!   its own (glass, frame rate, language, theme) and hands the rest to the
//!   backend (`apply_settings`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, SharedString, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Task, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, div, prelude::*, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, SW_HIDE, SW_SHOWNOACTIVATE,
    SetWindowLongPtrW, ShowWindowAsync, WS_EX_NOACTIVATE,
};

use crate::backend::settings::{DockSettings, Glass, Settings};
use crate::backend::shell;
use crate::bar::{self, Item};
use crate::glass::window::{GlassWindow, LAUNCHER_HOTKEY};
use crate::glass::{self, native};
use crate::menus::{self, Kind, Menu};
use crate::panels::{self, Ctx, PanelKind};
use crate::slide::{RISE, RISE_TIME, SINK, SINK_TIME, Shape, Slide};
use crate::strings;
use crate::ui::Theme;
use crate::widgets::clock::Clock;
use crate::{clock, look, paint, win};

/// The bar, logical px (tokens.ts: dockHeight 80, radius 26, bottomMargin 8).
const PILL_H: f32 = bar::HEIGHT;
const PILL_R: f32 = bar::RADIUS;
/// Gap under the bar to the bottom of the work area.
const GAP: f32 = 8.0;
/// Offset that takes the pill (and its shadow) below the work area.
const AWAY: f32 = PILL_H + GAP + 12.0;
/// Shadows (drawn by the glass, outside the shapes only), as the Tauri dock's CSS.
const PILL_SHADOW: native::Shadow = native::Shadow {
    y: 4.0,
    blur: 12.0,
    alpha: 0.22,
};
/// Least room kept around a shape in the window region.
const REGION_MARGIN: f32 = 4.0;
/// How long the dock stays after the cursor left it.
const LINGER: Duration = Duration::from_millis(700);
/// How often the cursor is checked (the Tauri dock's peek check).
const POLL: Duration = Duration::from_millis(50);

/// What the bar holds, left to right (the Tauri layout model, here in memory).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    Wallpaper,
    /// The apps cluster (pinned, then running).
    Apps,
    Separator,
    Widget(bar::Widget),
    Tray,
}

fn default_layout() -> Vec<Slot> {
    let mut v = vec![Slot::Wallpaper, Slot::Apps, Slot::Separator];
    v.extend(bar::Widget::BAR.iter().map(|w| Slot::Widget(*w)));
    v.push(Slot::Tray);
    v
}

/// The "+" slot of the edit mode (opens the gallery).
const ADD_SLOT: f32 = 52.0;

pub fn open(cx: &mut App) -> anyhow::Result<()> {
    let display = cx
        .primary_display()
        .ok_or_else(|| anyhow::anyhow!("no display"))?;
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(display.visible_bounds())),
            display_id: Some(display.id()),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            focus: false,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| Dock::new(window, cx)),
    )?;
    Ok(())
}

/// What the cursor is on (its highlight is a continuous-corner path, which
/// GPUI's `hover` style cannot draw).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hover {
    Item(Item),
    MenuRow(usize),
}

pub struct Dock {
    ui: HWND,
    pub hovered: Option<Hover>,
    glass: Option<GlassWindow>,
    /// The glass renderer gave up (no D3D11, no capture...): opaque panes instead.
    glass_failed: Arc<AtomicBool>,
    slide: Slide,
    /// Open menus; at most one not closing (others finish their exit).
    menus: Vec<Menu>,
    /// The front window when the open menu opened: another one closes it.
    front: isize,
    /// Centre x of the items that open popovers, from the last layout.
    anchors: Anchors,
    /// What the bar holds, and its apps.
    layout: Vec<Slot>,
    apps: Vec<crate::backend::apps::App>,
    /// The edit mode: items framed, with remove and keep badges, and "+".
    pub editing: bool,
    apps_checked: Instant,
    /// The dock's client area the glass was last placed on (screen px).
    placed: Option<RECT>,
    /// The region last given to both windows.
    region: Vec<(RECT, i32)>,
    /// Both windows hidden (the dock is away).
    hidden: bool,
    last_over: Instant,
    peek: bool,
    clock: Entity<Clock>,
    settings: Entity<Settings>,
    /// The settings last applied (to apply only what changed).
    applied: Option<DockSettings>,
    _poll: Task<()>,
}

impl Dock {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ui = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
            _ => HWND::default(),
        };
        prepare_ui_window(ui);

        let glass_failed = Arc::new(AtomicBool::new(false));
        let glass = match GlassWindow::create() {
            Ok(g) => {
                g.own(ui);
                if !g.register_launcher_hotkey() {
                    log::warn!("launcher: Alt+Space is taken by another app");
                }
                let failed = glass_failed.clone();
                glass::start(ui, g.hwnd(), move |e| {
                    log::error!("glass off: {e}");
                    failed.store(true, Ordering::SeqCst);
                });
                Some(g)
            }
            Err(e) => {
                log::error!("glass window: {e}");
                glass_failed.store(true, Ordering::SeqCst);
                None
            }
        };

        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                if this
                    .update_in(cx, |dock, window, cx| dock.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });

        let settings = cx.new(|_| Settings::load());
        cx.observe(&settings, |dock: &mut Dock, _, cx| {
            dock.apply_settings(cx);
            cx.notify();
        })
        .detach();

        let mut dock = Self {
            ui,
            hovered: None,
            glass,
            glass_failed,
            // Rises into place at launch: the first sync test.
            slide: Slide::still(AWAY),
            menus: Vec::new(),
            front: 0,
            anchors: Default::default(),
            layout: default_layout(),
            apps: bar::bar_apps(),
            apps_checked: Instant::now(),
            // GLINT_DOCK_EDIT=1: in the edit mode at launch (development).
            editing: std::env::var("GLINT_DOCK_EDIT").is_ok_and(|v| v == "1"),
            placed: None,
            region: Vec::new(),
            hidden: false,
            last_over: Instant::now(),
            peek: std::env::var("GLINT_DOCK_PEEK").map_or(true, |v| v != "0"),
            clock: cx.new(Clock::new),
            settings,
            applied: None,
            _poll: poll,
        };
        dock.apply_settings(cx);
        // The apps' icons, from the shell, off the UI thread; then redraw.
        let mut first: Vec<SharedString> = dock.apps.iter().map(|a| a.path.clone()).collect();
        first.push(bar::CLAUDE_APP.into());
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { crate::backend::apps::warm(first) })
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        dock.place_glass(window);
        dock.update_region(window, Instant::now());
        dock.show_glass(true);
        dock.slide_to(0.0, cx);
        // GLINT_DOCK_OPEN: a menu open at launch (development, screenshots).
        if let Some(kind) = std::env::var("GLINT_DOCK_OPEN")
            .ok()
            .as_deref()
            .and_then(Kind::parse)
        {
            cx.defer_in(window, move |dock, window, cx| dock.open(kind, window, cx));
        }
        dock
    }

    // ------------------------------------------------------------ geometry

    fn area(window: &Window) -> (f32, f32) {
        let s = window.viewport_size();
        (f32::from(s.width), f32::from(s.height))
    }

    /// The pill at rest, logical px of the window.
    /// The bar's width: its slots, gaps and padding.
    fn bar_width(&self) -> f32 {
        let slots: f32 = self.layout.iter().map(|s| self.slot_width(*s)).sum();
        let mut n = self.layout.len();
        let mut w = slots;
        if self.editing {
            w += ADD_SLOT;
            n += 1;
        }
        2.0 * bar::PAD + w + n.saturating_sub(1) as f32 * bar::GAP
    }

    fn slot_width(&self, s: Slot) -> f32 {
        match s {
            Slot::Wallpaper => bar::UNIT,
            // The grip of the edit mode adds 14 px.
            Slot::Apps => self.apps.len() as f32 * bar::APP_SLOT + if self.editing { APPS_GRIP } else { 0.0 },
            Slot::Separator => bar::separator_width(),
            Slot::Widget(w) => w.width(),
            Slot::Tray => bar::tray_width(),
        }
    }

    fn pill(&self, window: &Window) -> Shape {
        let (w, h) = Self::area(window);
        let bar_w = self.bar_width().min(w - 16.0);
        Shape {
            x: ((w - bar_w) / 2.0).round(),
            y: h - GAP - PILL_H,
            w: bar_w,
            h: PILL_H,
            r: PILL_R,
            opacity: 1.0,
        }
    }

    /// A shape in screen px (for the cursor), from the window's client origin.
    fn on_screen(&self, s: Shape, window: &Window) -> Option<RECT> {
        let c = self.placed?;
        let k = window.scale_factor();
        Some(RECT {
            left: c.left + (s.x * k).round() as i32,
            top: c.top + (s.y * k).round() as i32,
            right: c.left + ((s.x + s.w) * k).round() as i32,
            bottom: c.top + ((s.y + s.h) * k).round() as i32,
        })
    }

    /// The cursor is on the pill or an open menu.
    fn cursor_on_shapes(&self, cursor: POINT, window: &Window) -> bool {
        let pill = (self.slide.target() == 0.0).then(|| self.pill(window));
        pill.into_iter()
            .chain(self.menus.iter().filter(|m| !m.closing()).map(|m| m.shape))
            .filter_map(|s| self.on_screen(s, window))
            .any(|r| win::contains(r, cursor))
    }

    /// The glass window on the dock's client area, and the glass target.
    /// Checked on every tick: a no-op unless the dock window moved.
    fn place_glass(&mut self, window: &Window) {
        let Some(client) = win::client_rect(self.ui) else {
            return;
        };
        if self.placed == Some(client) {
            return;
        }
        self.placed = Some(client);
        self.region.clear(); // re-applied with the new place
        if let Some(g) = &self.glass {
            g.place(client);
        }
        let monitor = win::monitor_at(
            (client.left + client.right) / 2,
            (client.top + client.bottom) / 2,
        );
        glass::set_target(monitor.map(|m| glass::Target {
            client,
            monitor: m.rect,
            scale: window.scale_factor() as f64,
        }));
    }

    /// Both windows take clicks (and show) only on the pill and the menus,
    /// with room for shadows. The pill's part reaches down to the window's
    /// bottom: it slides through there.
    fn update_region(&mut self, window: &Window, now: Instant) {
        let k = window.scale_factor();
        let px = |v: f32| (v * k).round() as i32;
        let mut parts: Vec<(RECT, i32)> = Vec::new();
        let away = self.slide.target() != 0.0 && self.slide.done(now);
        if !away {
            let p = self.pill(window);
            let (_, h) = Self::area(window);
            let m = PILL_SHADOW.reach().max(REGION_MARGIN);
            parts.push((
                RECT {
                    left: px(p.x - m),
                    top: px(p.y - m),
                    right: px(p.x + p.w + m),
                    bottom: px(h),
                },
                px(p.r + m),
            ));
        }
        for menu in &self.menus {
            let s = menu.shape;
            let m = menus::SHADOW.reach().max(REGION_MARGIN);
            let below = menu.grow.nudge.max(0.0);
            parts.push((
                RECT {
                    left: px(s.x - m),
                    top: px(s.y - m - (-menu.grow.nudge).max(0.0)),
                    right: px(s.x + s.w + m),
                    bottom: px(s.y + s.h + m + below),
                },
                px(s.r + m),
            ));
        }
        if parts == self.region {
            return;
        }
        self.region = parts.clone();
        // The dock window's region is in window coordinates: its client area
        // may start inside it.
        let (dx, dy) = match (win::window_rect(self.ui), self.placed) {
            (Some(w), Some(c)) => (c.left - w.left, c.top - w.top),
            _ => (0, 0),
        };
        let shifted: Vec<(RECT, i32)> = parts
            .iter()
            .map(|(r, rad)| {
                (
                    RECT {
                        left: r.left + dx,
                        top: r.top + dy,
                        right: r.right + dx,
                        bottom: r.bottom + dy,
                    },
                    *rad,
                )
            })
            .collect();
        win::set_region(self.ui, win::region(&shifted));
        if let Some(g) = &self.glass {
            g.set_region(win::region(&parts));
        }
    }

    // ------------------------------------------------------------ settings

    /// Applies what changed in the settings: the glass's look and frame
    /// rate and the language here, the shell's switches through the backend.
    fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let s = self.settings.read(cx).v.clone();
        let before = self.applied.take();
        let changed = |f: fn(&DockSettings) -> bool| before.as_ref().is_none_or(|b| f(b) != f(&s));
        strings::set_language(s.language);
        if before.as_ref().is_none_or(|b| b.glass != s.glass) {
            native::set_look(glass_look(&s.glass));
        }
        if before.as_ref().is_none_or(|b| b.glass_fps != s.glass_fps) {
            // GLINT_GLASS_FPS (0 = every refresh) wins over the setting.
            let env = std::env::var("GLINT_GLASS_FPS").ok().and_then(|v| v.parse().ok());
            glass::set_fps(env.unwrap_or(s.glass_fps.cap()));
        }
        if before.is_some() {
            // At launch the shell is as the backend left it; afterwards, changes only.
            if changed(|d| d.hide_native_taskbar) {
                shell::set_hide_taskbar(s.hide_native_taskbar);
            }
            if changed(|d| d.reserve_space) {
                shell::set_reserve(s.reserve_space);
            }
            if changed(|d| d.follow_screen) {
                shell::set_follow(s.follow_screen);
            }
            if before.as_ref().is_some_and(|b| b.bar_size != s.bar_size || b.position != s.position) {
                log::info!("dock: bar size and position are saved, not applied yet (the pill is fixed)");
            }
        }
        self.applied = Some(s);
    }

    fn theme(&self, cx: &App) -> Theme {
        Theme::new(&self.settings.read(cx).v, self.glass.is_some())
    }

    /// Opens `kind` (or closes it if it is open): over the item that opens
    /// it (the tray, the clock's panel), else above the dock's middle.
    pub fn open(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let anchor = match kind {
            Kind::Tray => self.anchor(Item::Tray),
            Kind::Panel(PanelKind::Wallpaper) if self.layout.contains(&Slot::Wallpaper) => {
                self.anchor(Item::Wallpaper)
            }
            Kind::Panel(k) => match bar::Widget::BAR
                .iter()
                .find(|w| w.panel() == k && self.layout.contains(&Slot::Widget(**w)))
            {
                Some(w) => self.anchor(Item::Widget(*w)),
                None => Self::area(window).0 / 2.0,
            },
            _ => Self::area(window).0 / 2.0,
        };
        self.toggle_menu(kind, anchor, window, cx);
    }

    /// What a menu shows (none for the right-click menu).
    fn view(&self, kind: Kind, cx: &mut Context<Self>) -> Option<gpui::AnyView> {
        let ctx = Ctx {
            dock: cx.entity().downgrade(),
            settings: self.settings.clone(),
            glass: self.glass.is_some(),
        };
        Some(match kind {
            Kind::Context => return None,
            Kind::Launcher => panels::view(&ctx, cx, panels::launcher::Launcher::new).into(),
            Kind::Tray => panels::view(&ctx, cx, panels::tray::Tray::new).into(),
            Kind::Settings => panels::view(&ctx, cx, panels::settings::SettingsPanel::new).into(),
            Kind::Gallery => panels::view(&ctx, cx, panels::gallery::Gallery::new).into(),
            Kind::Panel(k) => panels::panel(k, &ctx, cx),
        })
    }

    // ------------------------------------------------------------ state

    fn show_glass(&self, on: bool) {
        if let Some(g) = &self.glass {
            g.show(on);
        }
    }

    fn show_windows(&mut self, window: &mut Window) {
        if !self.hidden {
            return;
        }
        // The last frames of both windows were drawn with nothing on screen.
        self.hidden = false;
        self.show_glass(true);
        unsafe {
            let _ = ShowWindowAsync(self.ui, SW_SHOWNOACTIVATE);
        }
        self.placed = None; // the target was cleared on hide
        self.place_glass(window);
        window.refresh();
    }

    fn hide_windows(&mut self) {
        self.hidden = true;
        glass::set_target(None);
        unsafe {
            let _ = ShowWindowAsync(self.ui, SW_HIDE);
        }
        self.show_glass(false);
    }

    fn slide_to(&mut self, to: f32, cx: &mut Context<Self>) {
        if self.slide.target() == to {
            return;
        }
        let (time, curve) = if to > 0.0 {
            (SINK_TIME, SINK)
        } else {
            (RISE_TIME, RISE)
        };
        self.slide = self.slide.retarget(Instant::now(), to, time, curve);
        native::set_slide(self.slide);
        cx.notify();
    }

    fn open_menu(&self) -> Option<Kind> {
        self.menus.iter().find(|m| !m.closing()).map(|m| m.kind)
    }

    /// Opens `kind` (closing the one open), or closes it if it is the one
    /// open. A popover still closing opens again from where it is; the
    /// right-click menu always opens anew, where the cursor is.
    fn toggle_menu(
        &mut self,
        kind: Kind,
        anchor: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = Instant::now();
        let again = kind != Kind::Context && self.open_menu() == Some(kind);
        for m in &mut self.menus {
            m.close(now);
        }
        if !again {
            self.show_windows(window);
            self.front = unsafe { GetForegroundWindow() }.0 as isize;
            match self
                .menus
                .iter_mut()
                .find(|m| m.kind == kind && kind != Kind::Context)
            {
                Some(m) => m.reopen(now),
                None => {
                    let pill_top = self.pill(window).y;
                    let mut menu = Menu::open(kind, anchor, Self::area(window), pill_top, self.editing, now);
                    menu.view = self.view(kind, cx);
                    self.menus.push(menu);
                }
            }
        }
        self.update_region(window, now);
        cx.notify();
    }

    pub fn close_menus(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.menus.iter().all(Menu::closing) {
            return;
        }
        for m in &mut self.menus {
            m.close(now);
        }
        cx.notify();
    }

    pub fn set_hover(&mut self, what: Hover, on: bool, cx: &mut Context<Self>) {
        let next = if on {
            Some(what)
        } else if self.hovered == Some(what) {
            None
        } else {
            self.hovered
        };
        if next != self.hovered {
            self.hovered = next;
            cx.notify();
        }
    }

    fn anchor(&self, item: Item) -> f32 {
        self.anchors.borrow().get(&item).copied().unwrap_or(0.0)
    }

    /// Enters or leaves the edit mode.
    pub fn set_editing(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.editing != on {
            self.editing = on;
            self.close_menus(cx);
            cx.notify();
        }
    }

    /// The edit mode's "Insert Separator" (DockMenu.tsx): one more at the end.
    pub fn insert_separator(&mut self, cx: &mut Context<Self>) {
        let at = self.layout.iter().position(|s| *s == Slot::Tray).unwrap_or(self.layout.len());
        self.layout.insert(at, Slot::Separator);
        self.close_menus(cx);
        cx.notify();
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        // Running apps (dots, apps not pinned): every 2 s, kept while editing.
        if !self.editing && now - self.apps_checked > Duration::from_secs(2) {
            self.apps_checked = now;
            let apps = bar::bar_apps();
            if apps != self.apps {
                self.apps = apps;
                cx.notify();
            }
        }
        if self.glass_failed.load(Ordering::SeqCst) && self.glass.is_some() {
            self.glass = None; // gives the dock window back, destroys the glass window
            cx.notify();
        }
        if LAUNCHER_HOTKEY.swap(false, Ordering::SeqCst) {
            self.open(Kind::Launcher, window, cx);
        }
        if !self.hidden {
            self.place_glass(window);
        }
        let Some(cursor) = win::cursor() else {
            return;
        };
        let on_shapes = self.cursor_on_shapes(cursor, window);

        // Menus: a click elsewhere, or another app in front, closes them.
        if self.open_menu().is_some() {
            let front = unsafe { GetForegroundWindow() }.0 as isize;
            if (win::mouse_button_down() && !on_shapes) || front != self.front {
                self.close_menus(cx);
            }
            self.last_over = now;
        }
        if self.editing && win::mouse_button_down() && !on_shapes && self.open_menu().is_none() {
            self.set_editing(false, cx);
        }
        self.update_region(window, now);

        if !self.peek || self.editing {
            return;
        }
        let pill = self.on_screen(self.pill(window), window);
        if self.slide.target() == 0.0 {
            // Up, or coming up.
            if on_shapes {
                self.last_over = now;
            } else if self.menus.is_empty() && now - self.last_over > LINGER {
                self.slide_to(AWAY, cx);
            }
            return;
        }
        // Away, or going away. The edge: the bottom pixels of the work area
        // (and the taskbar under it, if any), across the pill's width.
        let Some(pill) = pill else {
            return;
        };
        let bottom = win::monitor_at(cursor.x, cursor.y).map_or(pill.bottom, |m| m.work.bottom);
        let at_edge = cursor.y >= bottom - 2 && cursor.x >= pill.left && cursor.x < pill.right;
        if at_edge {
            self.show_windows(window);
            self.last_over = now;
            self.slide_to(0.0, cx);
            self.update_region(window, now);
        } else if !self.hidden && self.slide.done(now) && self.menus.is_empty() {
            self.hide_windows();
        }
    }
}

/// The dock window never takes the focus from the app in use, and has no
/// DWM corner rounding or border of its own (it is a transparent canvas).
fn prepare_ui_window(ui: HWND) {
    if ui.0.is_null() {
        return;
    }
    unsafe {
        let ex = GetWindowLongPtrW(ui, GWL_EXSTYLE);
        SetWindowLongPtrW(ui, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize);
        let corner = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            ui,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            size_of_val(&corner) as u32,
        );
        let none = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            ui,
            DWMWA_BORDER_COLOR,
            &none as *const _ as *const _,
            size_of_val(&none) as u32,
        );
    }
}

type Anchors = std::rc::Rc<std::cell::RefCell<std::collections::HashMap<Item, f32>>>;

/// Records the centre x of its parent (absolute, full size) at layout time.
fn anchor_probe(item: Item, anchors: Anchors) -> impl IntoElement {
    gpui::canvas(
        move |b: Bounds<gpui::Pixels>, _, _| {
            anchors
                .borrow_mut()
                .insert(item, f32::from(b.origin.x + b.size.width / 2.0));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// What a badge of the edit mode shows.
#[derive(Clone, Copy)]
enum Mark {
    /// The remove badge: a white bar of 9x2 (Dock.module.css `.remove`).
    Minus,
    /// Keep in dock: "+" (10 px).
    Plus,
    /// Widget settings: the gear (12 px).
    Gear,
}

/// A round 20 px badge on an item's corner in the edit mode (remove at the
/// top right, the gear at the top left), with its white ring.
fn badge(
    id: impl Into<gpui::ElementId>,
    mark: Mark,
    color: gpui::Hsla,
    (top, left, right): (f32, Option<f32>, Option<f32>),
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .top(px(top))
        .when_some(left, |d, l| d.left(px(l)))
        .when_some(right, |d, r| d.right(px(r)))
        .size(px(20.0))
        .rounded_full()
        .bg(color)
        .border(px(1.5))
        .border_color(gpui::hsla(0.0, 0.0, 1.0, 0.9))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .map(|d| match mark {
            Mark::Minus => d.child(div().w(px(9.0)).h(px(2.0)).rounded(px(1.0)).bg(gpui::white())),
            Mark::Plus => d.child(crate::ui::glyph("plus-small", 10.0, gpui::white())),
            Mark::Gear => d.child(crate::ui::glyph("gear", 12.0, gpui::white())),
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            f(window, cx)
        })
}

/// The remove badge's place: top -6, right -6.
const REMOVE_AT: (f32, Option<f32>, Option<f32>) = (-6.0, None, Some(-6.0));
/// The gear's: top -6, left -6.
const GEAR_AT: (f32, Option<f32>, Option<f32>) = (-6.0, Some(-6.0), None);
/// `--c-badge-neutral` (dark).
const NEUTRAL: gpui::Hsla = gpui::Hsla {
    h: 240.0 / 360.0,
    s: 0.03,
    l: 0.49,
    a: 0.9,
};

impl Dock {
    /// One clickable item of the bar: its anchor, its click, its badges.
    fn item(
        &self,
        id: impl Into<gpui::ElementId>,
        item: Item,
        width: f32,
        content: gpui::AnyElement,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .relative()
            .w(px(width))
            .h(px(bar::UNIT))
            .flex_none()
            .child(anchor_probe(item, self.anchors.clone()))
            .child(content)
            .on_hover(cx.listener(move |dock, on: &bool, _, cx| {
                dock.set_hover(Hover::Item(item), *on, cx)
            }))
    }

    /// The remove badge of a slot (the layout is in memory: nothing is saved).
    fn remove_badge(
        &self,
        index: usize,
        at: (f32, Option<f32>, Option<f32>),
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let this = cx.entity().downgrade();
        badge(("remove", index), Mark::Minus, th.red, at, move |_, cx| {
            this.update(cx, |dock, cx| {
                if index < dock.layout.len() {
                    let slot = dock.layout.remove(index);
                    log::info!("dock: {slot:?} removed (layout not saved yet)");
                    cx.notify();
                }
            })
            .ok();
        })
    }

    fn slot(&self, index: usize, slot: Slot, th: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let editing = self.editing;
        match slot {
            // The small variant of the remove badge: top -2, right -12.
            Slot::Separator => div()
                .relative()
                .h(px(bar::UNIT))
                .child(bar::separator(th))
                .when(editing, |d| {
                    d.child(self.remove_badge(index, (-2.0, None, Some(-12.0)), th, cx))
                })
                .into_any_element(),
            Slot::Wallpaper => self
                .item(("slot", index), Item::Wallpaper, bar::UNIT, bar::wallpaper(), cx)
                .when(editing, |d| d.child(self.remove_badge(index, REMOVE_AT, th, cx)))
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    if !dock.editing {
                        dock.open(Kind::Panel(PanelKind::Wallpaper), window, cx);
                    }
                }))
                .into_any_element(),
            Slot::Tray => self
                .item(("slot", index), Item::Tray, bar::tray_width(), bar::chevron(th), cx)
                .when(editing, |d| d.child(self.remove_badge(index, REMOVE_AT, th, cx)))
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    if !dock.editing {
                        dock.open(Kind::Tray, window, cx);
                    }
                }))
                .into_any_element(),
            Slot::Widget(w) => {
                let mut el = self
                    .item(("slot", index), Item::Widget(w), w.width(), bar::widget(w, th, &self.clock), cx)
                    .on_click(cx.listener(move |dock, _, window, cx| {
                        cx.stop_propagation();
                        if !dock.editing {
                            dock.open(Kind::Panel(w.panel()), window, cx);
                        }
                    }));
                if editing {
                    el = el.child(self.remove_badge(index, REMOVE_AT, th, cx));
                    if w.has_settings() {
                        el = el.child(badge(("settings", index), Mark::Gear, NEUTRAL, GEAR_AT, move |_, _| {
                            log::info!("dock: widget settings are not in the R&D dock yet")
                        }));
                    }
                }
                el.into_any_element()
            }
            Slot::Apps => {
                let apps: Vec<gpui::AnyElement> = self
                    .apps
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let app = a.clone();
                        let el = self
                            .item(("app", i), Item::App(i), bar::APP_SLOT, bar::app(a, th), cx)
                            .on_click(cx.listener(move |dock, _, _, cx| {
                                cx.stop_propagation();
                                if !dock.editing {
                                    crate::backend::apps::activate(&app);
                                    dock.close_menus(cx);
                                }
                            }));
                        let this = cx.entity().downgrade();
                        // Running apps not pinned get "keep in dock" (RunningApps.tsx).
                        let el = if editing && !a.pinned {
                            el.child(badge(("keep", i), Mark::Plus, th.accent, REMOVE_AT, move |_, cx| {
                                this.update(cx, |dock, cx| {
                                    if let Some(a) = dock.apps.get_mut(i) {
                                        a.pinned = true;
                                        log::info!("dock: {} kept in the dock (not saved yet)", a.name);
                                        cx.notify();
                                    }
                                })
                                .ok();
                            }))
                        } else {
                            el
                        };
                        el.into_any_element()
                    })
                    .collect();
                let mut cluster = div()
                    .id(("slot", index))
                    .relative()
                    .h(px(bar::UNIT))
                    .flex()
                    .items_center();
                if editing {
                    // The tray (inset -3px 1px, radius 21), the grip (18 px of
                    // dots), the cluster's remove badge (top -6, left -4).
                    let dots = th.dim;
                    cluster = cluster
                        .child(
                            div()
                                .absolute()
                                .top(px(-3.0))
                                .bottom(px(-3.0))
                                .left(px(1.0))
                                .right(px(1.0))
                                .child(paint::continuous(21.0, th.tile, Some(th.fg.opacity(0.10)))),
                        )
                        .child(
                            div()
                                .w(px(APPS_GRIP))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(div().flex().gap(px(2.0)).children((0..2).map(move |_| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.6))
                                        .children((0..3).map(move |_| div().size(px(2.2)).rounded_full().bg(dots)))
                                }))),
                        )
                        .child(self.remove_badge(index, (-6.0, Some(-4.0), None), th, cx));
                }
                cluster.children(apps).into_any_element()
            }
        }
    }
}

/// AppsCluster.tsx `APPS_GRIP`.
const APPS_GRIP: f32 = 18.0;

impl Render for Dock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Everything is evaluated for the vblank this frame will be shown at,
        // as the glass does.
        let at = clock::next_vblank();
        self.menus.retain(|m| !m.grow.closed(at));
        let dy = self.slide.at(at);
        let animating = !self.slide.done(at) || self.menus.iter().any(|m| !m.grow.done(at));
        if animating {
            window.request_animation_frame();
        }
        self.update_region(window, Instant::now());
        let th = self.theme(cx);
        let pill = self.pill(window);

        // The glass gets every shape with its motion (a no-op if unchanged).
        let mut surfaces = vec![native::Surface {
            shape: pill,
            grow: None,
            slides: true,
            shadow: PILL_SHADOW,
        }];
        surfaces.extend(self.menus.iter().map(Menu::surface));
        native::set_surfaces(surfaces, window.scale_factor());

        let menus: Vec<_> = self
            .menus
            .iter()
            .enumerate()
            .map(|(i, m)| m.render(i, at, &th, self.hovered, self.editing, cx))
            .collect();
        let slots: Vec<_> = self
            .layout
            .clone()
            .into_iter()
            .enumerate()
            .map(|(i, s)| self.slot(i, s, &th, cx))
            .collect();
        let add = self.editing.then(|| {
            div()
                .id("add-widgets")
                .relative()
                .w(px(ADD_SLOT))
                .h(px(bar::UNIT))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(
                    div()
                        .size(px(40.0))
                        .rounded_full()
                        .bg(th.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::ui::glyph("plus", 18.0, th.fg)),
                )
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    dock.open(Kind::Gallery, window, cx);
                }))
        });

        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("dock")
                    .role(Role::Toolbar)
                    .aria_label(if self.editing { "Glint, editing" } else { "Glint" })
                    .absolute()
                    .left(px(pill.x))
                    .top(px(pill.y + dy))
                    .w(px(pill.w))
                    .h(px(pill.h))
                    // The theme's tint (over the glass, or an opaque-looking
                    // pane), and its stroke.
                    .child(paint::continuous(PILL_R, th.pill, Some(th.stroke)))
                    .text_color(th.fg)
                    .flex()
                    .items_center()
                    .gap(px(bar::GAP))
                    .px(px(bar::PAD))
                    .font_family(crate::ui::FONT)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|dock, e: &gpui::MouseDownEvent, window, cx| {
                            dock.toggle_menu(Kind::Context, f32::from(e.position.x), window, cx);
                        }),
                    )
                    .on_click(cx.listener(|dock, _, _, cx| dock.close_menus(cx)))
                    .children(slots)
                    .children(add),
            )
            .children(menus)
    }
}

impl Drop for Dock {
    fn drop(&mut self) {
        glass::stop();
    }
}

/// The glass's look: the designed one (look.rs) with the settings' sliders.
fn glass_look(g: &Glass) -> native::Look {
    let d = look::clear_glass();
    native::Look {
        bezel: d.bezel,
        refraction: d.refraction * g.refraction,
        dispersion: g.fringe,
        blur: g.frost,
        specular_opacity: g.rim,
        specular_saturation: d.specular_saturation,
        light_angle: d.light_angle,
        profile: d.profile,
    }
}
