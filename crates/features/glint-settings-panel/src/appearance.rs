// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Appearance.

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rgb,
};

use glint_i18n::{fmt, t};
use glint_settings::{Accent, DockSettings, DockStyle, Glass, GlassFps, TINTED};
use glint_ui::{self as ui, Btn, Range, Theme};

use super::{SettingsPanel, on};
use crate::previews::*;

impl SettingsPanel {
    pub(super) fn appearance(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        // Theme: three cards with a preview.
        let styles = [
            (DockStyle::White, tt.white),
            (DockStyle::Black, tt.dark),
            (DockStyle::Clear, tt.clear),
        ];
        out.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(ui::strong(tt.theme, 13.0, th.fg))
                .child(div().flex().gap(px(10.0)).children(styles.into_iter().map(
                    |(style, label)| {
                        let set = on(st, move |d, _: ()| d.dock_style = style);
                        let selected = s.dock_style == style;
                        div()
                            .id(("theme", style as usize))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .child(div().relative().child(style_preview(style)).when(
                                selected,
                                |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .top(px(-4.0))
                                            .left(px(-4.0))
                                            .right(px(-4.0))
                                            .bottom(px(-4.0))
                                            .rounded(px(15.0))
                                            .border(px(2.5))
                                            .border_color(th.accent),
                                    )
                                },
                            ))
                            .child(
                                ui::text(label, 12.0, if selected { th.fg } else { th.dim })
                                    .font_weight(if selected {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    }),
                            )
                            .on_click(move |_, w, cx| set((), w, cx))
                    },
                )))
                .child(div().px(px(4.0)).child(ui::hint(
                    if s.dock_style == DockStyle::Clear {
                        tt.theme_hint_clear
                    } else {
                        tt.theme_hint
                    },
                    th,
                )))
                .into_any_element(),
        );

        if s.dock_style == DockStyle::Clear {
            let g = s.glass;
            let look = if g.tint == 0.0 {
                Some(0)
            } else if g.tint == TINTED {
                Some(1)
            } else {
                None
            };
            let def = Glass::default();
            let slider = |id: &'static str, value: f32, range: Range, set: fn(&mut Glass, f32)| {
                ui::slider(
                    id,
                    value,
                    range,
                    true,
                    th,
                    on(st, move |d, v: f32| set(&mut d.glass, v)),
                )
            };
            out.push(
                ui::section(
                    tt.glass,
                    Some(tt.glass_hint.into()),
                    th,
                    vec![
                        ui::row(
                            tt.look,
                            None,
                            th,
                            ui::segmented(
                                "glass-look",
                                vec![tt.look_clear.into(), tt.tinted.into()],
                                look,
                                th,
                                on(st, |d, i: usize| {
                                    d.glass.tint = if i == 0 { 0.0 } else { TINTED }
                                }),
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.tint,
                            format!("{:.0} %", g.tint * 100.0),
                            Some(tt.tint_hint.into()),
                            th,
                            slider(
                                "glass-tint",
                                g.tint,
                                range(0.0, 1.0, 0.05, def.tint),
                                |g, v| g.tint = v,
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.refraction,
                            format!("{:.2}", g.refraction),
                            Some(tt.refraction_hint.into()),
                            th,
                            slider(
                                "glass-refraction",
                                g.refraction,
                                range(0.0, 2.0, 0.05, def.refraction),
                                |g, v| g.refraction = v,
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.frost,
                            format!("{:.1} px", g.frost),
                            Some(tt.frost_hint.into()),
                            th,
                            slider(
                                "glass-frost",
                                g.frost,
                                range(0.0, 8.0, 0.5, def.frost),
                                |g, v| g.frost = v,
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.fringe,
                            format!("{:.2}", g.fringe),
                            Some(tt.fringe_hint.into()),
                            th,
                            slider(
                                "glass-fringe",
                                g.fringe,
                                range(0.0, 0.2, 0.01, def.fringe),
                                |g, v| g.fringe = v,
                            ),
                        )
                        .into_any_element(),
                        ui::slider_row(
                            tt.rim,
                            format!("{:.0} %", g.rim * 100.0),
                            Some(tt.rim_hint.into()),
                            th,
                            slider(
                                "glass-rim",
                                g.rim,
                                range(0.0, 1.0, 0.05, def.rim),
                                |g, v| g.rim = v,
                            ),
                        )
                        .into_any_element(),
                        div()
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .justify_end()
                            .child(ui::button(
                                "glass-reset",
                                t().common.reset,
                                Btn::Secondary,
                                th,
                                {
                                    let set = on(st, |d, _: ()| d.glass = Glass::default());
                                    move |w, cx| set((), w, cx)
                                },
                            ))
                            .into_any_element(),
                    ],
                )
                .into_any_element(),
            );

            let fps: Vec<SharedString> = GlassFps::ALL
                .iter()
                .map(|f| match f {
                    GlassFps::Auto => tt.auto.into(),
                    GlassFps::Display => tt.display.into(),
                    f => fmt(tt.fps, &[&f.cap()]).into(),
                })
                .collect();
            out.push(
                ui::section(
                    tt.refresh,
                    Some(tt.refresh_hint.into()),
                    th,
                    vec![
                        ui::row(
                            tt.frame_rate,
                            None,
                            th,
                            ui::segmented(
                                "glass-fps",
                                fps,
                                GlassFps::ALL.iter().position(|f| *f == s.glass_fps),
                                th,
                                on(st, |d, i: usize| d.glass_fps = GlassFps::ALL[i]),
                            ),
                        )
                        .into_any_element(),
                    ],
                )
                .into_any_element(),
            );
        }

        out.push(
            ui::section(
                tt.color,
                Some(tt.color_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.accent_wallpaper,
                        Some(
                            if s.accent_from_wallpaper {
                                tt.accent_wallpaper_on
                            } else {
                                tt.accent_wallpaper_off
                            }
                            .into(),
                        ),
                        th,
                        ui::toggle(
                            "accent-wallpaper",
                            s.accent_from_wallpaper,
                            th,
                            on(st, |d, v: bool| d.accent_from_wallpaper = v),
                        ),
                    )
                    .into_any_element(),
                    ui::row(
                        tt.accent_color,
                        None,
                        th,
                        div()
                            .flex()
                            .gap(px(8.0))
                            .children(Accent::ALL.into_iter().map(|a| {
                                let set = on(st, move |d, _: ()| {
                                    d.accent = a;
                                    d.accent_from_wallpaper = false;
                                });
                                ui::swatch(
                                    ("accent", a as usize),
                                    rgb(a.rgb()).into(),
                                    !s.accent_from_wallpaper && s.accent == a,
                                    th,
                                    move |w, cx| set((), w, cx),
                                )
                                .role(gpui::Role::RadioButton)
                                .aria_label(tt.accents[a as usize])
                            })),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );
        let _ = cx;
        out
    }
}
