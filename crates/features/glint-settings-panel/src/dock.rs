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
    BarSize, BarTheme, DockSettings, DockTiming, Genie, GenieMethod, MascotSize, Position, Preset,
    Spacing,
};
use glint_ui::{self as ui, Btn, Theme};

use super::{SettingsPanel, on};
use crate::previews::*;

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

        let m = s.magnification;
        out.push(
            ui::section(
                tt.magnification,
                Some(tt.magnification_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.magnification,
                        None,
                        th,
                        ui::toggle(
                            "magnify",
                            m.enabled,
                            th,
                            on(st, |d, v: bool| d.magnification.enabled = v),
                        ),
                    )
                    .into_any_element(),
                    ui::slider_row(
                        tt.size,
                        format!("{:.2}×", m.size),
                        None,
                        th,
                        ui::slider(
                            "magnify-size",
                            m.size,
                            range(1.2, 2.0, 0.05, 1.6),
                            m.enabled,
                            th,
                            on(st, |d, v: f32| d.magnification.size = v),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        let timing = s.timing;
        let normal = DockTiming::default();
        let time = |label: &'static str,
                    id: &'static str,
                    value: u32,
                    range_of: (u32, u32),
                    set: fn(&mut DockTiming, u32)| {
            let (max, default) = range_of;
            ui::slider_row(
                label,
                format!("{value} ms"),
                None,
                th,
                ui::slider(
                    id,
                    value as f32,
                    range(0.0, max as f32, 10.0, default as f32),
                    true,
                    th,
                    on(st, move |d, v: f32| set(&mut d.timing, v.round() as u32)),
                ),
            )
            .into_any_element()
        };
        out.push(
            ui::section(
                pick("Dock speed", "Vitesse du dock"),
                Some(
                    pick(
                        "How fast the dock comes and goes, and how long it waits before leaving.",
                        "La vitesse à laquelle le dock sort et se range, et son attente avant de partir.",
                    )
                    .into(),
                ),
                th,
                vec![
                    time(
                        pick("Coming out", "Sortie"),
                        "dock-rise",
                        timing.rise_ms,
                        (DockTiming::MAX_SLIDE_MS, normal.rise_ms),
                        |t, v| t.rise_ms = v,
                    ),
                    time(
                        pick("Going away", "Rangement"),
                        "dock-sink",
                        timing.sink_ms,
                        (DockTiming::MAX_SLIDE_MS, normal.sink_ms),
                        |t, v| t.sink_ms = v,
                    ),
                    time(
                        pick("Delay before hiding", "Attente avant de se ranger"),
                        "dock-delay",
                        timing.hide_delay_ms,
                        (DockTiming::MAX_DELAY_MS, normal.hide_delay_ms),
                        |t, v| t.hide_delay_ms = v,
                    ),
                ],
            )
            .into_any_element(),
        );

        out.push(
            ui::section(
                pick("Windows and top bar", "Fenêtres et barre du haut"),
                None,
                th,
                vec![
                    ui::row(
                        pick("Genie effect", "Effet génie"),
                        Some(
                            pick(
                                "Minimized windows are drawn into their icon in the dock.",
                                "Les fenêtres réduites sont aspirées dans leur icône du dock.",
                            )
                            .into(),
                        ),
                        th,
                        ui::segmented(
                            "genie",
                            vec![
                                pick("Off", "Non").into(),
                                pick("Fast", "Rapide").into(),
                                tt.normal.into(),
                                pick("Slow", "Lent").into(),
                            ],
                            Genie::ALL.iter().position(|v| *v == s.genie),
                            th,
                            on(st, move |d, i: usize| d.genie = Genie::ALL[i]),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        pick("Genie method", "Méthode du génie"),
                        Some(
                            pick(
                                "DLL: the smoothest, loads a small library into other programs. Anti-cheat software and Windows antivirus may flag or block it. Standard: nothing is loaded elsewhere, but a short flash may show.",
                                "DLL : le plus fluide, charge une petite bibliothèque dans les autres programmes. Les anti-triche et l’antivirus de Windows peuvent la signaler ou la bloquer. Standard : rien n’est chargé ailleurs, mais un bref flash peut apparaître.",
                            )
                            .into(),
                        ),
                        th,
                        ui::segmented(
                            "genie-method",
                            vec!["DLL".into(), "Standard".into()],
                            GenieMethod::ALL.iter().position(|v| *v == s.genie_method),
                            th,
                            on(st, move |d, i: usize| d.genie_method = GenieMethod::ALL[i]),
                        ),
                    )
                    .into_any_element(),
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
                    ui::row(
                        pick("Top bar theme", "Thème de la barre du haut"),
                        None,
                        th,
                        ui::segmented(
                            "menu-bar-theme",
                            vec![
                                pick("Dark", "Sombre").into(),
                                pick("White", "Blanc").into(),
                                pick("Glass", "Verre").into(),
                                pick("Transparent", "Transparent").into(),
                            ],
                            BarTheme::ALL.iter().position(|v| *v == s.menu_bar_theme),
                            th,
                            on(st, move |d, i: usize| d.menu_bar_theme = BarTheme::ALL[i]),
                        ),
                    )
                    .into_any_element(),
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
