// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Which windows show a picture. GPUI keeps an atlas per window: a picture is
//! kept while the last frame of one of them has it, then taken out of all of
//! them (`App::drop_image`), or it would stay in the atlas of the others.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use gpui::{App, Window};

thread_local! {
    /// The frames of each window, counted.
    static FRAMES: RefCell<HashMap<u64, u64>> = RefCell::default();
    static ALL: Cell<u64> = const { Cell::new(0) };
}

fn id(window: &Window) -> u64 {
    window.window_handle().window_id().as_u64()
}

/// A frame of `window` starts: all of it is drawn again. To call from the
/// render of every window that shows icons or pictures.
pub fn frame_starts(window: &Window) {
    start(id(window));
}

fn start(window: u64) {
    FRAMES.with_borrow_mut(|f| *f.entry(window).or_default() += 1);
    ALL.set(ALL.get() + 1);
}

/// The frames of all the windows, together.
pub(crate) fn frames() -> u64 {
    ALL.get()
}

/// Forgets the windows that closed: they show nothing.
pub(crate) fn forget_closed(cx: &App) {
    let open: Vec<u64> = cx
        .windows()
        .iter()
        .map(|w| w.window_id().as_u64())
        .collect();
    FRAMES.with_borrow_mut(|f| f.retain(|id, _| open.contains(id)));
}

/// Where a picture was last painted: each window, and in which of its frames.
#[derive(Default)]
pub(crate) struct Shown(Vec<(u64, u64)>);

impl Shown {
    /// Painted in the frame of `window` being drawn.
    pub(crate) fn mark(&mut self, window: &Window) {
        self.mark_in(id(window));
    }

    fn mark_in(&mut self, window: u64) {
        let frame = FRAMES.with_borrow(|f| f.get(&window).copied().unwrap_or(0));
        match self.0.iter_mut().find(|(w, _)| *w == window) {
            Some(seen) => seen.1 = frame,
            None => self.0.push((window, frame)),
        }
    }

    /// The last frame of a window has it.
    pub(crate) fn on_screen(&self) -> bool {
        FRAMES.with_borrow(|f| self.0.iter().any(|(w, at)| f.get(w) == Some(at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_on_screen_while_a_windows_last_frame_has_it() {
        let (dock, bar) = (1, 2);
        let mut shown = Shown::default();
        assert!(!shown.on_screen());
        start(dock);
        start(bar);
        shown.mark_in(bar);
        // The other window's frames change nothing.
        start(dock);
        start(dock);
        assert!(shown.on_screen());
        // Drawn in the dock too, then gone from the bar.
        shown.mark_in(dock);
        start(bar);
        assert!(shown.on_screen());
        start(dock);
        assert!(!shown.on_screen());
    }
}
