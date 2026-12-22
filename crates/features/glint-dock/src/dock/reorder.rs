// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Reordering in the edit mode: the bar's slots sort among
//! themselves, the pinned apps inside their block. The item follows the
//! cursor, its neighbours make room, and dropping it keeps the order.

use glint_geometry::motion::Curve;

use super::*;

/// How far the cursor goes before a press becomes a drag (`distance: 6`).
const THRESHOLD: f32 = 6.0;
/// How the neighbours make room (dnd-kit's default transition).
const SORT_TIME: Duration = Duration::from_millis(200);
const SORT: Curve = Curve(0.25, 0.1, 0.25, 1.0);

/// What is being sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum List {
    Slots,
    Apps,
}

/// A press on an item in the edit mode, then its drag.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    list: List,
    from: usize,
    /// Where it would land if dropped now.
    over: usize,
    /// The cursor's x when pressed.
    grab: f32,
    /// How far the item is from its place.
    dx: f32,
    /// The cursor went past the threshold.
    active: bool,
    /// The folder it would go into if dropped now.
    into: Option<usize>,
}

/// The offsets of the items of both lists, while making room and settling.
#[derive(Default)]
pub(super) struct Shifts {
    slots: Vec<Slide>,
    apps: Vec<Slide>,
}

impl Shifts {
    fn list(&mut self, list: List) -> &mut Vec<Slide> {
        match list {
            List::Slots => &mut self.slots,
            List::Apps => &mut self.apps,
        }
    }

    pub(super) fn done(&self, at: Instant) -> bool {
        self.slots.iter().chain(&self.apps).all(|s| s.done(at))
    }

    pub(super) fn clear(&mut self) {
        self.slots.clear();
        self.apps.clear();
    }
}

/// Items of a row: their widths and the gap between them.
struct Row {
    widths: Vec<f32>,
    gap: f32,
    /// An item with room before and after it (the apps of a full-width bar
    /// with the widgets apart): its place in the list, and the room.
    around: Option<(usize, f32, f32)>,
}

impl Row {
    fn lefts(&self, order: impl IntoIterator<Item = usize>) -> Vec<f32> {
        let mut lefts = vec![0.0; self.widths.len()];
        let mut x = 0.0;
        for i in order {
            let (before, after) = match self.around {
                Some((at, before, after)) if at == i => (before, after),
                _ => (0.0, 0.0),
            };
            x += before;
            lefts[i] = x;
            x += self.widths[i] + self.gap + after;
        }
        lefts
    }

    /// Where each item is now.
    fn rest(&self) -> Vec<f32> {
        self.lefts(0..self.widths.len())
    }

    /// Where each item goes once `from` is at `to`.
    fn moved(&self, from: usize, to: usize) -> Vec<f32> {
        let mut order: Vec<usize> = (0..self.widths.len()).collect();
        move_item(&mut order, from, to);
        self.lefts(order)
    }

    /// `dx` kept within the row.
    fn clamp(&self, from: usize, dx: f32) -> f32 {
        let rest = self.rest();
        let room_after = self
            .around
            .filter(|(at, ..)| at + 1 == self.widths.len())
            .map_or(0.0, |(.., after)| after);
        let end = rest
            .last()
            .zip(self.widths.last())
            .map_or(0.0, |(x, w)| x + w + room_after);
        dx.clamp(-rest[from], end - self.widths[from] - rest[from])
    }

    /// Where item `from`, moved by `dx`, would land: the place whose position
    /// for it is the closest (so that wide items reach both ends).
    fn over(&self, from: usize, dx: f32) -> usize {
        let at = self.rest()[from] + dx;
        let off = |to: usize| (self.moved(from, to)[from] - at).abs();
        (0..self.widths.len())
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
            .unwrap_or(from)
    }
}

fn move_item<T>(items: &mut Vec<T>, from: usize, to: usize) {
    let item = items.remove(from);
    items.insert(to, item);
}

impl Dock {
    fn row(&self, list: List) -> Row {
        match list {
            List::Slots => Row {
                widths: self.layout.iter().map(|s| self.slot_width(*s)).collect(),
                gap: self.m.gap,
                around: self
                    .layout
                    .iter()
                    .position(|s| *s == Slot::Apps)
                    .map(|at| (at, self.spread_drawn.before, self.spread_drawn.after)),
            },
            List::Apps => Row {
                widths: vec![self.m.app_slot; self.pinned_count()],
                gap: 0.0,
                around: None,
            },
        }
    }

    /// Pressed on an item: a drag, if the cursor moves enough.
    pub(super) fn press(&mut self, list: List, index: usize, x: f32, cx: &mut Context<Self>) {
        if !self.editing || self.drag.is_some() || index >= self.row(list).widths.len() {
            return;
        }
        self.drag = Some(Drag {
            list,
            from: index,
            over: index,
            grab: x,
            dx: 0.0,
            active: false,
            into: None,
        });
        cx.notify();
    }

    pub(super) fn drag_to(&mut self, x: f32, cx: &mut Context<Self>) {
        let Some(mut drag) = self.drag else { return };
        let dx = x - drag.grab;
        if !drag.active && dx.abs() < THRESHOLD {
            return;
        }
        let row = self.row(drag.list);
        if drag.from >= row.widths.len() {
            self.drag = None; // the item is gone
            return;
        }
        if !drag.active {
            drag.active = true;
            self.close_menus(cx);
            *self.shifts.list(drag.list) = vec![Slide::still(0.0); row.widths.len()];
        }
        drag.dx = row.clamp(drag.from, dx);
        drag.into = (drag.list == List::Apps)
            .then(|| self.folder_under(drag.from, drag.dx))
            .flatten();
        // Over a folder, nothing makes room.
        let over = match drag.into {
            Some(_) => drag.from,
            None => row.over(drag.from, drag.dx),
        };
        if over != drag.over {
            drag.over = over;
            let now = Instant::now();
            let (rest, moved) = (row.rest(), row.moved(drag.from, over));
            for (i, shift) in self.shifts.list(drag.list).iter_mut().enumerate() {
                *shift = shift.retarget(now, moved[i] - rest[i], SORT_TIME, SORT);
            }
        }
        self.drag = Some(drag);
        cx.notify();
    }

    /// An item is being dragged.
    pub(super) fn dragging(&self) -> bool {
        self.drag.is_some_and(|d| d.active)
    }

    /// The bar scrolled `by` px under the dragged item, which stays at the
    /// cursor (`x`).
    pub(super) fn drag_scrolled(&mut self, by: f32, x: f32, cx: &mut Context<Self>) {
        if self.dragging() {
            if let Some(d) = &mut self.drag {
                d.grab -= by;
            }
            self.drag_to(x, cx);
        }
    }

    /// Released: the item settles at its new place, kept in the settings.
    pub(super) fn drop_item(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else { return };
        cx.notify();
        let row = self.row(drag.list);
        if drag.active {
            self.dropped = Instant::now();
        }
        if !drag.active || drag.from >= row.widths.len() || drag.over >= row.widths.len() {
            return;
        }
        if let Some(folder) = drag.into.and_then(|i| self.apps.get(i)) {
            let (path, folder) = (
                self.apps[drag.from].app.path.clone(),
                folder.app.path.clone(),
            );
            self.shifts.clear();
            self.change(cx, |d| d.move_into_folder(&path, &folder));
            return;
        }
        // Every item starts from where it is on screen: no jump.
        let now = Instant::now();
        let (rest, moved) = (row.rest(), row.moved(drag.from, drag.over));
        let shifts = self.shifts.list(drag.list);
        let mut settle: Vec<Slide> = (0..row.widths.len())
            .map(|i| {
                let shift = if i == drag.from {
                    drag.dx
                } else {
                    shifts.get(i).map_or(0.0, |s| s.at(now))
                };
                Slide::new(rest[i] + shift - moved[i], 0.0, now, SORT_TIME, SORT)
            })
            .collect();
        move_item(&mut settle, drag.from, drag.over);
        *shifts = settle;
        if drag.from == drag.over {
            return;
        }
        match drag.list {
            List::Slots => move_item(&mut self.layout, drag.from, drag.over),
            List::Apps => move_item(&mut self.apps, drag.from, drag.over),
        }
        match drag.list {
            List::Slots => {
                let slots = self.layout.iter().map(|s| s.id().to_string()).collect();
                self.change(cx, |d| d.slots = Some(slots));
            }
            List::Apps => {
                let order: Vec<String> = self.apps.iter().map(|a| a.app.path.clone()).collect();
                self.change(cx, |d| {
                    if let Some(pins) = &mut d.pins {
                        pins.sort_by_key(|p| order.iter().position(|o| o == p.id()));
                    }
                });
            }
        }
    }

    /// The apps and folders kept in the dock come first.
    pub(super) fn pinned_count(&self) -> usize {
        self.apps.iter().take_while(|a| a.app.pinned).count()
    }

    /// The folder under an app moved by `dx`: over its middle (60 %).
    fn folder_under(&self, from: usize, dx: f32) -> Option<usize> {
        if self.apps.get(from)?.folder.is_some() {
            return None;
        }
        let slot = self.m.app_slot;
        let center = (from as f32 + 0.5) * slot + dx;
        let over = (center / slot).floor() as usize;
        let off = (center - (over as f32 + 0.5) * slot).abs();
        (over != from && off < slot * 0.3 && self.apps.get(over)?.folder.is_some()).then_some(over)
    }

    /// The dragged app would go into this folder.
    pub(super) fn is_target(&self, index: usize) -> bool {
        self.drag.is_some_and(|d| d.active && d.into == Some(index))
    }

    pub(super) fn is_dragged(&self, list: List, index: usize) -> bool {
        self.drag
            .is_some_and(|d| d.active && d.list == list && d.from == index)
    }

    /// How far an item is drawn from its place at `at`.
    pub(super) fn shift(&self, list: List, index: usize, at: Instant) -> f32 {
        match self.drag {
            Some(d) if d.active && d.list == list && d.from == index => d.dx,
            _ => match list {
                List::Slots => &self.shifts.slots,
                List::Apps => &self.shifts.apps,
            }
            .get(index)
            .map_or(0.0, |s| s.at(at)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> Row {
        Row {
            widths: vec![64.0, 8.0, 208.0, 64.0],
            gap: 8.0,
            around: None,
        }
    }

    #[test]
    fn at_rest_an_item_is_over_itself() {
        for i in 0..4 {
            assert_eq!(row().over(i, 0.0), i);
        }
    }

    #[test]
    fn neighbours_make_exactly_the_room_the_item_leaves() {
        let (rest, moved) = (row().rest(), row().moved(0, 2));
        assert_eq!(moved[1] - rest[1], -72.0);
        assert_eq!(moved[2] - rest[2], -72.0);
        assert_eq!(moved[3], rest[3]);
        assert_eq!(moved[0], 8.0 + 8.0 + 208.0 + 8.0);
    }

    #[test]
    fn an_item_stays_in_the_row_and_reaches_both_ends() {
        let r = row();
        assert_eq!(r.over(0, r.clamp(0, 9000.0)), 3);
        assert_eq!(r.over(3, r.clamp(3, -9000.0)), 0);
        assert_eq!(r.rest()[2] + r.clamp(2, -9000.0), 0.0);
    }

    #[test]
    fn a_wide_item_reaches_both_ends_too() {
        let r = row();
        assert_eq!(r.over(2, r.clamp(2, 9000.0)), 3);
        assert_eq!(r.over(2, r.clamp(2, -9000.0)), 0);
    }
}
