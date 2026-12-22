// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Mascot.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::Context;

use glint_i18n::pick;
use glint_mascot::Portrait;
use glint_settings::{DockSettings, MascotSize};
use glint_ui::Theme;

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item};
use crate::pictures;

/// The previews read so far, by the mascot's folder.
pub(crate) type Portraits = HashMap<String, Option<Rc<Portrait>>>;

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
        let cards: Vec<_> = packs
            .into_iter()
            .map(|(id, name)| {
                let picture = match art(&mut self.portraits, &id) {
                    Some(art) => pictures::portrait(art, 2.0, s.mascot == id),
                    None => pictures::mascot(14.0),
                };
                Choice::drawn(translated(name), picture)
            })
            .collect();
        mascots.extend(cards);
        let chosen = art(&mut self.portraits, &s.mascot);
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
                    .zip(MascotSize::ALL)
                    .map(|((name, size), v)| {
                        // The chosen animal at that size, at half scale.
                        let picture = match &chosen {
                            Some(art) => {
                                pictures::portrait(art.clone(), v.pixel() / 2.0, v == s.mascot_size)
                            }
                            None => pictures::mascot(size),
                        };
                        Choice::drawn(name, picture)
                    })
                    .collect(),
                on(st, |d, i: usize| d.mascot_size = MascotSize::ALL[i]),
            ),
        ]
    }
}

/// A mascot's preview, read once.
fn art(seen: &mut Portraits, id: &str) -> Option<Rc<Portrait>> {
    if id.is_empty() {
        return None;
    }
    seen.entry(id.to_owned())
        .or_insert_with(|| Portrait::of(id).map(Rc::new))
        .clone()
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
