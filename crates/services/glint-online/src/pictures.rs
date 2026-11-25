// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Avatars and icons of online accounts, each downloaded once.

use std::collections::HashMap;
use std::sync::Arc;

use glint_platform::http;
use parking_lot::Mutex;

const KEPT: usize = 32;
const MAX: usize = 1024 * 1024;

/// A picture (blocking: not on the interface's thread).
pub(crate) fn get(url: &str) -> Option<Arc<Vec<u8>>> {
    static ALL: Mutex<Option<HashMap<String, Arc<Vec<u8>>>>> = Mutex::new(None);
    if let Some(p) = ALL.lock().get_or_insert_default().get(url) {
        return Some(p.clone());
    }
    let bytes = http::get(url).bytes().ok().filter(|b| b.len() <= MAX)?;
    let picture = Arc::new(bytes);
    let mut all = ALL.lock();
    let all = all.get_or_insert_default();
    if all.len() >= KEPT {
        all.clear();
    }
    all.insert(url.into(), picture.clone());
    Some(picture)
}
