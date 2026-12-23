// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The colours of the theme in use.

use glint_desktop::accent;

use crate::access::{self, Palette};
use glint_settings::{DockSettings, DockStyle};
use gpui::{Hsla, hsla, rgb};

/// The colours of the theme in use: tokens.ts's light and dark sets, and
/// the dock's tint per style (dark, white, Clear).
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// `--c-text`.
    pub fg: Hsla,
    /// `--c-text-secondary`.
    pub dim: Hsla,
    /// `--c-text-tertiary`.
    pub faint: Hsla,
    /// `--c-card`: Settings' groups, gallery cards.
    pub fill: Hsla,
    /// `--c-fill-strong`: tracks, the toggle off.
    pub strong: Hsla,
    /// `--c-fill`: hover, secondary buttons, the close button.
    pub hover: Hsla,
    /// `--c-divider`.
    pub separator: Hsla,
    /// `--c-separator`: the bar's separator line.
    pub line: Hsla,
    /// `--c-field`: segmented controls, search fields.
    pub field: Hsla,
    /// `--c-surface`: a widget's tile, Settings' sidebar, the selected segment.
    pub surface: Hsla,
    /// `--c-surface-stroke`.
    pub surface_stroke: Hsla,
    /// Behind a menu or panel (over the glass, or an opaque pane).
    pub tint: Hsla,
    /// Behind the bar.
    pub pill: Hsla,
    /// The bar's and panels' hairline.
    pub stroke: Hsla,
    /// The apps cluster's tray in the edit mode (`--c-fill`).
    pub tile: Hsla,
    /// `--c-dot-on`: the running dot.
    pub dot: Hsla,
    pub accent: Hsla,
    /// System colours (tokens.ts `sys`).
    pub red: Hsla,
    pub green: Hsla,
    pub orange: Hsla,
    pub blue: Hsla,
    pub teal: Hsla,
    pub yellow: Hsla,
    pub indigo: Hsla,
    pub purple: Hsla,
    pub pink: Hsla,
    pub mint: Hsla,
    pub cyan: Hsla,
    pub brown: Hsla,
    /// `--c-clock-black`.
    pub black: Hsla,
    /// `--c-tip`: the charts' bubbles.
    pub tip: Hsla,
    /// `--c-fill-tertiary`: the panels' cards.
    pub card: Hsla,
    /// `--c-fill-secondary`: a card hovered or chosen.
    pub card_hover: Hsla,
    /// `--c-popover`: menus over a panel.
    pub popover: Hsla,
    pub light: bool,
    /// Widgets are drawn on tiles.
    pub tiles: bool,
}

pub(crate) const WHITE: Hsla = Hsla {
    h: 0.0,
    s: 0.0,
    l: 1.0,
    a: 1.0,
};

fn rgba(hex: u32, a: f32) -> Hsla {
    let mut c: Hsla = rgb(hex).into();
    c.a = a;
    c
}

impl Theme {
    /// The theme of the settings, as Windows lets it be: with a contrast
    /// theme or no transparency effects, no glass, and with a contrast theme
    /// the system's own colours.
    pub fn new(s: &DockSettings, glass: bool) -> Self {
        let now = access::get();
        let theme = Self::designed(s, glass && !access::flat());
        match now.contrast {
            Some(p) => theme.contrasted(p),
            None => theme,
        }
    }

    /// A contrast theme (Settings › Accessibility › Contrast themes): the
    /// system's colours, a visible edge on everything (a.11y.css `forced-colors`).
    fn contrasted(self, p: Palette) -> Self {
        let c = |hex: u32| -> Hsla { rgb(hex).into() };
        let (canvas, text) = (c(p.window), c(p.window_text));
        let light = canvas.l > 0.5;
        // What the text shows over the canvas, for a hover or a track.
        let veil = |a: f32| Hsla { a, ..text };
        Self {
            fg: text,
            dim: text,
            faint: c(p.gray_text),
            fill: canvas,
            strong: c(p.gray_text),
            hover: veil(0.28),
            separator: text,
            line: text,
            field: c(p.button_face),
            surface: canvas,
            surface_stroke: text,
            tint: canvas,
            pill: canvas,
            stroke: text,
            tile: veil(0.28),
            dot: text,
            accent: c(p.highlight),
            tip: canvas,
            card: canvas,
            card_hover: veil(0.28),
            popover: canvas,
            light,
            ..self
        }
    }

    fn designed(s: &DockSettings, glass: bool) -> Self {
        let light = s.dock_style == DockStyle::White;
        let accent_rgb = if s.accent_from_wallpaper {
            accent::wallpaper_accent(light).unwrap_or(s.accent.rgb())
        } else {
            s.accent.rgb()
        };
        let accent: Hsla = rgb(accent_rgb).into();
        let w = |a: f32| hsla(0.0, 0.0, 1.0, a);
        let k = |a: f32| hsla(0.0, 0.0, 0.0, a);
        if light {
            return Self {
                fg: k(0.85),
                dim: k(0.5),
                faint: k(0.26),
                fill: rgba(0xe8e8ec, 0.75),
                strong: k(0.16),
                hover: k(0.10),
                separator: k(0.10),
                line: rgba(0x3c3c43, 0.24),
                field: rgba(0x767680, 0.12),
                surface: w(0.78),
                surface_stroke: k(0.06),
                // No glass under the white theme: nothing to see through.
                tint: rgba(0xf6f6f8, 0.98),
                pill: w(0.97),
                stroke: k(0.10),
                tile: k(0.10),
                dot: k(0.72),
                accent,
                red: rgb(0xff383c).into(),
                green: rgb(0x34c759).into(),
                orange: rgb(0xff8d28).into(),
                blue: rgb(0x0088ff).into(),
                teal: rgb(0x00c3d0).into(),
                yellow: rgb(0xffcc00).into(),
                indigo: rgb(0x6155f5).into(),
                purple: rgb(0xcb30e0).into(),
                pink: rgb(0xff2d55).into(),
                mint: rgb(0x00c8b3).into(),
                cyan: rgb(0x00c0e8).into(),
                brown: rgb(0xac7f5e).into(),
                black: rgb(0x0b0b0c).into(),
                tip: rgba(0xf6f6f8, 0.97),
                card: k(0.05),
                card_hover: k(0.08),
                popover: rgba(0xfafafc, 0.98),
                light,
                tiles: true,
            };
        }
        // Dark set; the tint depends on the style.
        let tint = s.glass.tint;
        let (panel, pill) = match s.dock_style {
            // Clear: tokens.ts mixes rgba(0,0,0,.1) toward rgba(12,12,14,.78)
            // by the glass tint; panels carry text, so a darker start.
            DockStyle::Clear if glass => (
                rgba(0x222226, 0.62 + tint * 0.3),
                rgba(0x0c0c0e, 0.10 + tint * 0.68),
            ),
            // Dark ("black"), or Clear without the glass.
            _ => (rgba(0x141416, 0.985), rgba(0x0e0e10, 0.97)),
        };
        Self {
            fg: w(0.85),
            dim: w(0.55),
            faint: w(0.25),
            fill: w(0.07),
            strong: w(0.16),
            hover: w(0.10),
            separator: w(0.10),
            line: rgba(0xebebf5, 0.22),
            field: rgba(0x767680, 0.24),
            surface: w(0.075),
            surface_stroke: w(0.07),
            tint: panel,
            pill,
            stroke: w(0.12),
            tile: w(0.10),
            dot: w(0.78),
            accent,
            red: rgb(0xff4245).into(),
            green: rgb(0x30d158).into(),
            orange: rgb(0xff9230).into(),
            blue: rgb(0x0091ff).into(),
            teal: rgb(0x00d2e0).into(),
            yellow: rgb(0xffd600).into(),
            indigo: rgb(0x6d7cff).into(),
            purple: rgb(0xdb34f2).into(),
            pink: rgb(0xff375f).into(),
            mint: rgb(0x00dac3).into(),
            cyan: rgb(0x3cd3fe).into(),
            brown: rgb(0xb78a66).into(),
            black: rgb(0x000000).into(),
            tip: rgba(0x2c2c2e, 0.97),
            card: w(0.05),
            card_hover: w(0.08),
            popover: rgba(0x1e1e20, 0.98),
            light,
            tiles: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glint_platform::access::Access;

    #[test]
    fn a_contrast_theme_is_the_systems_own_and_opaque() {
        let before = access::get();
        let p = Palette {
            window: 0x000000,
            window_text: 0xffffff,
            highlight: 0x1aebff,
            highlight_text: 0x000000,
            button_face: 0x000000,
            button_text: 0xffffff,
            gray_text: 0x3ff23f,
        };
        access::set(Access {
            contrast: Some(p),
            ..before
        });
        let t = Theme::new(&DockSettings::default(), true);
        assert_eq!(t.pill.a, 1.0);
        assert_eq!(t.popover.a, 1.0);
        assert_eq!(t.fg, Hsla::from(rgb(0xffffff)));
        assert_eq!(t.accent, Hsla::from(rgb(0x1aebff)));
        assert!(!t.light);
        access::set(before);
    }

    #[test]
    fn without_transparency_the_glass_look_goes() {
        let before = access::get();
        let s = DockSettings {
            dock_style: DockStyle::Clear,
            ..Default::default()
        };
        let glassy = Theme::new(&s, true);
        access::set(Access {
            transparency: false,
            ..before
        });
        let flat = Theme::new(&s, true);
        assert!(
            flat.pill.a > glassy.pill.a,
            "{} {}",
            flat.pill.a,
            glassy.pill.a
        );
        access::set(before);
    }
}
