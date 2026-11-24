//! Time spent in each app today.
//! TODO(port): src-tauri/src/providers/screen_time.rs.

#[derive(Clone, Debug)]
pub struct Day {
    pub total_min: u32,
    pub yesterday_min: u32,
    /// (app, minutes, colour).
    pub apps: Vec<(&'static str, u32, u32)>,
    /// Minutes in each hour, 0..24.
    pub hours: [u32; 24],
}

pub fn today() -> Day {
    let mut hours = [0; 24];
    for (h, m) in [
        (9, 42),
        (10, 55),
        (11, 48),
        (12, 12),
        (13, 20),
        (14, 58),
        (15, 51),
        (16, 40),
        (17, 25),
        (20, 30),
        (21, 44),
    ] {
        hours[h] = m;
    }
    Day {
        total_min: hours.iter().sum(),
        yesterday_min: 371,
        apps: vec![
            ("Visual Studio Code", 152, 0x2a8ad4),
            ("Brave", 118, 0xfb542b),
            ("Discord", 61, 0x5865f2),
            ("Spotify", 40, 0x1db954),
            ("Terminal", 34, 0x8e8e93),
        ],
        hours,
    }
}
