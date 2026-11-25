// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings, live: views read `settings.read(cx).v` and change it with
//! `Settings::set`, which notifies every observer and saves the file 400 ms
//! later.

use std::time::Duration;

use glint_settings::{DockSettings, storage};
use gpui::{Context, Task};

const AUTOSAVE: Duration = Duration::from_millis(400);

pub struct Settings {
    pub v: DockSettings,
    save: Option<Task<()>>,
}

impl Settings {
    pub fn load() -> Self {
        Self {
            v: storage::load(),
            save: None,
        }
    }

    /// Changes the settings, tells every view, saves soon.
    pub fn set(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut DockSettings)) {
        let before = self.v.clone();
        f(&mut self.v);
        if self.v == before {
            return;
        }
        cx.notify();
        let v = self.v.clone();
        self.save = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(AUTOSAVE).await;
            storage::save(&v);
        }));
    }
}
