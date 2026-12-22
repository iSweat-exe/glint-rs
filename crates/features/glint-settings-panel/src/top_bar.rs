// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Top bar.

use gpui::Context;

use glint_i18n::pick;
use glint_settings::{BarTheme, DockSettings};
use glint_ui::Theme;

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item};
use crate::pictures;

impl SettingsPanel {
    pub(super) fn top_bar(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        _: &mut Context<Self>,
    ) -> Vec<Item> {
        let st = &self.ctx.settings;
        let off = (!s.menu_bar).then(|| {
            pick(
                "Turn the top bar on to choose.",
                "Activez la barre du haut pour choisir.",
            )
        });
        let names = [
            pick("Dark", "Sombre"),
            pick("White", "Blanc"),
            pick("Glass", "Verre"),
            pick("Transparent", "Transparent"),
        ];
        let cards = |picture: fn(BarTheme) -> gpui::Div| {
            BarTheme::ALL
                .into_iter()
                .zip(names)
                .map(|(theme, name)| Choice::drawn(name, picture(theme)))
                .collect::<Vec<_>>()
        };
        vec![
            self.card(Key::TopBar, None, th)
                .switch(s.menu_bar, on(st, |d, v: bool| d.menu_bar = v)),
            self.card(Key::BarBackground, off, th).choices(
                BarTheme::ALL
                    .iter()
                    .position(|v| *v == s.menu_bar_background),
                cards(pictures::bar_background),
                on(st, |d, i: usize| d.menu_bar_background = BarTheme::ALL[i]),
            ),
            self.card(Key::DropTheme, off, th).choices(
                BarTheme::ALL.iter().position(|v| *v == s.menu_bar_theme),
                cards(pictures::drop_theme),
                on(st, |d, i: usize| d.menu_bar_theme = BarTheme::ALL[i]),
            ),
        ]
    }
}
