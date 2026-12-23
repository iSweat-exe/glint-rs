// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Text as CSS draws it: the browser's line heights, and letter spacing,
//! which GPUI has not. Large text takes Inter's optical sizes (assets/fonts:
//! instances of Inter Variable, whose axis GPUI cannot set).

use std::sync::Arc;

use gpui::{
    App, Canvas, Div, Font, FontFeatures, FontStyle, FontWeight, Hsla, ParentElement, ShapedLine,
    SharedString, Styled, TextRun, Window, canvas, div, point, px,
};

use crate::text::FONT;

/// Inter's ascent and descent (em).
const ASCENT: f32 = 0.96875;
const DESCENT: f32 = 0.2412;

/// CSS `line-height: normal` at this size.
pub fn line_height(size: f32) -> f32 {
    (ASCENT * size).round() + (DESCENT * size).round()
}

/// Where the baseline of such a line is, from its top.
pub fn baseline(size: f32) -> f32 {
    (ASCENT * size).round()
}

/// Sets every digit under `e` to one width: a clock or a countdown that
/// changes does not move what is beside it.
pub fn steady_digits<E: Styled>(mut e: E) -> E {
    e.text_style().font_features = Some(tabular());
    e
}

/// Digits of one width (`--font-tabular`).
pub fn tabular() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// One line of text, in a line as high as the browser's.
pub fn line(s: impl Into<SharedString>, size: f32, weight: f32, color: Hsla) -> Div {
    // GPUI centres the line's exact height: off the browser's whole baseline.
    let off =
        baseline(size) - ASCENT * size - (line_height(size) - (ASCENT + DESCENT) * size) / 2.0;
    div()
        .relative()
        .top(px(off))
        .text_size(px(size))
        .text_color(color)
        .font_family(family(size, weight))
        .font_weight(FontWeight(weight))
        .line_height(px(line_height(size)))
        .whitespace_nowrap()
        .child(s.into())
}

/// Inter at this size: the nearest optical size that is bundled (SemiBold
/// and Bold only, which large text is set in).
fn family(size: f32, weight: f32) -> &'static str {
    match size {
        _ if weight < 600.0 => FONT,
        s if s >= 30.0 => "Inter 32",
        s if s >= 24.0 => "Inter 26",
        s if s >= 20.0 => "Inter 22",
        s if s >= 16.5 => "Inter 17",
        s if s >= 14.5 => "Inter 15",
        _ => FONT,
    }
}

fn font(size: f32, weight: f32) -> Font {
    Font {
        family: family(size, weight).into(),
        features: tabular(),
        fallbacks: None,
        weight: FontWeight(weight),
        style: FontStyle::Normal,
    }
}

/// How a tracked text is set.
#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub size: f32,
    pub weight: f32,
    /// `letter-spacing`, em.
    pub spacing: f32,
    /// `line-height` (a factor of the size); `None` is `normal`.
    pub leading: Option<f32>,
}

impl Type {
    pub const fn new(size: f32, weight: f32, spacing: f32) -> Self {
        Self {
            size,
            weight,
            spacing,
            leading: None,
        }
    }

    pub const fn leading(mut self, leading: f32) -> Self {
        self.leading = Some(leading);
        self
    }

    fn height(&self) -> f32 {
        self.leading
            .map_or(line_height(self.size), |l| l * self.size)
    }

    /// Where the baseline is, from the top of the line.
    pub fn baseline(&self) -> f32 {
        baseline(self.size) + (self.height() - line_height(self.size)) / 2.0
    }

    fn shape(&self, s: &str, color: Hsla, window: &Window) -> ShapedLine {
        let run = TextRun {
            len: s.len(),
            font: font(self.size, self.weight),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(s.to_string().into(), px(self.size), &[run], None)
    }

    fn width(&self, s: &str, window: &Window) -> f32 {
        let shaped = self.shape(s, gpui::black(), window);
        let glyphs: usize = shaped.runs.iter().map(|r| r.glyphs.len()).sum();
        f32::from(shaped.width) + glyphs as f32 * self.spacing * self.size
    }
}

/// A line of text with letter spacing.
pub fn tracked(s: &str, ty: Type, color: Hsla, window: &Window) -> Canvas<()> {
    let shaped = ty.shape(s, color, window);
    let width = ty.width(s, window);
    let base = ty.baseline();
    let spacing = ty.spacing * ty.size;
    canvas(
        |_, _, _| {},
        move |b, _, window: &mut Window, _: &mut App| {
            let y = b.origin.y + px(base);
            let mut n = 0.0;
            for run in &shaped.runs {
                for g in &run.glyphs {
                    let at = point(b.origin.x + g.position.x + px(n * spacing), y);
                    let size = px(ty.size);
                    let painted = if g.is_emoji {
                        window.paint_emoji(at, run.font_id, g.id, size)
                    } else {
                        window.paint_glyph(at, run.font_id, g.id, size, color)
                    };
                    if let Err(e) = painted {
                        log::debug!("text: {e:#}");
                    }
                    n += 1.0;
                }
            }
        },
    )
    .flex_none()
    .w(px(width))
    .h(px(ty.height()))
}

/// Text over `lines` lines at most, `width` wide; "…" when it goes on.
pub fn tracked_lines(
    s: &str,
    ty: Type,
    width: f32,
    lines: usize,
    color: Hsla,
    window: &Window,
) -> Div {
    let mut out: Vec<String> = vec![String::new()];
    let mut words = s.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let n = out.len();
        let last = &mut out[n - 1];
        let longer = if last.is_empty() {
            word.to_string()
        } else {
            format!("{last} {word}")
        };
        // DirectWrite sets text a hair tighter than the browser.
        if ty.width(&longer, window) <= width - 1.0 || last.is_empty() && n < lines {
            *last = longer;
        } else if n < lines {
            out.push(word.to_string());
        } else {
            // As many characters as fit, with the ellipsis.
            let mut cut = longer;
            if words.peek().is_some() || ty.width(&cut, window) > width {
                while !cut.is_empty() && ty.width(&format!("{cut}…"), window) > width {
                    cut.pop();
                }
                cut = format!("{}…", cut.trim_end());
            }
            *last = cut;
            break;
        }
    }
    div()
        .flex()
        .flex_col()
        .children(out.iter().map(|l| tracked(l, ty, color, window)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_as_high_as_the_browser_s() {
        for (size, height) in [(11.0, 14.0), (12.0, 15.0), (13.0, 16.0), (22.0, 26.0)] {
            assert_eq!(line_height(size), height);
        }
    }
}
