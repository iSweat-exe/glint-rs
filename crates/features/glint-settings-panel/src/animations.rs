// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › Animations: how smooth, how much, how fast.

use gpui::Context;

use glint_i18n::{fmt, pick, t};
use glint_settings::{
    DockSettings, DockStyle, DockTiming, FrameRate, Genie, GenieMethod, GlassFps,
};
use glint_ui::{self as ui, Theme};

use super::{SettingsPanel, on};
use crate::catalog::Key;
use crate::kit::{Choice, Item, group};
use crate::previews::range;

impl SettingsPanel {
    pub(super) fn animations(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<Item> {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let mut out = Vec::new();

        out.push(
            self.card(Key::FrameRate, None, th).choices(
                FrameRate::ALL.iter().position(|r| *r == s.frame_rate),
                FrameRate::ALL
                    .iter()
                    .map(|r| match r.cap() {
                        0 => Choice::text("VSync").note(pick("the screen's", "celle de l'écran")),
                        fps => Choice::text(fps.to_string()).note(pick("a second", "par seconde")),
                    })
                    .collect(),
                on(st, |d, i: usize| d.frame_rate = FrameRate::ALL[i]),
            ),
        );

        // The desktop behind the glass, with Clear Glass.
        let clear_only = (s.dock_style != DockStyle::Clear).then(|| {
            pick(
                "Only with the Clear Glass theme.",
                "Seulement avec le thème Clear Glass.",
            )
        });
        out.push(
            self.card(Key::GlassFps, clear_only, th).choices(
                GlassFps::ALL.iter().position(|f| *f == s.glass_fps),
                GlassFps::ALL
                    .iter()
                    .map(|f| match f {
                        GlassFps::Auto => Choice::text(tt.auto),
                        GlassFps::Display => Choice::text(tt.display),
                        f => Choice::text(fmt(tt.fps, &[&f.cap()])),
                    })
                    .collect(),
                on(st, |d, i: usize| d.glass_fps = GlassFps::ALL[i]),
            ),
        );

        out.push(group(tt.magnification, th));
        let m = s.magnification;
        out.push(
            self.card(Key::Magnification, None, th)
                .switch(m.enabled, on(st, |d, v: bool| d.magnification.enabled = v)),
        );
        let off = (!m.enabled).then(|| {
            pick(
                "Turn magnification on to set its size.",
                "Activez le grossissement pour régler sa taille.",
            )
        });
        let usual = 1.6;
        out.push(self.card(Key::MagnificationSize, off, th).slider(
            format!("{:.2}×", m.size),
            (m.size - usual).abs() > 0.001,
            {
                let back = on(st, move |d, _: ()| d.magnification.size = usual);
                move |w, cx| back((), w, cx)
            },
            ui::slider(
                "magnify-size",
                m.size,
                range(1.2, 2.0, 0.05, usual),
                m.enabled,
                th,
                on(st, |d, v: f32| d.magnification.size = v),
            ),
        ));

        out.push(group(pick("Dock speed", "Vitesse du dock"), th));
        let timing = s.timing;
        let normal = DockTiming::default();
        let mut time = |key: Key,
                        id: &'static str,
                        value: u32,
                        (max, usual): (u32, u32),
                        set: fn(&mut DockTiming, u32)| {
            out.push(self.card(key, None, th).slider(
                format!("{value} ms"),
                value != usual,
                {
                    let back = on(st, move |d, _: ()| set(&mut d.timing, usual));
                    move |w, cx| back((), w, cx)
                },
                ui::slider(
                    id,
                    value as f32,
                    range(0.0, max as f32, 10.0, usual as f32),
                    true,
                    th,
                    on(st, move |d, v: f32| set(&mut d.timing, v.round() as u32)),
                ),
            ));
        };
        time(
            Key::RiseTime,
            "dock-rise",
            timing.rise_ms,
            (DockTiming::MAX_SLIDE_MS, normal.rise_ms),
            |t, v| t.rise_ms = v,
        );
        time(
            Key::SinkTime,
            "dock-sink",
            timing.sink_ms,
            (DockTiming::MAX_SLIDE_MS, normal.sink_ms),
            |t, v| t.sink_ms = v,
        );
        time(
            Key::HideDelay,
            "dock-delay",
            timing.hide_delay_ms,
            (DockTiming::MAX_DELAY_MS, normal.hide_delay_ms),
            |t, v| t.hide_delay_ms = v,
        );

        out.push(group(pick("Minimized windows", "Fenêtres réduites"), th));
        out.push(
            self.card(Key::Genie, None, th).choices(
                Genie::ALL.iter().position(|v| *v == s.genie),
                Genie::ALL
                    .iter()
                    .zip([
                        pick("Off", "Aucun"),
                        pick("Fast", "Rapide"),
                        tt.normal,
                        pick("Slow", "Lent"),
                    ])
                    .map(|(g, label)| match g.duration_ms() {
                        Some(ms) => Choice::text(label).note(format!("{ms} ms")),
                        None => Choice::text(label).note("—"),
                    })
                    .collect(),
                on(st, |d, i: usize| d.genie = Genie::ALL[i]),
            ),
        );
        let no_genie = (s.genie == Genie::Off).then(|| {
            pick(
                "Turn the genie effect on to choose its method.",
                "Activez l'effet génie pour choisir sa méthode.",
            )
        });
        out.push(self.card(Key::GenieMethod, no_genie, th).choices(
            GenieMethod::ALL.iter().position(|v| *v == s.genie_method),
            vec![
                Choice::text("DLL").note(pick("smoothest", "le plus fluide")),
                Choice::text("Standard").note(pick("loads nothing", "ne charge rien")),
            ],
            on(st, |d, i: usize| d.genie_method = GenieMethod::ALL[i]),
        ));
        let _ = cx;
        out
    }
}
