// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the user asked Windows for, to see and move less (a contrast theme,
//! no transparency, no animation): kept here for every window to see, as
//! `Theme::new` follows it.

use std::cell::Cell;

pub use glint_platform::access::{Access, Palette};

thread_local! {
    static NOW: Cell<Access> = const {
        Cell::new(Access { contrast: None, transparency: true, animations: true })
    };
}

/// Takes what Windows says now; true when it differs from before.
pub fn set(a: Access) -> bool {
    NOW.replace(a) != a
}

pub fn get() -> Access {
    NOW.get()
}

/// No glass: a contrast theme, or transparency effects off. Panes are opaque.
pub fn flat() -> bool {
    let a = get();
    a.contrast.is_some() || !a.transparency
}

/// Windows allows things to move.
pub fn motion() -> bool {
    get().animations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_told_once() {
        let before = get();
        let off = Access {
            transparency: false,
            ..before
        };
        assert!(set(off));
        assert!(flat());
        assert!(!set(off));
        assert!(set(before));
    }
}
