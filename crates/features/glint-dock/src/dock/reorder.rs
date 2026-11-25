// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Reordering in the edit mode (OLD/src/App.tsx): the bar's slots sort among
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
}

impl Row {
    fn lefts(&self, order: impl IntoIterator<Item = usize>) -> Vec<f32> {
        let mut lefts = vec![0.0; self.widths.len()];
        let mut x = 0.0;
        for i in order {
            lefts[i] = x;
            x += self.widths[i] + self.gap;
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
        let end = rest
            .last()
            .zip(self.widths.last())
            .map_or(0.0, |(x, w)| x + w);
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
                gap: metrics::GAP,
            },
            List::Apps => Row {
                widths: vec![metrics::APP_SLOT; self.apps.iter().take_while(|a| a.pinned).count()],
                gap: 0.0,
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
        let over = row.over(drag.from, drag.dx);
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

    /// Released: the item settles at its new place, kept in the settings.
    pub(super) fn drop_item(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else { return };
        cx.notify();
        let row = self.row(drag.list);
        if !drag.active || drag.from >= row.widths.len() || drag.over >= row.widths.len() {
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
        let slots = self.layout.iter().map(|s| s.id().to_string()).collect();
        let apps = self
            .apps
            .iter()
            .filter(|a| a.pinned)
            .map(|a| a.path.clone())
            .collect();
        self.settings.update(cx, |settings, cx| {
            settings.set(cx, |d| match drag.list {
                List::Slots => d.slot_order = slots,
                List::Apps => d.app_order = apps,
            });
        });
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
