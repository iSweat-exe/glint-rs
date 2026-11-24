//! Dock widgets. One widget = one GPUI view (`Render`): its data in a
//! struct, its look in `render`, in plain Rust. No page, no IPC: a widget
//! reads its provider directly and calls `cx.notify()` when something changed.

pub mod clock;
