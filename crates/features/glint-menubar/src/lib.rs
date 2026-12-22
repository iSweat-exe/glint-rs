// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar at the top of the screen, as macOS has one: Glint's menu and the
//! app in front on the left; the notification icons, the network, the sound,
//! the battery, the keyboard's language and the clock on the right.
//!
//! Its window is taller than the bar, clipped to what it shows: the bar, and
//! the menu while it is open. Its strip of the screen is reserved, so that
//! maximized windows stop under it; a full screen app hides it.

#![forbid(unsafe_code)]

use std::time::Duration;

use glint_desktop::shell::{self, Edge};
use glint_desktop::tray;
use glint_host::{MenuKind, Settings};
use glint_i18n::{pick, t};
use glint_platform::{self as win, HWND, RECT};
use glint_ui::{self as ui, Theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Render, ScrollDelta, ScrollEvent, SharedString,
    StatefulInteractiveElement, Styled, Task, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, div, px,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// The bar's height, logical px.
pub const HEIGHT: f32 = 30.0;
/// The window's: the bar and the room of its menu.
const WINDOW_HEIGHT: f32 = 300.0;
const MENU_WIDTH: f32 = 240.0;
const MENU_ROW: f32 = 30.0;
/// Notification icons shown.
const TRAY: usize = 8;
const TICK: Duration = Duration::from_millis(100);

/// Opens one of the dock's menus (Settings).
type OpenMenu = Box<dyn Fn(MenuKind, &mut App)>;

/// The open bar; dropped by `close`.
pub struct MenuBar(WindowHandle<View>);

/// Opens the bar on the primary screen.
pub fn open(settings: Entity<Settings>, menus: OpenMenu, cx: &mut App) -> Option<MenuBar> {
    let display = cx.primary_display()?;
    let mut bounds: Bounds<gpui::Pixels> = display.bounds();
    bounds.size.height = px(WINDOW_HEIGHT);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: Some(display.id()),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            focus: false,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| View::new(settings, menus, window, cx)),
    )
    .map_err(|e| log::warn!("menu bar: {e:#}"))
    .ok()
    .map(MenuBar)
}

impl MenuBar {
    pub fn close(self, cx: &mut App) {
        shell::reserve_top(None);
        let _ = self.0.update(cx, |_, window, _| window.remove_window());
    }
}

/// What the tick watches: the bar is drawn again when it changes.
#[derive(Clone, PartialEq, Default)]
struct Seen {
    app: String,
    minute: (u16, u16),
    data: u64,
}

struct View {
    hwnd: HWND,
    settings: Entity<Settings>,
    menus: OpenMenu,
    /// Glint's menu is open.
    menu: bool,
    /// The button was down at the last tick.
    pressed: bool,
    seen: Seen,
    hidden: bool,
    /// Behind the topmost windows while a window is dragged: Windows' snap
    /// layouts open at the top of the screen.
    behind: bool,
    /// The region last given to the window.
    region: Vec<(RECT, i32)>,
    _tick: Task<()>,
}

/// The name of the app in front; `None` for Glint's own windows.
fn front_app() -> Option<String> {
    let front = win::foreground();
    if front == 0 {
        return Some(String::new());
    }
    let pid = win::process::of_window(win::hwnd(front));
    if pid == std::process::id() {
        return None;
    }
    let path = win::process::exe(pid)?;
    Some(if path.to_lowercase().ends_with("\\explorer.exe") {
        pick("File Explorer", "Explorateur de fichiers").to_string()
    } else {
        win::process::display_name(&path)
    })
}

fn minute() -> (u16, u16) {
    let (.., hour, minute) = win::time::local_now();
    (hour, minute)
}

/// "Tue 22 Dec  11:42".
fn clock() -> String {
    let (_, month, day, weekday, hour, minute) = win::time::local_now();
    let c = &t().common;
    let month: String = c.months[usize::from(month.clamp(1, 12) - 1)]
        .chars()
        .take(3)
        .collect();
    format!(
        "{} {day} {month}  {hour:02}:{minute:02}",
        c.weekdays[usize::from(weekday.min(6))]
    )
}

impl View {
    fn new(
        settings: Entity<Settings>,
        menus: OpenMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hwnd = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
            _ => HWND::default(),
        };
        win::prepare_overlay(hwnd);
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let tick = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if this
                    .update_in(cx, |bar, window, cx| bar.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let mut bar = Self {
            hwnd,
            settings,
            menus,
            menu: false,
            pressed: false,
            seen: Seen::default(),
            hidden: false,
            behind: false,
            region: Vec::new(),
            _tick: tick,
        };
        bar.place(window);
        bar
    }

    /// At the top of its screen, its strip reserved and its window clipped.
    fn place(&mut self, window: &mut Window) {
        let Some(now) = win::window_rect(self.hwnd) else {
            return;
        };
        let Some(monitor) = win::monitor_at((now.left + now.right) / 2, now.top + 1) else {
            return;
        };
        let k = window.scale_factor();
        let screen = monitor.rect;
        let wanted = RECT {
            bottom: screen.top + (WINDOW_HEIGHT * k).round() as i32,
            ..screen
        };
        // The client area goes to the screen's edges: the window has an
        // invisible frame around it.
        let client = win::client_rect(self.hwnd).unwrap_or(now);
        let (dx, dy) = (client.left - now.left, client.top - now.top);
        if (client.left, client.top, client.right, client.bottom)
            != (wanted.left, wanted.top, wanted.right, wanted.bottom)
        {
            let to = RECT {
                left: wanted.left - dx,
                top: wanted.top - dy,
                right: wanted.right + (now.right - client.right),
                bottom: wanted.bottom + (now.bottom - client.bottom),
            };
            win::move_to(self.hwnd, to);
            self.region.clear();
            // Drawn again at its new width.
            window.refresh();
        }
        let bar = RECT {
            bottom: screen.top + (HEIGHT * k).round() as i32,
            ..screen
        };
        shell::reserve_top(Some(shell::strip(Edge::Top, screen, bar)));

        // In the window's own coordinates.
        let width = screen.right - screen.left;
        let mut region = vec![(
            RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: (HEIGHT * k).round() as i32,
            },
            0,
        )];
        if self.menu {
            region.push((
                RECT {
                    left: (6.0 * k) as i32,
                    top: (HEIGHT * k).round() as i32,
                    right: ((6.0 + MENU_WIDTH) * k) as i32,
                    bottom: (WINDOW_HEIGHT * k) as i32,
                },
                (10.0 * k) as i32,
            ));
        }
        // The region is the window's, frame included.
        for (part, _) in &mut region {
            part.left += dx;
            part.right += dx;
            part.top += dy;
            part.bottom += dy;
        }
        if region != self.region {
            win::set_region(self.hwnd, win::region(&region));
            self.region = region;
        }
    }

    /// The cursor is on the bar or on its open menu.
    fn under_cursor(&self, window: &Window) -> bool {
        let (Some(p), Some(w)) = (win::cursor(), win::client_rect(self.hwnd)) else {
            return false;
        };
        let k = window.scale_factor();
        let (x, y) = ((p.x - w.left) as f32 / k, (p.y - w.top) as f32 / k);
        (x >= 0.0 && (0.0..HEIGHT).contains(&y))
            || (self.menu && (6.0..6.0 + MENU_WIDTH).contains(&x) && y < WINDOW_HEIGHT)
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let screen = win::window_rect(self.hwnd)
            .and_then(|w| win::monitor_at((w.left + w.right) / 2, w.top + 1));
        let full_screen = screen.is_some_and(|m| win::cover::full_screen(m.rect));
        if full_screen != self.hidden {
            self.hidden = full_screen;
            self.menu = false;
            win::set_visible(self.hwnd, !full_screen);
        }
        if self.hidden {
            return;
        }
        let dragged = win::window_dragged();
        if dragged != self.behind {
            self.behind = dragged;
            self.menu &= !dragged;
            win::set_topmost(self.hwnd, !dragged);
            cx.notify();
        }
        // A press elsewhere closes the menu.
        let pressed = win::mouse_button_down();
        if self.menu && pressed && !self.pressed && !self.under_cursor(window) {
            self.menu = false;
            cx.notify();
        }
        self.pressed = pressed;
        self.place(window);
        // Asked for, the services keep reading; a change is then seen below.
        let _ = (
            glint_media::audio::output(),
            glint_system::hardware::snapshot(),
            glint_controls::controls(),
            tray::items(),
        );
        let seen = Seen {
            app: front_app().unwrap_or_else(|| self.seen.app.clone()),
            minute: minute(),
            data: glint_core::feed::version(),
        };
        if seen != self.seen {
            self.seen = seen;
            cx.notify();
        }
    }

    fn theme(&self, cx: &App) -> Theme {
        Theme::new(&self.settings.read(cx).v, false)
    }

    /// Glint's menu, under its button.
    fn menu_list(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        type Run = fn(&mut View, &mut App);
        let entries: [(&'static str, Run); 5] = [
            (
                pick("Glint Settings…", "Réglages de Glint…"),
                |bar, cx| {
                    (bar.menus)(MenuKind::Settings, cx);
                },
            ),
            (pick("Show desktop", "Afficher le bureau"), |_, _| {
                glint_controls::show_desktop();
            }),
            (
                pick("Notification centre", "Centre de notifications"),
                |_, _| {
                    glint_controls::notifications();
                },
            ),
            (pick("Task Manager", "Gestionnaire des tâches"), |_, _| {
                win::process::open("taskmgr.exe");
            }),
            (pick("Lock", "Verrouiller"), |_, _| {
                glint_controls::lock();
            }),
        ];
        let hover = th.hover;
        div()
            .absolute()
            .left(px(6.0))
            .top(px(HEIGHT + 2.0))
            .w(px(MENU_WIDTH))
            .p(px(6.0))
            .rounded(px(10.0))
            .bg(th.tint)
            .border_1()
            .border_color(th.stroke)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(MENU_ROW))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .child(ui::text(
                        format!("Glint {}", glint_core::product::VERSION),
                        12.0,
                        th.dim,
                    )),
            )
            .children(entries.into_iter().enumerate().map(|(i, (label, run))| {
                div()
                    .id(("menu-bar-entry", i))
                    .h(px(MENU_ROW))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(ui::text(label, 13.0, th.fg))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.menu = false;
                        run(bar, cx);
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }
}

/// A clickable part of the bar.
fn item(id: impl Into<SharedString>, th: &Theme) -> gpui::Stateful<gpui::Div> {
    let hover = th.hover;
    div()
        .id(id.into())
        .h(px(HEIGHT - 6.0))
        .px(px(6.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.theme(cx);
        let audio = glint_media::audio::output();
        let battery = glint_system::hardware::snapshot().and_then(|s| s.battery.clone());
        let language = glint_controls::controls().and_then(|c| c.language.clone());

        let tray = tray::items().unwrap_or_default();
        let icons = tray.iter().take(TRAY).enumerate().map(|(i, icon)| {
            let (left, right) = (icon.path.clone(), icon.path.clone());
            item(format!("menu-bar-tray-{i}"), &th)
                .aria_label(SharedString::from(icon.name.clone()))
                .child(match &icon.icon {
                    Some(png) => div()
                        .relative()
                        .size(px(16.0))
                        .child(ui::photo(
                            ui::Photo::Bytes(png.clone()),
                            ui::Fit::Contain,
                            0.0,
                        ))
                        .into_any_element(),
                    None => ui::app_tile(&icon.path, &icon.name, 16.0),
                })
                .on_click(move |_, _, _| glint_apps::activate_path(&left))
                .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                    cx.stop_propagation();
                    tray::menu(&right);
                })
        });

        let sound = audio.map(|out| {
            let (volume, muted) = (out.volume, out.muted);
            let glyph = if muted || volume <= 0.0 {
                "speaker-muted"
            } else {
                "speaker"
            };
            // A click mutes, the wheel changes the volume.
            item("menu-bar-sound", &th)
                .child(ui::glyph(glyph, 14.0, th.fg))
                .child(ui::text(format!("{:.0}%", volume * 100.0), 12.0, th.fg))
                .on_click(move |_, _, _| glint_media::audio::mute_master(!muted))
                .on_scroll(move |e: &ScrollEvent, _, _| {
                    let y = match e.delta {
                        ScrollDelta::Lines(p) => p.y,
                        ScrollDelta::Pixels(p) => f32::from(p.y),
                    };
                    if y != 0.0 {
                        let step = 0.02 * y.signum();
                        glint_media::audio::set_master((volume + step).clamp(0.0, 1.0));
                    }
                })
        });

        let right = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .children(icons)
            .child(
                item("menu-bar-network", &th)
                    .child(ui::glyph("wifi", 14.0, th.fg))
                    .on_click(|_, _, _| win::process::open("ms-availablenetworks:")),
            )
            .children(sound)
            .children(battery.map(|b| {
                item("menu-bar-battery", &th)
                    .child(ui::text(
                        format!(
                            "{}{:.0}%",
                            if b.charging { "⚡" } else { "" },
                            b.level * 100.0
                        ),
                        12.0,
                        th.fg,
                    ))
                    .on_click(|_, _, _| win::process::open("ms-settings:batterysaver"))
            }))
            .children(language.map(|(code, _)| {
                item("menu-bar-language", &th)
                    .child(ui::text(code, 12.0, th.fg))
                    .on_click(|_, _, _| glint_controls::next_language())
            }))
            .child(
                item("menu-bar-clock", &th)
                    .child(ui::text(clock(), 12.5, th.fg))
                    .on_click(|_, _, _| glint_controls::notifications()),
            );

        let left = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                item("menu-bar-glint", &th)
                    .child(ui::glyph("command", 15.0, th.fg))
                    .on_click(cx.listener(|bar, _, window, cx| {
                        bar.menu = !bar.menu;
                        // This press must not close what it opens.
                        bar.pressed = true;
                        bar.place(window);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .px(px(6.0))
                    .child(ui::strong(self.seen.app.clone(), 13.0, th.fg)),
            );

        div()
            .size_full()
            .relative()
            .font_family(ui::FONT)
            .child(
                div()
                    .w_full()
                    .h(px(HEIGHT))
                    .px(px(6.0))
                    .bg(th.tint)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(left)
                    .child(right),
            )
            .children(self.menu.then(|| self.menu_list(&th, cx)))
    }
}
