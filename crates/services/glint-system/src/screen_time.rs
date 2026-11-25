// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Time spent in each app: today hour by hour, and the last seven days
//! (OLD/src-tauri/src/providers/screen_time.rs).
//!
//! A thread looks every few seconds at whether the user is there (input in
//! the last two minutes) and which app is in front. Everything stays on this
//! PC, in `screen-time.json` of Glint's local folder, for 35 days.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::{process, time};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

const TICK: Duration = Duration::from_secs(5);
/// No input for this long: away from the PC.
const AWAY: u32 = 120;
const KEEP_DAYS: usize = 35;
const SHOWN_DAYS: i64 = 7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInfo {
    pub name: String,
    /// Its exe (lowercase file name), and where it was last seen.
    pub exe: String,
    pub path: String,
}

/// An app (its index in `History::apps`) and its seconds.
pub type AppTime = (usize, u32);

#[derive(Clone, Debug, PartialEq)]
pub struct History {
    /// Every app of these days, the most used first.
    pub apps: Vec<AppInfo>,
    /// The last seven days, today last.
    pub days: Vec<Day>,
}

impl History {
    pub fn today(&self) -> &Day {
        &self.days[self.days.len() - 1]
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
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
    let mut totals: BTreeMap<usize, u32> = BTreeMap::new();
    for (app, seconds) in lists {
        *totals.entry(*app).or_default() += seconds;
    }
    let mut apps: Vec<AppTime> = totals.into_iter().filter(|a| a.1 > 0).collect();
    apps.sort_by_key(|a| std::cmp::Reverse(a.1));
    apps
}

static FEED: Feed<History> = Feed::new("screen-time", Duration::from_secs(15), || {
    let names: Vec<String> = last_days();
    Ok(history(&STORE.lock(), &names))
});

/// The last seven days, once the first is known.
pub fn days() -> Option<Arc<History>> {
    FEED.get()
}

/// What is on disk.
#[derive(Default, Serialize, Deserialize)]
struct Store {
    days: BTreeMap<String, StoredDay>,
    /// Exe -> its name.
    names: BTreeMap<String, String>,
    /// Exe -> where it was last seen.
    #[serde(default)]
    paths: BTreeMap<String, String>,
}

#[derive(Default, Serialize, Deserialize)]
struct StoredDay {
    /// Seconds per app (exe) within each local hour.
    #[serde(default)]
    hour_apps: Vec<HashMap<String, u32>>,
}

impl StoredDay {
    fn apps(&self) -> impl Iterator<Item = &String> {
        self.hour_apps.iter().flat_map(HashMap::keys)
    }
}

impl Store {
    fn add(&mut self, date: &str, hour: usize, exe: &str, path: &str, seconds: u32) {
        let day = self.days.entry(date.to_string()).or_default();
        day.hour_apps.resize(24, HashMap::new());
        *day.hour_apps[hour].entry(exe.to_string()).or_default() += seconds;
        if self.paths.get(exe).is_none_or(|p| p != path) {
            self.paths.insert(exe.to_string(), path.to_string());
        }
        if self.days.len() > KEEP_DAYS {
            while self.days.len() > KEEP_DAYS {
                self.days.pop_first();
            }
            // Names and paths of apps no kept day mentions any more.
            let used: BTreeSet<&String> = self.days.values().flat_map(StoredDay::apps).collect();
            self.names.retain(|k, _| used.contains(k));
            self.paths.retain(|k, _| used.contains(k));
        }
    }
}

static STORE: Mutex<Store> = Mutex::new(Store {
    days: BTreeMap::new(),
    names: BTreeMap::new(),
    paths: BTreeMap::new(),
});

fn file() -> Option<PathBuf> {
    glint_core::paths::local_dir().map(|d| d.join("screen-time.json"))
}

/// Starts measuring, for as long as Glint runs.
pub fn start() {
    if let Some(bytes) = file().and_then(|f| std::fs::read(f).ok()) {
        match serde_json::from_slice(&bytes) {
            Ok(s) => *STORE.lock() = s,
            Err(e) => log::warn!("screen time: unreadable, started again: {e}"),
        }
    }
    let started = std::thread::Builder::new()
        .name("screen-time-track".into())
        .spawn(track);
    if let Err(e) = started {
        log::error!("screen time: {e}");
    }
}

fn track() {
    // Nothing changes while the user is away: nothing to save then.
    let mut dirty = false;
    let mut tick = 0u64;
    loop {
        std::thread::sleep(TICK);
        tick += 1;
        if idle_seconds() < AWAY {
            let window = glint_platform::hwnd(glint_platform::foreground());
            if let Some(path) = process::exe(process::of_window(window)) {
                let exe = process::file_key(&path);
                // The name is read from disk: not under the views' lock.
                let known = STORE.lock().names.contains_key(&exe);
                let name = (!known).then(|| process::display_name(&path));
                let (date, hour) = now();
                let mut s = STORE.lock();
                if let Some(name) = name {
                    s.names.insert(exe.clone(), name);
                }
                s.add(&date, hour, &exe, &path, TICK.as_secs() as u32);
                dirty = true;
            }
        }
        // About once a minute.
        if dirty && tick.is_multiple_of(12) {
            dirty = false;
            save();
        }
    }
}

/// Writes what was measured (Glint is ending, too).
pub fn save() {
    let Some(file) = file() else { return };
    let bytes = serde_json::to_vec(&*STORE.lock());
    let written = bytes
        .map_err(std::io::Error::other)
        .and_then(|b| write(&file, &b));
    if let Err(e) = written {
        log::warn!("screen time: {e}");
    }
}

fn write(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = file.with_extension("tmp");
    std::fs::write(&temp, bytes)?;
    std::fs::rename(&temp, file)
}

fn idle_seconds() -> u32 {
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if !GetLastInputInfo(&mut last).as_bool() {
            return 0;
        }
        GetTickCount().wrapping_sub(last.dwTime) / 1000
    }
}

/// The local date ("2026-11-24") and hour.
fn now() -> (String, usize) {
    let (y, m, d, _, h, _) = time::local_now();
    (date(y.into(), m.into(), d.into()), h as usize)
}

fn date(y: i64, m: i64, d: i64) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// The last local dates, today last.
fn last_days() -> Vec<String> {
    let (y, m, d, ..) = time::local_now();
    let today = time::days_from_civil(y.into(), m.into(), d.into());
    (0..SHOWN_DAYS)
        .rev()
        .map(|back| {
            let (y, m, d) = time::civil_from_days(today - back);
            date(y, m, d)
        })
        .collect()
}

fn history(store: &Store, dates: &[String]) -> History {
    let mut totals: HashMap<&String, u32> = HashMap::new();
    for day in dates.iter().filter_map(|d| store.days.get(d)) {
        for (exe, s) in day.hour_apps.iter().flatten() {
            *totals.entry(exe).or_default() += s;
        }
    }
    let mut exes: Vec<(&String, u32)> = totals.into_iter().collect();
    exes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let index: HashMap<&String, usize> = exes.iter().enumerate().map(|(i, e)| (e.0, i)).collect();
    let days = dates
        .iter()
        .map(|d| {
            let mut hours: Vec<Vec<AppTime>> = store.days.get(d).map_or(Vec::new(), |day| {
                day.hour_apps
                    .iter()
                    .map(|h| {
                        let mut apps: Vec<AppTime> =
                            h.iter().map(|(exe, s)| (index[exe], *s)).collect();
                        apps.sort_by_key(|a| (std::cmp::Reverse(a.1), a.0));
                        apps
                    })
                    .collect()
            });
            hours.resize(24, Vec::new());
            Day { hours }
        })
        .collect();
    let apps = exes
        .into_iter()
        .map(|(exe, _)| AppInfo {
            name: store.names.get(exe).unwrap_or(exe).clone(),
            path: store.paths.get(exe).cloned().unwrap_or_default(),
            exe: exe.clone(),
        })
        .collect();
    History { apps, days }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        let mut s = Store::default();
        s.names.insert("zed.exe".into(), "Zed".into());
        s.add("2026-11-23", 9, "zed.exe", r"C:\zed.exe", 300);
        s.add("2026-11-24", 9, "zed.exe", r"C:\zed.exe", 600);
        s.add("2026-11-24", 9, "brave.exe", r"C:\brave.exe", 1200);
        s.add("2026-11-24", 21, "brave.exe", r"C:\brave.exe", 60);
        s
    }

    fn dates() -> Vec<String> {
        vec![
            "2026-11-22".into(),
            "2026-11-23".into(),
            "2026-11-24".into(),
        ]
    }

    #[test]
    fn days_come_in_order_with_their_apps() {
        let h = history(&store(), &dates());
        assert_eq!(h.apps[0].exe, "brave.exe");
        assert_eq!(h.apps[0].name, "brave.exe", "no name known: the exe's");
        assert_eq!(h.apps[1].name, "Zed");
        let seconds: Vec<u32> = h.days.iter().map(Day::seconds).collect();
        assert_eq!(seconds, [0, 300, 1860]);
        assert_eq!(h.today().apps(), [(0, 1260), (1, 600)]);
        assert_eq!(h.today().hours[9], [(0, 1200), (1, 600)]);
        assert!(h.days.iter().all(|d| d.hours.len() == 24));
    }

    #[test]
    fn old_days_and_their_apps_are_dropped() {
        let mut s = store();
        for i in 0..KEEP_DAYS {
            let d = date(2027, 1, 1 + i as i64);
            s.add(&d, 0, "new.exe", r"C:\new.exe", 5);
        }
        assert_eq!(s.days.len(), KEEP_DAYS);
        assert!(!s.paths.contains_key("zed.exe") && !s.names.contains_key("zed.exe"));
    }

    #[test]
    fn what_is_written_is_read_back() {
        let json = serde_json::to_vec(&store()).unwrap();
        let back: Store = serde_json::from_slice(&json).unwrap();
        assert_eq!(history(&back, &dates()), history(&store(), &dates()));
    }
}
