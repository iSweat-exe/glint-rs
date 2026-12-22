// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Appearance.

use gpui::{Context, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb};

use glint_i18n::{pick, t};
use glint_settings::{Accent, DockSettings, DockStyle, Glass, TINTED};
use glint_ui::{self as ui, Range, Theme};

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item, group};
use crate::previews::*;

impl SettingsPanel {
    pub(super) fn appearance(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<Item> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        let styles = [
            (DockStyle::White, tt.white),
            (DockStyle::Black, tt.dark),
            (DockStyle::Clear, tt.clear),
        ];
        out.push(
            self.card(Key::Theme, None, th).choices(
                styles.iter().position(|(v, _)| *v == s.dock_style),
                styles
                    .into_iter()
                    .map(|(style, label)| Choice::drawn(label, style_preview(style)))
                    .collect(),
                on(st, move |d, i: usize| d.dock_style = styles[i].0),
            ),
        );

        out.push(group(tt.glass, th));
        let clear_only = (s.dock_style != DockStyle::Clear).then(|| {
            pick(
                "Only with the Clear Glass theme.",
                "Seulement avec le thème Clear Glass.",
            )
        });
        let g = s.glass;
        let look = if g.tint == 0.0 {
            Some(0)
        } else if g.tint == TINTED {
            Some(1)
        } else {
            None
        };
        out.push(self.card(Key::GlassLook, clear_only, th).choices(
            look,
            vec![Choice::text(tt.look_clear), Choice::text(tt.tinted)],
            on(st, |d, i: usize| {
                d.glass.tint = if i == 0 { 0.0 } else { TINTED }
            }),
        ));
        let def = Glass::default();
        // A glass figure's card: its value, a slider, and back to the usual.
        let mut figure = |key: Key,
                          id: &'static str,
                          shown: String,
                          value: f32,
                          (limits, usual): (Range, f32),
                          set: fn(&mut Glass, f32)| {
            let moved = (value - usual).abs() > 0.001;
            out.push(self.card(key, clear_only, th).slider(
                shown,
                moved,
                {
                    let back = on(st, move |d, _: ()| set(&mut d.glass, usual));
                    move |w, cx| back((), w, cx)
                },
                ui::slider(
                    id,
                    value,
                    limits,
                    clear_only.is_none(),
                    th,
                    on(st, move |d, v: f32| set(&mut d.glass, v)),
                ),
            ));
        };
        figure(
            Key::GlassTint,
            "glass-tint",
            format!("{:.0} %", g.tint * 100.0),
            g.tint,
            (range(0.0, 1.0, 0.05, def.tint), def.tint),
            |g, v| g.tint = v,
        );
        figure(
            Key::GlassRefraction,
            "glass-refraction",
            format!("{:.2}", g.refraction),
            g.refraction,
            (range(0.0, 2.0, 0.05, def.refraction), def.refraction),
            |g, v| g.refraction = v,
        );
        figure(
            Key::GlassFrost,
            "glass-frost",
            format!("{:.1} px", g.frost),
            g.frost,
            (range(0.0, 8.0, 0.5, def.frost), def.frost),
            |g, v| g.frost = v,
        );
        figure(
            Key::GlassFringe,
            "glass-fringe",
            format!("{:.2}", g.fringe),
            g.fringe,
            (range(0.0, 0.2, 0.01, def.fringe), def.fringe),
            |g, v| g.fringe = v,
        );
        figure(
            Key::GlassRim,
            "glass-rim",
            format!("{:.0} %", g.rim * 100.0),
            g.rim,
            (range(0.0, 1.0, 0.05, def.rim), def.rim),
            |g, v| g.rim = v,
        );

        out.push(group(tt.color, th));
        out.push(self.card(Key::AccentFromWallpaper, None, th).switch(
            s.accent_from_wallpaper,
            on(st, |d, v: bool| d.accent_from_wallpaper = v),
        ));
        out.push(
            self.card(Key::AccentColor, None, th)
                .block(
                    div()
                        .flex()
                        .gap(px(12.0))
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
                ),
        );
        let _ = cx;
        out
    }
}
