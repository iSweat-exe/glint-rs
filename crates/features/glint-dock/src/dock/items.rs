// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar's items: what they show, their clicks, the edit mode's badges.

use super::arrival::Arrival;
use super::*;
use glint_ui::{motion, zoomed};
use glint_widgets::metrics::ITEM_R;

pub(super) type Anchors = std::rc::Rc<std::cell::RefCell<std::collections::HashMap<Item, f32>>>;

/// Records the centre x of its parent (absolute, full size) at layout time.
fn anchor_probe(item: Item, anchors: Anchors) -> impl IntoElement {
    gpui::canvas(
        move |b: Bounds<gpui::Pixels>, _, _| {
            anchors
                .borrow_mut()
                .insert(item, f32::from(b.origin.x + b.size.width / 2.0));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// What a badge of the edit mode shows.
#[derive(Clone, Copy)]
enum Mark {
    /// The remove badge: a white bar of 9x2 (Dock.module.css `.remove`).
    Minus,
    /// Keep in dock: "+" (10 px).
    Plus,
    /// The widget's settings.
    Gear,
}

/// A round 20 px badge on an item's corner in the edit mode (remove at the
/// top right, the gear at the top left), with its white ring.
fn badge(
    id: impl Into<gpui::ElementId>,
    mark: Mark,
    color: gpui::Hsla,
    (top, left, right): (f32, Option<f32>, Option<f32>),
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .top(px(top))
        .when_some(left, |d, l| d.left(px(l)))
        .when_some(right, |d, r| d.right(px(r)))
        .size(px(20.0))
        .rounded_full()
        .bg(color)
        .border(px(1.5))
        .border_color(gpui::hsla(0.0, 0.0, 1.0, 0.9))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .map(|d| match mark {
            Mark::Minus => d.child(
                div()
                    .w(px(9.0))
                    .h(px(2.0))
                    .rounded(px(1.0))
                    .bg(gpui::white()),
            ),
            Mark::Plus => d.child(glint_ui::glyph("plus-small", 10.0, gpui::white())),
            Mark::Gear => d.child(glint_ui::glyph("gear", 12.0, gpui::white())),
        })
        // A press on a badge is not a drag of its item.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            f(window, cx)
        })
}

/// The gear's place: top -6, left -6.
const GEAR_AT: (f32, Option<f32>, Option<f32>) = (-6.0, Some(-6.0), None);
/// The remove badge's place: top -6, right -6.
const REMOVE_AT: (f32, Option<f32>, Option<f32>) = (-6.0, None, Some(-6.0));
impl Dock {
    /// One clickable item of the bar: its anchor, its click, its badges.
    pub(super) fn item(
        &self,
        id: impl Into<gpui::ElementId>,
        item: Item,
        width: f32,
        content: gpui::AnyElement,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .relative()
            .w(px(width))
            .h(px(self.m.unit))
            .flex_none()
            .child(anchor_probe(item, self.anchors.clone()))
            .child(content)
            .on_hover(
                cx.listener(move |dock, on: &bool, _, cx| {
                    dock.set_hover(Hover::Item(item), *on, cx)
                }),
            )
            // Where the keyboard is.
            .when(self.at_key == Some(item), |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(-2.0))
                        .bottom(px(-2.0))
                        .left(px(-1.0))
                        .right(px(-1.0))
                        .rounded(px(16.0 * self.m.k))
                        .border_2()
                        .border_color(th.accent),
                )
            })
            .on_click(cx.listener(move |dock, _, window, cx| {
                cx.stop_propagation();
                dock.press_item(item, window, cx);
            }))
    }

    /// The remove badge of a slot.
    pub(super) fn remove_badge(
        &self,
        index: usize,
        at: (f32, Option<f32>, Option<f32>),
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let this = cx.entity().downgrade();
        badge(("remove", index), Mark::Minus, th.red, at, move |_, cx| {
            this.update(cx, |dock, cx| {
                dock.shifts.clear();
                dock.change(cx, |d| d.remove_slot(index));
            })
            .ok();
        })
    }

    /// An item as the edit mode moves it: wiggling, shifted, or dragged (then
    /// above the others). A press on it can start a drag.
    fn movable(
        &self,
        list: List,
        index: usize,
        id: &str,
        at: Instant,
        el: gpui::AnyElement,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let dragged = self.is_dragged(list, index);
        let mut x = self.shift(list, index, at);
        let mut y = 0.0;
        // The apps wiggle one by one, not with their block.
        if self.wiggles(cx) && !dragged && id != Slot::Apps.id() {
            let (wx, wy) = wiggle::wiggle(id, at.saturating_duration_since(self.edit_start));
            x += wx;
            y += wy;
        }
        let opacity = if dragged {
            1.0
        } else {
            self.edge_opacity(list, index)
        };
        let el = div()
            .relative()
            .flex_none()
            .left(px(x))
            .top(px(y))
            .when(opacity < 1.0, |d| d.opacity(opacity))
            .when(self.editing && id != Slot::Apps.id(), |d| {
                d.map(|d| {
                    if dragged {
                        d.cursor_grabbing()
                    } else {
                        d.cursor_grab()
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |dock, e: &gpui::MouseDownEvent, _, cx| {
                        dock.press(list, index, f32::from(e.position.x), cx)
                    }),
                )
            })
            .child(el);
        if dragged {
            gpui::deferred(el).into_any_element()
        } else {
            el.into_any_element()
        }
    }

    /// The items wiggle: in the edit mode, unless the settings or Windows say no.
    pub(super) fn wiggles(&self, cx: &App) -> bool {
        self.editing && self.animations && self.settings.read(cx).v.wiggle
    }

    /// A slot where it is at `at`.
    pub(super) fn slot(
        &self,
        index: usize,
        slot: Slot,
        at: Instant,
        th: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // Out of view: its room only.
        if !self.slot_seen(index) && !self.is_dragged(List::Slots, index) {
            return div()
                .flex_none()
                .w(px(self.slot_width(slot)))
                .h(px(self.m.unit))
                .into_any_element();
        }
        let el = self.slot_content(index, slot, at, th, window, cx);
        self.movable(List::Slots, index, slot.id(), at, el, cx)
    }

    /// An app's slot, or a folder's: its icon, its badges.
    fn app_slot(
        &self,
        i: usize,
        a: &BarApp,
        at: Instant,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // The slot widens, the icon rises out of the bar (and takes clicks there).
        let scale = self.magnifier.scale(i);
        // A new app: its room opens, its icon grows and fades in.
        let arrive = self.arrival(&a.app.path, at);
        let (width, lift) = (self.m.app_slot * scale * arrive.room, lift(scale, &self.m));
        let attention = glint_apps::wants_attention(&a.app);
        let launch = self.launching.get(&a.app.path);
        let rise = attention
            .filter(|_| self.animations)
            .map_or(0.0, |since| bar::bounce(since, at))
            .max(launch.map_or(0.0, |l| l.rise(at)))
            * if self.top { -1.0 } else { 1.0 };
        // Pushed into the bar by a window landing in it, up by one leaving.
        let rise = rise - self.swallow(a, at) * if self.top { -1.0 } else { 1.0 };
        let icon = glint_ui::zoom(self.m.k, || {
            bar::app(
                a,
                (scale, arrive.grow),
                self.m.app_slot * arrive.room,
                self.top,
                attention.is_some(),
                th,
            )
        });
        let icon = if arrive == Arrival::HERE {
            icon
        } else {
            div()
                .size_full()
                .opacity(arrive.fade)
                .child(icon)
                .into_any_element()
        };
        let el = self
            .item(("app", i), Item::App(i), width, icon, th, cx)
            .absolute()
            .left_0()
            .top(px(if self.top { -rise } else { -lift - rise }))
            .h(px(self.m.unit + lift))
            // Dimmed under the press, as on macOS.
            .when(!self.editing && self.animations, |d| {
                d.active(|s| s.opacity(0.65))
            })
            .when(self.is_target(i), |d| {
                d.bg(th.accent.opacity(0.35)).rounded(px(14.0))
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |dock, e: &gpui::MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    dock.menu_app = Some(i);
                    dock.toggle_menu(MenuKind::Context, f32::from(e.position.x), window, cx);
                }),
            );
        let this = cx.entity().downgrade();
        let pinned = a.app.pinned;
        let dragged = self.is_dragged(List::Apps, i);
        // Kept ones can go; running ones not kept can stay (RunningApps.tsx).
        let el = if self.editing && !dragged {
            let (mark, color) = if pinned {
                (Mark::Minus, th.red)
            } else {
                (Mark::Plus, th.accent)
            };
            el.child(badge(("keep", i), mark, color, REMOVE_AT, move |_, cx| {
                this.update(cx, |dock, cx| dock.keep(i, !pinned, cx)).ok();
            }))
        } else {
            el
        };
        let slot = div()
            .relative()
            .w(px(width))
            .h(px(self.m.unit))
            .child(el)
            .into_any_element();
        self.movable(List::Apps, i, &a.app.path, at, slot, cx)
    }

    fn slot_content(
        &self,
        index: usize,
        slot: Slot,
        at: Instant,
        th: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // The badges of an item go while it is dragged.
        let editing = self.editing && !self.is_dragged(List::Slots, index);
        match slot {
            // The small variant of the remove badge: top -2, right -12.
            Slot::Separator => div()
                .relative()
                .h(px(self.m.unit))
                .child(glint_ui::zoom(self.m.k, || bar::separator(th)))
                .when(editing, |d| {
                    d.child(self.remove_badge(index, (-2.0, None, Some(-12.0)), th, cx))
                })
                .into_any_element(),
            Slot::Widget(w) => {
                let ctx = self.ctx(cx);
                let live = !self.editing;
                // Pressed, it is drawn a little smaller, in the middle of its room.
                let pressed = self.sink.map_or(1.0, |s| s.scale(w.key, at));
                // Under the pointer its tile lights up softly.
                let hovered =
                    live && self.animations && self.hovered == Some(Hover::Item(Item::Widget(w)));
                let light = th.hover;
                let face = glint_ui::zoom(self.m.k * pressed, || {
                    let radius = zoomed(ITEM_R);
                    div()
                        .relative()
                        .child(widget(w, (live, false), th, &ctx, window, cx))
                        .child(motion::glide(
                            ("widget-light", index),
                            f32::from(u8::from(hovered)),
                            motion::SOFT,
                            move |v| {
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .child(paint::continuous(radius, light.opacity(v), None))
                            },
                        ))
                });
                let face = div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(face)
                    .into_any_element();
                let gear = editing && !w.widget.fields.is_empty();
                let this = cx.entity().downgrade();
                self.item(
                    ("slot", index),
                    Item::Widget(w),
                    w.width() * self.m.k,
                    face,
                    th,
                    cx,
                )
                .when(live, |d| {
                    d.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |dock, _, _, cx| dock.press_widget(w, cx)),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|dock, _, _, cx| dock.release_widget(cx)),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|dock, _, _, cx| dock.release_widget(cx)),
                    )
                })
                .when(editing, |d| {
                    d.child(self.remove_badge(index, REMOVE_AT, th, cx))
                })
                .when(gear, |d| {
                    let grey = gpui::hsla(0.67, 0.03, 0.49, 0.9);
                    d.child(badge(
                        ("gear", index),
                        Mark::Gear,
                        grey,
                        GEAR_AT,
                        move |window, cx| {
                            this.update(cx, |dock, cx| dock.open_settings_of(w.key, window, cx))
                                .ok();
                        },
                    ))
                })
                .into_any_element()
            }
            Slot::Apps => {
                let apps: Vec<gpui::AnyElement> = self
                    .apps
                    .iter()
                    .enumerate()
                    .map(|(i, a)| self.app_slot(i, a, at, th, cx))
                    .collect();
                let mut cluster = div()
                    .id(("slot", index))
                    .relative()
                    .h(px(self.m.unit))
                    .flex()
                    .items_center();
                if self.editing {
                    // The tray (inset -3px 1px, radius 21), the grip (18 px of
                    // dots), the cluster's remove badge (top -6, left -4).
                    let dots = th.dim;
                    cluster = cluster
                        .child(
                            div()
                                .absolute()
                                .top(px(-3.0))
                                .bottom(px(-3.0))
                                .left(px(1.0))
                                .right(px(1.0))
                                .child(paint::continuous(21.0, th.tile, Some(th.fg.opacity(0.10)))),
                        )
                        .child(
                            div()
                                // The whole block moves by its grip.
                                .cursor_grab()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |dock, e: &gpui::MouseDownEvent, _, cx| {
                                        dock.press(List::Slots, index, f32::from(e.position.x), cx)
                                    }),
                                )
                                .w(px(APPS_GRIP * self.m.k))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(div().flex().gap(px(2.0)).children((0..2).map(move |_| {
                                    div().flex().flex_col().gap(px(2.6)).children(
                                        (0..3).map(move |_| {
                                            div().size(px(2.2)).rounded_full().bg(dots)
                                        }),
                                    )
                                }))),
                        );
                }
                cluster.children(apps).into_any_element()
            }
        }
    }
}
