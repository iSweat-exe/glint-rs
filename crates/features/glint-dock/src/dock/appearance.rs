// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings, applied.

use super::*;

impl Dock {
    /// Applies what changed in the settings: the glass's look and frame
    /// rate and the language here, the shell's switches through the services.
    pub(super) fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let s = self.settings.read(cx).v.clone();
        let before = self.applied.take();
        let changed = |f: fn(&DockSettings) -> bool| before.as_ref().is_none_or(|b| f(b) != f(&s));
        glint_i18n::set_language(s.language);
        if before.as_ref().is_none_or(|b| b.glass != s.glass) {
            glass::set_look(glass_look(&s.glass));
        }
        if before.as_ref().is_none_or(|b| b.glass_fps != s.glass_fps) {
            // GLINT_GLASS_FPS (0 = every refresh) wins over the setting.
            let env = std::env::var("GLINT_GLASS_FPS")
                .ok()
                .and_then(|v| v.parse().ok());
            glass::set_fps(env.unwrap_or(s.glass_fps.cap()));
        }
        // At launch too.
        if changed(|d| d.hide_native_taskbar) {
            shell::set_hide_taskbar(s.hide_native_taskbar);
        }
        if before.is_some() {
            // Not ported yet: changes only.
            if changed(|d| d.reserve_space) {
                shell::set_reserve(s.reserve_space);
            }
            if changed(|d| d.follow_screen) {
                shell::set_follow(s.follow_screen);
            }
            if before
                .as_ref()
                .is_some_and(|b| b.bar_size != s.bar_size || b.position != s.position)
            {
                log::info!(
                    "dock: bar size and position are saved, not applied yet (the pill is fixed)"
                );
            }
        }
        self.applied = Some(s);
    }

    pub(super) fn theme(&self, cx: &App) -> Theme {
        Theme::new(&self.settings.read(cx).v, self.glass.is_some())
    }
}

/// The glass's look: the designed one (`glint_glass::optics`) with the settings' sliders.
fn glass_look(g: &Glass) -> glass::Look {
    let d = glass::optics::clear_glass();
    glass::Look {
        bezel: d.bezel,
        refraction: d.refraction * g.refraction,
        dispersion: g.fringe,
        blur: g.frost,
        specular_opacity: g.rim,
        specular_saturation: d.specular_saturation,
        light_angle: d.light_angle,
        profile: d.profile,
    }
}
