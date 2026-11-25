// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A widget's settings (WidgetSettings.tsx), made from its fields: opened by
//! the gear of the edit mode, or by the widget itself.

use std::collections::HashMap;

use glint_home as home;
use glint_host::Ctx;
use glint_i18n::{fmt, is_french};
use glint_online::accounts;
use glint_platform::{process, secrets};
use glint_settings::{DockSettings, Value};
use glint_ui::{self as ui, Btn, Changed, Field as Input, Theme};
use glint_widgets::{Field, Instance, Kind, Widget, set_value, value};
use gpui::{
    AnyElement, AppContext as _, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled,
    Subscription, Window, div, prelude::FluentBuilder as _, px,
};

const WIDTH: f32 = 308.0;
const PAD: f32 = 14.0;
const GAP: f32 = 10.0;
const LABEL: f32 = 20.0;
const BOX: f32 = 30.0;
const LINE: f32 = 22.0;

fn tr(en: &'static str, fr: &'static str) -> &'static str {
    if is_french() { fr } else { en }
}

/// How high a field is.
fn height(f: &Field, at: &Instance, settings: &DockSettings) -> f32 {
    match &f.kind {
        Kind::Bool(_) => 24.0,
        Kind::Number { .. } | Kind::Line { .. } => LABEL + BOX,
        Kind::Choice { options, .. } if short(options.iter().map(|o| o.1.get())) => LABEL + 28.0,
        Kind::Choice { options, .. } => LABEL + options.len() as f32 * 28.0,
        Kind::Lines { rows, .. } => LABEL + *rows as f32 * LINE + 16.0,
        Kind::Secret { help, link, .. } => {
            let lines = (help.get().chars().count() as f32 / 48.0).ceil();
            LABEL + BOX + lines * 15.0 + if link.is_some() { 18.0 } else { 0.0 } + 5.0
        }
        Kind::Pages(_) => {
            let n = match value(settings, at.key, f) {
                Value::List(l) => l.len(),
                _ => 0,
            };
            LABEL + (n as f32 + 1.0) * 34.0 + 120.0
        }
        Kind::Devices => {
            let n = home::devices().map_or(1, |d| d.len().clamp(1, 8));
            LABEL + n as f32 * 30.0
        }
    }
}

/// They fit side by side.
fn short<'a>(options: impl Iterator<Item = &'a str>) -> bool {
    options.map(|o| o.chars().count() + 4).sum::<usize>() <= 40
}

/// The popover's size, for a slot's widget.
pub fn size(slot: &str, settings: &DockSettings) -> (f32, f32) {
    let Some(at) = Instance::of_slot(slot, settings) else {
        return (WIDTH, 80.0);
    };
    let fields = at.widget.fields;
    let all: f32 = fields
        .iter()
        .map(|f| height(f, &at, settings) + GAP)
        .sum::<f32>()
        + 20.0;
    let note = if has_account(fields) { 40.0 } else { 0.0 };
    (WIDTH, (2.0 * PAD + all + note).min(560.0))
}

fn has_account(fields: &[Field]) -> bool {
    fields
        .iter()
        .any(|f| f.shared.is_some() || matches!(f.kind, Kind::Secret { .. }))
}

pub struct WidgetSettings {
    ctx: Ctx,
    at: Option<Instance>,
    /// The fields typed in, by their key (several, for a text of lines).
    inputs: HashMap<&'static str, Vec<Entity<Input>>>,
    subscriptions: Vec<Subscription>,
    scroll: ScrollHandle,
    /// The stack's list of widgets to add is open.
    adding: bool,
    error: Option<String>,
    focused: bool,
}

impl WidgetSettings {
    pub fn new(ctx: Ctx, slot: &str, cx: &mut Context<Self>) -> Self {
        let settings = ctx.settings.read(cx).v.clone();
        let at = Instance::of_slot(slot, &settings);
        let mut view = Self {
            ctx,
            at,
            inputs: HashMap::new(),
            subscriptions: Vec::new(),
            scroll: ScrollHandle::new(),
            adding: false,
            error: None,
            focused: false,
        };
        let Some(at) = at else { return view };
        for f in at.widget.fields {
            let text = match value(&settings, at.key, f) {
                Value::Text(t) => t,
                Value::Number(n) => format!("{n}"),
                _ => String::new(),
            };
            let inputs = match &f.kind {
                Kind::Line { placeholder, .. } => {
                    vec![view.input(f, &text, placeholder.get(), cx)]
                }
                Kind::Number { .. } => vec![view.input(f, &text, "", cx)],
                Kind::Secret { placeholder, .. } => {
                    let hint = placeholder.get();
                    let hint = if hint.is_empty() {
                        tr("Paste the key", "Collez la clé")
                    } else {
                        hint
                    };
                    vec![cx.new(|cx| Input::new(hint, cx).secret().font_size(13.0))]
                }
                Kind::Lines { placeholder, .. } => {
                    let hints: Vec<&str> = placeholder.get().lines().collect();
                    let mut lines: Vec<&str> = text.lines().collect();
                    if lines.is_empty() {
                        lines.push("");
                    }
                    lines
                        .iter()
                        .enumerate()
                        .map(|(i, l)| {
                            let hint = hints.get(i).copied().unwrap_or("");
                            view.input(f, l, if i == 0 { hint } else { "" }, cx)
                        })
                        .collect()
                }
                _ => continue,
            };
            view.inputs.insert(f.key, inputs);
        }
        view
    }

    /// A field whose changes are the setting's.
    fn input(
        &mut self,
        f: &'static Field,
        text: &str,
        hint: &str,
        cx: &mut Context<Self>,
    ) -> Entity<Input> {
        let (text, hint) = (text.to_string(), hint.to_string());
        let input = cx.new(|cx| {
            let mut i = Input::new(hint, cx).font_size(13.0);
            i.set_text(&text, cx);
            i
        });
        let typed = cx.subscribe(&input, move |v: &mut Self, _, _: &Changed, cx| {
            v.typed(f, cx)
        });
        self.subscriptions.push(typed);
        input
    }

    fn typed(&mut self, f: &'static Field, cx: &mut Context<Self>) {
        let texts: Vec<String> = self
            .inputs
            .get(f.key)
            .into_iter()
            .flatten()
            .map(|i| i.read(cx).text().to_string())
            .collect();
        let v = match &f.kind {
            Kind::Number { min, max, .. } => {
                match texts
                    .first()
                    .and_then(|t| t.trim().replace(',', ".").parse::<f64>().ok())
                {
                    Some(n) => Value::Number(n.clamp(*min, *max)),
                    None => return,
                }
            }
            Kind::Lines { .. } => Value::Text(texts.join("\n")),
            _ => Value::Text(texts.into_iter().next().unwrap_or_default()),
        };
        self.put(f, v, cx);
    }

    fn put(&self, f: &'static Field, v: Value, cx: &mut Context<Self>) {
        let Some(at) = self.at else { return };
        self.ctx.settings.update(cx, |s, cx| {
            s.set(cx, |d| set_value(d, at.key, f, v));
        });
    }

    fn value(&self, f: &Field, cx: &Context<Self>) -> Value {
        let key = self.at.map_or("", |a| a.key);
        value(&self.ctx.settings.read(cx).v, key, f)
    }

    fn field(&mut self, i: usize, f: &'static Field, th: &Theme, cx: &mut Context<Self>) -> Div {
        let label = ui::text(f.label.get(), 12.0, th.dim).font_weight(FontWeight::SEMIBOLD);
        let this = cx.entity().downgrade();
        let put = move |v: Value, cx: &mut gpui::App| {
            this.update(cx, |view, cx| {
                view.put(f, v, cx);
                cx.notify();
            })
            .ok();
        };
        let base = div().flex().flex_col().gap(px(5.0));
        match &f.kind {
            Kind::Bool(_) => {
                let on = self.value(f, cx) == Value::Bool(true);
                div()
                    .min_h(px(24.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(div().flex_1().min_w_0().child(label))
                    .child(ui::toggle(("flag", i), on, th, move |on, _, cx| {
                        put(Value::Bool(on), cx)
                    }))
            }
            Kind::Choice { options, .. } => {
                let now = self.value(f, cx);
                let selected = options
                    .iter()
                    .position(|o| now == Value::Text(o.0.to_string()));
                let base = base.child(label);
                if short(options.iter().map(|o| o.1.get())) {
                    let names = options.iter().map(|o| o.1.get().into()).collect();
                    return base.child(ui::segmented(
                        f.key,
                        names,
                        selected,
                        th,
                        move |i, _, cx| put(Value::Text(options[i].0.into()), cx),
                    ));
                }
                let hover = th.hover;
                base.child(
                    div()
                        .rounded(px(8.0))
                        .bg(th.field)
                        .flex()
                        .flex_col()
                        .children(options.iter().enumerate().map(|(n, o)| {
                            let put = put.clone();
                            div()
                                .id((f.key, n))
                                .h(px(28.0))
                                .px(px(10.0))
                                .rounded(px(8.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .hover(move |s| s.bg(hover))
                                .child(ui::text(o.1.get(), 13.0, th.fg))
                                .when(selected == Some(n), |d| {
                                    d.child(ui::glyph("check", 12.0, th.accent))
                                })
                                .on_click(move |_, _, cx| put(Value::Text(o.0.into()), cx))
                        })),
                )
            }
            Kind::Line { .. } | Kind::Number { .. } => {
                let input = self.inputs.get(f.key).and_then(|v| v.first()).cloned();
                base.child(label)
                    .children(input.map(|i| Input::boxed(&i, th, cx)))
            }
            Kind::Lines { rows, .. } => base.child(label).child(self.lines(f, *rows, th, cx)),
            Kind::Secret {
                name, help, link, ..
            } => self.secret(i, f, name, help.get(), *link, label, th, cx),
            Kind::Pages(_) => self.pages(f, label, th, cx),
            Kind::Devices => self.devices(f, label, th, cx),
        }
    }

    /// A text of several lines: Enter adds one, Backspace takes an empty one.
    fn lines(
        &self,
        f: &'static Field,
        rows: u32,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let inputs = self.inputs.get(f.key).cloned().unwrap_or_default();
        let last = inputs.len().saturating_sub(1);
        let end = inputs.last().cloned();
        div()
            .id(f.key)
            .h(px(rows as f32 * LINE + 16.0))
            .px(px(10.0))
            .py(px(8.0))
            .rounded(px(8.0))
            .bg(th.field)
            .overflow_y_scroll()
            .flex()
            .flex_col()
            // Under the last line: at its end.
            .on_click(move |_, window, cx| {
                if let Some(e) = &end
                    && !window.default_prevented()
                {
                    e.update(cx, |i, cx| i.focus(window, cx));
                }
            })
            .children(inputs.into_iter().enumerate().map(|(n, input)| {
                let view = Input::view(&input, th, cx);
                div()
                    .id((f.key, n))
                    .h(px(LINE))
                    .flex_none()
                    .flex()
                    .items_center()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(cx.listener(move |v, e: &KeyDownEvent, window, cx| {
                        let empty = input.read(cx).text().is_empty();
                        let to = match e.keystroke.key.as_str() {
                            "enter" => {
                                let new = v.input(f, "", "", cx);
                                if let Some(all) = v.inputs.get_mut(f.key) {
                                    all.insert(n + 1, new);
                                }
                                n + 1
                            }
                            "backspace" if empty && last > 0 => {
                                if let Some(all) = v.inputs.get_mut(f.key) {
                                    all.remove(n);
                                }
                                n.saturating_sub(1)
                            }
                            "up" if n > 0 => n - 1,
                            "down" if n < last => n + 1,
                            _ => return,
                        };
                        cx.stop_propagation();
                        v.typed(f, cx);
                        if let Some(i) = v.inputs.get(f.key).and_then(|a| a.get(to)).cloned() {
                            i.update(cx, |i, cx| i.focus(window, cx));
                        }
                        cx.notify();
                    }))
                    .child(view)
            }))
    }

    /// A key: it goes to the Credential Manager and is never shown again.
    fn secret(
        &self,
        i: usize,
        f: &'static Field,
        name: &'static str,
        help: &'static str,
        link: Option<(glint_widgets::T, &'static str)>,
        label: Div,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(input) = self.inputs.get(f.key).and_then(|v| v.first()).cloned() else {
            return div();
        };
        let saved = secrets::has(name);
        let typed = !input.read(cx).text().trim().is_empty();
        let save = {
            let input = input.clone();
            move |v: &mut Self, cx: &mut Context<Self>| {
                let text = input.read(cx).text().trim().to_string();
                if text.is_empty() {
                    return;
                }
                v.error = secrets::set(name, &text).err();
                input.update(cx, |i, cx| i.set_text("", cx));
                accounts::keys_changed();
                cx.notify();
            }
        };
        let enter = save.clone();
        let this = cx.entity().downgrade();
        let button = if typed {
            let this = this.clone();
            Some(ui::button(
                ("secret-save", i),
                tr("Save", "Enregistrer"),
                Btn::Secondary,
                th,
                move |_, cx| {
                    this.update(cx, |v, cx| save(v, cx)).ok();
                },
            ))
        } else if saved {
            Some(ui::button(
                ("secret-remove", i),
                tr("Remove", "Retirer"),
                Btn::Secondary,
                th,
                move |_, cx| {
                    secrets::delete(name);
                    accounts::keys_changed();
                    this.update(cx, |_, cx| cx.notify()).ok();
                },
            ))
        } else {
            None
        };
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(div().flex().child(label).when(saved, |d| {
                d.child(
                    ui::text(tr(" · saved", " · enregistrée"), 12.0, th.green)
                        .font_weight(FontWeight::SEMIBOLD),
                )
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .on_key_down(cx.listener(move |v, e: &KeyDownEvent, _, cx| {
                        if e.keystroke.key == "enter" {
                            cx.stop_propagation();
                            enter(v, cx);
                        }
                    }))
                    .child(div().flex_1().min_w_0().child(Input::boxed(&input, th, cx)))
                    .children(button),
            )
            .when(!help.is_empty(), |d| {
                d.child(ui::text(help, 11.0, th.dim).line_height(gpui::relative(1.35)))
            })
            .when_some(link, |d, (text, url)| {
                d.child(
                    div()
                        .id(("secret-link", i))
                        .cursor_pointer()
                        .child(
                            ui::text(format!("{} ↗", text.get()), 11.0, th.accent)
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .on_click(move |_, _, _| process::open(url)),
                )
            })
    }

    /// The widgets of a stack: their order, and those that could come.
    fn pages(&self, f: &'static Field, label: Div, th: &Theme, cx: &mut Context<Self>) -> Div {
        let Some(at) = self.at else { return div() };
        let list = match self.value(f, cx) {
            Value::List(l) => l,
            _ => Vec::new(),
        };
        let fits = |w: &Widget| w.has_size(at.size) && w.id != "smart-stack";
        let list: Vec<String> = list
            .into_iter()
            .filter(|id| Widget::of_id(id).is_some_and(fits))
            .collect();
        let n = list.len();
        let set = {
            let this = cx.entity().downgrade();
            move |l: Vec<String>, cx: &mut gpui::App| {
                this.update(cx, |v, cx| {
                    v.put(f, Value::List(l), cx);
                    cx.notify();
                })
                .ok();
            }
        };
        let row = |i: usize, id: &String| {
            let name = Widget::of_id(id).map_or("", |w| w.name.get());
            let button = |tag: &'static str, sign: &'static str, on: bool, to: Vec<String>| {
                let (set, hover) = (set.clone(), th.hover);
                div()
                    .id((tag, i))
                    .w(px(24.0))
                    .h(px(22.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!on, |d| d.opacity(0.35))
                    .when(on, |d| {
                        d.hover(move |s| s.bg(hover))
                            .on_click(move |_, _, cx| set(to.clone(), cx))
                    })
                    .child(ui::text(sign, 12.0, th.dim))
            };
            let swapped = |a: usize, b: usize| {
                let mut l = list.clone();
                if a < n && b < n {
                    l.swap(a, b);
                }
                l
            };
            let mut without = list.clone();
            without.remove(i);
            div()
                .h(px(30.0))
                .pl(px(10.0))
                .pr(px(4.0))
                .rounded(px(8.0))
                .bg(th.field)
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(ui::text(name, 13.0, th.fg).flex_1().min_w_0().truncate())
                .child(button("up", "↑", i > 0, swapped(i, i.wrapping_sub(1))))
                .child(button("down", "↓", i + 1 < n, swapped(i, i + 1)))
                .child(button("remove", "✕", n > 1, without))
        };
        let rows: Vec<AnyElement> = list
            .iter()
            .enumerate()
            .map(|(i, id)| row(i, id).into_any_element())
            .collect();
        let mut free: Vec<&'static Widget> = glint_widgets::catalog::WIDGETS
            .iter()
            .filter(|w| fits(w) && !list.iter().any(|id| id == w.id))
            .collect();
        free.sort_by_key(|w| w.name.get().to_lowercase());
        let (hover, accent) = (th.hover, th.accent);
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(label)
            .child(div().flex().flex_col().gap(px(4.0)).children(rows))
            .child(
                div()
                    .id("stack-add")
                    .h(px(30.0))
                    .px(px(10.0))
                    .rounded(px(8.0))
                    .bg(th.field)
                    .flex()
                    .items_center()
                    .justify_between()
                    .hover(move |s| s.bg(hover))
                    .child(ui::text(
                        tr("Add a widget…", "Ajouter un widget…"),
                        13.0,
                        accent,
                    ))
                    .child(ui::glyph("pull-down", 12.0, th.dim))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.adding = !v.adding;
                        cx.notify();
                    })),
            )
            .when(self.adding, |d| {
                d.child(
                    div()
                        .id("stack-free")
                        .h(px(120.0))
                        .rounded(px(8.0))
                        .bg(th.field)
                        .overflow_y_scroll()
                        .children(free.into_iter().enumerate().map(|(i, w)| {
                            let (set, mut to) = (set.clone(), list.clone());
                            to.push(w.id.into());
                            div()
                                .id(("stack-free", i))
                                .h(px(26.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .hover(move |s| s.bg(hover))
                                .child(ui::text(w.name.get(), 12.5, th.fg))
                                .on_click(move |_, _, cx| set(to.clone(), cx))
                        })),
                )
            })
    }

    /// The devices of the home, those chosen checked.
    fn devices(&self, f: &'static Field, label: Div, th: &Theme, cx: &mut Context<Self>) -> Div {
        let chosen = match self.value(f, cx) {
            Value::List(l) => l,
            _ => Vec::new(),
        };
        let all = home::devices().unwrap_or_default();
        let hover = th.hover;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(label)
            .when(all.is_empty(), |d| {
                d.child(ui::hint(
                    tr(
                        "Connect Home Assistant in the Home panel first.",
                        "Connectez d'abord Home Assistant dans le panneau Maison.",
                    ),
                    th,
                ))
            })
            .child(
                div()
                    .rounded(px(8.0))
                    .bg(th.field)
                    .children(all.iter().enumerate().map(|(i, d)| {
                        let on = chosen.contains(&d.id);
                        let mut to = chosen.clone();
                        if on {
                            to.retain(|c| *c != d.id);
                        } else {
                            to.push(d.id.clone());
                        }
                        let this = this.clone();
                        div()
                            .id(("device", i))
                            .h(px(30.0))
                            .px(px(10.0))
                            .rounded(px(8.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .hover(move |s| s.bg(hover))
                            .child(ui::text(d.name.clone(), 13.0, th.fg).truncate())
                            .when(on, |e| e.child(ui::glyph("check", 12.0, th.accent)))
                            .on_click(move |_, _, cx| {
                                this.update(cx, |v, cx| {
                                    v.put(f, Value::List(to.clone()), cx);
                                    cx.notify();
                                })
                                .ok();
                            })
                    })),
            )
    }
}

impl Render for WidgetSettings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let Some(at) = self.at else {
            return div().id("widget-settings");
        };
        // The keyboard is for its first field.
        if !std::mem::replace(&mut self.focused, true) {
            let first = at
                .widget
                .fields
                .iter()
                .find_map(|f| self.inputs.get(f.key)?.last().cloned());
            if let Some(i) = first {
                window.defer(cx, move |window, cx| {
                    i.update(cx, |i, cx| i.focus(window, cx));
                });
            }
        }
        let fields: Vec<Div> = at
            .widget
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| self.field(i, f, &th, cx))
            .collect();
        let service = at.widget.name.0.split(' ').next().unwrap_or("").to_string();
        div()
            .id("widget-settings")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(px(PAD))
            .text_color(th.fg)
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(
                div().flex().justify_center().child(
                    ui::text(at.widget.name.get(), 13.0, th.fg).font_weight(FontWeight::SEMIBOLD),
                ),
            )
            .children(fields)
            .children(self.error.clone().map(|e| ui::text(e, 11.0, th.red)))
            .when(has_account(at.widget.fields), |d| {
                d.child(
                    ui::text(
                        fmt(
                            tr(
                                "Account details are shared by every {} widget.",
                                "Les informations de compte sont partagées par tous les widgets {}.",
                            ),
                            &[&service],
                        ),
                        11.0,
                        th.dim,
                    )
                    .line_height(gpui::relative(1.35)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_widget_s_settings_have_a_size() {
        let s = DockSettings::default();
        for w in glint_widgets::catalog::WIDGETS {
            let (width, height) = size(w.id, &s);
            assert!(width > 0.0 && (40.0..=560.0).contains(&height), "{}", w.id);
        }
    }
}
