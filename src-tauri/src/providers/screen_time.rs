//! `screen-time` provider: time in front of the PC today, hour by hour, and
//! per app, by day and by week.
//!
//! A background thread looks every few seconds at whether the user is active
//! (input in the last two minutes) and which app is in front, and adds those
//! seconds to today's hour and to that app. Everything stays on this machine
//! in `%LOCALAPPDATA%\app.glint.dock\screen-time.json` (last 35 days).

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::Provider;
use crate::win;

const TICK: Duration = Duration::from_secs(5);
/// No input for this long = away from the PC.
const IDLE_SECS: u32 = 120;
const KEEP_DAYS: usize = 35;

#[derive(Default, Serialize, Deserialize, Clone)]
struct Day {
    /// Active seconds per local hour.
    hours: Vec<u32>,
    /// Active seconds per app (lower-cased exe name).
    apps: HashMap<String, u32>,
    /// Active seconds per app within each local hour (Day Timeline's stacked bars).
    #[serde(default)]
    hour_apps: Vec<HashMap<String, u32>>,
}

#[derive(Default, Serialize, Deserialize)]
struct Store {
    days: BTreeMap<String, Day>,
    /// Exe name -> friendly name, for display.
    names: HashMap<String, String>,
    /// Exe name -> full path last seen, for the app's icon in the panel.
    #[serde(default)]
    paths: HashMap<String, String>,
}

fn path() -> PathBuf {
    crate::migrate::local_dir().join("screen-time.json")
}

fn today() -> (String, usize) {
    let t = unsafe { GetLocalTime() };
    (
        format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay),
        t.wHour as usize,
    )
}

/// The last `n` local dates ("YYYY-MM-DD"), oldest first, today last.
fn last_days(n: i64) -> Vec<String> {
    let t = unsafe { GetLocalTime() };
    let today = crate::web::days_from_civil(t.wYear as i64, t.wMonth as i64, t.wDay as i64);
    (0..n)
        .rev()
        .map(|back| {
            let (y, m, d) = crate::web::civil_from_days(today - back);
            format!("{y:04}-{m:02}-{d:02}")
        })
        .collect()
}

fn idle_secs() -> u32 {
    let mut li = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut li) }.as_bool() {
        return 0;
    }
    let now = unsafe { windows::Win32::System::SystemInformation::GetTickCount() };
    now.wrapping_sub(li.dwTime) / 1000
}

pub struct ScreenTimeProvider {
    store: Arc<Mutex<Store>>,
}

impl ScreenTimeProvider {
    pub fn new() -> Self {
        let store: Store = std::fs::read(path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let store = Arc::new(Mutex::new(store));
        let s = store.clone();
        std::thread::Builder::new()
            .name("screen-time".into())
            .spawn(move || track(s))
            .ok();
        Self { store }
    }
}

fn track(store: Arc<Mutex<Store>>) {
    let mut ticks = 0u32;
    // Something changed since the last save (nothing does while the user is away).
    let mut dirty = false;
    loop {
        std::thread::sleep(TICK);
        if idle_secs() < IDLE_SECS {
            dirty = true;
            let (date, hour) = today();
            let fg = unsafe { GetForegroundWindow() };
            let exe = (!fg.0.is_null()).then(|| win::window_exe(fg)).flatten();
            // Reading the exe's version info hits the disk: not under the lock
            // the UI's snapshot waits on.
            let named = exe.as_ref().map(|e| {
                let key = win::file_key(e);
                let known = store.lock().names.contains_key(&key);
                (key, (!known).then(|| win::exe_display_name(e)))
            });
            let mut s = store.lock();
            if let Some((key, name)) = named {
                if let Some(name) = name {
                    s.names.insert(key.clone(), name);
                }
                if let Some(e) = exe.as_ref()
                    && s.paths.get(&key) != Some(e)
                {
                    s.paths.insert(key, e.clone());
                }
            }
            let day = s.days.entry(date).or_default();
            if day.hours.len() != 24 {
                day.hours.resize(24, 0);
            }
            day.hours[hour] += TICK.as_secs() as u32;
            if let Some(exe) = exe {
                let key = win::file_key(&exe);
                *day.apps.entry(key.clone()).or_default() += TICK.as_secs() as u32;
                if day.hour_apps.len() != 24 {
                    day.hour_apps.resize(24, HashMap::new());
                }
                *day.hour_apps[hour].entry(key).or_default() += TICK.as_secs() as u32;
            }
            let mut dropped = false;
            while s.days.len() > KEEP_DAYS {
                let first = s.days.keys().next().cloned();
                if let Some(k) = first {
                    s.days.remove(&k);
                    dropped = true;
                }
            }
            // Names and paths of apps no kept day mentions any more.
            if dropped {
                let Store { days, names, paths } = &mut *s;
                let used: std::collections::HashSet<&String> =
                    days.values().flat_map(|d| d.apps.keys()).collect();
                names.retain(|k, _| used.contains(k));
                paths.retain(|k, _| used.contains(k));
            }
        }
        ticks += 1;
        // Save about once a minute, when there is something new.
        if ticks.is_multiple_of(12) && dirty {
            dirty = false;
            let bytes = serde_json::to_vec(&*store.lock());
            if let Ok(bytes) = bytes {
                let p = path();
                if let Some(dir) = p.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let tmp = p.with_extension("tmp");
                if std::fs::write(&tmp, bytes).is_ok() {
                    let _ = std::fs::rename(&tmp, &p);
                }
            }
        }
    }
}

impl Provider for ScreenTimeProvider {
    fn id(&self) -> &'static str {
        "screen-time"
    }

    fn default_interval(&self) -> Duration {
        Duration::from_secs(30)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let s = self.store.lock();
        let (date, _) = today();
        let day = s.days.get(&date).cloned().unwrap_or_default();
        let mut hours = day.hours.clone();
        hours.resize(24, 0);
        let total: u32 = hours.iter().sum();
        let mut apps: Vec<_> = day.apps.iter().collect();
        apps.sort_by(|a, b| b.1.cmp(a.1));
        let top: Vec<Value> = apps
            .into_iter()
            .take(8)
            .map(|(k, v)| json!({ "key": k, "name": s.names.get(k).cloned().unwrap_or_else(|| k.clone()), "seconds": v }))
            .collect();
        // Last 7 calendar days, oldest first (days without data count as 0).
        let week: Vec<Value> = last_days(7)
            .into_iter()
            .map(|d| {
                let seconds = s
                    .days
                    .get(&d)
                    .map_or(0, |day| day.hours.iter().sum::<u32>());
                json!({ "date": d, "seconds": seconds })
            })
            .collect();
        // Per hour, the apps used in it (biggest first, at most 6 each).
        let mut by_hour: Vec<Value> = Vec::with_capacity(24);
        for h in 0..24 {
            let mut list: Vec<(&String, &u32)> = day
                .hour_apps
                .get(h)
                .map(|m| m.iter().collect())
                .unwrap_or_default();
            list.sort_by(|a, b| b.1.cmp(a.1));
            by_hour.push(Value::Array(
                list.into_iter()
                    .take(6)
                    .map(|(k, v)| json!({ "key": k, "seconds": v }))
                    .collect(),
            ));
        }
        // The App Usage panel: each of the last 7 days in full (every app,
        // every hour), plus the name and exe path of each app seen in them.
        let mut seen: std::collections::BTreeSet<&String> = Default::default();
        let days: Vec<Value> = last_days(7)
            .into_iter()
            .map(|d| {
                let Some(day) = s.days.get(&d) else {
                    return json!({ "date": d, "seconds": 0, "hours": vec![0u32; 24], "apps": [], "hourApps": vec![Value::Array(vec![]); 24] });
                };
                let mut hours = day.hours.clone();
                hours.resize(24, 0);
                let mut apps: Vec<(&String, &u32)> = day.apps.iter().collect();
                apps.sort_by(|a, b| b.1.cmp(a.1));
                seen.extend(apps.iter().map(|(k, _)| *k));
                let hour_apps: Vec<Value> = (0..24)
                    .map(|h| {
                        let mut list: Vec<(&String, &u32)> = day.hour_apps.get(h).map(|m| m.iter().collect()).unwrap_or_default();
                        list.sort_by(|a, b| b.1.cmp(a.1));
                        Value::Array(list.into_iter().map(|(k, v)| json!({ "key": k, "seconds": v })).collect())
                    })
                    .collect();
                json!({
                    "date": d,
                    "seconds": hours.iter().sum::<u32>(),
                    "hours": hours,
                    "apps": apps.into_iter().map(|(k, v)| json!({ "key": k, "seconds": v })).collect::<Vec<_>>(),
                    "hourApps": hour_apps,
                })
            })
            .collect();
        let info: serde_json::Map<String, Value> = seen
            .into_iter()
            .map(|k| (k.clone(), json!({ "name": s.names.get(k).cloned().unwrap_or_else(|| k.clone()), "path": s.paths.get(k) })))
            .collect();
        Ok(
            json!({ "total": total, "hours": hours, "apps": top, "week": week, "hourApps": by_hour, "days": days, "appInfo": info }),
        )
    }
}
