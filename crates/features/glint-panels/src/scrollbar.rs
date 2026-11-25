// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The thin scrollbar of the previous app's lists (Windows' and Chromium's:
//! 10 px, arrows at the ends).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Bounds, DispatchPhase, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, ScrollHandle, Styled, canvas, fill, point,
    px, rgb, size,
};

use glint_ui::Theme;

const WIDTH: f32 = 10.0;
const BUTTON: f32 = 11.5;
/// A press on an arrow scrolls by this.
const STEP: f32 = 40.0;

/// The scrollbar of a list `content` px high. `grab`: where its thumb was
/// grabbed, kept by the view.
pub fn thin(
    scroll: ScrollHandle,
    content: f32,
    grab: Rc<Cell<Option<f32>>>,
    th: &Theme,
) -> impl IntoElement + use<> {
    let (track, thumb) = if th.light {
        (rgb(0xfcfcfc), rgb(0x8b8b8b))
    } else {
        (rgb(0x2c2c2c), rgb(0x9f9f9f))
    };
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        move |b: Bounds<Pixels>, hitbox, window, _| {
            let h = f32::from(b.size.height);
            let room = h - 2.0 * BUTTON;
            let len = (room * h / content).max(20.0);
            let most = (content - h).max(1.0);
            let at = (-f32::from(scroll.offset().y)).clamp(0.0, most);
            let top = BUTTON + (room - len) * at / most;
            let x = |v: f32| b.left() + px(v);
            let y = |v: f32| b.top() + px(v);

            window.paint_quad(fill(b, track));
            let bar = Bounds::new(point(x(2.0), y(top)), size(px(6.0), px(len)));
            window.paint_quad(fill(bar, thumb).corner_radii(px(3.0)));
            for (tip, base) in [(4.0, 8.0), (h - 4.0, h - 8.0)] {
                let mut p = PathBuilder::fill();
                p.move_to(point(x(5.0), y(tip)));
                p.line_to(point(x(8.0), y(base)));
                p.line_to(point(x(2.0), y(base)));
                p.close();
                if let Ok(p) = p.build() {
                    window.paint_path(p, thumb);
                }
            }

            let go = {
                let scroll = scroll.clone();
                move |to: f32| scroll.set_offset(point(px(0.0), px(-to.clamp(0.0, most))))
            };
            {
                let (go, grab) = (go.clone(), grab.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || e.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    let p = f32::from(e.position.y - b.top());
                    if p < BUTTON {
                        go(at - STEP);
                    } else if p > h - BUTTON {
                        go(at + STEP);
                    } else if (top..top + len).contains(&p) {
                        grab.set(Some(p - top));
                    } else {
                        go(if p < top { at - h } else { at + h });
                    }
                    window.refresh();
                });
            }
            {
                let grab = grab.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, _| {
                    if phase == DispatchPhase::Bubble
                        && let Some(from) = grab.get()
                    {
                        if e.pressed_button != Some(MouseButton::Left) {
                            grab.set(None);
                            return;
                        }
                        let p = f32::from(e.position.y - b.top()) - from - BUTTON;
                        go(p / (room - len).max(1.0) * most);
                        window.refresh();
                    }
                });
            }
            window.on_mouse_event(move |_: &MouseUpEvent, _, _, _| grab.set(None));
        },
    )
    .w(px(WIDTH))
    .h_full()
    .flex_none()
}
