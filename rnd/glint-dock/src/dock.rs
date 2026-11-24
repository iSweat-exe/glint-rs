//! The dock: a GPUI window at the bottom of the screen, with the glass
//! window right under it.
//!
//! - Glass surfaces come from the layout: a `canvas` inside the pill reads
//!   its bounds every frame and hands them to the glass (no-op if unchanged).
//! - The dock slides away when the cursor has left it for `LINGER`, and comes
//!   back when the cursor touches the bottom edge under it. Both windows draw
//!   the same `Slide` for the same vblank; once it is away, both windows are
//!   hidden (nothing left to click on), and shown again before it comes back.
//! - `GLINT_DOCK_PEEK=0` keeps it up.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, BoxShadow, Context, Entity, IntoElement, ParentElement, Pixels, Render, Role,
    Styled, Task, Window, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    canvas, div, hsla, point, prelude::*, px, size,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, SW_HIDE, SW_SHOWNOACTIVATE, SetWindowLongPtrW, ShowWindow,
    WS_EX_NOACTIVATE,
};

use crate::glass::{self, native, window::GlassWindow};
use crate::slide::{RISE, RISE_TIME, SINK, SINK_TIME, Slide};
use crate::widgets::clock::Clock;
use crate::{clock, look, win};

/// Pill, logical px.
const PILL_W: f32 = 236.0;
const PILL_H: f32 = 56.0;
const PILL_R: f32 = 22.0;
/// Room around the pill for its shadow; the gap under it to the screen edge.
const MARGIN: f32 = 16.0;
const GAP: f32 = 12.0;
const WIN_W: f32 = PILL_W + 2.0 * MARGIN;
const WIN_H: f32 = MARGIN + PILL_H + GAP;
/// Offset that takes the pill (and its shadow) out of the window.
const AWAY: f32 = PILL_H + GAP + 12.0;
/// How long the dock stays after the cursor left it.
const LINGER: Duration = Duration::from_millis(700);
/// How often the cursor is checked (the Tauri dock's peek check).
const POLL: Duration = Duration::from_millis(50);

pub fn open(cx: &mut App) -> anyhow::Result<()> {
    let display = cx
        .primary_display()
        .ok_or_else(|| anyhow::anyhow!("no display"))?;
    let work = display.visible_bounds();
    let bounds = Bounds {
        origin: point(
            work.origin.x + (work.size.width - px(WIN_W)) / 2.0,
            work.origin.y + work.size.height - px(WIN_H),
        ),
        size: size(px(WIN_W), px(WIN_H)),
    };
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
            ..Default::default()
        },
        |window, cx| cx.new(|cx| Dock::new(window, cx)),
    )?;
    Ok(())
}

pub struct Dock {
    ui: HWND,
    glass: Option<GlassWindow>,
    /// The glass renderer gave up (no D3D11, no capture...): opaque pane instead.
    glass_failed: Arc<AtomicBool>,
    slide: Slide,
    /// The dock's client area the glass was last placed on (screen px).
    placed: Option<RECT>,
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
            glass,
            glass_failed,
            // Rises into place at launch: the first sync test.
            slide: Slide::still(AWAY),
            placed: None,
            hidden: false,
            last_over: Instant::now(),
            peek: std::env::var("GLINT_DOCK_PEEK").map_or(true, |v| v != "0"),
            clock: cx.new(Clock::new),
            _poll: poll,
        };
        dock.place_glass(window);
        dock.show_glass(true);
        dock.slide_to(0.0, window, cx);
        dock
    }

    /// The glass window on the dock's client area, and the glass target.
    /// Checked on every tick: a no-op unless the dock window moved (screen,
    /// DPI or work area change).
    fn place_glass(&mut self, window: &Window) {
        let Some(client) = win::client_rect(self.ui) else {
            return;
        };
        if self.placed == Some(client) {
            return;
        }
        self.placed = Some(client);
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

    fn show_glass(&self, on: bool) {
        if let Some(g) = &self.glass {
            g.show(on);
        }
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

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.glass_failed.load(Ordering::SeqCst) && self.glass.is_some() {
            self.glass = None; // drops (destroys) the glass window
            cx.notify();
        }
        if !self.hidden {
            self.place_glass(window);
        }
        if !self.peek {
            return;
        }
        let (Some(cursor), Some(rect)) = (win::cursor(), win::window_rect(self.ui)) else {
            return;
        };
        let now = Instant::now();
        if self.slide.target() == 0.0 {
            // Up, or coming up.
            if win::contains(rect, cursor) {
                self.last_over = now;
            } else if now - self.last_over > LINGER {
                self.slide_to(AWAY, window, cx);
            }
            return;
        }
        // Away, or going away. The edge: the bottom pixels of the work area
        // (and the taskbar under it, if any), across the dock's width.
        let bottom = win::monitor_at(cursor.x, cursor.y).map_or(rect.bottom, |m| m.work.bottom);
        let at_edge = cursor.y >= bottom - 2 && cursor.x >= rect.left && cursor.x < rect.right;
        if at_edge {
            if self.hidden {
                // The last frames of both windows were drawn with the pill away:
                // showing them first shows nothing, then the slide brings it in.
                self.hidden = false;
                self.show_glass(true);
                unsafe {
                    let _ = ShowWindow(self.ui, SW_SHOWNOACTIVATE);
                }
                self.placed = None; // the target was cleared on hide
                self.place_glass(window);
                window.refresh();
            }
            self.last_over = now;
            self.slide_to(0.0, window, cx);
        } else if !self.hidden && self.slide.done(now) {
            self.hidden = true;
            glass::set_target(None);
            unsafe {
                let _ = ShowWindow(self.ui, SW_HIDE);
            }
            self.show_glass(false);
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

impl Render for Dock {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Evaluated for the vblank this frame will be shown at, like the glass.
        let at = clock::next_vblank();
        let dy = self.slide.at(at);
        if !self.slide.done(at) {
            window.request_animation_frame();
        }
        let glass = self.glass.is_some();

        div().size_full().relative().child(
            // The pill's box: no border, so its bounds are the pill's outer edge.
            div()
                .absolute()
                .left(px(MARGIN))
                .top(px(MARGIN + dy))
                .w(px(PILL_W))
                .h(px(PILL_H))
                .child(
                    // Reports the pill to the glass, at rest (the glass adds the slide).
                    canvas(
                        move |bounds: Bounds<Pixels>, window, _| {
                            native::set_surfaces(
                                vec![native::Surface {
                                    x: f32::from(bounds.origin.x),
                                    y: f32::from(bounds.origin.y) - dy,
                                    w: f32::from(bounds.size.width),
                                    h: f32::from(bounds.size.height),
                                    r: PILL_R,
                                    opacity: 1.0,
                                }],
                                window.scale_factor(),
                            );
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
                .child(
                    div()
                        .id("dock")
                        .role(Role::Toolbar)
                        .aria_label("Glint")
                        .size_full()
                        .rounded(px(PILL_R))
                        // Tint over the glass (tokens.ts, dark Clear), or an
                        // opaque-looking pane when there is no glass.
                        .bg(if glass {
                            hsla(0.0, 0.0, 0.0, 0.10)
                        } else {
                            hsla(240.0 / 360.0, 0.08, 0.05, 0.82)
                        })
                        .border_1()
                        .border_color(hsla(0.0, 0.0, 1.0, 0.18))
                        .shadow(vec![BoxShadow {
                            color: hsla(0.0, 0.0, 0.0, 0.22),
                            offset: point(px(0.0), px(4.0)),
                            blur_radius: px(12.0),
                            spread_radius: px(0.0),
                            inset: false,
                        }])
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(18.0))
                        .font_family("Segoe UI")
                        .child(
                            div()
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
                        .child(self.clock.clone()),
                ),
        )
    }
}

impl Drop for Dock {
    fn drop(&mut self) {
        glass::stop();
    }
}
