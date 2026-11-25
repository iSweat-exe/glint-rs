// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar's items: what they show, their clicks, the edit mode's badges.

use super::*;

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
    /// Widget settings: the gear (12 px).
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

/// The remove badge's place: top -6, right -6.
const REMOVE_AT: (f32, Option<f32>, Option<f32>) = (-6.0, None, Some(-6.0));
/// The gear's: top -6, left -6.
const GEAR_AT: (f32, Option<f32>, Option<f32>) = (-6.0, Some(-6.0), None);
/// `--c-badge-neutral` (dark).
const NEUTRAL: gpui::Hsla = gpui::Hsla {
    h: 240.0 / 360.0,
    s: 0.03,
    l: 0.49,
    a: 0.9,
};

impl Dock {
    /// One clickable item of the bar: its anchor, its click, its badges.
    pub(super) fn item(
        &self,
        id: impl Into<gpui::ElementId>,
        item: Item,
        width: f32,
        content: gpui::AnyElement,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .relative()
            .w(px(width))
            .h(px(metrics::UNIT))
            .flex_none()
            .child(anchor_probe(item, self.anchors.clone()))
            .child(content)
            .on_hover(
                cx.listener(move |dock, on: &bool, _, cx| {
                    dock.set_hover(Hover::Item(item), *on, cx)
                }),
            )
    }

    /// The remove badge of a slot (the layout is in memory: nothing is saved).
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
                if index < dock.layout.len() {
                    let slot = dock.layout.remove(index);
                    dock.shifts.clear();
                    log::info!("dock: {slot:?} removed (layout not saved yet)");
                    cx.notify();
                }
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
        let el = div()
            .relative()
            .flex_none()
            .left(px(x))
            .top(px(y))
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
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let el = self.slot_content(index, slot, at, th, cx);
        self.movable(List::Slots, index, slot.id(), at, el, cx)
    }

    fn slot_content(
        &self,
        index: usize,
        slot: Slot,
        at: Instant,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // The badges of an item go while it is dragged.
        let editing = self.editing && !self.is_dragged(List::Slots, index);
        match slot {
            // The small variant of the remove badge: top -2, right -12.
            Slot::Separator => div()
                .relative()
                .h(px(metrics::UNIT))
                .child(bar::separator(th))
                .when(editing, |d| {
                    d.child(self.remove_badge(index, (-2.0, None, Some(-12.0)), th, cx))
                })
                .into_any_element(),
            Slot::Wallpaper => self
                .item(
                    ("slot", index),
                    Item::Wallpaper,
                    metrics::UNIT,
                    bar::wallpaper(),
                    cx,
                )
                .when(editing, |d| {
                    d.child(self.remove_badge(index, REMOVE_AT, th, cx))
                })
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    if !dock.editing {
                        dock.open(MenuKind::Panel(PanelKind::Wallpaper), window, cx);
                    }
                }))
                .into_any_element(),
            Slot::Tray => self
                .item(
                    ("slot", index),
                    Item::Tray,
                    bar::tray_width(),
                    bar::chevron(th),
                    cx,
                )
                .when(editing, |d| {
                    d.child(self.remove_badge(index, REMOVE_AT, th, cx))
                })
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    if !dock.editing {
                        dock.open(MenuKind::Tray, window, cx);
                    }
                }))
                .into_any_element(),
            Slot::Widget(w) => {
                let mut el = self
                    .item(
                        ("slot", index),
                        Item::Widget(w),
                        w.width(),
                        widget(w, th, &self.clock),
                        cx,
                    )
                    .on_click(cx.listener(move |dock, _, window, cx| {
                        cx.stop_propagation();
                        if !dock.editing {
                            dock.open(MenuKind::Panel(w.panel()), window, cx);
                        }
                    }));
                if editing {
                    el = el.child(self.remove_badge(index, REMOVE_AT, th, cx));
                    if w.has_settings() {
                        el = el.child(badge(
                            ("settings", index),
                            Mark::Gear,
                            NEUTRAL,
                            GEAR_AT,
                            move |_, _| log::info!("dock: widget settings are not available yet"),
                        ));
                    }
                }
                el.into_any_element()
            }
            Slot::Apps => {
                let apps: Vec<gpui::AnyElement> = self
                    .apps
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let app = a.clone();
                        // The slot widens, the icon rises above the bar (and
                        // takes clicks there).
                        let scale = self.magnifier.scale(i);
                        let (width, lift) = (metrics::APP_SLOT * scale, lift(scale));
                        let el = self
                            .item(("app", i), Item::App(i), width, bar::app(a, scale, th), cx)
                            .absolute()
                            .left_0()
                            .top(px(-lift))
                            .h(px(metrics::UNIT + lift))
                            .on_click(cx.listener(move |dock, _, _, cx| {
                                cx.stop_propagation();
                                if !dock.editing {
                                    glint_apps::activate(&app);
                                    dock.close_menus(cx);
                                }
                            }));
                        let this = cx.entity().downgrade();
                        // Running apps not pinned get "keep in dock" (RunningApps.tsx).
                        let el = if self.editing && !a.pinned {
                            el.child(badge(
                                ("keep", i),
                                Mark::Plus,
                                th.accent,
                                REMOVE_AT,
                                move |_, cx| {
                                    this.update(cx, |dock, cx| {
                                        if let Some(a) = dock.apps.get_mut(i) {
                                            a.pinned = true;
                                            log::info!(
                                                "dock: {} kept in the dock (not saved yet)",
                                                a.name
                                            );
                                            // Pinned ones first, as the bar shows them.
                                            dock.apps.sort_by_key(|a| !a.pinned);
                                            dock.shifts.clear();
                                            cx.notify();
                                        }
                                    })
                                    .ok();
                                },
                            ))
                        } else {
                            el
                        };
                        let slot = div()
                            .relative()
                            .w(px(width))
                            .h(px(metrics::UNIT))
                            .child(el)
                            .into_any_element();
                        self.movable(List::Apps, i, &a.path, at, slot, cx)
                    })
                    .collect();
                let mut cluster = div()
                    .id(("slot", index))
                    .relative()
                    .h(px(metrics::UNIT))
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
                                .w(px(APPS_GRIP))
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
                        )
                        .when(editing, |d| {
                            d.child(self.remove_badge(index, (-6.0, Some(-4.0), None), th, cx))
                        });
                }
                cluster.children(apps).into_any_element()
            }
        }
    }
}
