// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What goes to its new place instead of jumping there: a value, the
//! highlight of the chosen option, an icon that becomes another. What it was
//! lives as long as the element is drawn, so nothing moves when a view opens.
//! With Windows' animation effects off, everything jumps.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use glint_geometry::motion::{RISE, Slide};
use glint_platform as win;
use gpui::{
    AnyElement, App, Bounds, BoxShadow, Canvas, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Rgba, Styled, Window, canvas,
    div, fill, point, px, size,
};

use crate::{access, frames, glyph, zoom, zoomed, zpx};

/// Under the finger: a switch, a highlight.
pub const QUICK: Duration = Duration::from_millis(130);
/// Something that opens or fills.
pub const SOFT: Duration = Duration::from_millis(220);

/// Where a value is headed, from where it was (`None`: first drawn).
fn follow(
    was: Option<Slide>,
    target: f32,
    from: Option<f32>,
    time: Duration,
    now: Instant,
    jump: bool,
    least: f32,
) -> Slide {
    if jump {
        return Slide::still(target);
    }
    match was {
        None => from.map_or(Slide::still(target), |from| {
            Slide::new(from, target, now, time, RISE)
        }),
        Some(was) if was.target() == target => was,
        // Too small a change to be seen moving.
        Some(was) if (was.target() - target).abs() < least && was.done(now) => Slide::still(target),
        Some(was) => was.retarget(now, target, time, RISE),
    }
}

/// An element built from a value that glides to its target.
pub struct Glide {
    id: ElementId,
    target: f32,
    time: Duration,
    from: Option<f32>,
    least: f32,
    held_jumps: bool,
    build: Option<Box<dyn FnOnce(f32) -> AnyElement>>,
}

/// `build`s with a value on its way to `target`, at the zoom of the caller.
pub fn glide<E: IntoElement>(
    id: impl Into<ElementId>,
    target: f32,
    time: Duration,
    build: impl FnOnce(f32) -> E + 'static,
) -> Glide {
    let k = zoomed(1.0);
    Glide {
        id: id.into(),
        target,
        time,
        from: None,
        least: 0.0,
        held_jumps: false,
        build: Some(Box::new(move |v| zoom(k, || build(v).into_any_element()))),
    }
}

impl Glide {
    /// Starts from `from` when first drawn: it appears.
    pub fn from(mut self, from: f32) -> Self {
        self.from = Some(from);
        self
    }

    /// A gauge: changes under 1 % and those of a drag are not animated.
    pub fn gauge(mut self) -> Self {
        self.least = 0.01;
        self.held_jumps = true;
        self
    }
}

impl Element for Glide {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let jump = !access::motion() || (self.held_jumps && win::mouse_button_down());
        let value = match global_id {
            Some(id) => window.with_element_state(id, |was: Option<Slide>, window| {
                let now = Instant::now();
                let slide = follow(
                    was,
                    self.target,
                    self.from,
                    self.time,
                    now,
                    jump,
                    self.least,
                );
                if !slide.done(now) {
                    frames::next_frame(window);
                }
                (slide.at(now), slide)
            }),
            None => self.target,
        };
        let mut child = match self.build.take() {
            Some(build) => build(value),
            None => gpui::Empty.into_any_element(),
        };
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}

thread_local! {
    /// The gauges being drawn: their widget, and how many before.
    static SCOPE: Cell<Option<(&'static str, u64)>> = const { Cell::new(None) };
}

/// Names the gauges `build` draws, in the order it draws them, so that they
/// can glide from one frame to the next.
pub fn scope<T>(name: &'static str, build: impl FnOnce() -> T) -> T {
    let before = SCOPE.replace(Some((name, 0)));
    let built = build();
    SCOPE.set(before);
    built
}

/// The next gauge's name; `None` outside a scope (an example: nothing moves).
pub fn next_id() -> Option<ElementId> {
    let (name, n) = SCOPE.get()?;
    SCOPE.set(Some((name, n + 1)));
    Some(ElementId::NamedInteger(name.into(), n))
}

/// `a` to `b`, `t` of the way.
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    let at = |a: f32, b: f32| a + (b - a) * t.clamp(0.0, 1.0);
    Rgba {
        r: at(a.r, b.r),
        g: at(a.g, b.g),
        b: at(a.b, b.b),
        a: at(a.a, b.a),
    }
    .into()
}

/// The icon `first`, or `then` when `second`: one fades into the other.
pub fn swap(
    id: impl Into<ElementId>,
    second: bool,
    (first, then): (&'static str, &'static str),
    side: f32,
    color: Hsla,
) -> Glide {
    let target = f32::from(u8::from(second));
    glide(id, target, SOFT, move |v| {
        let layer = |name, opacity| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .opacity(opacity)
                .child(glyph(name, side, color))
        };
        div()
            .relative()
            .flex_none()
            .size(zpx(side))
            .child(layer(first, 1.0 - v))
            .child(layer(then, v))
    })
}

/// Where the options of a row are, told by their [`place`].
pub type Places = Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>;

/// In option `index` (which is `relative`): tells where it is.
pub fn place(places: &Places, index: usize) -> Canvas<()> {
    let places = places.clone();
    canvas(
        move |bounds, _, _| {
            let mut all = places.borrow_mut();
            if all.len() <= index {
                all.resize(index + 1, None);
            }
            all[index] = Some(bounds);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// How the highlight of the chosen option is drawn.
#[derive(Clone)]
pub struct Highlight {
    pub radius: f32,
    pub fill: Hsla,
    pub border: Option<(f32, Hsla)>,
    pub shadow: Option<BoxShadow>,
}

/// The highlight on its way: from where, and how far (0..1) it is to the chosen one.
#[derive(Clone, Copy)]
struct Moving {
    selected: usize,
    /// x, y, width, height, from the row's corner.
    from: [f32; 4],
    way: Slide,
}

fn between(from: [f32; 4], to: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

/// The highlight behind the chosen option, sliding from one to another. The
/// first child of the row, which is `relative`: it draws under the options.
pub fn chosen(
    id: impl Into<ElementId>,
    places: &Places,
    selected: Option<usize>,
    look: Highlight,
) -> Canvas<()> {
    let (id, places) = (id.into(), places.clone());
    canvas(
        |_, _, _| {},
        move |row: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            let Some(selected) = selected else { return };
            let Some(Some(at)) = places.borrow().get(selected).copied() else {
                return;
            };
            let to = [
                f32::from(at.origin.x - row.origin.x),
                f32::from(at.origin.y - row.origin.y),
                f32::from(at.size.width),
                f32::from(at.size.height),
            ];
            let now = Instant::now();
            let shown = window.with_global_id(id, |id, window| {
                window.with_element_state(id, |was: Option<Moving>, window| {
                    let still = Moving {
                        selected,
                        from: to,
                        way: Slide::still(1.0),
                    };
                    let moving = match was {
                        Some(was) if access::motion() && was.selected != selected => {
                            // From where it was seen, to the option now chosen.
                            let old = places.borrow().get(was.selected).copied().flatten();
                            let old = old.map_or(to, |b| {
                                [
                                    f32::from(b.origin.x - row.origin.x),
                                    f32::from(b.origin.y - row.origin.y),
                                    f32::from(b.size.width),
                                    f32::from(b.size.height),
                                ]
                            });
                            Moving {
                                selected,
                                from: between(was.from, old, was.way.at(now)),
                                way: Slide::new(0.0, 1.0, now, SOFT, RISE),
                            }
                        }
                        Some(was) if was.selected == selected && !was.way.done(now) => was,
                        _ => still,
                    };
                    if !moving.way.done(now) {
                        frames::next_frame(window);
                    }
                    (between(moving.from, to, moving.way.at(now)), moving)
                })
            });
            let [x, y, w, h] = shown;
            let bounds = Bounds::new(
                point(row.origin.x + px(x), row.origin.y + px(y)),
                size(px(w), px(h)),
            );
            let radius = px(look.radius);
            if let Some(shadow) = look.shadow {
                window.paint_drop_shadows(bounds, radius.into(), &[shadow]);
            }
            let mut quad = fill(bounds, look.fill).corner_radii(radius);
            if let Some((width, color)) = look.border {
                quad = quad.border_widths(px(width)).border_color(color);
            }
            window.paint_quad(quad);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIME: Duration = Duration::from_millis(100);

    #[test]
    fn it_appears_where_it_is_and_glides_to_a_new_target() {
        let now = Instant::now();
        let first = follow(None, 1.0, None, TIME, now, false, 0.0);
        assert_eq!((first.at(now), first.done(now)), (1.0, true));
        let next = follow(Some(first), 0.0, None, TIME, now, false, 0.0);
        assert_eq!(next.at(now), 1.0);
        assert!(!next.done(now));
        assert_eq!(next.at(now + TIME), 0.0);
    }

    #[test]
    fn it_can_start_from_elsewhere() {
        let now = Instant::now();
        let s = follow(None, 1.0, Some(0.0), TIME, now, false, 0.0);
        assert_eq!((s.at(now), s.target()), (0.0, 1.0));
    }

    #[test]
    fn it_jumps_when_told_or_when_the_change_is_too_small() {
        let now = Instant::now();
        let was = Slide::still(0.5);
        let jumped = follow(Some(was), 0.9, Some(0.0), TIME, now, true, 0.0);
        assert_eq!(jumped.at(now), 0.9);
        let small = follow(Some(was), 0.505, None, TIME, now, false, 0.01);
        assert_eq!((small.at(now), small.done(now)), (0.505, true));
    }

    #[test]
    fn gauges_are_named_in_order_within_a_scope() {
        assert!(next_id().is_none());
        let (a, b) = scope("cpu", || (next_id(), next_id()));
        assert!(a.is_some() && b.is_some() && a != b);
        assert_eq!(scope("cpu", next_id), a);
        assert!(next_id().is_none());
    }
}
