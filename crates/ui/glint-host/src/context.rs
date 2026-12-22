// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What a view gets from the dock that shows it.

use std::rc::Rc;

use glint_settings::PinnedApp;
use glint_ui::Theme;
use gpui::{App, AppContext as _, Context, Entity, Render, Window};

use crate::{MenuKind, Settings};

/// What a view can ask of the dock. The views know this, not the dock: they
/// build, and can be tested, without it.
pub trait DockHost {
    /// Opens a menu, or closes it if it is open.
    fn open(&self, kind: MenuKind, window: &mut Window, cx: &mut App);
    /// Closes every menu (a choice was made).
    fn close_menus(&self, cx: &mut App);
    /// Enters or leaves the edit mode.
    fn edit(&self, cx: &mut App);
    /// Opens the settings of a widget of the bar (its slot's id).
    fn widget_settings(&self, slot: &str, window: &mut Window, cx: &mut App);
    /// The keyboard comes to the bar (a widget's field), and goes back.
    fn take_keyboard(&self, window: &mut Window, cx: &mut App);
    fn give_keyboard_back(&self, cx: &mut App);
    /// The launcher's list changed: its panel takes this height.
    fn launcher_height(&self, height: f32, window: &mut Window, cx: &mut App);
}

/// What is dragged from the gallery to the dock.
#[derive(Clone, Debug, PartialEq)]
pub enum Dragged {
    /// A widget: its slot's id.
    Slot(String),
    App(PinnedApp),
}

/// What every view gets: the dock, the settings, and whether the glass is on
/// (for the theme).
#[derive(Clone)]
pub struct Ctx {
    pub host: Rc<dyn DockHost>,
    pub settings: Entity<Settings>,
    pub glass: bool,
}

impl Ctx {
    pub fn theme(&self, cx: &App) -> Theme {
        Theme::new(&self.settings.read(cx).v, self.glass)
    }

    /// Closes every menu (a choice was made).
    pub fn close_menus(&self, cx: &mut App) {
        self.host.close_menus(cx);
    }
}

/// A view that redraws when the settings change.
pub fn view<V: Render>(
    ctx: &Ctx,
    cx: &mut App,
    f: impl FnOnce(Ctx, &mut Context<V>) -> V,
) -> Entity<V> {
    let ctx = ctx.clone();
    cx.new(|cx| {
        cx.observe(&ctx.settings, |_, _, cx| cx.notify()).detach();
        f(ctx, cx)
    })
}
