//! Data providers: Rust-side sources of live data for widgets.
//!
//! A provider produces JSON snapshots. The registry polls a provider only
//! while at least one widget is subscribed, at the fastest interval asked for,
//! and pushes each snapshot to the UI as the event `provider://<id>`.
//!
//! Adding a provider (Now Playing via SMTC, audio, network, ...) = implement
//! `Provider` in a new file and add one line to `Registry::new`. Providers that
//! are event-driven rather than polled can call `Registry::push` themselves.

pub mod ai_usage;
mod apps;
pub mod clipboard;
mod hardware;
pub mod media;
mod processes;
mod screen_time;
mod sensors;
mod system;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use parking_lot::Mutex;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, State};

pub trait Provider: Send + Sync {
    fn id(&self) -> &'static str;
    /// Used when a subscriber does not ask for a specific interval.
    fn default_interval(&self) -> Duration;
    fn snapshot(&self) -> Result<Value, String>;
}

#[derive(Serialize, Clone)]
pub struct Payload {
    pub source: &'static str,
    pub data: Value,
    /// Unix milliseconds.
    pub ts: u64,
}

struct Subscription {
    count: usize,
    interval: Duration,
    stop: Arc<AtomicBool>,
}

pub struct Registry {
    providers: HashMap<&'static str, Arc<dyn Provider>>,
    subs: Mutex<HashMap<&'static str, Subscription>>,
    last: Arc<Mutex<HashMap<&'static str, Payload>>>,
}

/// Providers asked to take a snapshot now instead of at their next tick
/// (Windows told us something changed: a new track, play/pause...).
fn wakes() -> &'static Mutex<std::collections::HashSet<&'static str>> {
    static W: std::sync::OnceLock<Mutex<std::collections::HashSet<&'static str>>> =
        std::sync::OnceLock::new();
    W.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

/// Event-driven providers call this from their OS event handlers.
pub fn wake(id: &'static str) {
    wakes().lock().insert(id);
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl Registry {
    pub fn new() -> Self {
        let list: Vec<Arc<dyn Provider>> = vec![
            Arc::new(system::SystemProvider::new()),
            Arc::new(apps::AppsProvider),
            Arc::new(media::MediaProvider),
            Arc::new(clipboard::ClipboardProvider),
            Arc::new(ai_usage::AiUsageProvider),
            Arc::new(screen_time::ScreenTimeProvider::new()),
            Arc::new(processes::ProcessesProvider::new()),
            Arc::new(crate::controls::ControlsProvider),
        ];
        Self {
            providers: list.into_iter().map(|p| (p.id(), p)).collect(),
            subs: Mutex::new(HashMap::new()),
            last: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn get(&self, id: &str) -> Result<Arc<dyn Provider>, String> {
        self.providers
            .get(id)
            .cloned()
            .ok_or_else(|| format!("unknown provider '{id}'"))
    }

    fn subscribe(&self, app: AppHandle, id: &str, interval: Option<u64>) -> Result<(), String> {
        let p = self.get(id)?;
        let want = interval
            .map(Duration::from_millis)
            .unwrap_or(p.default_interval())
            .max(Duration::from_millis(250));
        let mut subs = self.subs.lock();
        if let Some(s) = subs.get_mut(p.id()) {
            s.count += 1;
            if want < s.interval {
                // Restart the poller at the faster rate.
                s.stop.store(true, Ordering::SeqCst);
                s.interval = want;
                s.stop = self.spawn(app, p, want);
            }
            return Ok(());
        }
        let stop = self.spawn(app, p.clone(), want);
        subs.insert(
            p.id(),
            Subscription {
                count: 1,
                interval: want,
                stop,
            },
        );
        Ok(())
    }

    fn unsubscribe(&self, id: &str) {
        let mut subs = self.subs.lock();
        let Some(key) = subs.keys().find(|k| **k == id).copied() else {
            return;
        };
        if let Some(s) = subs.get_mut(key) {
            s.count = s.count.saturating_sub(1);
            if s.count == 0 {
                s.stop.store(true, Ordering::SeqCst);
                subs.remove(key);
            }
        }
    }

    /// Drops every subscription (the UI reloaded and will subscribe again).
    fn reset(&self) {
        for (_, s) in self.subs.lock().drain() {
            s.stop.store(true, Ordering::SeqCst);
        }
    }

    fn spawn(&self, app: AppHandle, p: Arc<dyn Provider>, every: Duration) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let last = self.last.clone();
        std::thread::spawn(move || {
            let event = format!("provider://{}", p.id());
            // Data last pushed to the UI: identical snapshots (nothing playing
            // changed, same open apps...) are not sent again, which spares the
            // IPC round trip and a re-render of every widget reading them.
            let mut sent: Option<Value> = None;
            while !flag.load(Ordering::SeqCst) {
                match p.snapshot() {
                    Ok(data) => {
                        let payload = Payload {
                            source: p.id(),
                            data,
                            ts: now_ms(),
                        };
                        if sent.as_ref() != Some(&payload.data) {
                            let _ = app.emit(&event, &payload);
                            sent = Some(payload.data.clone());
                        }
                        last.lock().insert(p.id(), payload);
                    }
                    Err(e) => {
                        // The next good snapshot must reach the UI, even if unchanged.
                        sent = None;
                        let _ = app.emit(&format!("{event}/error"), e);
                    }
                }
                // Sleep in small steps so unsubscribe stops the thread promptly.
                let mut slept = Duration::ZERO;
                while slept < every
                    && !flag.load(Ordering::SeqCst)
                    && !wakes().lock().remove(p.id())
                {
                    let step = Duration::from_millis(100).min(every - slept);
                    std::thread::sleep(step);
                    slept += step;
                }
            }
        });
        stop
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn provider_list(reg: State<'_, Registry>) -> Vec<&'static str> {
    let mut ids: Vec<_> = reg.providers.keys().copied().collect();
    ids.sort_unstable();
    ids
}

/// Reads a provider now. Snapshots block (file reads, WinRT calls, the opt-in
/// HTTP request), so they run on the blocking pool, not on an async worker.
#[tauri::command]
pub async fn provider_snapshot(
    reg: State<'_, Registry>,
    source: String,
) -> Result<Payload, String> {
    let p = reg.get(&source)?;
    let last = reg.last.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let payload = Payload {
            source: p.id(),
            data: p.snapshot()?,
            ts: now_ms(),
        };
        last.lock().insert(p.id(), payload.clone());
        Ok(payload)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn provider_subscribe(
    app: AppHandle,
    reg: State<'_, Registry>,
    source: String,
    interval_ms: Option<u64>,
) -> Result<(), String> {
    reg.subscribe(app, &source, interval_ms)
}

#[tauri::command]
pub fn provider_unsubscribe(reg: State<'_, Registry>, source: String) {
    reg.unsubscribe(&source)
}

#[tauri::command]
pub fn provider_reset(reg: State<'_, Registry>) {
    reg.reset()
}
