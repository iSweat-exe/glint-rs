// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Top bar.

use gpui::{AnyElement, Context, IntoElement};

use glint_i18n::{pick, t};
use glint_settings::{BarTheme, DockSettings};
use glint_ui::{self as ui, Theme};

use super::{SettingsPanel, on};

impl SettingsPanel {
    pub(super) fn top_bar(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        _: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let st = &self.ctx.settings;
        vec![
            ui::section(
                t().s.top_bar,
                None,
                th,
                vec![
                    ui::row(
                        pick("Top bar", "Barre du haut"),
                        Some(
                            pick(
                                "A bar at the top of the screen, as macOS has one.",
                                "Une barre en haut de l'écran, comme sur macOS.",
                            )
                            .into(),
                        ),
                        th,
                        ui::toggle(
                            "menu-bar",
                            s.menu_bar,
                            th,
                            on(st, |d, v: bool| d.menu_bar = v),
                        ),
                    )
                    .into_any_element(),
                    theme_row(
                        "menu-bar-background",
                        pick("Bar background", "Fond de la barre"),
                        s.menu_bar_background,
                        th,
                        on(st, move |d, i: usize| {
                            d.menu_bar_background = BarTheme::ALL[i]
                        }),
                    ),
                    theme_row(
                        "menu-bar-theme",
                        pick("Drop theme", "Thème de la goutte"),
                        s.menu_bar_theme,
                        th,
                        on(st, move |d, i: usize| d.menu_bar_theme = BarTheme::ALL[i]),
                    ),
                ],
            )
            .into_any_element(),
        ]
    }
}

/// One of the top bar's two themes, `now` chosen.
fn theme_row(
    id: &'static str,
    label: &'static str,
    now: BarTheme,
    th: &Theme,
    pick_one: impl Fn(usize, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    ui::row(
        label,
        None,
        th,
        ui::segmented(
            id,
            vec![
                pick("Dark", "Sombre").into(),
                pick("White", "Blanc").into(),
                pick("Glass", "Verre").into(),
                pick("Transparent", "Transparent").into(),
            ],
            BarTheme::ALL.iter().position(|v| *v == now),
            th,
            pick_one,
        ),
    )
    .into_any_element()
}
