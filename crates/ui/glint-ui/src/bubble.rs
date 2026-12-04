// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bubble beside the pointer (ChartTip.tsx): it says what the chart or
//! the title under the pointer says. One at a time, for the whole dock: who
//! hovers puts it, the dock draws it over everything and gives it room in
//! its window (the window only shows its pill and its menus).

use std::cell::RefCell;

use gpui::{
    Anchor, AnyElement, BoxShadow, FontWeight, IntoElement, ParentElement, Pixels, Point, Styled,
    Window, anchored, deferred, div, hsla, point, px,
};

use crate::{Theme, Type, line, tracked};

/// What the bubble says, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Bubble {
    /// Who put it: a chart, a title.
    pub owner: String,
    /// The pointer, window px.
    pub at: Point<Pixels>,
    /// Where the pointer is across the chart, 0..1 (a marker follows it).
    pub t: f32,
    /// A dim line over the text.
    pub title: Option<String>,
    pub text: String,
    /// One quiet line (a window's full title) instead of a figure.
    pub small: bool,
}

thread_local! {
    static NOW: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

/// Puts the bubble; true when something changed.
pub fn show(b: Bubble) -> bool {
    NOW.with_borrow_mut(|now| {
        let same = now.as_ref() == Some(&b);
        *now = Some(b);
        !same
    })
}

/// Takes it away; true when there was one.
pub fn clear() -> bool {
    NOW.with_borrow_mut(|now| now.take().is_some())
}

/// Takes it away if `owner` put it (a leave must not take another's).
pub fn clear_of(owner: &str) -> bool {
    NOW.with_borrow_mut(|now| {
        if now.as_ref().is_some_and(|b| b.owner == owner) {
            *now = None;
            true
        } else {
            false
        }
    })
}

/// Where the pointer is across the chart of `owner`, if it is on it.
pub fn hot(owner: &str) -> Option<f32> {
    NOW.with_borrow(|now| now.as_ref().filter(|b| b.owner == owner).map(|b| b.t))
}

/// The pointer's place while there is a bubble.
pub fn at() -> Option<Point<Pixels>> {
    NOW.with_borrow(|now| now.as_ref().map(|b| b.at))
}

/// The bubble, over everything.
pub fn view(th: &Theme, window: &Window) -> Option<AnyElement> {
    let b = NOW.with_borrow(|now| now.clone())?;
    let flip = b.at.x > window.viewport_size().width - px(170.0);
    let shadow = BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.28),
        offset: point(px(0.0), px(8.0)),
        blur_radius: px(28.0),
        spread_radius: px(0.0),
        inset: false,
    };
    let body = if b.small {
        line(b.text, 12.0, 500.0, th.fg).into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(b.title.map(|t| line(t, 11.0, 500.0, th.dim)))
            .child(tracked(
                &b.text,
                Type::new(15.0, 700.0, -0.025),
                th.fg,
                window,
            ))
            .into_any_element()
    };
    let (px_in, py_in) = if b.small { (10.0, 6.0) } else { (12.0, 9.0) };
    Some(
        deferred(
            anchored()
                .anchor(if flip {
                    Anchor::BottomRight
                } else {
                    Anchor::BottomLeft
                })
                .position(b.at + point(px(if flip { -12.0 } else { 14.0 }), px(-12.0)))
                .snap_to_window()
                .child(
                    div()
                        .px(px(px_in))
                        .py(px(py_in))
                        .rounded(px(if b.small { 10.0 } else { 14.0 }))
                        .bg(th.popover)
                        .border(px(0.5))
                        .border_color(th.fg.opacity(0.12))
                        .shadow(vec![shadow])
                        .font_weight(FontWeight::MEDIUM)
                        .child(body),
                ),
        )
        .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bubble(owner: &str, x: f32) -> Bubble {
        Bubble {
            owner: owner.into(),
            at: point(px(x), px(10.0)),
            t: 0.5,
            title: None,
            text: "1".into(),
            small: false,
        }
    }

    #[test]
    fn one_bubble_at_a_time_and_only_its_owner_takes_it_away() {
        clear();
        assert!(show(bubble("a", 1.0)));
        assert!(!show(bubble("a", 1.0)), "nothing changed");
        assert!(show(bubble("b", 2.0)));
        assert_eq!(hot("a"), None);
        assert_eq!(hot("b"), Some(0.5));
        assert!(!clear_of("a"));
        assert!(clear_of("b"));
        assert!(at().is_none());
        assert!(!clear());
    }
}
