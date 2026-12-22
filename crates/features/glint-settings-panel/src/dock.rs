// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Dock.

use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use glint_i18n::{pick, t};
use glint_settings::{
    BarSize, DockPadding, DockSettings, EDGE_GAP, EDGE_GAP_MAX, FullAlign, Position, Preset,
    Spacing,
};
use glint_ui::{self as ui, Btn, Theme};

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item, group};
use crate::pictures;
use crate::previews::{preset_preview, range};

impl SettingsPanel {
    pub(super) fn dock(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<Item> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Default layouts: two columns of cards, and Undo once one was applied.
        let cards: Vec<AnyElement> = Preset::ALL
            .into_iter()
            .map(|p| {
                let (name, description) = tt.preset_items[p as usize];
                let pick = {
                    let st = st.clone();
                    let this = cx.entity().downgrade();
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        let v = &st.read(cx).v;
                        let before = (v.preset, v.slots.clone());
                        st.update(cx, |s, cx| s.set(cx, |d| p.apply(d)));
                        this.update(cx, |me, cx| {
                            me.undo = Some(before);
                            cx.notify();
                        })
                        .ok();
                    }
                };
                div()
                    .id(("preset", p as usize))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .cursor_pointer()
                    .child(preset_preview(p, th))
                    .child(div().h(px(2.0)))
                    .child(
                        ui::text(
                            name,
                            13.0,
                            if s.preset == Some(p) {
                                th.accent
                            } else {
                                th.fg
                            },
                        )
                        .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui::text(description, 11.0, th.dim).line_height(gpui::relative(1.3)))
                    .on_click(pick)
                    .into_any_element()
            })
            .collect();
        let undo = self.undo.clone().map(|before| {
            let st = st.clone();
            let this = cx.entity().downgrade();
            ui::button(
                "preset-undo",
                t().common.undo,
                Btn::Secondary,
                th,
                move |_, cx| {
                    let (preset, slots) = before.clone();
                    st.update(cx, |s, cx| {
                        s.set(cx, |d| {
                            d.preset = preset;
                            d.slots = slots;
                        })
                    });
                    this.update(cx, |me, cx| {
                        me.undo = None;
                        cx.notify();
                    })
                    .ok();
                },
            )
        });
        out.push(
            self.card(Key::Presets, None, th).block(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .grid()
                            .grid_cols(3)
                            .gap_x(px(10.0))
                            .gap_y(px(12.0))
                            .children(cards),
                    )
                    .children(undo.map(|b| div().flex().justify_end().child(b))),
            ),
        );

        out.push(group(tt.size_position, th));
        let sizes = [BarSize::Small, BarSize::Normal, BarSize::Full];
        out.push(
            self.card(Key::BarSize, None, th).choices(
                sizes.iter().position(|b| *b == s.bar_size),
                [tt.small, tt.normal, tt.full]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| Choice::drawn(label, pictures::bar_size(i)))
                    .collect(),
                on(st, move |d, i: usize| d.bar_size = sizes[i]),
            ),
        );
        let not_full = (s.bar_size != BarSize::Full).then(|| {
            pick(
                "Only with the full width size.",
                "Seulement avec la taille pleine largeur.",
            )
        });
        out.push(
            self.card(Key::FullAlign, not_full, th).choices(
                FullAlign::ALL.iter().position(|a| *a == s.full_align),
                [
                    pick("Left", "À gauche"),
                    pick("Center", "Au centre"),
                    pick("Right", "À droite"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, label)| Choice::drawn(label, pictures::full(i, s.full_split)))
                .collect(),
                on(st, |d, i: usize| d.full_align = FullAlign::ALL[i]),
            ),
        );
        out.push(
            self.card(Key::FullSplit, not_full, th)
                .switch(s.full_split, on(st, |d, v: bool| d.full_split = v)),
        );
        out.push(
            self.card(Key::Spacing, None, th).choices(
                Spacing::ALL.iter().position(|v| *v == s.spacing),
                [pick("Compact", "Serré"), tt.normal, pick("Large", "Large")]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| Choice::drawn(label, pictures::spacing(i)))
                    .collect(),
                on(st, move |d, i: usize| d.spacing = Spacing::ALL[i]),
            ),
        );
        out.push(
            self.card(Key::Padding, None, th).choices(
                DockPadding::ALL.iter().position(|v| *v == s.padding),
                [
                    pick("Small", "Petite"),
                    pick("Normal", "Normale"),
                    pick("Spacious", "Spacieuse"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, label)| Choice::drawn(label, pictures::padding(i)))
                .collect(),
                on(st, move |d, i: usize| d.padding = DockPadding::ALL[i]),
            ),
        );
        out.push(self.card(Key::WidgetBackgrounds, None, th).choices(
            Some(usize::from(!s.widget_backgrounds)),
            vec![
                Choice::drawn(pick("With", "Avec"), pictures::widgets(true)),
                Choice::drawn(pick("Without", "Sans"), pictures::widgets(false)),
            ],
            on(st, |d, i: usize| d.widget_backgrounds = i == 0),
        ));
        let gap = s.edge_gap.min(EDGE_GAP_MAX);
        let full = (s.bar_size == BarSize::Full).then(|| {
            pick(
                "A full-width dock stays against the edge.",
                "Un dock en pleine largeur reste collé au bord.",
            )
        });
        out.push(self.card(Key::Height, full, th).slider(
            format!("{gap} px"),
            gap != EDGE_GAP,
            {
                let set = on(st, |d, _: ()| d.edge_gap = EDGE_GAP);
                move |w, cx| set((), w, cx)
            },
            ui::slider(
                "edge-gap",
                gap as f32,
                range(0.0, EDGE_GAP_MAX as f32, 2.0, EDGE_GAP as f32),
                full.is_none(),
                th,
                on(st, |d, v: f32| d.edge_gap = v.round() as u32),
            ),
        ));
        let positions = [Position::Bottom, Position::Top];
        out.push(self.card(Key::Position, None, th).choices(
            positions.iter().position(|p| *p == s.position),
            vec![
                Choice::drawn(tt.bottom, pictures::position(false)),
                Choice::drawn(tt.top, pictures::position(true)),
            ],
            on(st, move |d, i: usize| d.position = positions[i]),
        ));
        out.push(
            self.card(Key::ReserveSpace, None, th)
                .switch(s.reserve_space, on(st, |d, v: bool| d.reserve_space = v)),
        );

        out.push(group(tt.editing, th));
        out.push(
            self.card(Key::Wiggle, None, th)
                .switch(s.wiggle, on(st, |d, v: bool| d.wiggle = v)),
        );
        out
    }
}
