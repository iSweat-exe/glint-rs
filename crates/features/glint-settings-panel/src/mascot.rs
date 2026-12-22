// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Mascot.

use gpui::Context;

use glint_i18n::pick;
use glint_settings::{DockSettings, MascotSize};
use glint_ui::Theme;

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item};
use crate::pictures;

impl SettingsPanel {
    pub(super) fn mascot(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        _: &mut Context<Self>,
    ) -> Vec<Item> {
        let st = &self.ctx.settings;
        let packs = glint_mascot::packs();
        let ids: Vec<String> = std::iter::once(String::new())
            .chain(packs.iter().map(|(id, _)| id.clone()))
            .collect();
        let mut mascots = vec![Choice::drawn(pick("None", "Aucune"), pictures::mascot(0.0))];
        mascots.extend(
            packs
                .into_iter()
                .map(|(_, name)| Choice::drawn(translated(name), pictures::mascot(14.0))),
        );
        let none = s.mascot.is_empty().then(|| {
            pick(
                "Choose a mascot to set its size.",
                "Choisissez une mascotte pour régler sa taille.",
            )
        });
        let sizes = [
            (pick("Small", "Petite"), 9.0),
            (pick("Medium", "Moyenne"), 14.0),
            (pick("Large", "Grande"), 20.0),
            (pick("Huge", "Très grande"), 27.0),
        ];
        vec![
            self.card(Key::Mascot, None, th).choices(
                ids.iter().position(|id| *id == s.mascot),
                mascots,
                on(st, move |d, i: usize| d.mascot = ids[i].clone()),
            ),
            self.card(Key::MascotSize, none, th).choices(
                MascotSize::ALL.iter().position(|v| *v == s.mascot_size),
                sizes
                    .into_iter()
                    .map(|(name, size)| Choice::drawn(name, pictures::mascot(size)))
                    .collect(),
                on(st, |d, i: usize| d.mascot_size = MascotSize::ALL[i]),
            ),
        ]
    }
}

/// The name of a mascot, in the user's language when it is one of Glint's
/// plain words.
fn translated(name: String) -> String {
    let word = match name.as_str() {
        "Bear" => pick("Bear", "Ours"),
        "Pigeon" => pick("Pigeon", "Pigeon"),
        "Rat" => pick("Rat", "Rat"),
        "Seagull" => pick("Seagull", "Mouette"),
        "Sheep" => pick("Sheep", "Mouton"),
        "Snake" => pick("Snake", "Serpent"),
        "Wolf" => pick("Wolf", "Loup"),
        _ => return name,
    };
    word.to_owned()
}
