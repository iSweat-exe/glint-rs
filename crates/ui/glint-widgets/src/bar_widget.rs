// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The widgets the bar can hold today.

use glint_host::PanelKind;

use crate::metrics::width;

/// The bar's widgets, at their manifest's default size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarWidget {
    /// claude-usage (large): the 5-hour session.
    Session,
    /// claude-cost (small): today's cost.
    Cost,
    /// screen-time "App Usage" (large).
    Usage,
    /// today (large): the date, the time, the weather.
    Today,
    /// audio-output (small): the volume ring.
    Audio,
    /// now-playing (extra large).
    Media,
}

impl BarWidget {
    pub const DEFAULT: [BarWidget; 6] = [
        BarWidget::Session,
        BarWidget::Cost,
        BarWidget::Usage,
        BarWidget::Today,
        BarWidget::Audio,
        BarWidget::Media,
    ];

    /// Its key in the saved order.
    pub fn id(self) -> &'static str {
        match self {
            BarWidget::Session => "claude-usage",
            BarWidget::Cost => "claude-cost",
            BarWidget::Usage => "screen-time",
            BarWidget::Today => "today",
            BarWidget::Audio => "audio-output",
            BarWidget::Media => "now-playing",
        }
    }

    fn units(self) -> u32 {
        match self {
            BarWidget::Cost | BarWidget::Audio => 1,
            BarWidget::Session | BarWidget::Usage | BarWidget::Today => 3,
            BarWidget::Media => 5,
        }
    }

    pub fn width(self) -> f32 {
        width(self.units())
    }

    pub fn panel(self) -> PanelKind {
        match self {
            BarWidget::Session | BarWidget::Cost => PanelKind::Ai,
            BarWidget::Usage => PanelKind::ScreenTime,
            BarWidget::Today => PanelKind::Clock,
            BarWidget::Audio => PanelKind::Audio,
            BarWidget::Media => PanelKind::Media,
        }
    }

    /// Widgets with settings show the gear in the edit mode.
    pub fn has_settings(self) -> bool {
        matches!(
            self,
            BarWidget::Today | BarWidget::Session | BarWidget::Media
        )
    }
}
