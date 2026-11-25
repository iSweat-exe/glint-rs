// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Calendar events from ICS feeds.
//! TODO(port): OLD/src-tauri/src/web.rs (`calendar_events(urls)`); the feed
//! URLs are secrets (secrets.rs).

#[derive(Clone, Debug)]
pub struct Event {
    pub title: &'static str,
    /// Days from today (0 = today).
    pub day: i32,
    /// Minutes after midnight; None = all day.
    pub start_min: Option<u32>,
    pub duration_min: u32,
    pub calendar: &'static str,
    pub color: u32,
}

pub fn events() -> Vec<Event> {
    let e = |title, day, start_min, duration_min, calendar, color| Event {
        title,
        day,
        start_min,
        duration_min,
        calendar,
        color,
    };
    vec![
        e("Stand-up", 0, Some(9 * 60 + 30), 15, "Work", 0x0a84ff),
        e("Design review", 0, Some(14 * 60), 60, "Work", 0x0a84ff),
        e("Sport", 0, Some(18 * 60 + 30), 90, "Personal", 0x30d158),
        e("Release Glint", 1, None, 0, "Work", 0xff9f0a),
        e("Dentist", 2, Some(11 * 60), 45, "Personal", 0x30d158),
        e(
            "Dinner with Sam",
            4,
            Some(20 * 60),
            120,
            "Personal",
            0xbf5af2,
        ),
    ]
}
