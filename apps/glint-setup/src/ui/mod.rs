// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The installer's window: a rail of steps on the left, the screen of the
//! step on the right. The flow is `flow.rs`; the work is `engine.rs`.

mod screens;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use glint_settings::{DockSettings, DockStyle};
use glint_ui::{self as ui, Theme};
use gpui::{
    App, AppContext as _, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, div, px, rgb, size,
};

use crate::engine::{self, Installed, Options, Progress, Stage};
use crate::flow::{Args, Kind, Mode, Step};
use crate::paths;
use crate::payload::Payload;

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 500.0;

/// What the worker thread tells the window.
#[derive(Default)]
struct Shared {
    progress: Option<Progress>,
    /// Set when the work is over.
    result: Option<Result<(), String>>,
}

pub struct Setup {
    args: Args,
    mode: Mode,
    step: Step,
    th: Theme,
    version: String,
    payload: Option<Payload>,
    kind: Kind,
    installed: Option<Installed>,
    /// The folder, as typed or picked.
    dir: String,
    desktop: bool,
    start_menu: bool,
    startup: bool,
    launch: bool,
    purge: bool,
    shared: Arc<Mutex<Shared>>,
    error: Option<String>,
    /// The work is running: the window polls it.
    running: bool,
}

/// Opens the window; the process ends with it.
pub fn run(
    args: Args,
    payload: Option<Payload>,
    version: String,
    cx: &mut App,
) -> Result<(), String> {
    let setup_args = args.clone();
    let bounds = gpui::Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Opaque,
            is_resizable: false,
            focus: true,
            show: true,
            ..Default::default()
        },
        move |window, cx| {
            window.set_window_title(if setup_args.mode == Mode::Install {
                "Glint"
            } else {
                "Glint uninstall"
            });
            cx.new(|cx| Setup::new(setup_args, payload, version, cx))
        },
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

impl Setup {
    fn new(args: Args, payload: Option<Payload>, version: String, cx: &mut Context<Self>) -> Self {
        let installed = engine::installed();
        let kind = Kind::classify(installed.as_ref().map(|i| i.version.as_str()), &version);
        let dir = args
            .dir
            .clone()
            .or_else(|| installed.as_ref().map(|i| i.dir.clone()))
            .unwrap_or_else(paths::default_dir);
        let settings = DockSettings {
            dock_style: DockStyle::Black,
            ..Default::default()
        };
        let th = Theme::new(&settings, false);
        let mut setup = Self {
            mode: args.mode,
            step: args.step.unwrap_or(Step::Welcome),
            th,
            version,
            payload,
            kind,
            installed,
            dir: dir.display().to_string(),
            desktop: true,
            start_menu: true,
            // An update leaves the choice the user made.
            startup: false,
            launch: true,
            purge: args.purge,
            shared: Arc::default(),
            error: None,
            running: false,
            args,
        };
        // `/P`: no question, straight to the work.
        if setup.args.display == crate::flow::Display::Passive && setup.args.step.is_none() {
            setup.start(cx);
        }
        setup
    }

    fn options(&self) -> Options {
        Options {
            dir: PathBuf::from(self.dir.trim()),
            desktop: self.desktop,
            start_menu: self.start_menu,
            startup: if self.args.update {
                None
            } else {
                Some(self.startup)
            },
            launch: self.launch,
        }
    }

    fn go(&mut self, step: Step, cx: &mut Context<Self>) {
        self.step = step;
        cx.notify();
    }

    /// Starts the work on a thread of its own, and polls it.
    fn start(&mut self, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        self.running = true;
        self.error = None;
        self.step = Step::Progress;
        let shared = Arc::new(Mutex::new(Shared::default()));
        self.shared = shared.clone();
        let (mode, payload, version) = (self.mode, self.payload.clone(), self.version.clone());
        let (opts, purge) = (self.options(), self.purge);
        std::thread::spawn(move || {
            let mut report = |p: Progress| {
                if let Ok(mut s) = shared.lock() {
                    s.progress = Some(p);
                }
            };
            let result = match mode {
                Mode::Install => engine::install(payload.as_ref(), &version, &opts, &mut report),
                Mode::Uninstall => engine::uninstall(&opts.dir, purge, &mut report),
            };
            if let Ok(mut s) = shared.lock() {
                s.result = Some(result);
            }
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(33))
                    .await;
                let alive = this.update(cx, |s, cx| s.poll(cx)).unwrap_or(false);
                if !alive {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    /// Looks at the worker: true while it works.
    fn poll(&mut self, cx: &mut Context<Self>) -> bool {
        let result = self.shared.lock().ok().and_then(|s| s.result.clone());
        match result {
            None => {
                cx.notify();
                true
            }
            Some(result) => {
                self.running = false;
                match result {
                    Ok(()) => {
                        self.step = Step::Done;
                        // `/P`: the app comes back by itself, and this closes.
                        if self.args.display == crate::flow::Display::Passive {
                            self.finish(cx);
                        }
                    }
                    Err(e) => {
                        self.error = Some(e);
                        self.step = Step::Error;
                    }
                }
                cx.notify();
                false
            }
        }
    }

    fn progress(&self) -> Progress {
        self.shared
            .lock()
            .ok()
            .and_then(|s| s.progress)
            .unwrap_or(Progress {
                stage: Stage::Closing,
                done: 0,
                total: 1,
            })
    }

    /// The last button: starts Glint if asked, and closes.
    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.mode == Mode::Install && (self.launch || self.args.launch) {
            engine::launch(&PathBuf::from(self.dir.trim()));
        }
        cx.quit();
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let start = PathBuf::from(self.dir.trim());
        let title = glint_i18n::pick("Install Glint in", "Installer Glint dans").to_string();
        cx.spawn(async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move { glint_platform::dialog::folder(&title, Some(&start)) })
                .await;
            if let Ok(Some(folder)) = picked {
                // The folder picked is the parent: Glint gets its own in it,
                // unless the user picked one that already is Glint's.
                let folder = if folder
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("glint"))
                {
                    folder
                } else {
                    folder.join("Glint")
                };
                this.update(cx, |s, cx| {
                    s.dir = folder.display().to_string();
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.th;
        div()
            .size_full()
            .flex()
            .bg(rgb(0x1c1c1e))
            .border_1()
            .border_color(th.separator)
            .text_color(th.fg)
            .child(self.rail(&th))
            .child(
                div()
                    .flex_1()
                    // A long message wraps instead of widening the window's
                    // content past its edge.
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.title_bar(&th, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .px(px(34.0))
                            .pb(px(28.0))
                            .child(self.screen(&th, cx)),
                    ),
            )
    }
}

impl Setup {
    /// The strip at the top: it moves the window, with its two buttons.
    fn title_bar(&self, th: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let hover = th.hover;
        let button = |id: &'static str, glyph: &'static str, close: bool| {
            div()
                .id(id)
                .size(px(30.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(ui::glyph(glyph, 12.0, th.dim))
                .on_click(cx.listener(move |_, _, window, cx| {
                    if close {
                        cx.quit();
                    } else {
                        window.minimize_window();
                    }
                }))
        };
        div()
            .id("title-bar")
            .h(px(44.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(2.0))
            .pr(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .child(button("minimize", "minimize", false))
            .child(button("close", "window-close", true))
    }
}
