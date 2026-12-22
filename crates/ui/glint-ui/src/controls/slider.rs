// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The slider.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, HitboxBehavior, Hsla, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Styled, Window, canvas, fill, hsla, point,
    px, size,
};

use super::Callback;
use crate::theme::WHITE;
use crate::{Theme, motion};

#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub min: f32,
    pub max: f32,
    pub step: f32,
    /// Double-click puts it back.
    pub default: f32,
}

thread_local! {
    /// The slider being dragged (one at a time).
    static DRAGGING: RefCell<Option<SharedString>> = const { RefCell::new(None) };
}

/// A slider: click or drag along it, double-click resets it. The drag keeps
/// going when the cursor leaves the track (window-level mouse events).
pub fn slider(
    id: impl Into<SharedString>,
    value: f32,
    range: Range,
    enabled: bool,
    th: &Theme,
    f: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let look = Look {
        knob: 9.0,
        edge: 9.0,
        on: if enabled { th.accent } else { th.faint },
        see_through: false,
    };
    track(id.into(), value, range, enabled, look, th, Rc::new(f))
}

/// The volume mixer's slider (audioPanel.module.css `.range`): the track as
/// wide as the slider, a 16 px knob. `see_through`: in a dimmed row, whose
/// knob must not show the track under it.
pub fn thin_slider(
    id: impl Into<SharedString>,
    value: f32,
    range: Range,
    see_through: bool,
    th: &Theme,
    f: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let look = Look {
        knob: 8.0,
        edge: 0.0,
        on: th.accent,
        see_through,
    };
    track(id.into(), value, range, true, look, th, Rc::new(f))
}

struct Look {
    /// The knob's radius.
    knob: f32,
    /// Between the slider's sides and its track's.
    edge: f32,
    on: Hsla,
    see_through: bool,
}

fn track(
    id: SharedString,
    value: f32,
    range: Range,
    enabled: bool,
    look: Look,
    th: &Theme,
    f: Callback<f32>,
) -> impl IntoElement {
    let frac = ((value - range.min) / (range.max - range.min)).clamp(0.0, 1.0);
    let (on, track, light) = (look.on, th.strong, th.light);
    motion::glide(id.clone(), frac, motion::SOFT, move |frac| {
        drawn(id, frac, range, enabled, look, (on, track, light), f)
    })
    .gauge()
}

fn drawn(
    id: SharedString,
    frac: f32,
    range: Range,
    enabled: bool,
    look: Look,
    (on, track, light): (Hsla, Hsla, bool),
    f: Callback<f32>,
) -> impl IntoElement {
    let ring = if light {
        hsla(0.0, 0.0, 0.0, 0.18)
    } else {
        hsla(0.0, 0.0, 0.0, 0.25)
    };
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        move |b: Bounds<Pixels>, hitbox, window, _| {
            let knob_r = look.knob;
            let cy = b.center().y;
            let x0 = b.origin.x + px(knob_r);
            let w = (b.size.width - px(2.0 * knob_r)).max(px(1.0));
            let kx = x0 + w * frac;
            let (left, right) = (b.left() + px(look.edge), b.right() - px(look.edge));
            let mut part = |from: Pixels, to: Pixels, color| {
                if to > from {
                    let bounds = Bounds::new(point(from, cy - px(2.0)), size(to - from, px(4.0)));
                    window.paint_quad(fill(bounds, color).corner_radii(px(2.0)));
                }
            };
            if look.see_through {
                part(left, kx - px(knob_r - 1.0), on);
                part(kx + px(knob_r - 1.0), right, track);
            } else {
                part(left, right, track);
                part(left, kx, on);
            }
            let knob = |r: f32| {
                Bounds::new(
                    point(kx - px(r), cy - px(r)),
                    size(px(2.0 * r), px(2.0 * r)),
                )
            };
            if !look.see_through {
                window.paint_quad(fill(knob(knob_r + 0.5), ring).corner_radii(px(knob_r + 0.5)));
            }
            window.paint_quad(fill(knob(knob_r), WHITE).corner_radii(px(knob_r)));
            if !enabled {
                return;
            }
            let value_at = move |x: Pixels| {
                let t = (f32::from(x - x0) / f32::from(w)).clamp(0.0, 1.0);
                let v = range.min + t * (range.max - range.min);
                ((v / range.step).round() * range.step).clamp(range.min, range.max)
            };
            let dragging = {
                let id = id.clone();
                move || DRAGGING.with(|d| d.borrow().as_ref() == Some(&id))
            };
            {
                let (id, f) = (id.clone(), f.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || e.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    if e.click_count >= 2 {
                        DRAGGING.with(|d| d.borrow_mut().take());
                        f(range.default, window, cx);
                    } else {
                        DRAGGING.with(|d| *d.borrow_mut() = Some(id.clone()));
                        f(value_at(e.position.x), window, cx);
                    }
                });
            }
            {
                let (dragging, f) = (dragging.clone(), f.clone());
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble
                        && e.pressed_button == Some(MouseButton::Left)
                        && dragging()
                    {
                        f(value_at(e.position.x), window, cx);
                    }
                });
            }
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                if phase == DispatchPhase::Bubble && dragging() {
                    DRAGGING.with(|d| d.borrow_mut().take());
                }
            });
        },
    )
    .h(px(22.0))
    .w_full()
}
