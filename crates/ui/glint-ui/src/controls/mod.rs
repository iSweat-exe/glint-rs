// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Interactive controls. Each takes its callback as
//! `Fn(.., &mut Window, &mut App)`: the caller updates what it owns (usually
//! `Settings::set`), and observers redraw.

mod button;
mod field;
mod segmented;
mod slider;
mod toggle;

use std::rc::Rc;

use gpui::{App, Window};

pub use button::{Btn, button, close_button, icon_button, swatch};
pub use field::{Changed, Field};
pub use segmented::segmented;
pub use slider::{Range, slider, thin_slider};
pub use toggle::toggle;

type Callback<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
