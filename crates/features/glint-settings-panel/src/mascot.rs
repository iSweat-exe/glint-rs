// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Mascot.

use gpui::{AnyElement, Context, IntoElement};

use glint_i18n::{pick, t};
use glint_settings::{DockSettings, MascotSize};
use glint_ui::{self as ui, Theme};

use super::{SettingsPanel, on};

impl SettingsPanel {
    pub(super) fn mascot(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        _: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let st = &self.ctx.settings;
        vec![
            ui::section(
                t().s.mascot,
                None,
                th,
                vec![
                    ui::row(
                        pick("Mascot", "Mascotte"),
                        Some(
                            pick(
                                "A companion that walks on top of the dock.",
                                "Un compagnon qui marche sur le dock.",
                            )
                            .into(),
                        ),
                        th,
                        {
                            let packs = glint_mascot::packs();
                            let ids: Vec<String> = std::iter::once(String::new())
                                .chain(packs.iter().map(|(id, _)| id.clone()))
                                .collect();
                            let mut names = vec![pick("None", "Aucune").into()];
                            names.extend(packs.into_iter().map(|(_, name)| name.into()));
                            ui::segmented(
                                "mascot",
                                names,
                                ids.iter().position(|id| *id == s.mascot),
                                th,
                                on(st, move |d, i: usize| d.mascot = ids[i].clone()),
                            )
                        },
                    )
                    .into_any_element(),
                    ui::row(
                        pick("Mascot size", "Taille de la mascotte"),
                        None,
                        th,
                        ui::segmented(
                            "mascot-size",
                            vec![
                                pick("Small", "Petite").into(),
                                pick("Medium", "Moyenne").into(),
                                pick("Large", "Grande").into(),
                                pick("Huge", "Très grande").into(),
                            ],
                            MascotSize::ALL.iter().position(|v| *v == s.mascot_size),
                            th,
                            on(st, move |d, i: usize| d.mascot_size = MascotSize::ALL[i]),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        ]
    }
}
