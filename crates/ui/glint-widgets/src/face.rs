// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What a widget draws with: its place, its settings, the theme, the time.

use std::cell::Cell;
use std::time::{Duration, Instant};

use glint_host::Ctx;
use glint_platform::time::{local_now, until_next_minute, until_next_second};
use glint_settings::Value;
use glint_ui::{self as ui, Theme, Type};
use gpui::{App, Canvas, Div, FontWeight, Hsla, Styled, Window, relative};

use crate::model::{self, Instance, Size, T};

thread_local! {
    /// A button of a widget took the last press.
    static CLAIMED: Cell<bool> = const { Cell::new(false) };
    /// When a widget drawn since the last `next_redraw` is to be drawn again.
    static AGAIN: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// A widget's own button took the press: its click is not the widget's.
pub(crate) fn claim_press() {
    CLAIMED.set(true);
}

/// Whether a widget's own button took the press the widget now hears of
/// (GPUI tells a child before its parent).
pub fn take_claimed_press() -> bool {
    CLAIMED.take()
}

/// The widget being drawn shows something else in this long.
pub fn again(after: Duration) {
    let at = Instant::now() + after;
    AGAIN.set(Some(AGAIN.get().map_or(at, |a| a.min(at))));
}

/// When the widgets just drawn are to be drawn again.
pub fn next_redraw() -> Option<Instant> {
    AGAIN.take()
}

/// A local date and time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub year: i64,
    /// 1..=12.
    pub month: u32,
    pub day: u32,
    /// 0 is Monday.
    pub weekday: usize,
    pub hour: u32,
    pub minute: u32,
}

impl Now {
    pub const fn new(
        year: i64,
        month: u32,
        day: u32,
        weekday: usize,
        hour: u32,
        minute: u32,
    ) -> Self {
        Self {
            year,
            month,
            day,
            weekday,
            hour,
            minute,
        }
    }

    pub fn local() -> Self {
        let (y, mo, d, wd, h, mi) = local_now();
        Self::new(
            y.into(),
            mo.into(),
            d.into(),
            wd.into(),
            h.into(),
            mi.into(),
        )
    }

    /// Minutes since midnight.
    pub fn minutes(&self) -> u32 {
        self.hour * 60 + self.minute
    }
}

pub struct Face<'a> {
    pub at: Instance,
    pub size: Size,
    /// Its own buttons work (in the dock, not in the edit mode).
    pub live: bool,
    /// As the gallery shows it: what it shows is an example.
    pub sample: bool,
    pub th: &'a Theme,
    pub ctx: &'a Ctx,
    pub window: &'a mut Window,
    pub cx: &'a mut App,
}

/// Changes the settings of a widget.
#[derive(Clone)]
pub struct Saver {
    ctx: Ctx,
    at: Instance,
}

impl Saver {
    /// Keeps something of the widget's own (no field of its settings shows it).
    pub fn keep(&self, key: &str, value: Value, cx: &mut App) {
        let (slot, key) = (self.at.key, key.to_string());
        self.ctx.settings.update(cx, |s, cx| {
            s.set(cx, |d| d.set_widget_value(slot, &key, value))
        });
    }

    pub fn put(&self, key: &str, value: Value, cx: &mut App) {
        let Some(field) = self.at.widget.fields.iter().find(|f| f.key == key) else {
            return;
        };
        let slot = self.at.key;
        self.ctx.settings.update(cx, |s, cx| {
            s.set(cx, |d| model::set_value(d, slot, field, value))
        });
    }
}

impl Face<'_> {
    /// A setting. An example has those of a new widget.
    fn value(&self, key: &str) -> Option<Value> {
        let field = self.at.widget.fields.iter().find(|f| f.key == key)?;
        let slot = if self.sample { "" } else { self.at.key };
        Some(model::value(
            &self.ctx.settings.read(self.cx).v,
            slot,
            field,
        ))
    }

    pub fn text(&self, key: &str) -> String {
        match self.value(key) {
            Some(Value::Text(t)) => t,
            _ => String::new(),
        }
    }

    /// A text setting the user changed.
    pub fn chosen(&self, key: &str) -> Option<String> {
        let settings = &self.ctx.settings.read(self.cx).v;
        match settings.widgets.get(self.at.key)?.values.get(key)? {
            Value::Text(t) => Some(t.clone()),
            _ => None,
        }
    }

    pub fn number(&self, key: &str) -> f64 {
        match self.value(key) {
            Some(Value::Number(n)) => n,
            _ => 0.0,
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        matches!(self.value(key), Some(Value::Bool(true)))
    }

    pub fn list(&self, key: &str) -> Vec<String> {
        match self.value(key) {
            Some(Value::List(l)) => l,
            _ => Vec::new(),
        }
    }

    /// What `Saver::keep` kept.
    pub fn kept_list(&self, key: &str) -> Vec<String> {
        if self.sample {
            return Vec::new();
        }
        let settings = &self.ctx.settings.read(self.cx).v;
        let kept = settings
            .widgets
            .get(self.at.key)
            .and_then(|w| w.values.get(key));
        match kept {
            Some(Value::List(l)) => l.clone(),
            _ => Vec::new(),
        }
    }

    /// Opens its settings.
    pub fn editor(&self) -> impl Fn(&mut Window, &mut App) + 'static {
        let (host, slot) = (self.ctx.host.clone(), self.at.key);
        move |window, cx| host.widget_settings(slot, window, cx)
    }

    pub fn saver(&self) -> Saver {
        Saver {
            ctx: self.ctx.clone(),
            at: self.at,
        }
    }

    pub fn small(&self) -> bool {
        self.size == Size::Small
    }

    pub fn xlarge(&self) -> bool {
        self.size == Size::XLarge
    }

    /// The time, drawn again on the minute; the example's, in the gallery.
    pub fn now(&self, example: Now) -> Now {
        if self.sample {
            return example;
        }
        again(until_next_minute() + Duration::from_millis(20));
        Now::local()
    }

    /// Drawn again on the second.
    pub fn each_second(&self) {
        if !self.sample {
            again(until_next_second() + Duration::from_millis(10));
        }
    }

    /// Drawn again at each of the screen's frames: something moves.
    pub fn moving(&mut self) {
        if !self.sample {
            glint_ui::frames::next_frame(self.window);
        }
    }

    /// A line of text: its size, weight and letter spacing (em), in a line as
    /// high as its size (`line-height: 1`).
    pub fn t(
        &self,
        s: impl AsRef<str>,
        size: f32,
        weight: f32,
        em: f32,
        color: Hsla,
    ) -> Canvas<()> {
        let ty = Type::new(ui::zoomed(size), weight, em).leading(1.0);
        ui::tracked(s.as_ref(), ty, color, self.window)
    }

    pub fn fg(&self, s: impl AsRef<str>, size: f32, weight: f32, em: f32) -> Canvas<()> {
        self.t(s, size, weight, em, self.th.fg)
    }

    pub fn dim(&self, s: impl AsRef<str>, size: f32, weight: f32) -> Canvas<()> {
        self.t(s, size, weight, 0.0, self.th.dim)
    }

    /// A line of text cut with "…" where its parent ends.
    pub fn cut(
        &self,
        s: impl Into<gpui::SharedString>,
        size: f32,
        weight: f32,
        color: Hsla,
    ) -> Div {
        cut(s, size, weight, color)
    }
}

/// A line of text cut with "…" where its parent ends.
pub fn cut(s: impl Into<gpui::SharedString>, size: f32, weight: f32, color: Hsla) -> Div {
    // A line a little higher than its size, so that nothing of a letter is cut.
    ui::text(s, size, color)
        .font_weight(FontWeight(weight))
        .line_height(relative(1.3))
        .my(ui::zpx(-0.15 * size))
        .min_h(ui::zpx(1.3 * size))
        .min_w_0()
        .truncate()
}

/// Several words of the language in use.
pub fn tr(en: &'static str, fr: &'static str) -> &'static str {
    T(en, fr).get()
}

/// "Oct 1", "1 oct.".
pub fn month_day(month: u32, day: u32) -> String {
    let m = short_month(month);
    match glint_i18n::current() {
        glint_i18n::Language::De => format!("{day}. {m}"),
        glint_i18n::Language::En => format!("{m} {day}"),
        _ => format!("{day} {m}"),
    }
}

/// "Oct", "oct.".
pub fn short_month(month: u32) -> &'static str {
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let i = (month.clamp(1, 12) - 1) as usize;
    tr(EN[i], FR[i])
}

/// "1,234.5", "1 234,5".
pub fn num(v: f64, decimals: usize) -> String {
    let comma = glint_i18n::is_continental();
    let fr = glint_i18n::is_french();
    let s = format!("{:.*}", decimals, v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::new();
    if v < 0.0 && s.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.push('-');
    }
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(if fr {
                '\u{202f}'
            } else if comma {
                '.'
            } else {
                ','
            });
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push(if comma { ',' } else { '.' });
        out.push_str(frac);
    }
    out
}

/// 940, 2.4K, 12.4K, 1.2M (Tiles.tsx `fmtCount`).
pub fn count(n: f64) -> String {
    let short = |v: f64, unit: &str| {
        let s = if v >= 100.0 {
            format!("{v:.0}")
        } else {
            let s = format!("{v:.1}");
            s.strip_suffix(".0").unwrap_or(&s).to_string()
        };
        format!("{s}{unit}")
    };
    if n >= 1e6 {
        short(n / 1e6, "M")
    } else if n >= 1e3 {
        short(n / 1e3, "K")
    } else {
        format!("{n:.0}")
    }
}

/// "24", "GB": as Explorer rounds sizes (format.ts `bytes`).
pub fn bytes(n: f64) -> (String, &'static str) {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let (mut v, mut i) = (n, 0);
    while v >= 1000.0 && i < units.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    let decimals = if v >= 10.0 || i == 0 { 0 } else { 1 };
    (num(v, decimals), units[i])
}

/// "150 KB/s".
pub fn speed(per_second: f64) -> String {
    let (v, u) = bytes(per_second.max(0.0));
    format!("{v} {u}/s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_short() {
        let got: Vec<String> = [940.0, 2400.0, 12_400.0, 1.2e6, 1000.0]
            .into_iter()
            .map(count)
            .collect();
        assert_eq!(got, ["940", "2.4K", "12.4K", "1.2M", "1K"]);
    }

    #[test]
    fn the_soonest_redraw_wins() {
        assert_eq!(next_redraw(), None);
        again(Duration::from_secs(60));
        again(Duration::from_secs(1));
        assert!(next_redraw().unwrap() < Instant::now() + Duration::from_secs(2));
        assert_eq!(next_redraw(), None, "taken");
    }
}
