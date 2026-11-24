//! Clock widget: time and date in the user's own format (Windows locale),
//! refreshed on the minute.

use std::time::Duration;

use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, Role, SharedString, Styled, Task,
    Window, div, prelude::*, px, rgb,
};
use windows::Win32::Globalization::{GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::{PCWSTR, w};

pub struct Clock {
    time: SharedString,
    date: SharedString,
    _tick: Task<()>,
}

impl Clock {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (time, date, wait) = now();
        let tick = cx.spawn(async move |this, cx| {
            let mut wait = wait;
            loop {
                cx.background_executor().timer(wait).await;
                let (time, date, next) = now();
                wait = next;
                let alive = this.update(cx, |clock, cx| {
                    if clock.time != time || clock.date != date {
                        (clock.time, clock.date) = (time, date);
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        Self {
            time,
            date,
            _tick: tick,
        }
    }
}

impl Render for Clock {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("clock")
            .role(Role::Label)
            .aria_label(SharedString::from(format!("{} {}", self.time, self.date)))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(1.0))
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xffffff))
                    .child(self.time.clone()),
            )
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(gpui::hsla(0.0, 0.0, 1.0, 0.72))
                    .child(self.date.clone()),
            )
    }
}

/// Time and date formatted now, and how long until the next minute.
fn now() -> (SharedString, SharedString, Duration) {
    let st = unsafe { GetLocalTime() };
    let time = format_with(|buf| unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            TIME_NOSECONDS,
            Some(&st),
            PCWSTR::null(),
            Some(buf),
        )
    });
    let date = format_with(|buf| unsafe {
        GetDateFormatEx(
            PCWSTR::null(),
            Default::default(),
            Some(&st),
            w!("ddd d MMM"),
            Some(buf),
            PCWSTR::null(),
        )
    });
    let into_minute = Duration::from_millis(st.wSecond as u64 * 1000 + st.wMilliseconds as u64);
    let wait = Duration::from_secs(60).saturating_sub(into_minute) + Duration::from_millis(20);
    (time.into(), date.into(), wait)
}

fn format_with(f: impl FnOnce(&mut [u16]) -> i32) -> String {
    let mut buf = [0u16; 64];
    let n = f(&mut buf);
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)])
}
