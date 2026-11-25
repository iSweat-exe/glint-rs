// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Online services read with the user's keys: osu!, PostHog (and the
//! widgets' others: Steam, GitHub...).
//! TODO(port): OLD/src-tauri/src/online.rs (`online_fetch(service, params)`),
//! posthog.rs, steam.rs; web.rs (`github_contributions`); keys in
//! secrets.rs (Windows Credential Manager).

#[derive(Clone, Debug)]
pub struct OsuProfile {
    pub user: &'static str,
    pub global_rank: u32,
    pub country_rank: u32,
    pub pp: f32,
    pub accuracy: f32,
    pub play_count: u32,
    /// (beatmap, mods, pp, accuracy).
    pub top: Vec<(&'static str, &'static str, f32, f32)>,
}

pub fn osu() -> OsuProfile {
    OsuProfile {
        user: "glint",
        global_rank: 48_213,
        country_rank: 2_107,
        pp: 5_412.0,
        accuracy: 0.9871,
        play_count: 38_904,
        top: vec![
            ("Camellia - Ghost [Extra]", "HD", 312.0, 0.9842),
            ("xi - Blue Zenith [FOUR DIMENSIONS]", "", 298.0, 0.9765),
            ("Function Phantom - Neuromancer", "HR", 291.0, 0.9903),
            ("DragonForce - Through the Fire", "DT", 284.0, 0.9711),
        ],
    }
}

#[derive(Clone, Debug)]
pub struct Analytics {
    pub project: &'static str,
    pub visitors: u32,
    pub pageviews: u32,
    pub events: u32,
    /// Visitors per day, the last 7 days.
    pub last_7d: [u32; 7],
}

pub fn posthog() -> Analytics {
    Analytics {
        project: "glint.app",
        visitors: 1_284,
        pageviews: 3_920,
        events: 18_410,
        last_7d: [140, 162, 155, 210, 198, 231, 188],
    }
}
