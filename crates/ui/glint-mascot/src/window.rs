// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The mascot's own small window, moved along the top of the dock: the dock's
//! window is left as it is.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use glint_online::ai_usage::Usage;
use glint_platform::{self as win, HWND, POINT, RECT};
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
}

static PERCH: Mutex<Option<Perch>> = Mutex::new(None);
/// The pointer is on the mascot, or holds it.
static ENGAGED: AtomicBool = AtomicBool::new(false);

/// The dock stays out while the mascot is in the user's hands.
pub fn engaged() -> bool {
    ENGAGED.load(Ordering::Relaxed)
}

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
            // Never active: its own clock paces it, not GPUI's 30 a second.
            inactive_frame_interval: None,
            low_power_frame_interval: None,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| View::new(pack, pixel, window, cx)),
    )
    .map_err(|e| log::warn!("mascot: {e:#}"))
    .ok()
    .map(Mascot)
}

#[derive(Clone, Copy)]
struct Hand {
    grip: (i32, i32),
    from: POINT,
    moved: bool,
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
    /// Its client area's corner on screen.
    spot: (i32, i32),
    /// The pointer holding it: its offset from that corner, where it went
    /// down, and whether it has moved since.
    hand: Option<Hand>,
    /// The perch it was last on: it lands there if the dock goes meanwhile.
    last: Option<Perch>,
    /// The opacity last drawn.
    faded: f32,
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
            let mut wait = Some(TICK);
            loop {
                let executor = cx.background_executor();
                match wait {
                    Some(time) => executor.timer(time).await,
                    // It moves: one step for each picture the screen shows.
                    None => {
                        executor
                            .spawn(async { win::frame_clock::wait_vblank() })
                            .await
                    }
                }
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
            spot: (0, 0),
            hand: None,
            last: None,
            faded: 1.0,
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

    /// The pointer went down on it.
    fn press(&mut self) {
        let Some(cursor) = win::cursor() else {
            return;
        };
        self.hand = Some(Hand {
            grip: (cursor.x - self.spot.0, cursor.y - self.spot.1),
            from: cursor,
            moved: false,
        });
        ENGAGED.store(true, Ordering::Relaxed);
    }

    /// The window's client area goes to (`x`, `y`).
    fn put_at(&mut self, (x, y): (i32, i32), (w, h): (i32, i32), cx: &mut Context<Self>) {
        self.spot = (x, y);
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
            // After this update: moved from inside it, GPUI would hear of it
            // while the app is borrowed, and drop the message.
            let hwnd = self.hwnd;
            cx.foreground_executor()
                .spawn(async move {
                    win::move_to(hwnd, to);
                    // Over the dock, which is topmost too.
                    win::set_topmost(hwnd, true);
                })
                .detach();
            self.put = (x, y);
        }
    }

    /// One step; how long until the next (none: the screen's next picture).
    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Duration> {
        let now = Instant::now();
        // The dock may go while it is in the hand or in the air.
        let flying = self.hand.is_some() || self.life.act.airborne();
        let perch = (*PERCH.lock()).or(self.last.filter(|_| flying));
        let perch = perch.filter(|p| {
            !win::monitor_at((p.left + p.right) / 2, p.y)
                .is_some_and(|m| win::cover::full_screen(m.rect))
        });
        let shown = perch.is_some() && self.life.act != Act::Gone;
        if shown != self.shown {
            self.shown = shown;
            self.put = (i32::MIN, i32::MIN);
            win::set_visible(self.hwnd, shown);
        }
        let Some(perch) = perch else {
            self.hand = None;
            ENGAGED.store(false, Ordering::Relaxed);
            return Some(TICK);
        };
        self.last = Some(perch);
        let k = window.scale_factor();
        let cell = self.pixel(window);
        let (w, h) = (
            self.pack.cell.0 as i32 * cell,
            self.pack.cell.1 as i32 * cell,
        );
        // Heights and distances grow with the mascot.
        let unit = self.size / BASE_PIXEL * k;
        let room = (perch.right - perch.left - w).max(0);
        // The ground's row on the edge; under it, the body hangs below.
        let ground = (self.pack.ground as i32 + 1) * cell;
        let floor = if perch.under {
            // Just under the edge, whatever its height.
            perch.y - ground + (self.pack.tall as i32 + 1) * cell
        } else {
            perch.y - ground
        };

        // In the hand: it follows the pointer until the button is let go.
        if let Some(mut hand) = self.hand {
            let cursor = win::cursor().unwrap_or(hand.from);
            let far = (cursor.x - hand.from.x).abs() + (cursor.y - hand.from.y).abs();
            if !hand.moved && far > (5.0 * k) as i32 {
                hand.moved = true;
                self.life.grab(now);
            }
            self.hand = Some(hand);
            if win::mouse_button_down() {
                if hand.moved {
                    self.put_at((cursor.x - hand.grip.0, cursor.y - hand.grip.1), (w, h), cx);
                    if self.life.act != self.drawn.0 || self.frame(now) != self.drawn.1 {
                        cx.notify();
                    }
                }
                return None;
            }
            self.hand = None;
            if hand.moved {
                let x = self.spot.0 - perch.left;
                let on = x.clamp(0, room);
                self.life.release(
                    now,
                    on as f32 / room.max(1) as f32,
                    (x - on) as f32 / unit,
                    (floor - self.spot.1) as f32 / unit,
                    !perch.under && self.pack.has(Act::Chute),
                );
            } else {
                self.life.clicked(now);
            }
            cx.notify();
        }

        let (.., hour, _) = win::time::local_now();
        let usage = glint_online::ai_usage::usage();
        let claude = glint_online::ai_usage::claude_activity();
        self.life.step(
            now,
            World {
                width: room as f32 / unit,
                away: win::idle_time(),
                excited: perch.excited,
                limit: usage.is_some_and(|u| nearly_used_up(&u)),
                night: hour < 5,
                music: glint_media::playback::media()
                    .is_some_and(|m| m.playing.as_ref().is_some_and(|p| p.playing)),
                working: claude.working,
                waiting: claude.waiting,
                compacting: claude.compacting,
                done: claude.done,
                failed: claude.failed,
                // Under a dock at the top there is no room to fly.
                hops: !perch.under && self.pack.has(Act::Jump),
                chutes: !perch.under && self.pack.has(Act::Chute),
                pauses: self.pack.pauses,
            },
        );
        // Whole art pixels at a time along the perch, as pixel art moves.
        let along = (room as f32 * self.life.at) as i32 / cell * cell;
        let x = perch.left + along + (self.life.aside(now) * unit).round() as i32;
        let y = floor - (self.life.lift(now) * unit).round() as i32;
        self.put_at((x, y), (w, h), cx);

        let over = win::cursor()
            .is_some_and(|c| (x..x + w).contains(&c.x) && (y + h / 2..y + h).contains(&c.y));
        ENGAGED.store(shown && over, Ordering::Relaxed);
        if (self.life.act, self.frame(now)) != self.drawn || self.life.opacity(now) != self.faded {
            cx.notify();
        }
        let fading = self.life.opacity(now) < 1.0 && self.life.act != Act::Gone;
        let moves = self.life.act == Act::Walk || self.life.act.airborne() || fading;
        (!moves).then_some(TICK)
    }
}

/// An AI limit is at 90 %.
fn nearly_used_up(u: &Usage) -> bool {
    let claude = u.claude.as_ref().and_then(|c| c.limits.as_ref());
    claude.is_some_and(|l| l.five_hour.used >= 0.9)
        || u.codex
            .iter()
            .flat_map(|c| &c.limits)
            .any(|l| l.used >= 0.9)
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let frame = self.frame(now);
        self.drawn = (self.life.act, frame);
        let mut runs = self.pack.strip(self.life.act).frames[frame].clone();
        if self.pack.turned(self.life.goes_left()) {
            pack::mirror(&mut runs, self.pack.cell.0);
        }
        self.faded = self.life.opacity(now);
        for run in &mut runs {
            run.color.a *= self.faded;
        }
        let device = self.pixel(window);
        self.clip(&runs, device);
        let cell = device as f32 / window.scale_factor();
        div()
            .size_full()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|view, _, _, _| view.press()))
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
