// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Animations: how smooth, how much, how fast.

use gpui::{AnyElement, Context, IntoElement, SharedString};

use glint_i18n::{fmt, pick, t};
use glint_settings::{
    DockSettings, DockStyle, DockTiming, FrameRate, Genie, GenieMethod, GlassFps,
};
use glint_ui::{self as ui, Theme};

use super::{SettingsPanel, on};
use crate::previews::range;

impl SettingsPanel {
    pub(super) fn animations(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        let rates: Vec<SharedString> = FrameRate::ALL
            .iter()
            .map(|r| match r.cap() {
                0 => "VSync".into(),
                fps => fps.to_string().into(),
            })
            .collect();
        out.push(
            ui::section(
                tt.smoothness,
                Some(tt.smoothness_hint.into()),
                th,
                vec![
                    ui::row(
                        tt.frame_rate,
                        None,
                        th,
                        ui::segmented(
                            "frame-rate",
                            rates,
                            FrameRate::ALL.iter().position(|r| *r == s.frame_rate),
                            th,
                            on(st, |d, i: usize| d.frame_rate = FrameRate::ALL[i]),
                        ),
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        );

        // The desktop behind the glass, with Clear Glass.
        if s.dock_style == DockStyle::Clear {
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
                pick("Minimized windows", "Fenêtres réduites"),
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
                ],
            )
            .into_any_element(),
        );
        let _ = cx;
        out
    }
}
