// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A folder's popover (DockPopover.tsx): its name, which can be changed, and
//! its apps. In the edit mode, a badge takes an app out.

use std::time::{Duration, Instant};

use glint_apps::App;
use glint_geometry::motion::RISE;
use glint_host::Ctx;
use glint_i18n::t;
use glint_settings::Folder;
use glint_ui::{self as ui, Changed, Field, frames};
use gpui::{
    AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};

const COLUMNS: usize = 4;
const CELL: (f32, f32) = (84.0, 84.0);
const PAD: f32 = 14.0;
const HEAD: f32 = 38.0;
/// Each app starts this long after the one before, and takes this long.
const STAGGER: Duration = Duration::from_millis(28);
const RISE_IN: Duration = Duration::from_millis(180);
/// Those after it come with it.
const STAGGERED: usize = 15;

/// How far the `i`th app of a folder is, 0..1, `since` it opened.
fn cascade(i: usize, since: Duration) -> f32 {
    let own = since.saturating_sub(STAGGER * i.min(STAGGERED) as u32);
    RISE.ease(own.as_secs_f32() / RISE_IN.as_secs_f32())
}

/// The popover's size for a folder.
pub fn size(folder: &Folder) -> (f32, f32) {
    let rows = folder.apps.len().div_ceil(COLUMNS).clamp(1, 4) as f32;
    (
        2.0 * PAD + COLUMNS as f32 * CELL.0,
        2.0 * PAD + HEAD + rows * CELL.1,
    )
}

pub struct FolderView {
    ctx: Ctx,
    id: String,
    name: Entity<Field>,
    editing: bool,
    /// The window in front when it opened.
    front: isize,
    scroll: ScrollHandle,
    /// When it opened: its apps come one after another.
    opened: Instant,
    _renamed: Subscription,
}

impl FolderView {
    pub fn new(ctx: Ctx, id: String, editing: bool, front: isize, cx: &mut Context<Self>) -> Self {
        let name = ctx
            .settings
            .read(cx)
            .v
            .folder(&id)
            .map(|f| f.name.clone())
            .unwrap_or_default();
        let field = cx.new(|cx| {
            let mut f = Field::new(t().x.folder_name, cx).font_size(15.0);
            f.set_text(&name, cx);
            f
        });
        let renamed = cx.subscribe(&field, |v, field, _: &Changed, cx| {
            let name = field.read(cx).text().trim().to_string();
            let id = v.id.clone();
            v.ctx
                .settings
                .update(cx, |s, cx| s.set(cx, |d| d.rename_folder(&id, &name)));
        });
        Self {
            ctx,
            id,
            name: field,
            editing,
            front,
            scroll: ScrollHandle::new(),
            opened: Instant::now(),
            _renamed: renamed,
        }
    }
}

impl Render for FolderView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let folder = self
            .ctx
            .settings
            .read(cx)
            .v
            .folder(&self.id)
            .cloned()
            .unwrap_or_default();
        let hover = th.hover;
        let front = self.front;
        let since = if glint_ui::access::motion() {
            self.opened.elapsed()
        } else {
            Duration::MAX
        };
        let last = folder.apps.len().saturating_sub(1);
        if cascade(last, since) < 1.0 {
            frames::next_frame(window);
        }
        let cells: Vec<_> = folder
            .apps
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let app = App::new(&a.name, a.path.clone(), a.matches.clone());
                let ctx = self.ctx.clone();
                let editing = self.editing;
                let (settings, path, id) =
                    (self.ctx.settings.clone(), a.path.clone(), self.id.clone());
                div()
                    .id(("folder-app", i))
                    .relative()
                    .opacity(cascade(i, since))
                    .top(px(8.0 * (1.0 - cascade(i, since))))
                    .w(px(CELL.0))
                    .h(px(CELL.1))
                    .flex_none()
                    .rounded(px(14.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(ui::app_tile(&a.path, &a.name, 44.0))
                    .child(
                        ui::text(a.name.clone(), 11.0, th.fg)
                            .w(px(CELL.0 - 8.0))
                            .text_center()
                            .truncate(),
                    )
                    .when(editing, |d| {
                        d.child(
                            div()
                                .id(("folder-out", i))
                                .absolute()
                                .top(px(2.0))
                                .right(px(10.0))
                                .size(px(20.0))
                                .rounded_full()
                                .bg(th.red)
                                .border(px(1.5))
                                .border_color(gpui::white())
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .w(px(9.0))
                                        .h(px(2.0))
                                        .rounded(px(1.0))
                                        .bg(gpui::white()),
                                )
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    settings.update(cx, |s, cx| {
                                        s.set(cx, |d| d.take_from_folder(&path, &id))
                                    });
                                }),
                        )
                    })
                    .on_click(move |_, _, cx| {
                        if !editing {
                            glint_apps::activate(&app, Some(front));
                            ctx.close_menus(cx);
                        }
                    })
            })
            .collect();
        div()
            .size_full()
            .p(px(PAD))
            .flex()
            .flex_col()
            .text_color(th.fg)
            .child(
                div()
                    .h(px(HEAD))
                    .flex_none()
                    .px(px(4.0))
                    .flex()
                    .items_start()
                    .child(Field::view(&self.name, &th, cx)),
            )
            .child(if cells.is_empty() {
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ui::hint(t().x.folder_empty, &th).text_center())
                    .into_any_element()
            } else {
                div()
                    .id("folder-apps")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_wrap()
                    .content_start()
                    .children(cells)
                    .into_any_element()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_come_one_after_another_and_all_get_there() {
        assert_eq!(cascade(0, Duration::ZERO), 0.0);
        let soon = Duration::from_millis(60);
        assert!(cascade(0, soon) > cascade(1, soon));
        assert_eq!(cascade(40, soon), cascade(STAGGERED, soon));
        assert_eq!(cascade(40, Duration::MAX), 1.0);
        assert_eq!(cascade(40, Duration::from_secs(1)), 1.0);
    }
}
