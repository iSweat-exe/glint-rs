// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! More items than the screen has room for: the bar's content scrolls
//! sideways, with the wheel, a touchpad, a finger, or by dragging the bar; it
//! fades at the edges where there is more (Dock.tsx `useScrollFade`).
//!
//! Places here are px of the content, from where it starts when it is not
//! scrolled.

use gpui::{MouseMoveEvent, MouseUpEvent, ScrollDelta, ScrollEvent, ScrollSource};

use super::*;

/// What a line of the wheel scrolls (a notch is three).
const LINE: f32 = 42.0;
/// A scroll of the bar goes on over a widget that has a wheel of its own.
const GESTURE: Duration = Duration::from_millis(350);
/// How far the cursor goes before a press drags the bar.
const THRESHOLD: f32 = 6.0;
/// The fade at the edges (Dock.module.css `data-fade`: 36 px).
const FADE: f32 = 36.0;
/// Kept around what is brought in view.
const MARGIN: f32 = 44.0;
/// Content this close to the view is drawn.
const AHEAD: f32 = 160.0;
/// Dragging an item this close to an edge scrolls, up to this fast (px/s).
const EDGE: f32 = 64.0;
const EDGE_SPEED: f32 = 1100.0;

/// What is seen of the content: from where, and how much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub(super) from: f32,
    pub(super) width: f32,
    /// Over the glass there is no colour to fade to: the items do.
    soft: bool,
}

impl View {
    /// How much of an item is drawn, near an edge over the glass.
    fn opacity(&self, left: f32, width: f32) -> f32 {
        if !self.soft {
            return 1.0;
        }
        let seen = (left + width).min(self.from + self.width) - left.max(self.from);
        let t = (seen / width.clamp(1.0, 72.0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn near(&self, left: f32, width: f32) -> bool {
        left + width > self.from - AHEAD && left < self.from + self.width + AHEAD
    }
}

/// The bar dragged by the mouse.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pan {
    /// Where it was pressed, where the cursor was last, and when.
    pressed: f32,
    last: (f32, Instant),
    /// Px per second.
    velocity: f32,
    active: bool,
}

impl Dock {
    /// Room in the content for the badges of its first and last items.
    fn scroll_pad(&self) -> f32 {
        if self.editing { 8.0 } else { 0.0 }
    }

    /// How much of the content does not fit (none: 0).
    pub(super) fn overflow(&self, window: &Window) -> f32 {
        let over = self.base_width() - self.pill(window).w;
        if over < 1.0 {
            0.0
        } else {
            over + 2.0 * self.scroll_pad()
        }
    }

    fn view_width(&self, window: &Window) -> f32 {
        self.pill(window).w - 2.0 * self.m.pad
    }

    /// How far the content is moved to the left, on whole device px.
    pub(super) fn scrolled(&self, window: &Window) -> f32 {
        let k = window.scale_factor();
        (self.scroll.at() * k).round() / k - self.scroll_pad()
    }

    /// The content moves to where it is at `at`.
    pub(super) fn step_scroll(&mut self, at: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let over = self.overflow(window);
        self.scroll.set_max(over);
        let dt = self
            .scroll_last
            .map_or(Duration::ZERO, |last| at.saturating_duration_since(last));
        if over == 0.0 {
            self.view = None;
            self.scroll_last = None;
            self.reveal = None;
            self.pan = None;
            return;
        }
        if let Some((from, to)) = self.reveal.take().and_then(|i| self.place_of(i)) {
            let view = self.view_width(window);
            self.scroll.reveal(from, to, view, MARGIN);
            if !self.animations {
                let by = self.scroll.target() - self.scroll.at();
                self.scroll.push(by);
            }
        }
        let edge = self.edge_scroll(dt, window, cx);
        self.scroll.step(dt);
        let moving = edge || !self.scroll.settled();
        if moving {
            // What the cursor is on changes under it: not a rest on an app.
            self.hover_since = self.hover_since.map(|_| Instant::now());
            glint_ui::frames::next_frame(window);
        }
        self.scroll_last = moving.then_some(at);
        self.view = Some(View {
            from: self.scrolled(window) + self.scroll_pad(),
            width: self.view_width(window),
            soft: self.theme(cx).pill.a < 0.9,
        });
    }

    /// Where an item is in the content.
    fn place_of(&self, item: Item) -> Option<(f32, f32)> {
        match item {
            Item::App(i) => {
                let left = self.apps_left()? - self.m.pad + self.scroll_pad();
                let from = left + i as f32 * self.m.app_slot;
                Some((from, from + self.m.app_slot))
            }
            Item::Widget(w) => {
                let at = self
                    .layout
                    .iter()
                    .position(|s| matches!(s, Slot::Widget(o) if o.key == w.key))?;
                let from = self.slot_left(at);
                Some((from, from + self.slot_width(self.layout[at])))
            }
        }
    }

    fn slot_left(&self, index: usize) -> f32 {
        let before = self.layout[..index.min(self.layout.len())].iter();
        self.scroll_pad()
            + before
                .map(|s| self.slot_width(*s) + self.m.gap)
                .sum::<f32>()
    }

    /// A slot is in view, or about to be.
    pub(super) fn slot_seen(&self, index: usize) -> bool {
        let Some(view) = self.view else { return true };
        let Some(slot) = self.layout.get(index) else {
            return true;
        };
        view.near(self.slot_left(index), self.slot_width(*slot))
    }

    /// How much of an item is drawn, near an edge.
    pub(super) fn edge_opacity(&self, list: List, index: usize) -> f32 {
        let Some(view) = self.view.filter(|v| v.soft) else {
            return 1.0;
        };
        match list {
            List::Slots => match self.layout.get(index) {
                // The apps fade one by one.
                None | Some(Slot::Apps) => 1.0,
                Some(slot) => view.opacity(self.slot_left(index), self.slot_width(*slot)),
            },
            List::Apps => self
                .place_of(Item::App(index))
                .map_or(1.0, |(from, to)| view.opacity(from, to - from)),
        }
    }

    /// The wheel, a touchpad or a finger over the bar. `capture`: before the
    /// widgets. Whether it scrolled.
    fn wheel(&mut self, e: &ScrollEvent, capture: bool, cx: &mut Context<Self>) -> bool {
        if self.scroll.max() == 0.0 {
            return false;
        }
        let (x, y, touch) = match e.delta {
            ScrollDelta::Lines(d) => (d.x * LINE, d.y * LINE, false),
            ScrollDelta::Pixels(d) => (f32::from(d.x), f32::from(d.y), true),
        };
        let sideways = x.abs() > y.abs();
        let by = -if sideways { x } else { y };
        let now = Instant::now();
        // A widget's own wheel (the volume...) is its own, but to go past it.
        let ours = sideways
            || e.source == ScrollSource::Touch
            || now.saturating_duration_since(self.wheeled) < GESTURE;
        if by == 0.0 || capture && !ours {
            return false;
        }
        self.wheeled = now;
        if touch || !self.animations {
            self.scroll.push(by);
        } else {
            self.scroll.glide(by);
        }
        if matches!(
            self.open_menu(),
            Some(MenuKind::Context | MenuKind::Preview)
        ) {
            self.close_menus(cx);
        }
        cx.notify();
        true
    }

    /// Pressed on the bar: it may be dragged.
    pub(super) fn press_bar(&mut self, x: f32, cx: &mut Context<Self>) {
        if self.editing || self.scroll.max() == 0.0 {
            return;
        }
        // A finger on it stops it.
        self.scroll.push(0.0);
        self.pan = Some(Pan {
            pressed: x,
            last: (x, Instant::now()),
            velocity: 0.0,
            active: false,
        });
        cx.notify();
    }

    fn pan_to(&mut self, x: f32, cx: &mut Context<Self>) {
        let Some(mut pan) = self.pan else { return };
        if !pan.active && (x - pan.pressed).abs() < THRESHOLD {
            return;
        }
        let now = Instant::now();
        let (before, then) = pan.last;
        if pan.active {
            self.scroll.push(before - x);
            let dt = now.saturating_duration_since(then).as_secs_f32().max(0.001);
            // Smoothed: the mouse's events come unevenly.
            pan.velocity += ((before - x) / dt - pan.velocity) * 0.35;
        } else {
            pan.active = true;
            // The press drags the bar: it is no click.
            self.release_widget(cx);
            self.close_menus(cx);
        }
        pan.last = (x, now);
        self.pan = Some(pan);
        cx.notify();
    }

    /// Released. Whether the bar was dragged: that press is no click.
    fn pan_end(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(pan) = self.pan.take() else {
            return false;
        };
        cx.notify();
        if !pan.active {
            return false;
        }
        // Held still before the release: no throw.
        let still = pan.last.1.elapsed() > Duration::from_millis(80);
        if self.animations && !still {
            self.scroll.throw(pan.velocity.clamp(-4000.0, 4000.0));
        }
        true
    }

    /// An item dragged near an edge scrolls the bar. Whether it does.
    fn edge_scroll(&mut self, dt: Duration, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(x) = self.edge_pointer(window, cx) else {
            return false;
        };
        let pill = self.pill(window);
        let near = |d: f32| (1.0 - d / EDGE).clamp(0.0, 1.0);
        let pull = near(pill.x + pill.w - x) - near(x - pill.x);
        if pull == 0.0 {
            return false;
        }
        let by = pull * pull.abs() * EDGE_SPEED * dt.as_secs_f32().min(0.05);
        let moved = self.scroll.push(by);
        if moved != 0.0 {
            self.drag_scrolled(moved, x, cx);
        }
        // It may still go further.
        if pull > 0.0 {
            self.scroll.at() < self.scroll.max()
        } else {
            self.scroll.at() > 0.0
        }
    }

    /// The cursor, while it drags an item over the bar (or the gallery's, to it).
    fn edge_pointer(&self, window: &Window, cx: &App) -> Option<f32> {
        let dragging = self.dragging();
        if !dragging && !cx.has_active_drag() {
            return None;
        }
        let (x, y) = self.pointer(window)?;
        let pill = self.pill(window);
        let over = (pill.y - 24.0..pill.y + pill.h + 24.0).contains(&y);
        (dragging || over).then_some(x)
    }

    /// The bar is to be drawn: something dragged from the gallery is at an edge.
    pub(super) fn edge_waits(&self, window: &Window, cx: &App) -> bool {
        self.scroll.max() > 0.0
            && self.edge_pointer(window, cx).is_some_and(|x| {
                let pill = self.pill(window);
                x < pill.x + EDGE || x > pill.x + pill.w - EDGE
            })
    }

    /// The bar's content, in view.
    pub(super) fn scrolling_row(
        &self,
        items: Vec<gpui::AnyElement>,
        window: &Window,
        th: &Theme,
    ) -> Vec<gpui::AnyElement> {
        let view = self.view_width(window);
        let row = div()
            .absolute()
            .top_0()
            .h_full()
            .left(px(-self.scrolled(window)))
            .flex()
            .items_center()
            .gap(px(self.m.gap))
            .children(items);
        let port = div()
            .absolute()
            .top_0()
            .left(px(self.m.pad))
            .w(px(view))
            .h_full()
            // Sideways only: badges and bouncing icons go out of the bar.
            .overflow_x_hidden()
            .child(row);
        let strength = |hidden: f32| (hidden / FADE).clamp(0.0, 1.0);
        let left = strength(self.scroll.at());
        let right = strength(self.scroll.max() - self.scroll.at());
        let soft = th.pill.a < 0.9;
        let color = if soft {
            gpui::black().opacity(0.28)
        } else {
            th.pill.alpha(1.0)
        };
        let fade = |angle: f32, strength: f32| {
            div()
                .absolute()
                .top(px(1.0))
                .bottom(px(1.0))
                .w(px(FADE))
                .bg(gpui::linear_gradient(
                    angle,
                    gpui::linear_color_stop(color.opacity(strength), 0.0),
                    gpui::linear_color_stop(color.opacity(0.0), 1.0),
                ))
        };
        let mut out = vec![port.into_any_element()];
        if left > 0.0 {
            out.push(fade(90.0, left).left(px(self.m.pad)).into_any_element());
        }
        if right > 0.0 {
            out.push(fade(270.0, right).right(px(self.m.pad)).into_any_element());
        }
        out
    }
}

/// Takes the wheel over the bar (its first child: the widgets come before it,
/// but for a scroll under way).
pub(super) fn wheel_events(dock: Entity<Dock>) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            window.on_mouse_event(move |e: &ScrollEvent, phase, _, cx| {
                if !bounds.contains(&e.position) {
                    return;
                }
                let capture = phase == gpui::DispatchPhase::Capture;
                if dock.update(cx, |dock, cx| dock.wheel(e, capture, cx)) {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Follows the mouse while the bar is pressed, wherever it is. Drawn last: a
/// release that ends a drag is taken from what is under it.
pub(super) fn pan_events(dock: Entity<Dock>) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moved = dock.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture && e.dragging() {
                    moved.update(cx, |dock, cx| dock.pan_to(f32::from(e.position.x), cx));
                }
            });
            window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture
                    && e.button == MouseButton::Left
                    && dock.update(cx, |dock, cx| dock.pan_end(cx))
                {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_fade_as_they_leave_the_view() {
        let v = View {
            from: 100.0,
            width: 400.0,
            soft: true,
        };
        assert_eq!(v.opacity(150.0, 64.0), 1.0);
        assert_eq!(v.opacity(20.0, 64.0), 0.0);
        let half = v.opacity(68.0, 64.0);
        assert!((half - 0.5).abs() < 0.01, "{half}");
        assert_eq!(v.opacity(0.0, 352.0), 1.0, "a wide one is still much seen");
        let opaque = View { soft: false, ..v };
        assert_eq!(opaque.opacity(20.0, 64.0), 1.0);
    }

    #[test]
    fn what_is_far_is_not_drawn() {
        let v = View {
            from: 500.0,
            width: 400.0,
            soft: false,
        };
        assert!(v.near(600.0, 64.0) && v.near(400.0, 64.0));
        assert!(!v.near(0.0, 200.0) && !v.near(1200.0, 64.0));
    }
}
