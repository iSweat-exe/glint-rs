// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What a widget is: its texts, its sizes, its settings, the function that
//! draws it (OLD/src/widgets/types.ts); and one of them in the dock.

use std::collections::BTreeMap;
use std::sync::Mutex;

use glint_host::PanelKind;
use glint_settings::{DockSettings, Value};
use gpui::AnyElement;

use crate::catalog::WIDGETS;
use crate::face::Face;
use crate::metrics::width;

/// A text in English and in French.
#[derive(Clone, Copy, Debug)]
pub struct T(pub &'static str, pub &'static str);

impl T {
    /// In the language in use.
    pub fn get(self) -> &'static str {
        if glint_i18n::is_french() {
            self.1
        } else {
            self.0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Clocks,
    Productivity,
    System,
    AppsFiles,
    MediaAudio,
    Ai,
    Analytics,
    Social,
    Stocks,
    Finance,
    Weather,
    OnlineMail,
}

impl Category {
    /// In the gallery sidebar's order (categories.ts).
    pub const ALL: [Category; 12] = [
        Category::Clocks,
        Category::Productivity,
        Category::System,
        Category::AppsFiles,
        Category::MediaAudio,
        Category::Ai,
        Category::Analytics,
        Category::Social,
        Category::Stocks,
        Category::Finance,
        Category::Weather,
        Category::OnlineMail,
    ];

    pub fn name(self) -> &'static str {
        glint_i18n::t().gallery.categories[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Size {
    Small,
    Medium,
    Large,
    XLarge,
}

impl Size {
    /// Its key in the settings.
    pub fn id(self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
            Size::XLarge => "xlarge",
        }
    }
}

/// A setting of a widget.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: T,
    pub kind: Kind,
    /// It describes an account: every widget of the service has the same.
    pub shared: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Bool(bool),
    Number {
        default: f64,
        min: f64,
        max: f64,
    },
    Choice {
        default: &'static str,
        options: &'static [(&'static str, T)],
    },
    Line {
        default: &'static str,
        placeholder: T,
    },
    Lines {
        default: &'static str,
        placeholder: T,
        rows: u32,
    },
    /// A key or token, kept in the Windows Credential Manager under `name`.
    Secret {
        name: &'static str,
        placeholder: T,
        help: T,
        /// Where the key is created.
        link: Option<(T, &'static str)>,
    },
    /// The widgets of a stack.
    Pages(&'static [&'static str]),
    /// Devices of the smart home.
    Devices,
}

impl Kind {
    fn default(&self) -> Value {
        match self {
            Kind::Bool(b) => Value::Bool(*b),
            Kind::Number { default, .. } => Value::Number(*default),
            Kind::Choice { default, .. }
            | Kind::Line { default, .. }
            | Kind::Lines { default, .. } => Value::Text((*default).into()),
            Kind::Secret { .. } => Value::Text(String::new()),
            Kind::Devices => Value::List(Vec::new()),
            Kind::Pages(p) => Value::List(p.iter().map(|s| s.to_string()).collect()),
        }
    }
}

pub struct Widget {
    /// Its key in the dock's layout.
    pub id: &'static str,
    pub name: T,
    pub about: T,
    /// What else it is searched by.
    pub words: T,
    pub category: Category,
    /// The sizes it comes in and their units, the smallest first.
    pub sizes: &'static [(Size, u32)],
    /// Its size at first.
    pub size: Size,
    /// What a click on it opens.
    pub panel: Option<PanelKind>,
    pub fields: &'static [Field],
    pub face: fn(&mut Face) -> AnyElement,
}

impl Widget {
    pub fn of_id(id: &str) -> Option<&'static Widget> {
        WIDGETS.iter().find(|w| w.id == id)
    }

    pub fn width(&self, size: Size) -> f32 {
        let units = self
            .sizes
            .iter()
            .find(|s| s.0 == size)
            .or(self.sizes.first())
            .map_or(1, |s| s.1);
        width(units)
    }

    pub fn has_size(&self, size: Size) -> bool {
        self.sizes.iter().any(|s| s.0 == size)
    }
}

/// A widget in the dock.
#[derive(Clone, Copy)]
pub struct Instance {
    pub widget: &'static Widget,
    /// Its slot's id in the settings ("todos", a second one "todos#2").
    pub key: &'static str,
    pub size: Size,
}

impl PartialEq for Instance {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.size == other.size
    }
}

impl Eq for Instance {}

impl std::hash::Hash for Instance {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl std::fmt::Debug for Instance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.key, self.size.id())
    }
}

/// The same text, for good: slots' ids are few, and compared and copied often.
fn kept(s: &str) -> &'static str {
    static KEPT: Mutex<BTreeMap<String, &'static str>> = Mutex::new(BTreeMap::new());
    let Ok(mut all) = KEPT.lock() else { return "" };
    if let Some(k) = all.get(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.to_string().into_boxed_str());
    all.insert(s.into(), k);
    k
}

impl Instance {
    /// Of a slot's id.
    pub fn of_slot(slot: &str, settings: &DockSettings) -> Option<Instance> {
        let id = match slot.split('#').next()? {
            "wallpaper" => "wallpaper-gallery",
            id => id,
        };
        let widget = Widget::of_id(id)?;
        let saved = settings.widgets.get(slot).and_then(|w| w.size.as_deref());
        let size = widget
            .sizes
            .iter()
            .map(|s| s.0)
            .find(|s| Some(s.id()) == saved)
            .unwrap_or(widget.size);
        Some(Instance {
            widget,
            key: kept(slot),
            size,
        })
    }

    /// As the gallery shows it.
    pub fn sample(widget: &'static Widget) -> Instance {
        Instance {
            widget,
            key: widget.id,
            size: widget.size,
        }
    }

    pub fn width(&self) -> f32 {
        self.widget.width(self.size)
    }

    /// The size after this one (the edit mode's click).
    pub fn next_size(&self) -> Size {
        let sizes = self.widget.sizes;
        let at = sizes.iter().position(|s| s.0 == self.size).unwrap_or(0);
        sizes[(at + 1) % sizes.len()].0
    }
}

/// A setting's value: the widget's, else the service's, else its default.
pub fn value(settings: &DockSettings, slot: &str, field: &Field) -> Value {
    let own = || settings.widgets.get(slot)?.values.get(field.key).cloned();
    let found = match field.shared {
        Some(name) => settings.shared_value(name),
        None => own(),
    };
    found.unwrap_or_else(|| field.kind.default())
}

/// Changes a setting of a widget (or of its service).
pub fn set_value(settings: &mut DockSettings, slot: &str, field: &Field, value: Value) {
    match field.shared {
        Some(name) => settings.set_shared(name, value),
        None => settings.set_widget_value(slot, field.key, value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_sizes_make_sense() {
        for (i, w) in WIDGETS.iter().enumerate() {
            assert!(WIDGETS.iter().skip(i + 1).all(|o| o.id != w.id), "{}", w.id);
            assert!(w.has_size(w.size), "{}", w.id);
            assert!(w.sizes.windows(2).all(|s| s[0].1 < s[1].1), "{}", w.id);
            assert!(!w.name.0.is_empty() && !w.name.1.is_empty(), "{}", w.id);
        }
    }

    #[test]
    fn a_slot_is_a_widget_at_its_size() {
        let mut s = DockSettings::default();
        assert_eq!(
            Instance::of_slot("cpu", &s).map(|i| i.size),
            Some(Size::Small)
        );
        s.set_widget_size("cpu#2", "medium");
        let second = Instance::of_slot("cpu#2", &s).unwrap();
        assert_eq!((second.widget.id, second.size), ("cpu", Size::Medium));
        assert_eq!(second.next_size(), Size::Small);
        assert!(Instance::of_slot("no-such", &s).is_none());
    }

    #[test]
    fn values_fall_back_to_the_service_s_then_the_default() {
        let w = Widget::of_id("pomodoro").unwrap();
        let mut s = DockSettings::default();
        assert_eq!(
            value(&s, "pomodoro", &w.fields[0]),
            Value::Number(25.0),
            "the default"
        );
        set_value(&mut s, "pomodoro", &w.fields[0], Value::Number(50.0));
        assert_eq!(value(&s, "pomodoro", &w.fields[0]), Value::Number(50.0));
        assert_eq!(value(&s, "pomodoro#2", &w.fields[0]), Value::Number(25.0));
        let git = Widget::of_id("github").unwrap();
        set_value(&mut s, "github", &git.fields[0], Value::Text("me".into()));
        assert_eq!(
            value(&s, "github-activity", &git.fields[0]),
            Value::Text("me".into()),
            "shared"
        );
    }
}
