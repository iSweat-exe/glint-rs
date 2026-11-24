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

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Task, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, div, hsla, prelude::*, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, SW_HIDE, SW_SHOWNOACTIVATE,
    SetWindowLongPtrW, ShowWindow, WS_EX_NOACTIVATE,
};

use crate::glass::window::{GlassWindow, LAUNCHER_HOTKEY};
use crate::glass::{self, native};
use crate::menus::{self, Kind, Menu};
use crate::slide::{RISE, RISE_TIME, SINK, SINK_TIME, Shape, Slide};
use crate::strings::t;
use crate::widgets::clock::Clock;
use crate::{clock, look, paint, win};

/// Pill, logical px.
const PILL_W: f32 = 268.0;
const PILL_H: f32 = 56.0;
const PILL_R: f32 = 22.0;
/// Gap under the pill to the bottom of the work area.
const GAP: f32 = 12.0;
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
/// Highlight under a hovered dock item.
const HOVER_FILL: gpui::Hsla = gpui::Hsla {
    h: 0.0,
    s: 0.0,
    l: 1.0,
    a: 0.12,
};
/// How long the dock stays after the cursor left it.
const LINGER: Duration = Duration::from_millis(700);
/// How often the cursor is checked (the Tauri dock's peek check).
const POLL: Duration = Duration::from_millis(50);

/// Dock items that open something.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Launcher,
    Tray,
    Clock,
}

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
    Launcher,
    Tray,
    Clock,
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
    anchors: std::rc::Rc<std::cell::RefCell<[f32; 3]>>,
    /// The dock's client area the glass was last placed on (screen px).
    placed: Option<RECT>,
    /// The region last given to both windows.
    region: Vec<(RECT, i32)>,
    /// Both windows hidden (the dock is away).
    hidden: bool,
    last_over: Instant,
    peek: bool,
    clock: Entity<Clock>,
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
                let d = look::clear_glass();
                native::set_look(native::Look {
                    bezel: d.bezel,
                    refraction: d.refraction,
                    dispersion: d.dispersion,
                    blur: d.blur,
                    specular_opacity: d.specular_opacity,
                    specular_saturation: d.specular_saturation,
                    light_angle: d.light_angle,
                    profile: d.profile,
                });
                // GLINT_GLASS_FPS: capture rate cap (0 = every refresh), 60 by default.
                if let Some(fps) = std::env::var("GLINT_GLASS_FPS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                {
                    glass::set_fps(fps);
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
            placed: None,
            region: Vec::new(),
            hidden: false,
            last_over: Instant::now(),
            peek: std::env::var("GLINT_DOCK_PEEK").map_or(true, |v| v != "0"),
            clock: cx.new(Clock::new),
            _poll: poll,
        };
        dock.place_glass(window);
        dock.update_region(window, Instant::now());
        dock.show_glass(true);
        dock.slide_to(0.0, window, cx);
        dock
    }

    // ------------------------------------------------------------ geometry

    fn area(window: &Window) -> (f32, f32) {
        let s = window.viewport_size();
        (f32::from(s.width), f32::from(s.height))
    }

    /// The pill at rest, logical px of the window.
    fn pill(window: &Window) -> Shape {
        let (w, h) = Self::area(window);
        Shape {
            x: ((w - PILL_W) / 2.0).round(),
            y: h - GAP - PILL_H,
            w: PILL_W,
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
        let pill = (self.slide.target() == 0.0).then(|| Self::pill(window));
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
            let p = Self::pill(window);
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
            let _ = ShowWindow(self.ui, SW_SHOWNOACTIVATE);
        }
        self.placed = None; // the target was cleared on hide
        self.place_glass(window);
        window.refresh();
    }

    fn hide_windows(&mut self) {
        self.hidden = true;
        glass::set_target(None);
        unsafe {
            let _ = ShowWindow(self.ui, SW_HIDE);
        }
        self.show_glass(false);
    }

    fn slide_to(&mut self, to: f32, window: &mut Window, cx: &mut Context<Self>) {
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
        window.request_animation_frame();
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
                    let pill_top = Self::pill(window).y;
                    self.menus
                        .push(Menu::open(kind, anchor, Self::area(window), pill_top, now));
                }
            }
        }
        self.update_region(window, now);
        window.request_animation_frame();
        cx.notify();
    }

    pub fn close_menus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.menus.iter().all(Menu::closing) {
            return;
        }
        for m in &mut self.menus {
            m.close(now);
        }
        window.request_animation_frame();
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
        self.anchors.borrow()[item as usize]
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.glass_failed.load(Ordering::SeqCst) && self.glass.is_some() {
            self.glass = None; // gives the dock window back, destroys the glass window
            cx.notify();
        }
        if LAUNCHER_HOTKEY.swap(false, Ordering::SeqCst) {
            let (w, _) = Self::area(window);
            self.toggle_menu(Kind::Launcher, w / 2.0, window, cx);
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
                self.close_menus(window, cx);
            }
            self.last_over = now;
        }
        self.update_region(window, now);

        if !self.peek {
            return;
        }
        let pill = self.on_screen(Self::pill(window), window);
        if self.slide.target() == 0.0 {
            // Up, or coming up.
            if on_shapes {
                self.last_over = now;
            } else if self.menus.is_empty() && now - self.last_over > LINGER {
                self.slide_to(AWAY, window, cx);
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
            self.slide_to(0.0, window, cx);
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

/// A dock button with a Segoe MDL2 glyph, reporting its centre x.
fn button(
    id: &'static str,
    glyph: &'static str,
    label: &'static str,
    item: Item,
    hovered: bool,
    anchors: std::rc::Rc<std::cell::RefCell<[f32; 3]>>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .when(hovered, |d| {
            d.child(paint::continuous(12.0, HOVER_FILL, None))
        })
        .child(anchor_probe(item, anchors))
        .child(
            div()
                .font_family("Segoe MDL2 Assets")
                .text_size(px(16.0))
                .text_color(hsla(0.0, 0.0, 1.0, 0.9))
                .child(glyph),
        )
}

/// Records the centre x of its parent (absolute, full size) at layout time.
fn anchor_probe(
    item: Item,
    anchors: std::rc::Rc<std::cell::RefCell<[f32; 3]>>,
) -> impl IntoElement {
    gpui::canvas(
        move |b: Bounds<gpui::Pixels>, _, _| {
            anchors.borrow_mut()[item as usize] = f32::from(b.origin.x + b.size.width / 2.0);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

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
        let glass = self.glass.is_some();
        let pill = Self::pill(window);

        // The glass gets every shape with its motion (a no-op if unchanged).
        let mut surfaces = vec![native::Surface {
            shape: pill,
            grow: None,
            slides: true,
            shadow: PILL_SHADOW,
        }];
        surfaces.extend(self.menus.iter().map(Menu::surface));
        native::set_surfaces(surfaces, window.scale_factor());

        let t = t();
        let anchors = self.anchors.clone();
        let menus: Vec<_> = self
            .menus
            .iter()
            .enumerate()
            .map(|(i, m)| m.render(i, at, glass, self.hovered, cx))
            .collect();

        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("dock")
                    .role(Role::Toolbar)
                    .aria_label("Glint")
                    .absolute()
                    .left(px(pill.x))
                    .top(px(pill.y + dy))
                    .w(px(pill.w))
                    .h(px(pill.h))
                    // Tint over the glass (tokens.ts, dark Clear), or an
                    // opaque-looking pane when there is no glass; the stroke.
                    .child(paint::continuous(
                        PILL_R,
                        if glass {
                            hsla(0.0, 0.0, 0.0, 0.10)
                        } else {
                            menus::tint(false)
                        },
                        Some(menus::STROKE),
                    ))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(8.0))
                    .font_family("Segoe UI")
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|dock, e: &gpui::MouseDownEvent, window, cx| {
                            dock.toggle_menu(Kind::Context, f32::from(e.position.x), window, cx);
                        }),
                    )
                    .on_click(cx.listener(|dock, _, window, cx| dock.close_menus(window, cx)))
                    .child(
                        button(
                            "launcher",
                            "\u{E721}",
                            t.launcher,
                            Item::Launcher,
                            self.hovered == Some(Hover::Launcher),
                            anchors.clone(),
                        )
                        .on_hover(cx.listener(|dock, on: &bool, _, cx| {
                            dock.set_hover(Hover::Launcher, *on, cx)
                        }))
                        .on_click(cx.listener(|dock, _, window, cx| {
                            cx.stop_propagation();
                            let (w, _) = Self::area(window);
                            dock.toggle_menu(Kind::Launcher, w / 2.0, window, cx);
                        })),
                    )
                    .child(
                        button(
                            "tray",
                            "\u{E70E}",
                            t.system_tray,
                            Item::Tray,
                            self.hovered == Some(Hover::Tray),
                            anchors.clone(),
                        )
                        .on_hover(cx.listener(|dock, on: &bool, _, cx| {
                            dock.set_hover(Hover::Tray, *on, cx)
                        }))
                        .on_click(cx.listener(|dock, _, window, cx| {
                            cx.stop_propagation();
                            let x = dock.anchor(Item::Tray);
                            dock.toggle_menu(Kind::Tray, x, window, cx);
                        })),
                    )
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(24.0))
                            .mx(px(4.0))
                            .bg(hsla(0.0, 0.0, 1.0, 0.18)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().size(px(8.0)).rounded_full().bg(gpui::rgb(0x6ee7b7)))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(hsla(0.0, 0.0, 1.0, 0.86))
                                    .child("Glint R&D"),
                            ),
                    )
                    .child(
                        div()
                            .id("clock-item")
                            .relative()
                            .h(px(44.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .when(self.hovered == Some(Hover::Clock), |d| {
                                d.child(paint::continuous(12.0, HOVER_FILL, None))
                            })
                            .on_hover(cx.listener(|dock, on: &bool, _, cx| {
                                dock.set_hover(Hover::Clock, *on, cx)
                            }))
                            .child(anchor_probe(Item::Clock, anchors))
                            .child(self.clock.clone())
                            .on_click(cx.listener(|dock, _, window, cx| {
                                cx.stop_propagation();
                                let x = dock.anchor(Item::Clock);
                                dock.toggle_menu(Kind::Clock, x, window, cx);
                            })),
                    ),
            )
            .children(menus)
    }
}

impl Drop for Dock {
    fn drop(&mut self) {
        glass::stop();
    }
}
