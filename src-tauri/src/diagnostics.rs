//! Logs and crash reports, so "the dock disappeared" can be answered.
//!
//! - Every `log::` call (Rust) and every `log_frontend` call (UI) goes to
//!   `%LOCALAPPDATA%\<identifier>\logs\glint.log`, rotated at 2 MB, 5 files kept.
//! - A panic writes `crash-<unix ms>.txt` next to it (message, location,
//!   backtrace, version) before the shell's own hook restores the taskbar.
//! - Settings > General > Diagnostics opens the folder, and the UI asks
//!   `diagnostics_last_crash` at startup to say when the last run crashed.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();

const LOG_FILE: &str = "glint";
/// A crash report is "new" (shown once in the UI) while this marker exists.
const UNSEEN: &str = "crash-unseen";

pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(Target::new(TargetKind::LogDir {
            file_name: Some(LOG_FILE.into()),
        }))
        .target(Target::new(TargetKind::Stdout))
        .level(level)
        // Chatty dependencies: their warnings are kept, their info lines are not.
        .level_for("tao", log::LevelFilter::Warn)
        .level_for("wry", log::LevelFilter::Warn)
        .level_for("tauri", log::LevelFilter::Warn)
        .max_file_size(2 * 1024 * 1024)
        .rotation_strategy(RotationStrategy::KeepSome(5))
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .build()
}

/// Called first in `setup`: remembers the folder, installs the panic hook and
/// writes the session header.
pub fn init<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(dir) = app.path().app_log_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = LOG_DIR.set(dir);
    }
    install_panic_hook(app.package_info().version.to_string());
    log::info!(
        "Glint {} starting (Windows build {}, {})",
        app.package_info().version,
        crate::win::os_build().unwrap_or_default(),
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
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// The text of a crash report; pure so it can be tested.
pub fn crash_report(
    version: &str,
    message: &str,
    location: &str,
    thread: &str,
    backtrace: &str,
) -> String {
    format!(
        "Glint {version} crashed\n\
         thread: {thread}\n\
         at: {location}\n\
         message: {message}\n\n\
         backtrace:\n{backtrace}\n"
    )
}

fn install_panic_hook(version: String) {
    let prev = std::panic::take_hook();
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
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        log::error!("panic on thread {thread} at {location}: {message}");
        if let Some(dir) = LOG_DIR.get() {
            let report = crash_report(&version, &redact(&message), &location, &thread, &backtrace);
            let _ = std::fs::write(dir.join(format!("crash-{}.txt", now_ms())), report);
            let _ = std::fs::write(dir.join(UNSEEN), b"");
        }
        log::logger().flush();
        prev(info);
    }));
}

/// Newest `crash-*.txt` in `dir`, by name (names carry the time).
pub fn newest_crash(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("crash-") && n.ends_with(".txt"))
        })
        .max_by_key(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("crash-"))
                .and_then(|s| s.parse::<u128>().ok())
                .unwrap_or(0)
        })
}

/// Removes what must never reach a log file someone may send to support:
/// URL query strings and fragments (API keys, private calendar tokens) and
/// long opaque tokens (bearer keys, OAuth tokens).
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
                .all(|c| c.is_ascii_alphanumeric() || "-_.=+/".contains(c))
        {
            out.push_str("[redacted]");
        } else {
            out.push_str(word);
        }
    }
    out
}

/// "calendar.google.com" from a URL, for logs that must not carry the URL.
pub fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_string()
}

/// UI messages and errors (window.onerror, failed fetches) into the same log.
#[tauri::command]
pub fn log_frontend(level: String, message: String) {
    // A runaway loop in the UI must not fill the disk.
    let message: String = redact(&message).chars().take(2000).collect();
    match level.as_str() {
        "error" => log::error!(target: "ui", "{message}"),
        "warn" => log::warn!(target: "ui", "{message}"),
        "debug" => log::debug!(target: "ui", "{message}"),
        _ => log::info!(target: "ui", "{message}"),
    }
}

/// Opens the logs folder in Explorer.
#[tauri::command]
pub fn diagnostics_open_logs() -> Result<(), String> {
    let dir = LOG_DIR.get().ok_or("no log folder")?;
    std::process::Command::new("explorer")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The first line of the last crash, once: true only the first time it is
/// asked after a crash (the UI shows it then forgets it).
#[tauri::command]
pub fn diagnostics_last_crash() -> Option<String> {
    let dir = LOG_DIR.get()?;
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_carries_what_support_needs() {
        let r = crash_report("1.2.3", "boom", "src/shell/mod.rs:42", "main", "frames");
        assert!(r.starts_with("Glint 1.2.3 crashed"));
        assert!(r.contains("at: src/shell/mod.rs:42"));
        assert!(r.contains("message: boom"));
        assert!(r.contains("thread: main"));
    }

    #[test]
    fn newest_crash_is_picked_by_time_not_name_order() {
        let dir = std::env::temp_dir().join(format!("glint-diag-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        for n in [
            "crash-900.txt",
            "crash-10000.txt",
            "crash-abc.txt",
            "glint.log",
        ] {
            std::fs::write(dir.join(n), "x").unwrap();
        }
        assert_eq!(
            newest_crash(&dir).unwrap().file_name().unwrap(),
            "crash-10000.txt"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn secrets_never_reach_the_log() {
        let r = redact(
            "GET https://calendar.google.com/calendar/ical/x/private-abc123/basic.ics?token=s3cr3t failed",
        );
        assert!(!r.contains("s3cr3t"));
        assert!(
            r.contains("https://calendar.google.com/calendar/ical/x/private-abc123/basic.ics?…")
        );
        let r = redact("Bearer sk-ant-oat01-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789 refused");
        assert_eq!(r, "Bearer [redacted] refused");
        assert_eq!(redact("Open-Meteo 503"), "Open-Meteo 503");
        assert_eq!(
            host_of("https://p01-caldav.icloud.com/published/2/ABC?x=1"),
            "p01-caldav.icloud.com"
        );
    }

    #[test]
    fn no_crash_in_an_empty_folder() {
        let dir = std::env::temp_dir().join(format!("glint-diag-empty-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(newest_crash(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
