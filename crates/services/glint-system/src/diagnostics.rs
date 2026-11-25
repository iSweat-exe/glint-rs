// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Logs and crash reports, so "the dock disappeared" can be answered
//! (OLD/src-tauri/src/diagnostics.rs). On this PC only:
//!
//! - every `log` call goes to `glint.log` (and the console, when there is
//!   one), with secrets removed; 2 MB a file, 5 kept;
//! - a panic writes `crash-<unix ms>.txt` next to it.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use glint_core::product;
use glint_platform::{process, registry, time};
use log::{LevelFilter, Log, Metadata, Record};
use parking_lot::Mutex;

const FILE: &str = "glint.log";
const MAX: u64 = 2 * 1024 * 1024;
const KEEP: usize = 5;
/// A crash is "new" (told in Settings) while this file exists.
const UNSEEN: &str = "crash-unseen";

fn dir() -> Option<&'static PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = glint_core::paths::local_dir()?.join("logs");
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir)
    })
    .as_ref()
}

struct Logger {
    /// What `RUST_LOG` asks (a level), else Info.
    level: LevelFilter,
    file: Mutex<Option<File>>,
}

impl Log for Logger {
    fn enabled(&self, m: &Metadata) -> bool {
        // Dependencies: their warnings are kept, their info lines are not.
        let level = if m.target().starts_with("glint") {
            self.level
        } else {
            self.level.min(LevelFilter::Warn)
        };
        m.level() <= level
    }

    fn log(&self, r: &Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let (y, mo, d, ..) = time::local_now();
        let (h, mi, s) = time::local_hms();
        let line = format!(
            "[{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}][{}][{}] {}\n",
            r.level(),
            r.target(),
            redact(&r.args().to_string())
        );
        if cfg!(debug_assertions) {
            eprint!("{line}");
        }
        let mut file = self.file.lock();
        if let Some(f) = file.as_mut() {
            let _ = f.write_all(line.as_bytes());
            if f.metadata().is_ok_and(|m| m.len() > MAX) {
                *file = None;
                *file = open(true);
            }
        }
    }

    fn flush(&self) {
        if let Some(f) = self.file.lock().as_mut() {
            let _ = f.flush();
        }
    }
}

fn open(rotate: bool) -> Option<File> {
    let dir = dir()?;
    let path = dir.join(FILE);
    let full = std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX);
    if rotate || full {
        let old = |n: usize| dir.join(format!("glint.{n}.log"));
        for n in (1..KEEP - 1).rev() {
            let _ = std::fs::rename(old(n), old(n + 1));
        }
        let _ = std::fs::rename(&path, old(1));
    }
    OpenOptions::new().create(true).append(true).open(path).ok()
}

/// Called first in `main`: logs to the file, reports panics.
pub fn init() {
    let level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|l| l.parse().ok())
        .unwrap_or(LevelFilter::Info);
    let logger = Logger {
        level,
        file: Mutex::new(open(false)),
    };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(level);
    }
    report_panics();
    log::info!(
        "Glint {} starting (Windows build {}, {})",
        product::VERSION,
        registry::machine_string(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuild"
        )
        .unwrap_or_default(),
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

fn crash_report(message: &str, location: &str, thread: &str, backtrace: &str) -> String {
    format!(
        "Glint {} crashed\nthread: {thread}\nat: {location}\nmessage: {message}\n\n\
         backtrace:\n{backtrace}\n",
        product::VERSION
    )
}

fn report_panics() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        log::error!("panic on thread {thread} at {location}: {message}");
        if let Some(dir) = dir() {
            let backtrace = std::backtrace::Backtrace::force_capture().to_string();
            let report = crash_report(&redact(&message), &location, &thread, &backtrace);
            let _ = std::fs::write(dir.join(format!("crash-{}.txt", now_ms())), report);
            let _ = std::fs::write(dir.join(UNSEEN), b"");
        }
        log::logger().flush();
        previous(info);
    }));
}

/// Opens the logs' folder.
pub fn open_logs() {
    if let Some(dir) = dir() {
        process::open(&dir.to_string_lossy());
    }
}

/// What the last run crashed on, told once (until Glint starts again).
pub fn last_crash() -> Option<String> {
    static CRASH: OnceLock<Option<String>> = OnceLock::new();
    CRASH
        .get_or_init(|| {
            let dir = dir()?;
            let unseen = dir.join(UNSEEN);
            if !unseen.exists() {
                return None;
            }
            let _ = std::fs::remove_file(unseen);
            let report = std::fs::read_to_string(newest_crash(dir)?).ok()?;
            report
                .lines()
                .find_map(|l| l.strip_prefix("message: "))
                .map(str::to_string)
        })
        .clone()
}

/// The newest `crash-*.txt`, by name (it carries the time).
fn newest_crash(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?;
            let time = name.strip_prefix("crash-")?.strip_suffix(".txt")?;
            Some((time.parse::<u128>().ok()?, p))
        })
        .max()
        .map(|(_, p)| p)
}

/// Removes what must never reach a log someone may send to support: URLs'
/// queries (API keys, private calendars) and long opaque tokens.
pub fn redact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if word.contains("://") {
            let cut = word.find(['?', '#']).unwrap_or(word.len());
            out.push_str(&word[..cut]);
            if cut < word.len() {
                out.push_str("?…");
            }
        } else if word.len() >= 32
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.=+".contains(c))
        {
            out.push_str("[redacted]");
        } else {
            out.push_str(word);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_carries_what_support_needs() {
        let r = crash_report("boom", "src/dock/mod.rs:42", "main", "frames");
        assert!(r.starts_with(&format!("Glint {} crashed", product::VERSION)));
        assert!(r.contains("at: src/dock/mod.rs:42"));
        assert!(r.contains("message: boom"));
        assert!(r.contains("thread: main"));
    }

    #[test]
    fn the_newest_crash_is_picked_by_time() {
        let dir = std::env::temp_dir().join(format!("glint-diag-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(newest_crash(&dir).is_none());
        for n in ["crash-900.txt", "crash-10000.txt", "crash-abc.txt", FILE] {
            std::fs::write(dir.join(n), "x").unwrap();
        }
        let newest = newest_crash(&dir).unwrap();
        assert_eq!(newest.file_name().unwrap(), "crash-10000.txt");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn secrets_never_reach_the_log() {
        let r = redact("GET https://a.com/private/basic.ics?token=s3cr3t failed");
        assert_eq!(r, "GET https://a.com/private/basic.ics?… failed");
        let r = redact("Bearer sk-ant-oat01-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789 refused");
        assert_eq!(r, "Bearer [redacted] refused");
        assert_eq!(redact("Open-Meteo 503"), "Open-Meteo 503");
    }
}
