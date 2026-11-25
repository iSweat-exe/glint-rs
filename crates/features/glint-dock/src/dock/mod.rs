// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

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
//! - The settings (glint-settings) are the dock's: it applies what is
//!   its own (glass, frame rate, language, theme) and hands the rest to the
//!   services (`apply_settings`).

mod appearance;
mod geometry;
mod items;
mod layout;
mod magnification;
mod menu_control;
mod render;
mod reorder;
mod visibility;
mod wiggle;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use glint_desktop::shell;
use glint_geometry::motion::{RISE, RISE_TIME, SINK, SINK_TIME, Shape, Slide};
use glint_glass as glass;
use glint_glass::{GlassWindow, take_launcher_hotkey};
use glint_host::{Ctx, DockHost, MenuKind, PanelKind, Settings};
use glint_platform::{self as win, HWND, POINT, RECT, frame_clock as clock};
use glint_settings::{DockSettings, Glass};
use glint_ui::{Theme, paint};
use glint_widgets::{BarWidget, Clock, metrics, widget};
use gpui::{
    App, Bounds, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Task, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div, prelude::*, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::bar::{self, Item};
use crate::menus::{self, Menu};
use items::Anchors;
pub(crate) use layout::sort_as;
use layout::{ADD_SLOT, Slot, default_layout};
use magnification::{Magnifier, lift};
use render::APPS_GRIP;
use reorder::{Drag, List, Shifts};

/// The bar, logical px (tokens.ts: dockHeight 80, radius 26, bottomMargin 8).
const PILL_H: f32 = metrics::HEIGHT;
const PILL_R: f32 = metrics::RADIUS;
/// Gap under the bar to the bottom of the work area.
const GAP: f32 = 8.0;
/// Offset that takes the pill (and its shadow) below the work area.
const AWAY: f32 = PILL_H + GAP + 12.0;
/// The taskbar is hidden and the dock placed by then, at launch.
const SETTLED: Duration = Duration::from_millis(1500);
/// Shadows (drawn by the glass, outside the shapes only), as the Tauri dock's CSS.
const PILL_SHADOW: glass::Shadow = glass::Shadow {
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

/// Opens the dock on the primary screen.
pub fn open(cx: &mut App) -> anyhow::Result<()> {
    cx.on_app_quit(|_| {
        shell::restore_taskbar();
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
    apps: Vec<glint_apps::App>,
    /// The edit mode: items framed, with remove and keep badges, and "+".
    pub editing: bool,
    /// When the edit mode started, and whether Windows allows animations then.
    edit_start: Instant,
    animations: bool,
    drag: Option<Drag>,
    shifts: Shifts,
    magnifier: Magnifier,
    fake_pointer: Option<f32>,
    apps_checked: Instant,
    /// The icons drawn so far.
    icons: u64,
    /// The dock's client area the glass was last placed on (screen px).
    placed: Option<RECT>,
    /// The work area the dock was last moved to.
    work: Option<RECT>,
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
        win::prepare_overlay(ui);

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

        let mut layout = default_layout();
        sort_as(&mut layout, &settings.read(cx).v.slot_order, |s| s.id());
        let apps = bar::bar_apps(&settings.read(cx).v.app_order);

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
            layout,
            apps,
            apps_checked: Instant::now(),
            icons: 0,
            // GLINT_DOCK_EDIT=1: in the edit mode at launch (development).
            editing: std::env::var("GLINT_DOCK_EDIT").is_ok_and(|v| v == "1"),
            edit_start: Instant::now(),
            animations: win::animations_enabled(),
            drag: None,
            shifts: Shifts::default(),
            magnifier: Magnifier::default(),
            fake_pointer: std::env::var("GLINT_DOCK_POINTER")
                .ok()
                .and_then(|v| v.parse().ok()),
            placed: None,
            work: None,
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
        // Start's apps (their names), in the background.
        glint_apps::prepare_installed();
        dock.place_glass(window);
        dock.update_region(window, Instant::now());
        dock.show_glass(true);
        dock.slide_to(0.0, cx);
        // GLINT_DOCK_OPEN: a menu open at launch (development, screenshots).
        if let Some(kind) = std::env::var("GLINT_DOCK_OPEN")
            .ok()
            .as_deref()
            .and_then(MenuKind::parse)
        {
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
}
