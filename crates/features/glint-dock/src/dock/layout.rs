// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar holds.

use glint_geometry::spread::Align;
use glint_settings::{BarSize, DockSettings, FullAlign};
use glint_widgets::Instance;

/// What the bar holds, left to right.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Slot {
    /// The apps cluster (pinned, then running).
    Apps,
    Separator,
    Widget(Instance),
}

impl Slot {
    /// Its key in the settings.
    pub(super) fn id(self) -> &'static str {
        match self {
            Slot::Apps => "apps",
            Slot::Separator => glint_settings::SEPARATOR,
            Slot::Widget(w) => w.key,
        }
    }

    fn of_id(id: &str, settings: &DockSettings) -> Option<Slot> {
        Some(match id {
            "apps" => Slot::Apps,
            glint_settings::SEPARATOR => Slot::Separator,
            _ => Slot::Widget(Instance::of_slot(id, settings)?),
        })
    }
}

/// Where the content is gathered and whether the widgets are apart from the
/// apps: a bar that is not of the full width fits its content.
pub(super) fn arrangement(settings: &DockSettings) -> (Align, bool) {
    if settings.bar_size != BarSize::Full {
        return (Align::Middle, false);
    }
    let align = match settings.full_align {
        FullAlign::Left => Align::Start,
        FullAlign::Center => Align::Middle,
        FullAlign::Right => Align::End,
    };
    (align, settings.full_split)
}

/// The settings' slots (those this version does not know are left out). With
/// the widgets apart and the apps on a side, the apps are at that end.
pub(super) fn slots(settings: &DockSettings) -> Vec<Slot> {
    let mut slots: Vec<Slot> = settings
        .bar_slots()
        .iter()
        .filter_map(|id| Slot::of_id(id, settings))
        .collect();
    let (align, split) = arrangement(settings);
    if split
        && align != Align::Middle
        && let Some(at) = slots.iter().position(|s| *s == Slot::Apps)
    {
        let apps = slots.remove(at);
        match align {
            Align::Start => slots.insert(0, apps),
            _ => slots.push(apps),
        }
    }
    slots
}

/// The "+" slot of the edit mode (opens the gallery).
pub(super) const ADD_SLOT: f32 = 52.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_first_run_slot_is_known_both_ways() {
        let s = DockSettings::default();
        let got: Vec<&str> = slots(&s).into_iter().map(Slot::id).collect();
        assert_eq!(got, glint_settings::DEFAULT_SLOTS);
    }

    #[test]
    fn apart_on_a_side_the_apps_are_at_that_end() {
        let mut s = DockSettings {
            bar_size: BarSize::Full,
            slots: Some(vec!["today".into(), "apps".into(), "tray".into()]),
            ..DockSettings::default()
        };
        let got = |s: &DockSettings| -> Vec<&str> { slots(s).into_iter().map(Slot::id).collect() };
        assert_eq!(got(&s), ["today", "apps", "tray"]);
        s.full_align = FullAlign::Left;
        assert_eq!(got(&s), ["apps", "today", "tray"]);
        s.full_align = FullAlign::Right;
        assert_eq!(got(&s), ["today", "tray", "apps"]);
    }

    #[test]
    fn unknown_slots_are_left_out() {
        let s = DockSettings {
            slots: Some(vec!["today".into(), "no-such".into()]),
            ..DockSettings::default()
        };
        let got: Vec<&str> = slots(&s).into_iter().map(Slot::id).collect();
        assert_eq!(got, ["apps", "today"], "and the apps are always there");
    }
}
