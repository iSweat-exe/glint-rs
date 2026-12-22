// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! One frame of the dock.

use super::*;

/// AppsCluster.tsx `APPS_GRIP`.
pub(super) const APPS_GRIP: f32 = 18.0;

impl Dock {
    /// Icons bounce (apps asking for attention).
    fn bouncing(&self) -> bool {
        self.animations
            && self
                .apps
                .iter()
                .any(|a| glint_apps::wants_attention(&a.app).is_some())
    }
}

impl Render for Dock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        glint_ui::icons_frame();
        self.drawn = Instant::now();
        // Everything is evaluated for the vblank this frame will be shown at,
        // as the glass does.
        let at = clock::next_vblank();
        self.step_arrivals(at);
        self.menus.retain(|m| !m.grow.closed(at));
        let dy = self.slide.at(at);
        self.step_scroll(at, window, cx);
        self.magnify(at, window, cx);
        let magnifying = self.magnifier.moving(at);
        let animating = magnifying
            || !self.slide.done(at)
            || self.menus.iter().any(|m| !m.grow.done(at))
            || !self.shifts.done(at)
            || self.wiggles(cx)
            || self.bouncing()
            || !self.landings.is_empty()
            || !self.arrivals.is_empty();
        // Away, nothing shows: nothing to draw at the screen's rate.
        if animating && !self.hidden {
            glint_ui::frames::next_frame(window);
        }
        self.seat_settings(window);
        self.update_region(window, Instant::now());
        self.publish_perch(window);
        let th = self.theme(cx);
        let pill = self.pill(window);

        // The glass gets every shape with its motion (a no-op if unchanged).
        let mut surfaces = vec![glass::Surface {
            shape: pill,
            grow: None,
            slides: true,
            // While the icons change size, the glass draws every frame: it
            // would be one behind them if it waited for each new size.
            live: magnifying || !self.arrivals.is_empty(),
            reach: self.magnify_zone(window).map(|(l, r, _)| (l, r)),
            shadow: PILL_SHADOW,
            shoulder: 0.0,
        }];
        surfaces.extend(self.menus.iter().map(Menu::surface));
        // No glass with a contrast theme or without transparency effects:
        // opaque panes, the theme's.
        if glint_ui::access::flat() {
            surfaces.clear();
        }
        glass::set_surfaces(surfaces, window.scale_factor());

        let state = self.menu_state();
        let menus: Vec<_> = self
            .menus
            .iter()
            .enumerate()
            .map(|(i, m)| m.render(i, at, &th, self.hovered, &state, cx))
            .collect();
        let scrolls = self.view.is_some();
        let mut slots: Vec<_> = self
            .layout
            .clone()
            .into_iter()
            .enumerate()
            .map(|(i, s)| self.slot(i, s, at, &th, window, cx))
            .collect();
        self.again = glint_widgets::next_redraw();
        let add = self.editing.then(|| {
            div()
                .id("add-widgets")
                .relative()
                .w(px(ADD_SLOT * self.m.k))
                .h(px(self.m.unit))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(
                    div()
                        .size(px(40.0 * self.m.k))
                        .rounded_full()
                        .bg(th.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glint_ui::glyph("plus", 18.0, th.fg)),
                )
                .on_click(cx.listener(|dock, _, window, cx| {
                    cx.stop_propagation();
                    dock.open(MenuKind::Gallery, window, cx);
                }))
        });

        slots.extend(add.map(IntoElement::into_any_element));
        if scrolls {
            slots = self.scrolling_row(slots, window, &th);
        }

        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|dock, e, window, cx| dock.key(e, window, cx)))
            .child(
                div()
                    .id("dock")
                    .role(Role::Toolbar)
                    .aria_label(if self.editing {
                        "Glint, editing"
                    } else {
                        "Glint"
                    })
                    .absolute()
                    .left(px(pill.x))
                    .top(px(pill.y + dy))
                    .w(px(pill.w))
                    .h(px(pill.h))
                    // The theme's tint (over the glass, or an opaque-looking
                    // pane), and its stroke.
                    .child(paint::continuous(self.m.radius, th.pill, Some(th.stroke)))
                    .text_color(th.fg)
                    .flex()
                    .items_center()
                    .when(self.m.full, |d| d.justify_center())
                    .gap(px(self.m.gap))
                    .px(px(self.m.pad))
                    .font_family(glint_ui::FONT)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|dock, e: &gpui::MouseDownEvent, window, cx| {
                            dock.menu_app = None;
                            dock.toggle_menu(
                                MenuKind::Context,
                                f32::from(e.position.x),
                                window,
                                cx,
                            );
                        }),
                    )
                    .on_click(cx.listener(|dock, _, _, cx| dock.close_menus(cx)))
                    // Widgets and apps dragged from the gallery.
                    .drag_over::<Dragged>(|s, _, _, _| s.opacity(0.85))
                    .on_drop(cx.listener(|dock, what: &Dragged, window, cx| {
                        let x = f32::from(window.mouse_position().x);
                        dock.take_dragged(what, x, window, cx);
                    }))
                    .when(scrolls, |d| d.child(scroll::wheel_events(cx.entity())))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|dock, e: &gpui::MouseDownEvent, _, cx| {
                            dock.press_bar(f32::from(e.position.x), cx)
                        }),
                    )
                    .children(slots),
            )
            .children(menus)
            .children(glint_ui::bubble::view(&th, window))
            .child(pointer_events(cx.entity()))
            .children(self.drag.is_some().then(|| drag_events(cx.entity())))
            .children(self.pan.is_some().then(|| scroll::pan_events(cx.entity())))
    }
}

/// Magnifies as soon as the mouse moves, on the bar or on an icon risen
/// above it (window-level events).
fn pointer_events(dock: Entity<Dock>) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moved = dock.clone();
            window.on_mouse_event(move |_: &gpui::MouseMoveEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    moved.update(cx, |dock, cx| dock.follow_pointer(window, cx));
                }
            });
            window.on_mouse_event(move |_: &gpui::MouseExitEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    dock.update(cx, |dock, cx| dock.follow_pointer(window, cx));
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Follows the mouse during a drag, wherever it is (window-level events).
fn drag_events(dock: Entity<Dock>) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moved = dock.clone();
            window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    moved.update(cx, |dock, cx| dock.drag_to(f32::from(e.position.x), cx));
                }
            });
            window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture && e.button == MouseButton::Left {
                    dock.update(cx, |dock, cx| dock.drop_item(cx));
                }
            });
        },
    )
    .absolute()
    .size_0()
}
