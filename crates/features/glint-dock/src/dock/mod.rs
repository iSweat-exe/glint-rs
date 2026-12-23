// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock: a GPUI window over the screen's work area, clipped by a window
//! region to what it shows (the pill, open menus), with the glass window
//! right under it, clipped the same way. Clicks anywhere else reach the apps
//! behind.
//!
//! - Shapes and their motion are the dock's own: the pill (which slides),
//!   menus (which grow, `menus.rs`). Each render hands them to the glass,
//!   which evaluates the same motion for the same vblank.
//! - The dock slides away while the window in front covers it, and comes back
//!   when it does not, or when the cursor pushes the screen's edge under it.
//!   Once away, both windows are clipped to nothing and the glass rests; they
//!   leave the screen only under a full screen app.
//! - Menus close on a click outside them (any app), when another app comes
//!   to the front, or when what opened them is clicked again.
//! - `GLINT_DOCK_PEEK=0` keeps the dock up.
//! - The settings (glint-settings) are the dock's: it applies what is
//!   its own (glass, frame rate, language, theme) and hands the rest to the
//!   services (`apply_settings`).

mod appearance;
mod arrival;
mod band;
mod extras;
mod geometry;
mod items;
mod keyboard;
mod launch;
mod layout;
mod magnification;
mod menu_control;
mod render;
mod reorder;
mod scroll;
mod sink;
mod visibility;
mod wiggle;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use glint_apps::AppWindow;
use glint_desktop::shell::{self, Edge};
use glint_geometry::motion::{Shape, Slide};
use glint_geometry::scroll::Scroll;
use glint_geometry::spread::{Align, Spread};
use glint_glass as glass;
use glint_glass::{GlassWindow, take_focus_hotkey, take_launcher_hotkey};
use glint_host::{Ctx, DockHost, Dragged, MenuKind, Settings};
use glint_platform::{self as win, HWND, POINT, RECT, frame_clock as clock};
use glint_settings::{BarSize, DockSettings, DockStyle, Glass, Pin, Position};
use glint_ui::{Theme, paint};
use glint_widgets::metrics::Metrics;
use glint_widgets::{Instance, widget};
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Task, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div, prelude::*, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::bar::{self, BarApp, Item};
use crate::menus::{self, Menu};
use crate::preview::Thumbs;
use items::Anchors;
use layout::{ADD_SLOT, Slot};
use magnification::{Magnifier, lift};
use render::APPS_GRIP;
use reorder::{Drag, List, Shifts};
use scroll::{Pan, View};

/// The taskbar is hidden and the dock placed by then, at launch.
const SETTLED: Duration = Duration::from_millis(1500);
/// Shadows (drawn by the glass, outside the shapes only).
const PILL_SHADOW: glass::Shadow = glass::Shadow {
    y: 4.0,
    blur: 12.0,
    alpha: 0.22,
};
/// Least room kept around a shape in the window region.
const REGION_MARGIN: f32 = 4.0;
/// Covered, or not, for this long before anything moves.
const SETTLE: Duration = Duration::from_millis(80);
/// The cursor may go this far from the dock (screen px).
const NEAR: i32 = 18;
/// Pushing another screen's edge for this long calls the dock there.
const SUMMON: Duration = Duration::from_millis(180);
/// The dock rises on its new screen after this long, drawn or not.
const DRAWN_LIMIT: Duration = Duration::from_millis(400);
/// The window in front may still change for this long after a menu opened.
const SETTLING: Duration = Duration::from_millis(700);
/// Resting on an app for this long shows its windows.
const PREVIEW_DWELL: Duration = Duration::from_millis(520);
/// Time to cross from the icon to its previews.
const PREVIEW_GRACE: Duration = Duration::from_millis(300);
/// How often the cursor is checked (to show or hide the dock).
const POLL: Duration = Duration::from_millis(50);
/// And with the cursor this near the dock's edge (screen px), or while the
/// dock changes screen.
const POLL_NEAR: Duration = Duration::from_millis(16);
const NEAR_EDGE: i32 = 96;

/// Opens the dock on the primary screen.
pub fn open(cx: &mut App) -> anyhow::Result<()> {
    cx.on_app_quit(|_| {
        glint_genie::shutdown();
        shell::restore();
        glint_system::screen_time::save();
        async {}
    })
    .detach();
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
            // Never active: the chosen frame rate limits it (glint_ui::frames),
            // not GPUI's 30 a second.
            inactive_frame_interval: None,
            low_power_frame_interval: None,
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
    apps: Vec<BarApp>,
    /// Apps that just came into the bar, since when, and the room (px) their
    /// arrival has not opened yet.
    arrivals: std::collections::HashMap<String, Instant>,
    /// Windows the genie brings to an icon or takes from it, by exe: when,
    /// and whether out.
    landings: std::collections::HashMap<String, (Instant, bool)>,
    deficit: f32,
    /// The edit mode: items framed, with remove and keep badges, and "+".
    pub editing: bool,
    /// When the edit mode started, and whether Windows allows animations then.
    edit_start: Instant,
    animations: bool,
    /// When Windows' accessibility settings were last read.
    access_checked: Instant,
    drag: Option<Drag>,
    shifts: Shifts,
    magnifier: Magnifier,
    fake_pointer: Option<f32>,
    apps_checked: Instant,
    /// The icons and the live data drawn so far.
    icons: u64,
    data: u64,
    /// When a frame was last drawn.
    drawn: Instant,
    /// The bar's metrics, and the edge it is at.
    m: Metrics,
    top: bool,
    focus: FocusHandle,
    /// The dock took the keyboard, from this window.
    has_keyboard: bool,
    keyboard_from: isize,
    /// The item of the bar the keyboard is on.
    at_key: Option<Item>,
    keyboard_lost: u32,
    /// When the open menu opened, and whether the keyboard came to it.
    menu_opened: Instant,
    menu_fronted: bool,
    /// The folder shown.
    folder: String,
    /// The app the right-click menu is about.
    menu_app: Option<usize>,
    /// The right-click menu offers an update.
    menu_update: bool,
    /// The windows previewed.
    previewed: Vec<AppWindow>,
    /// The height of their thumbnails.
    previewed_height: f32,
    /// The app they belong to: its path and its name, for the icon.
    previewed_app: (String, String),
    thumbs: Thumbs,
    /// When the cursor left the icon and its previews.
    preview_left: Instant,
    /// The app under the cursor, since when.
    hover_app: Option<usize>,
    hover_since: Option<Instant>,
    /// The window in front covers the dock, since when.
    covered: bool,
    covered_since: Instant,
    /// The dock's strip of the screen is its own.
    reserved: bool,
    /// Full width: where the content is gathered, the widgets apart or not.
    arrange: (Align, bool),
    /// The room around the apps as last drawn (for the drag of an item).
    spread_drawn: Spread,
    /// The screen the dock moved to (0: where it started), the one it is
    /// going to, the one whose edge is pushed since when.
    home: isize,
    moving: Option<isize>,
    summon: Option<(isize, Instant)>,
    /// When the window got to the screen it goes to.
    landed: Option<Instant>,
    /// The dock's area on the screen (see `band`), and the client area of its
    /// window, which the glass was last placed on (screen px).
    placed: Option<RECT>,
    client: Option<RECT>,
    /// The work area the dock is on, and the client area last asked of Windows.
    work: Option<RECT>,
    asked: Option<RECT>,
    /// A resize on its way: since when, and to which client area.
    resizing: Option<(Instant, RECT)>,
    /// The work area's height, logical px.
    full_h: f32,
    /// The window takes a band (`GLINT_BAND=0`: never, to compare), whether it
    /// is tall now, and since when nothing needs that.
    banded: bool,
    tall: bool,
    low_since: Option<Instant>,
    /// The region last given to both windows.
    region: Vec<(RECT, i32)>,
    /// The dock is away.
    hidden: bool,
    /// The windows are on the screen (not under a full screen app).
    mapped: bool,
    last_over: Instant,
    peek: bool,
    /// The content's scroll (more items than the screen has room for), when it
    /// was last moved, and when the wheel last did.
    scroll: Scroll,
    scroll_last: Option<Instant>,
    wheeled: Instant,
    /// What is seen of it; none when all of it is.
    view: Option<View>,
    /// An item to bring in view.
    reveal: Option<Item>,
    pan: Option<Pan>,
    /// The widget being pressed, or coming back up.
    sink: Option<sink::Sink>,
    /// The apps being started, by their path.
    launching: std::collections::HashMap<String, launch::Launch>,
    /// The entry of the right-click menu chosen, blinking: its row and since when.
    chosen: Option<(usize, Instant)>,
    /// When the widgets are to be drawn again.
    again: Option<Instant>,
    /// The widget whose settings are open (its slot's id).
    widget: String,
    /// When an item was last dropped: the press that ends a drag is no click.
    dropped: Instant,
    settings: Entity<Settings>,
    /// The settings last applied (to apply only what changed).
    applied: Option<DockSettings>,
    _poll: Task<()>,
    /// The bar at the top of the screen, when it is on.
    menu_bar: Option<glint_menubar::MenuBar>,
    /// The mascot out, which one and how big.
    mascot: Option<((String, f32), glint_mascot::Mascot)>,
}

impl Dock {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ui = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
            _ => HWND::default(),
        };
        win::prepare_overlay(ui);

        let glass_failed = Arc::new(AtomicBool::new(false));
        let glass = match GlassWindow::create() {
            Ok(g) => {
                g.own(ui);
                if !g.register_focus_hotkey() {
                    log::warn!("dock: its hotkey is taken by another app");
                }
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
            let mut wait = POLL;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(next) = this.update_in(cx, |dock, window, cx| {
                    dock.tick(window, cx);
                    dock.next_poll()
                }) else {
                    break;
                };
                wait = next;
            }
        });

        let settings = cx.new(|_| Settings::load());
        cx.observe(&settings, |dock: &mut Dock, _, cx| {
            dock.apply_settings(cx);
            cx.notify();
        })
        .detach();

        // First run: the apps this PC has.
        settings.update(cx, |s, cx| {
            if s.v.pins.is_none() {
                s.set(cx, |d| {
                    let apps = glint_apps::default_pins();
                    d.pins = Some(apps.iter().map(|a| Pin::App(bar::pinned(a))).collect());
                });
            }
        });
        let v = settings.read(cx).v.clone();
        let layout = layout::slots(&v);
        let arrange = layout::arrangement(&v);
        let apps = bar::bar_apps(v.pins.as_deref().unwrap_or_default());
        let m = extras::metrics(&v);
        let top = v.position == Position::Top;
        let now = Instant::now();
        // A contrast theme, no transparency, no animation: before the first frame.
        let access = win::access::read();
        glint_ui::access::set(access);

        let mut dock = Self {
            ui,
            hovered: None,
            glass,
            glass_failed,
            // Rises into place at launch: the first sync test.
            slide: Slide::still(0.0),
            menus: Vec::new(),
            front: 0,
            anchors: Default::default(),
            layout,
            apps,
            arrivals: Default::default(),
            landings: Default::default(),
            deficit: 0.0,
            apps_checked: Instant::now(),
            icons: 0,
            data: 0,
            drawn: now,
            m,
            top,
            focus: cx.focus_handle(),
            has_keyboard: false,
            keyboard_from: 0,
            at_key: None,
            keyboard_lost: 0,
            menu_opened: now,
            menu_fronted: false,
            folder: String::new(),
            menu_app: None,
            menu_update: false,
            previewed: Vec::new(),
            previewed_height: 0.0,
            previewed_app: (String::new(), String::new()),
            thumbs: Thumbs::default(),
            preview_left: now,
            hover_app: None,
            hover_since: None,
            covered: false,
            covered_since: now,
            reserved: false,
            arrange,
            spread_drawn: Spread::default(),
            home: 0,
            moving: None,
            summon: None,
            landed: None,
            // GLINT_DOCK_EDIT=1: in the edit mode at launch (development).
            editing: std::env::var("GLINT_DOCK_EDIT").is_ok_and(|v| v == "1"),
            edit_start: Instant::now(),
            animations: access.animations,
            access_checked: now,
            drag: None,
            shifts: Shifts::default(),
            magnifier: Magnifier::default(),
            fake_pointer: std::env::var("GLINT_DOCK_POINTER")
                .ok()
                .and_then(|v| v.parse().ok()),
            placed: None,
            client: None,
            work: None,
            asked: None,
            resizing: None,
            full_h: 0.0,
            banded: std::env::var("GLINT_BAND").map_or(true, |v| v != "0"),
            tall: false,
            low_since: None,
            region: Vec::new(),
            hidden: false,
            mapped: true,
            last_over: Instant::now(),
            peek: std::env::var("GLINT_DOCK_PEEK").map_or(true, |v| v != "0"),
            scroll: Scroll::default(),
            scroll_last: None,
            wheeled: now,
            view: None,
            reveal: None,
            pan: None,
            sink: None,
            launching: Default::default(),
            chosen: None,
            again: None,
            widget: String::new(),
            dropped: now,
            settings,
            applied: None,
            _poll: poll,
            menu_bar: None,
            mascot: None,
        };
        // Rises into place.
        dock.slide = Slide::still(dock.away());
        glass::set_slide(dock.slide);
        dock.apply_settings(cx);
        // Start's apps (their names), in the background.
        glint_apps::prepare_installed();
        glint_apps::watch_attention();
        glint_system::screen_time::start();
        dock.place_glass(window);
        dock.update_region(window, Instant::now());
        dock.show_glass(true);
        dock.slide_to(0.0, cx);
        glint_system::stats::mark_visible();
        glint_update::start_checks();
        // GLINT_DOCK_OPEN: a menu open at launch (development, screenshots).
        // Else, once: the first launch's tour, or the notes of the update
        // that just installed (a moment later: the dock settles first).
        let wanted = std::env::var("GLINT_DOCK_OPEN")
            .ok()
            .as_deref()
            .and_then(MenuKind::parse)
            .or_else(|| {
                if !dock.settings.read(cx).v.onboarded {
                    Some(MenuKind::Welcome)
                } else if glint_update::pending_whats_new().is_some() {
                    Some(MenuKind::WhatsNew)
                } else {
                    None
                }
            });
        if let Some(kind) = wanted {
            // Once the dock is on the work area: moving there closes the menus.
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(SETTLED).await;
                this.update_in(cx, |dock, window, cx| dock.open(kind, window, cx))
                    .ok();
            })
            .detach();
        }
        dock
    }
}

impl Drop for Dock {
    fn drop(&mut self) {
        glass::stop();
    }
}

/// The dock as its views see it.
struct Host(WeakEntity<Dock>);

impl DockHost for Host {
    fn open(&self, kind: MenuKind, window: &mut Window, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.open(kind, window, cx))
            .ok();
    }

    fn close_menus(&self, cx: &mut App) {
        self.0.update(cx, |dock, cx| dock.close_menus(cx)).ok();
    }

    fn edit(&self, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.set_editing(true, cx))
            .ok();
    }

    fn widget_settings(&self, slot: &str, window: &mut Window, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.open_settings_of(slot, window, cx))
            .ok();
    }

    fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.take_keyboard(window, cx))
            .ok();
    }

    fn give_keyboard_back(&self, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.give_keyboard_back(cx))
            .ok();
    }

    fn launcher_height(&self, height: f32, window: &mut Window, cx: &mut App) {
        self.0
            .update(cx, |dock, cx| dock.resize_launcher(height, window, cx))
            .ok();
    }
}
