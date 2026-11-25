// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the bar holds.

use glint_settings::DockSettings;
use glint_widgets::BarWidget;

/// What the bar holds, left to right.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Slot {
    Wallpaper,
    /// The apps cluster (pinned, then running).
    Apps,
    Separator,
    Widget(BarWidget),
    Tray,
}

impl Slot {
    /// Its key in the settings.
    pub(super) fn id(self) -> &'static str {
        match self {
            Slot::Wallpaper => "wallpaper",
            Slot::Apps => "apps",
            Slot::Separator => glint_settings::SEPARATOR,
            Slot::Widget(w) => w.id(),
            Slot::Tray => "tray",
        }
    }

    fn of_id(id: &str) -> Option<Slot> {
        Some(match id {
            "wallpaper" => Slot::Wallpaper,
            "apps" => Slot::Apps,
            glint_settings::SEPARATOR => Slot::Separator,
            "tray" => Slot::Tray,
            _ => Slot::Widget(BarWidget::of_id(id)?),
        })
    }
}

/// The settings' slots (those this version does not know are left out).
pub(super) fn slots(settings: &DockSettings) -> Vec<Slot> {
    settings
        .bar_slots()
        .iter()
        .filter_map(|id| Slot::of_id(id))
        .collect()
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
    fn unknown_slots_are_left_out() {
        let s = DockSettings {
            slots: Some(vec!["today".into(), "no-such".into()]),
            ..DockSettings::default()
        };
        assert_eq!(
            slots(&s),
            [Slot::Apps, Slot::Widget(BarWidget::Today)],
            "and the apps are always there"
        );
    }
}
