// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The Today widget (widgets/today, large): the weekday and the date, a
//! hairline, the time and the weather; refreshed on the minute. Its colours
//! come from the bar (the text colour is inherited).

use std::time::Duration;

use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, Role, SharedString, Styled, Task,
    Window, div, prelude::*, relative, rgb,
};

use glint_i18n::t;
use glint_online::weather;
use glint_platform::time::{local_now, until_next_minute};
use glint_ui::{self as ui, zoom, zpx};

pub struct Clock {
    /// The bar's scale.
    pub k: f32,
    _tick: Task<()>,
}

impl Clock {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let tick = cx.spawn(async move |this, cx| {
            loop {
                let wait = until_next_minute() + Duration::from_millis(20);
                cx.background_executor().timer(wait).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        Self {
            k: 1.0,
            _tick: tick,
        }
    }
}

impl Render for Clock {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        zoom(self.k, today)
    }
}

fn today() -> impl IntoElement + use<> {
    {
        let (_, mo, d, wd, h, mi) = local_now();
        let c = &t().common;
        let weekday = c.weekdays_long[wd as usize].to_uppercase();
        let month: String = c.months[mo as usize - 1].chars().take(3).collect();
        let f = weather::forecast();
        let time = format!("{h:02}:{mi:02}");
        div()
            .id("today")
            .role(Role::Label)
            .aria_label(SharedString::from(format!("{weekday} {d} {month} {time}")))
            .size_full()
            .px(zpx(16.0))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(zpx(10.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xff4245))
                            .child(weekday),
                    )
                    .child(
                        div()
                            .text_size(zpx(19.0))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.1))
                            .child(format!("{month} {d}")),
                    ),
            )
            .child(
                div()
                    .mx(zpx(14.0))
                    .w(zpx(1.0))
                    .h(relative(0.66))
                    .bg(gpui::hsla(0.0, 0.0, 0.5, 0.35)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(
                        div()
                            .text_size(zpx(17.0))
                            .font_weight(FontWeight::BOLD)
                            .child(time),
                    )
                    .when_some(f, |d, f| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(zpx(4.0))
                                .text_size(zpx(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .opacity(0.65)
                                .child(ui::picture(f.sky.icon(), 14.0))
                                .child(format!("{:.0}°", f.temp)),
                        )
                    }),
            )
    }
}
