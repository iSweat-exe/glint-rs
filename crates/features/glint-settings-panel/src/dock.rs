// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Dock.

use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use glint_i18n::{pick, t};
use glint_settings::{
    BarSize, DockPadding, DockSettings, EDGE_GAP, EDGE_GAP_MAX, Position, Preset, Spacing,
};
use glint_ui::{self as ui, Btn, Theme};

use super::{SettingsPanel, on};
use crate::previews::{preset_preview, range};

impl SettingsPanel {
    pub(super) fn dock(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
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
        out.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(ui::strong(tt.presets, 13.0, th.fg))
                        .when_some(self.undo.clone(), |d, before| {
                            let undo = {
                                let st = st.clone();
                                let this = cx.entity().downgrade();
                                move |_: &mut Window, cx: &mut App| {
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
                                }
                            };
                            d.child(ui::button(
                                "preset-undo",
                                t().common.undo,
                                Btn::Secondary,
                                th,
                                undo,
                            ))
                        }),
                )
                .child(
                    div()
                        .grid()
                        .grid_cols(3)
                        .gap_x(px(10.0))
                        .gap_y(px(12.0))
                        .pt(px(4.0))
                        .children(cards),
                )
                .child(div().px(px(4.0)).child(ui::hint(tt.presets_hint, th)))
                .into_any_element(),
        );

        let sizes = [BarSize::Small, BarSize::Normal, BarSize::Full];
        let positions = [Position::Bottom, Position::Top];
        out.push(
            ui::section(
                tt.size_position,
                None,
                th,
                vec![
                    ui::row(
                        tt.bar_size,
                        None,
                        th,
                        ui::segmented(
                            "bar-size",
                            vec![tt.small.into(), tt.normal.into(), tt.full.into()],
                            sizes.iter().position(|b| *b == s.bar_size),
                            th,
                            on(st, move |d, i: usize| d.bar_size = sizes[i]),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        pick("Icon spacing", "Espacement des icônes"),
                        None,
                        th,
                        ui::segmented(
                            "spacing",
                            vec![
                                pick("Compact", "Compact").into(),
                                tt.normal.into(),
                                pick("Large", "Large").into(),
                            ],
                            Spacing::ALL.iter().position(|v| *v == s.spacing),
                            th,
                            on(st, move |d, i: usize| d.spacing = Spacing::ALL[i]),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        pick("Dock padding", "Marge du dock"),
                        None,
                        th,
                        ui::segmented(
                            "padding",
                            vec![
                                pick("Small", "Petite").into(),
                                pick("Normal", "Normale").into(),
                                pick("Spacious", "Spacieuse").into(),
                            ],
                            DockPadding::ALL.iter().position(|v| *v == s.padding),
                            th,
                            on(st, move |d, i: usize| d.padding = DockPadding::ALL[i]),
                        ),
                    )
                    .into_any_element(),
                    ui::slider_row(
                        pick("Height", "Hauteur"),
                        format!("{} px", s.edge_gap.min(EDGE_GAP_MAX)),
                        Some(
                            pick(
                                "From the screen's edge; not at full width.",
                                "Depuis le bord de l'écran ; pas en pleine largeur.",
                            )
                            .into(),
                        ),
                        th,
                        ui::slider(
                            "edge-gap",
                            s.edge_gap.min(EDGE_GAP_MAX) as f32,
                            range(0.0, EDGE_GAP_MAX as f32, 2.0, EDGE_GAP as f32),
                            s.bar_size != BarSize::Full,
                            th,
                            on(st, |d, v: f32| d.edge_gap = v.round() as u32),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.position,
                        None,
                        th,
                        ui::segmented(
                            "position",
                            vec![tt.bottom.into(), tt.top.into()],
                            positions.iter().position(|p| *p == s.position),
                            th,
                            on(st, move |d, i: usize| d.position = positions[i]),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        out.push(
            ui::section(
                tt.editing,
                None,
                th,
                vec![
                    ui::row(
                        tt.wiggle,
                        Some(tt.wiggle_hint.into()),
                        th,
                        ui::toggle("wiggle", s.wiggle, th, on(st, |d, v: bool| d.wiggle = v)),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );
        out
    }
}
