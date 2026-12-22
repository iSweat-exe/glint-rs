// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings, applied.

use glint_settings::GenieMethod;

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
        if before
            .as_ref()
            .is_none_or(|b| b.capture_fps() != s.capture_fps() || b.frame_rate != s.frame_rate)
        {
            // GLINT_GLASS_FPS (0 = every refresh) wins over the setting.
            let env = std::env::var("GLINT_GLASS_FPS")
                .ok()
                .and_then(|v| v.parse().ok());
            glass::set_fps(env.unwrap_or(s.capture_fps()));
            glass::set_motion_fps(s.frame_rate.cap());
            glint_ui::frames::set_cap(s.frame_rate.cap());
        }
        if changed_genie(before.as_ref(), &s) {
            glint_genie::set_dll(s.genie_method == GenieMethod::Dll);
            glint_genie::set_duration(s.genie.duration_ms().map(Duration::from_millis));
        }
        // At launch too.
        if changed(|d| d.hide_native_taskbar) {
            shell::set_hide_taskbar(s.hide_native_taskbar);
        }
        glint_online::weather::set_place(s.weather_place.as_ref().map(|p| {
            glint_online::weather::Place {
                name: p.name.clone(),
                lat: p.lat,
                lon: p.lon,
            }
        }));
        glint_online::accounts::configure(&s.osu_user, &s.posthog_project, s.posthog_eu);
        glint_online::ai_usage::set_live(s.claude_consented(), s.claude_live);
        glint_online::ai_usage::set_usage_command(s.claude_usage_command);
        glint_online::ai_usage::set_desktop_cache(s.claude_desktop_cache);
        glint_media::playback::set_sources(&s.media_sources);
        let m = extras::metrics(&s);
        let top = s.position == Position::Top;
        if m != self.m || top != self.top {
            let before = std::mem::replace(&mut self.m, m);
            // Their places were those of the bar before. The settings stay
            // open, and move with it: its size is being set in them.
            if top == self.top && self.open_menu() == Some(MenuKind::Settings) {
                self.move_menus(before);
            } else {
                self.close_menus(cx);
            }
            if top != self.top {
                self.top = top;
                // From the other edge.
                self.work = None;
                if self.slide.target() != 0.0 {
                    self.slide = Slide::still(self.away());
                    glass::set_slide(self.slide);
                }
            }
        }
        let layout = layout::slots(&s);
        if layout != self.layout {
            // A widget just added, or resized, comes in view.
            let new = layout.iter().find(|s| !self.layout.contains(s));
            if let Some(Slot::Widget(w)) = new {
                self.reveal = Some(Item::Widget(*w));
            }
            self.layout = layout;
            if self.drag.is_none() {
                self.shifts.clear();
            }
        }
        if before.as_ref().is_none_or(|b| b.pins != s.pins) {
            let apps = bar::bar_apps(s.pins.as_deref().unwrap_or_default());
            self.set_apps(apps);
        }
        let menu_bar = s.menu_bar;
        let mascot = (s.mascot.clone(), s.mascot_size);
        self.applied = Some(s);
        self.apply_menu_bar(menu_bar, cx);
        self.apply_mascot(mascot.0, mascot.1.pixel(), cx);
        cx.notify();
    }

    /// Changes the settings (the dock's layout).
    pub(super) fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut DockSettings)) {
        self.settings.update(cx, |s, cx| s.set(cx, f));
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

fn changed_genie(before: Option<&DockSettings>, now: &DockSettings) -> bool {
    before.is_none_or(|b| (b.genie, b.genie_method) != (now.genie, now.genie_method))
}
