// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The installer. Arguments: see `flow::Args`.

#![windows_subsystem = "windows"]

use glint_setup::flow::Args;
use glint_setup::payload::Payload;
use glint_setup::{VERSION, running_from_install, silent, ui, wants_window};

fn main() {
    let mut args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            fail(&e);
            return;
        }
    };
    // The uninstaller kept in the install folder uninstalls, whatever it is given.
    if running_from_install().is_some() {
        args.mode = glint_setup::flow::Mode::Uninstall;
    }
    let language = args
        .lang
        .as_deref()
        .map(glint_i18n::Language::from_code)
        .unwrap_or(glint_i18n::Language::System);
    glint_i18n::set_language(language);
    let payload = match Payload::from_current_exe() {
        Ok(p) => p,
        Err(e) => {
            fail(&e.to_string());
            return;
        }
    };
    if !wants_window(&args) {
        std::process::exit(silent(&args, payload.as_ref()));
    }
    gpui_platform::application()
        .with_assets(glint_assets::Assets)
        .run(move |cx| {
            let _ = cx.text_system().add_fonts(glint_assets::fonts());
            if let Err(e) = ui::run(args, payload, VERSION.to_string(), cx) {
                fail(&e);
                cx.quit();
            }
        });
}

/// The subsystem has no console: a message box says it.
fn fail(message: &str) {
    glint_platform::dialog::alert(message);
}
