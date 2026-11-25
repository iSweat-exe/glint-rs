// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A line of text to type in (and Windows' input methods). What it does not
//! use itself (Enter, Escape, the up and down arrows) goes to what is around.

use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Render, ShapedLine, SharedString, Styled, TextRun,
    UTF16Selection, Window, canvas, div, fill, point, prelude::FluentBuilder as _, px, size,
};
use unicode_segmentation::UnicodeSegmentation as _;

use crate::Theme;

/// The text changed.
pub struct Changed;

pub struct Field {
    focus: FocusHandle,
    text: String,
    placeholder: SharedString,
    /// Dots instead of the text (a key, a token).
    secret: bool,
    /// Bytes of `text`.
    selected: Range<usize>,
    /// The cursor is at the start of the selection.
    reversed: bool,
    /// What an input method is composing.
    marked: Option<Range<usize>>,
    selecting: bool,
    /// The last layout: where each byte of the text shown is.
    line: Option<ShapedLine>,
    bounds: Bounds<Pixels>,
    /// How far a long text is scrolled.
    scroll: Pixels,
    font_size: f32,
}

impl EventEmitter<Changed> for Field {}

impl Focusable for Field {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// The dot shown for each character of a secret.
const DOT: &str = "•";

impl Field {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            text: String::new(),
            placeholder: placeholder.into(),
            secret: false,
            selected: 0..0,
            reversed: false,
            marked: None,
            selecting: false,
            line: None,
            bounds: Bounds::default(),
            scroll: px(0.0),
            font_size: 13.0,
        }
    }

    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.text = one_line(text);
        self.selected = self.text.len()..self.text.len();
        self.marked = None;
        cx.emit(Changed);
        cx.notify();
    }

    pub fn set_placeholder(&mut self, text: impl Into<SharedString>) {
        self.placeholder = text.into();
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
    }

    fn cursor(&self) -> usize {
        if self.reversed {
            self.selected.start
        } else {
            self.selected.end
        }
    }

    fn move_to(&mut self, at: usize, select: bool, cx: &mut Context<Self>) {
        if !select {
            self.selected = at..at;
            self.reversed = false;
        } else {
            if self.reversed {
                self.selected.start = at;
            } else {
                self.selected.end = at;
            }
            if self.selected.end < self.selected.start {
                self.reversed = !self.reversed;
                self.selected = self.selected.end..self.selected.start;
            }
        }
        cx.notify();
    }

    fn replace(&mut self, range: Range<usize>, new: &str, cx: &mut Context<Self>) {
        let new = one_line(new);
        self.text.replace_range(range.clone(), &new);
        let end = range.start + new.len();
        self.selected = end..end;
        self.reversed = false;
        self.marked = None;
        cx.emit(Changed);
        cx.notify();
    }

    /// Deletes the selection, else up to `to`.
    fn delete_to(&mut self, to: usize, cx: &mut Context<Self>) {
        let range = if self.selected.is_empty() {
            let at = self.cursor();
            at.min(to)..at.max(to)
        } else {
            self.selected.clone()
        };
        if !range.is_empty() {
            self.replace(range, "", cx);
        }
    }

    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let m = e.keystroke.modifiers;
        let (text, at) = (&self.text, self.cursor());
        // AltGr is Control+Alt: it types.
        if m.alt || m.platform {
            return false;
        }
        match (e.keystroke.key.as_str(), m.control) {
            ("left", word) => {
                let to = match (word, self.selected.is_empty() || m.shift) {
                    (true, _) => word_before(text, at),
                    (_, true) => before(text, at),
                    _ => self.selected.start,
                };
                self.move_to(to, m.shift, cx);
            }
            ("right", word) => {
                let to = match (word, self.selected.is_empty() || m.shift) {
                    (true, _) => word_after(text, at),
                    (_, true) => after(text, at),
                    _ => self.selected.end,
                };
                self.move_to(to, m.shift, cx);
            }
            ("home", _) => self.move_to(0, m.shift, cx),
            ("end", _) => self.move_to(self.text.len(), m.shift, cx),
            ("backspace", word) => {
                let to = if word {
                    word_before(text, at)
                } else {
                    before(text, at)
                };
                self.delete_to(to, cx);
            }
            ("delete", word) => {
                let to = if word {
                    word_after(text, at)
                } else {
                    after(text, at)
                };
                self.delete_to(to, cx);
            }
            ("a", true) => {
                self.selected = 0..self.text.len();
                self.reversed = false;
                cx.notify();
            }
            ("c" | "x", true) => {
                // A secret is not copied out.
                if !self.selected.is_empty() && !self.secret {
                    let part = self.text[self.selected.clone()].to_string();
                    cx.write_to_clipboard(ClipboardItem::new_string(part));
                    if e.keystroke.key == "x" {
                        self.replace(self.selected.clone(), "", cx);
                    }
                }
            }
            ("v", true) => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.replace(self.selected.clone(), text.trim(), cx);
                }
            }
            _ => return false,
        }
        true
    }

    /// The text as it shows.
    fn shown(&self) -> SharedString {
        if self.text.is_empty() {
            self.placeholder.clone()
        } else if self.secret {
            DOT.repeat(self.text.chars().count()).into()
        } else {
            self.text.clone().into()
        }
    }

    /// A byte of the text -> of the text as it shows.
    fn to_shown(&self, at: usize) -> usize {
        if self.secret {
            self.text[..at].chars().count() * DOT.len()
        } else {
            at
        }
    }

    fn to_text(&self, shown: usize) -> usize {
        if !self.secret {
            return shown.min(self.text.len());
        }
        self.text
            .char_indices()
            .nth(shown / DOT.len())
            .map_or(self.text.len(), |(i, _)| i)
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let Some(line) = self.line.as_ref().filter(|_| !self.text.is_empty()) else {
            return 0;
        };
        self.to_text(line.closest_index_for_x(position.x - self.bounds.left() + self.scroll))
    }

    fn utf16(&self, at: usize) -> usize {
        self.text[..at].encode_utf16().count()
    }

    fn bytes(&self, utf16: usize) -> usize {
        let mut n = 0;
        for (i, c) in self.text.char_indices() {
            if n >= utf16 {
                return i;
            }
            n += c.len_utf16();
        }
        self.text.len()
    }

    fn range_bytes(&self, r: &Range<usize>) -> Range<usize> {
        let start = self.bytes(r.start);
        start..self.bytes(r.end).max(start)
    }
}

fn one_line(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn before(text: &str, at: usize) -> usize {
    text[..at]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |g| g.0)
}

fn after(text: &str, at: usize) -> usize {
    text[at..]
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| at + g.len())
}

fn word_before(text: &str, at: usize) -> usize {
    text[..at]
        .unicode_word_indices()
        .next_back()
        .map_or(0, |w| w.0)
}

fn word_after(text: &str, at: usize) -> usize {
    text[at..]
        .unicode_word_indices()
        .next()
        .map_or(text.len(), |(i, w)| at + i + w.len())
}

impl EntityInputHandler for Field {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = self.range_bytes(&range);
        actual.replace(self.utf16(r.start)..self.utf16(r.end));
        Some(self.text[r].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.utf16(self.selected.start)..self.utf16(self.selected.end),
            reversed: self.reversed,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let m = self.marked.as_ref()?;
        Some(self.utf16(m.start)..self.utf16(m.end))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|r| self.range_bytes(&r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        self.replace(range, text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|r| self.range_bytes(&r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        let start = range.start;
        self.replace(range, text, cx);
        let end = self.selected.end;
        self.marked = (end > start).then_some(start..end);
        if let Some(s) = selected {
            let base = self.utf16(start);
            let r = self.range_bytes(&(base + s.start..base + s.end));
            self.selected = r.start.min(end)..r.end.min(end);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let line = self.line.as_ref()?;
        let r = self.range_bytes(&range);
        let x = |at| bounds.left() - self.scroll + line.x_for_index(self.to_shown(at));
        Some(Bounds::from_corners(
            point(x(r.start), bounds.top()),
            point(x(r.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.utf16(self.index_at(at)))
    }
}

/// Colours a field is drawn with.
struct Look {
    fg: Hsla,
    dim: Hsla,
    accent: Hsla,
}

/// What is painted, and what the mouse does.
fn line(field: Entity<Field>, look: Look) -> impl IntoElement {
    canvas(
        {
            let field = field.clone();
            move |bounds, window, cx| {
                field.update(cx, |f, _| f.layout(bounds, &look, window));
                look
            }
        },
        move |bounds, look, window, cx| {
            let focus = field.read(cx).focus.clone();
            window.handle_input(&focus, ElementInputHandler::new(bounds, field.clone()), cx);
            let focused = focus.is_focused(window);
            let f = field.read(cx);
            let Some(shaped) = f.line.clone() else { return };
            let origin = point(bounds.left() - f.scroll, bounds.top());
            let x = |at: usize| origin.x + shaped.x_for_index(f.to_shown(at));
            let (empty, selected) = (f.text.is_empty(), f.selected.clone());
            let cursor = if empty { origin.x } else { x(f.cursor()) };
            let marks = (!selected.is_empty()).then(|| (x(selected.start), x(selected.end)));
            window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                if let Some((from, to)) = marks.filter(|_| focused) {
                    let b =
                        Bounds::from_corners(point(from, bounds.top()), point(to, bounds.bottom()));
                    window.paint_quad(fill(b, look.accent.opacity(0.35)));
                }
                let _ = shaped.paint(
                    origin,
                    bounds.size.height,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                if focused && marks.is_none() {
                    let inset = bounds.size.height * 0.1;
                    let b = Bounds::new(
                        point(cursor, bounds.top() + inset),
                        size(px(1.5), bounds.size.height - inset * 2.0),
                    );
                    window.paint_quad(fill(b, look.accent));
                }
            });
        },
    )
    .size_full()
}

impl Field {
    fn layout(&mut self, bounds: Bounds<Pixels>, look: &Look, window: &mut Window) {
        let text = self.shown();
        let run = TextRun {
            len: text.len(),
            font: window.text_style().font(),
            color: if self.text.is_empty() {
                look.dim
            } else {
                look.fg
            },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(text, px(self.font_size), &[run], None);
        // The cursor stays in sight.
        let cursor = if self.text.is_empty() {
            px(0.0)
        } else {
            shaped.x_for_index(self.to_shown(self.cursor()))
        };
        let width = bounds.size.width - px(2.0);
        let most = (shaped.width - width).max(px(0.0));
        self.scroll = self
            .scroll
            .min(cursor)
            .max(cursor - width)
            .clamp(px(0.0), most);
        self.line = Some(shaped);
        self.bounds = bounds;
    }

    /// The line itself, `th`'s colours; what is around it is the caller's.
    pub fn view(field: &Entity<Field>, th: &Theme, cx: &App) -> impl IntoElement + use<> {
        let f = field.read(cx);
        let (size, focus) = (f.font_size, f.focus.clone());
        let look = Look {
            fg: th.fg,
            dim: th.dim.opacity(0.8),
            accent: th.accent,
        };
        let on = |g: fn(&mut Field, &Point<Pixels>, bool, &mut Context<Field>)| {
            let field = field.clone();
            move |at: &Point<Pixels>, shift: bool, cx: &mut App| {
                field.update(cx, |f, cx| g(f, at, shift, cx));
            }
        };
        let down = on(|f, at, shift, cx| {
            f.selecting = true;
            let i = f.index_at(*at);
            f.move_to(i, shift, cx);
        });
        let moved = on(|f, at, _, cx| {
            if f.selecting {
                let i = f.index_at(*at);
                f.move_to(i, true, cx);
            }
        });
        let up = on(|f, _, _, _| f.selecting = false);
        let (up_out, double) = (up.clone(), field.clone());
        let typed = field.clone();
        let focus_on_click = focus.clone();
        div()
            .track_focus(&focus)
            .cursor(CursorStyle::IBeam)
            .flex_1()
            .min_w_0()
            .h(px((size * 1.4).round()))
            .on_key_down(move |e, _, cx| {
                if typed.update(cx, |f, cx| f.key(e, cx)) {
                    cx.stop_propagation();
                }
            })
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, window, cx| {
                window.focus(&focus_on_click, cx);
                if e.click_count >= 2 {
                    double.update(cx, |f, cx| {
                        f.selected = 0..f.text.len();
                        f.reversed = false;
                        cx.notify();
                    });
                } else {
                    down(&e.position, e.modifiers.shift, cx);
                }
                cx.stop_propagation();
            })
            .on_mouse_move(move |e: &MouseMoveEvent, _, cx| moved(&e.position, false, cx))
            .on_mouse_up(MouseButton::Left, move |e: &MouseUpEvent, _, cx| {
                up(&e.position, false, cx)
            })
            .on_mouse_up_out(MouseButton::Left, move |e: &MouseUpEvent, _, cx| {
                up_out(&e.position, false, cx)
            })
            .child(line(field.clone(), look))
    }

    /// A field in its box (28 px high, on `--c-field`).
    pub fn boxed(field: &Entity<Field>, th: &Theme, cx: &App) -> impl IntoElement + use<> {
        let focused = field.read(cx).focus.clone();
        let accent = th.accent;
        div()
            .h(px(30.0))
            .w_full()
            .px(px(10.0))
            .rounded(px(8.0))
            .bg(th.field)
            .border_1()
            .border_color(th.surface_stroke)
            .flex()
            .items_center()
            .track_focus(&focused)
            .focus(move |s| s.border_color(accent))
            .child(Self::view(field, th, cx))
    }
}

impl Render for Field {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Drawn by `view`, inside what uses it.
        div().when(false, |d| d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_moves_by_what_is_seen() {
        let s = "e\u{301}a👍b";
        assert_eq!(after(s, 0), 3);
        assert_eq!(after(s, 4), 8);
        assert_eq!(before(s, 8), 4);
        assert_eq!(before(s, 0), 0);
        assert_eq!(after(s, s.len()), s.len());
    }

    #[test]
    fn words_are_skipped_whole() {
        let s = "visual studio  code";
        assert_eq!(word_before(s, s.len()), 15);
        assert_eq!(word_before(s, 15), 7);
        assert_eq!(word_after(s, 0), 6);
        assert_eq!(word_after(s, 13), s.len());
    }

    #[test]
    fn a_pasted_text_is_one_line() {
        assert_eq!(one_line("a\r\nb\tc"), "a  b c");
    }
}
