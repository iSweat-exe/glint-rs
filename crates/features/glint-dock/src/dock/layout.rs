// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar holds.

use glint_widgets::BarWidget;

/// What the bar holds, left to right (the Tauri layout model, here in memory).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Slot {
    Wallpaper,
    /// The apps cluster (pinned, then running).
    Apps,
    Separator,
    Widget(BarWidget),
    Tray,
}

pub(super) fn default_layout() -> Vec<Slot> {
    let mut v = vec![Slot::Wallpaper, Slot::Apps, Slot::Separator];
    v.extend(BarWidget::DEFAULT.iter().map(|w| Slot::Widget(*w)));
    v.push(Slot::Tray);
    v
}

impl Slot {
    /// Its key in the saved order.
    pub(super) fn id(self) -> &'static str {
        match self {
            Slot::Wallpaper => "wallpaper",
            Slot::Apps => "apps",
            Slot::Separator => "separator",
            Slot::Widget(w) => w.id(),
            Slot::Tray => "tray",
        }
    }
}

/// Sorts `items` as in `order`; those it does not list stay after, as they were.
pub(crate) fn sort_as<T>(items: &mut [T], order: &[String], id: impl Fn(&T) -> &str) {
    items.sort_by_key(|item| {
        order
            .iter()
            .position(|o| o == id(item))
            .unwrap_or(order.len())
    });
}

/// The "+" slot of the edit mode (opens the gallery).
pub(super) const ADD_SLOT: f32 = 52.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saved_order_is_applied_and_the_rest_follows() {
        let mut layout = default_layout();
        sort_as(&mut layout, &["tray".into(), "today".into()], |s| s.id());
        assert_eq!(layout[0], Slot::Tray);
        assert_eq!(layout[1], Slot::Widget(BarWidget::Today));
        assert_eq!(layout[2], Slot::Wallpaper);
        assert_eq!(layout.len(), default_layout().len());
    }

    #[test]
    fn no_saved_order_changes_nothing() {
        let mut layout = default_layout();
        sort_as(&mut layout, &[], |s| s.id());
        assert_eq!(layout, default_layout());
    }
}
