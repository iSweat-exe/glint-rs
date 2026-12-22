// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The mascot's own small window, moved along the top of the dock: the dock's
//! window is left as it is.

use std::time::{Duration, Instant};

use glint_platform::{self as win, HWND, RECT};
use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, Styled, Task, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle,
    WindowKind, WindowOptions, canvas, div, fill, point, px, size,
};
use parking_lot::Mutex;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::life::{Act, Life, World};
use crate::pack::{self, Pack, Run};

const TICK: Duration = Duration::from_millis(50);
/// In the air, where 20 steps a second would show.
const AIR_TICK: Duration = Duration::from_millis(16);
/// The art pixel the speed and the heights are set for, logical px.
const BASE_PIXEL: f32 = 2.0;

/// The edge the mascot lives on, screen px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub left: i32,
    pub right: i32,
    pub y: i32,
    /// Under the edge (a dock at the top) rather than on it.
    pub under: bool,
    /// A notification is waiting.
    pub excited: bool,
    /// An AI limit is nearly used up.
    pub limit: bool,
    pub music: bool,
}

static PERCH: Mutex<Option<Perch>> = Mutex::new(None);

/// Where the mascot can be now; `None`: nowhere (the dock is away).
pub fn set_perch(perch: Option<Perch>) {
    *PERCH.lock() = perch;
}

/// The mascot on screen; dropped by `close`.
pub struct Mascot(WindowHandle<View>);

impl Mascot {
    pub fn close(self, cx: &mut App) {
        let _ = self.0.update(cx, |_, window, _| window.remove_window());
    }
}

/// Brings the mascot `id` out, each of its art pixels `pixel` logical px wide.
pub fn open(id: &str, pixel: f32, cx: &mut App) -> Option<Mascot> {
    let pack = pack::load(id)
        .map_err(|e| log::warn!("mascot {id}: {e}"))
        .ok()?;
    let display = cx.primary_display()?;
    let bounds = Bounds {
        origin: display.bounds().origin,
        size: size(
            px(pack.cell.0 as f32 * pixel),
            px(pack.cell.1 as f32 * pixel),
        ),
    };
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: Some(display.id()),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| View::new(pack, pixel, window, cx)),
    )
    .map_err(|e| log::warn!("mascot: {e:#}"))
    .ok()
    .map(Mascot)
}

struct View {
    hwnd: HWND,
    pack: Pack,
    /// An art pixel, logical px.
    size: f32,
    life: Life,
    shown: bool,
    /// The act and frame last drawn.
    drawn: (Act, usize),
    /// Where the window was last put.
    put: (i32, i32),
    _tick: Task<()>,
}

impl View {
    fn new(pack: Pack, size: f32, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hwnd = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
            _ => HWND::default(),
        };
        win::prepare_overlay(hwnd);
        let tick = cx.spawn_in(window, async move |this, cx| {
            let mut wait = TICK;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(next) = this.update_in(cx, |view, window, cx| view.tick(window, cx)) else {
                    break;
                };
                wait = next;
            }
        });
        let now = Instant::now();
        Self {
            hwnd,
            pack,
            size,
            life: Life::new(now, win::time::unix_ms() as u32),
            shown: false,
            drawn: (Act::Idle, usize::MAX),
            put: (i32::MIN, i32::MIN),
            _tick: tick,
        }
    }

    /// An art pixel, device px: whole, or some would be wider than others.
    fn pixel(&self, window: &Window) -> i32 {
        (self.size * window.scale_factor()).round().max(1.0) as i32
    }

    fn frame(&self, now: Instant) -> usize {
        let strip = self.pack.strip(self.life.act);
        let t = now.saturating_duration_since(self.life.since).as_secs_f32();
        (t * strip.fps) as usize % strip.frames.len()
    }

    /// Cuts the window to the pixels drawn: no pane shows around them, and
    /// clicks beside the mascot go through.
    fn clip(&self, runs: &[Run], cell: i32) {
        let (Some(whole), Some(client)) =
            (win::window_rect(self.hwnd), win::client_rect(self.hwnd))
        else {
            return;
        };
        // The region is the window's, frame included.
        let (dx, dy) = (client.left - whole.left, client.top - whole.top);
        let parts: Vec<(RECT, i32)> = runs
            .iter()
            .map(|r| {
                let (x, y) = (dx + r.x as i32 * cell, dy + r.y as i32 * cell);
                let part = RECT {
                    left: x,
                    top: y,
                    right: x + r.len as i32 * cell,
                    bottom: y + cell,
                };
                (part, 0)
            })
            .collect();
        win::set_region(self.hwnd, win::region(&parts));
    }

    /// One step; how long until the next.
    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Duration {
        let perch = *PERCH.lock();
        let perch = perch.filter(|p| {
            !win::monitor_at((p.left + p.right) / 2, p.y)
                .is_some_and(|m| win::cover::full_screen(m.rect))
        });
        if perch.is_some() != self.shown {
            self.shown = perch.is_some();
            self.put = (i32::MIN, i32::MIN);
            win::set_visible(self.hwnd, self.shown);
        }
        let Some(perch) = perch else {
            return TICK;
        };
        let now = Instant::now();
        let k = window.scale_factor();
        let cell = self.pixel(window);
        let (w, h) = (
            self.pack.cell.0 as i32 * cell,
            self.pack.cell.1 as i32 * cell,
        );
        let room = (perch.right - perch.left - w).max(0);
        let (.., hour, _) = win::time::local_now();
        self.life.step(
            now,
            World {
                width: room as f32 / k / (self.size / BASE_PIXEL),
                away: win::idle_time(),
                excited: perch.excited,
                limit: perch.limit,
                night: hour < 5,
                music: perch.music,
                // Under a dock at the top there is no room to fly.
                hops: !perch.under && self.pack.has(Act::Jump),
                chutes: !perch.under && self.pack.has(Act::Chute),
                pauses: self.pack.pauses,
            },
        );
        // Whole art pixels at a time, as pixel art moves.
        let x = perch.left + (room as f32 * self.life.at) as i32 / cell * cell;
        // The ground's row on the edge; under it, the body hangs below.
        let ground = (self.pack.ground as i32 + 1) * cell;
        let y = if perch.under {
            perch.y - ground + 11 * cell
        } else {
            perch.y - ground - (self.life.lift(now) * self.size / BASE_PIXEL * k).round() as i32
        };
        if (x, y) != self.put
            && let (Some(whole), Some(client)) =
                (win::window_rect(self.hwnd), win::client_rect(self.hwnd))
        {
            let (dx, dy) = (client.left - whole.left, client.top - whole.top);
            let to = RECT {
                left: x - dx,
                top: y - dy,
                right: x + w + (whole.right - client.right),
                bottom: y + h + (whole.bottom - client.bottom),
            };
            win::move_to(self.hwnd, to);
            // Over the dock, which is topmost too.
            win::set_topmost(self.hwnd, true);
            self.put = (x, y);
        }
        if (self.life.act, self.frame(now)) != self.drawn {
            cx.notify();
        }
        if self.life.act.airborne() {
            AIR_TICK
        } else {
            TICK
        }
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let frame = self.frame(now);
        self.drawn = (self.life.act, frame);
        let runs = self.pack.strip(self.life.act).frames[frame].clone();
        let device = self.pixel(window);
        self.clip(&runs, device);
        let cell = device as f32 / window.scale_factor();
        div()
            .size_full()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    view.life.clicked(Instant::now());
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| {
                        for run in &runs {
                            let origin =
                                b.origin + point(px(run.x as f32 * cell), px(run.y as f32 * cell));
                            let area = size(px(run.len as f32 * cell), px(cell));
                            window.paint_quad(fill(Bounds::new(origin, area), run.color));
                        }
                    },
                )
                .size_full(),
            )
    }
}
