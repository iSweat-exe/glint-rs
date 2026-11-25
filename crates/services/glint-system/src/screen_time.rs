// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Time spent in each app: today hour by hour, and the last seven days.
//! TODO(port): OLD/src-tauri/src/providers/screen_time.rs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppInfo {
    pub name: &'static str,
    /// Its exe, to find its icon.
    pub exe: &'static str,
}

/// An app (its index in `APPS`) and its seconds.
pub type AppTime = (usize, u32);

/// Every app of the sample, the most used first.
pub const APPS: [AppInfo; 16] = [
    app("Glint", "glint.exe"),
    app("Brave Browser", "brave.exe"),
    app("Claude", "claude.exe"),
    app("Zed", "zed.exe"),
    app("Windows Explorer", "explorer.exe"),
    app("Discord", "discord.exe"),
    app("Windows Terminal Host", "openconsole.exe"),
    app("Task Manager", "taskmgr.exe"),
    app("Steam", "steam.exe"),
    app("Notepad", "notepad.exe"),
    app("Settings", "systemsettings.exe"),
    app("Wallpaper Engine", "wallpaper64.exe"),
    app("Photos", "photos.exe"),
    app("Snipping Tool", "snippingtool.exe"),
    app("Calculator", "calculatorapp.exe"),
    app("Registry Editor", "regedit.exe"),
];

const fn app(name: &'static str, exe: &'static str) -> AppInfo {
    AppInfo { name, exe }
}

#[derive(Clone, Debug)]
pub struct Day {
    /// The apps' seconds in each hour, 0..24.
    pub hours: Vec<Vec<AppTime>>,
}

impl Day {
    pub fn seconds(&self) -> u32 {
        self.hours.iter().flatten().map(|a| a.1).sum()
    }

    pub fn total_min(&self) -> u32 {
        self.seconds() / 60
    }

    pub fn hour_seconds(&self) -> Vec<u32> {
        self.hours
            .iter()
            .map(|h| h.iter().map(|a| a.1).sum())
            .collect()
    }

    /// Each app's time, the most used first.
    pub fn apps(&self) -> Vec<AppTime> {
        sum(self.hours.iter().flatten())
    }
}

/// Each app's time over several lists, the most used first.
pub fn sum<'a>(lists: impl Iterator<Item = &'a AppTime>) -> Vec<AppTime> {
    let mut totals = [0; APPS.len()];
    for (app, seconds) in lists {
        totals[*app] += seconds;
    }
    let mut apps: Vec<AppTime> = totals.into_iter().enumerate().filter(|a| a.1 > 0).collect();
    apps.sort_by_key(|a| std::cmp::Reverse(a.1));
    apps
}

pub fn today() -> Day {
    let mut hours = vec![Vec::new(); 24];
    hours[5] = vec![(0, 428), (1, 337), (2, 505), (4, 100), (5, 143)];
    hours[6] = vec![
        (0, 500),
        (1, 274),
        (2, 89),
        (3, 309),
        (4, 100),
        (6, 147),
        (9, 31),
    ];
    hours[7] = vec![(0, 71), (1, 284), (5, 107), (10, 25), (11, 20)];
    hours[11] = vec![(1, 42), (4, 75), (7, 69), (8, 40), (12, 10), (13, 9)];
    hours[12] = vec![(0, 20), (2, 139), (14, 15), (15, 5)];
    hours[21] = vec![(0, 11)];
    Day { hours }
}

/// The last seven days, today last.
pub fn days() -> Vec<Day> {
    // (seconds, first hour, the apps' shares in percent)
    const PAST: [(u32, usize, [u32; 8]); 6] = [
        (26_100, 9, [20, 26, 14, 12, 6, 10, 8, 4]),
        (30_240, 8, [24, 22, 18, 16, 5, 7, 5, 3]),
        (18_900, 10, [12, 34, 8, 6, 10, 20, 6, 4]),
        (24_300, 9, [26, 20, 22, 14, 6, 6, 4, 2]),
        (27_915, 8, [22, 24, 20, 10, 8, 8, 6, 2]),
        (19_100, 11, [16, 30, 16, 12, 6, 12, 6, 2]),
    ];
    PAST.into_iter()
        .map(|(seconds, first, shares)| {
            let mut hours = vec![Vec::new(); 24];
            let each = seconds / 10;
            for i in 0..10 {
                // Every other hour is busier.
                let of_hour = if i % 2 == 0 {
                    each + each / 5
                } else {
                    each - each / 5
                };
                let mut left = of_hour;
                for (app, share) in shares.iter().enumerate().skip(1) {
                    let s = of_hour * share / 100;
                    hours[first + i].push((app, s));
                    left -= s;
                }
                hours[first + i].push((0, left));
            }
            Day { hours }
        })
        .chain([today()])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_add_up_to_the_day() {
        for d in days() {
            assert_eq!(d.seconds(), d.apps().iter().map(|a| a.1).sum::<u32>());
        }
    }

    #[test]
    fn the_most_used_comes_first() {
        let apps = today().apps();
        assert!(apps.windows(2).all(|w| w[0].1 >= w[1].1));
    }
}
