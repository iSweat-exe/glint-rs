// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The Claude plan's limits, and who is signed in to Claude Code.
//!
//! Without consent, only Claude Code's own cache in `~/.claude.json` (or the
//! user's status line) is read, Claude Desktop's HTTP cache (`desktop.rs`),
//! or, if turned on, what `claude -p /usage`
//! prints. Live usage (opt-in) asks Anthropic with Claude
//! Code's sign-in: the token is read from its file and sent only to
//! api.anthropic.com; it is never stored, logged nor refreshed.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use glint_platform::http;
use glint_platform::time::unix_ms;
use parking_lot::Mutex;
use serde_json::Value;

use super::{Account, Limits, Source, Window, desktop, home, parse_iso};

/// Both sources give `resets_at` in Unix seconds or ISO, and the percentage
/// as `used_percentage` (the status line) or `utilization` (the cache).
fn window(w: Option<&Value>) -> Option<Window> {
    let w = w.filter(|w| w.is_object())?;
    let used = w
        .get("used_percentage")
        .or_else(|| w.get("utilization"))
        .and_then(Value::as_f64)?;
    let resets_at = w.get("resets_at").and_then(|r| {
        r.as_i64()
            .map(|s| s * 1000)
            .or_else(|| r.as_str().and_then(parse_iso))
    });
    Some(Window {
        used: (used / 100.0) as f32,
        resets_at,
    })
}

fn limits(v: &Value, updated: Option<i64>, source: Source) -> Option<Limits> {
    Some(Limits {
        five_hour: window(v.get("five_hour"))?,
        seven_day: window(v.get("seven_day")),
        updated: updated.unwrap_or(0),
        source,
    })
}

/// `claude-limits.json`, written by the user's status line (`rate_limits`,
/// plus `updated_at` in Unix seconds).
fn from_status_line(v: &Value) -> Option<Limits> {
    let at = v
        .get("updated_at")
        .and_then(Value::as_i64)
        .map(|s| s * 1000);
    limits(v, at, Source::ClaudeCode)
}

/// Claude Code caches the usage it fetches. Not another account's.
fn from_claude_config(v: &Value) -> Option<Limits> {
    let c = v.get("cachedUsageUtilization")?;
    let signed_in = v
        .pointer("/oauthAccount/accountUuid")
        .and_then(Value::as_str);
    let owner = c.get("accountUuid").and_then(Value::as_str);
    if let (Some(a), Some(b)) = (signed_in, owner)
        && a != b
    {
        return None;
    }
    let at = c.get("fetchedAtMs").and_then(Value::as_i64);
    limits(c.get("utilization")?, at, Source::ClaudeCode)
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// `~/.claude.json` can weigh megabytes: parsed again only when it changes.
fn config() -> (Option<Limits>, Option<String>) {
    type Found = (Option<Limits>, Option<String>);
    type Stamped = Option<((u64, SystemTime), Found)>;
    static LAST: Mutex<Stamped> = Mutex::new(None);
    let Some(path) = home().map(|h| h.join(".claude.json")) else {
        return Default::default();
    };
    let Some(stamp) = std::fs::metadata(&path)
        .ok()
        .and_then(|m| Some((m.len(), m.modified().ok()?)))
    else {
        return Default::default();
    };
    if let Some((at, v)) = LAST.lock().as_ref()
        && *at == stamp
    {
        return v.clone();
    }
    let v = read_json(&path).map_or_else(Found::default, |v| {
        let organization = v
            .pointer("/oauthAccount/organizationUuid")
            .and_then(Value::as_str)
            .map(str::to_owned);
        (from_claude_config(&v), organization)
    });
    *LAST.lock() = Some((stamp, v.clone()));
    v
}

/// The most recent of the local sources.
pub(super) fn local_limits() -> Option<Limits> {
    let bridge = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .and_then(|d| read_json(&d.join("Glint").join("claude-limits.json")))
        .and_then(|v| from_status_line(&v));
    let (cached, organization) = config();
    let desktop = DESKTOP
        .load(Ordering::Relaxed)
        .then(|| desktop::last_usage(organization.as_deref(), unix_ms()))
        .flatten()
        .and_then(|(v, at)| limits(&v, Some(at), Source::ClaudeDesktop));
    [bridge, cached, desktop, command_limits(unix_ms())]
        .into_iter()
        .flatten()
        .max_by_key(|l| l.updated)
}

static DESKTOP: AtomicBool = AtomicBool::new(false);

/// True when it changed.
pub(super) fn set_desktop(on: bool) -> bool {
    DESKTOP.swap(on, Ordering::Relaxed) != on
}

static COMMAND: AtomicBool = AtomicBool::new(false);
/// The last reading, and when `claude` was asked.
static ASKED: Mutex<Option<(i64, Option<Limits>)>> = Mutex::new(None);
const COMMAND_EVERY: i64 = 5 * 60_000;
/// After a text that could not be read: an old `claude` may take `/usage` for
/// a question, which costs.
const COMMAND_BACKOFF: i64 = 6 * 60 * 60_000;
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

/// True when it changed.
pub(super) fn set_command(on: bool) -> bool {
    let changed = COMMAND.swap(on, Ordering::Relaxed) != on;
    if changed {
        *ASKED.lock() = None;
    }
    changed
}

pub(super) fn command_failed() -> bool {
    COMMAND.load(Ordering::Relaxed) && matches!(*ASKED.lock(), Some((_, None)))
}

/// What `claude -p /usage` prints.
fn ask_claude() -> Option<String> {
    let mut run = Command::new(claude_exe()?);
    if let Some(dir) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Glint")) {
        run.current_dir(dir);
    }
    let mut child = run
        .args(["-p", "/usage", "--no-session-persistence"])
        .env(glint_claude::PROBE, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .spawn()
        .ok()?;
    let start = Instant::now();
    while child.try_wait().ok()?.is_none() {
        if start.elapsed() > COMMAND_TIMEOUT {
            let _ = child.kill();
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let out = child.wait_with_output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn command_limits(now: i64) -> Option<Limits> {
    if !COMMAND.load(Ordering::Relaxed) {
        return None;
    }
    if let Some((at, last)) = ASKED.lock().as_ref() {
        let every = if last.is_some() {
            COMMAND_EVERY
        } else {
            COMMAND_BACKOFF
        };
        if now - at < every {
            return last.clone();
        }
    }
    let read = ask_claude()
        .and_then(|text| glint_claude::parse_usage(&text))
        .map(|(session, week)| {
            let window = |used| Window {
                used,
                resets_at: None,
            };
            Limits {
                five_hour: window(session),
                seven_day: week.map(window),
                updated: unix_ms(),
                source: Source::ClaudeCode,
            }
        });
    *ASKED.lock() = Some((now, read.clone()));
    read
}

/// The user agreed (Settings › Claude) to Glint reading the sign-in.
static CONSENT: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicBool = AtomicBool::new(false);
/// The last answer, and when it was asked.
static CACHE: Mutex<Option<(i64, Result<Limits, String>)>> = Mutex::new(None);
const LIVE_EVERY: i64 = 2 * 60_000;
/// After "too many requests".
const LIVE_BACKOFF: i64 = 10 * 60_000;
const URL: &str = "https://api.anthropic.com/api/oauth/usage";

/// True when something changed.
pub(super) fn set_live(consent: bool, live: bool) -> bool {
    let live = consent && live;
    let changed = CONSENT.swap(consent, Ordering::Relaxed) != consent
        || LIVE.swap(live, Ordering::Relaxed) != live;
    if changed {
        *CACHE.lock() = None;
    }
    changed
}

/// Claude Code's OAuth access token, if still valid. Never refreshed here:
/// refreshing would rotate the token Claude Code itself relies on.
fn token(now: i64) -> Result<String, String> {
    let path = home()
        .ok_or("no home folder")?
        .join(".claude")
        .join(".credentials.json");
    let v = read_json(&path).ok_or("not signed in to Claude Code")?;
    let o = v
        .get("claudeAiOauth")
        .ok_or("Claude Code is not signed in with a Claude account")?;
    let token = o
        .get("accessToken")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .ok_or("no Claude Code sign-in")?;
    // expiresAt is Unix ms (s in some files); unknown units: just try.
    if let Some(exp) = o.get("expiresAt").and_then(Value::as_i64) {
        let exp_ms = if exp > 100_000_000_000 {
            Some(exp)
        } else if exp > 1_000_000_000 {
            Some(exp * 1000)
        } else {
            None
        };
        if exp_ms.is_some_and(|e| e <= now) {
            return Err("Claude Code sign-in expired: open Claude Code once to renew it".into());
        }
    }
    Ok(token.to_string())
}

fn fetch(token: &str) -> Result<Limits, String> {
    let r = http::get(URL)
        .bearer(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("Accept", "application/json")
        .header("Cache-Control", "no-cache")
        .send()?;
    match r.status {
        200..=299 => {}
        401 | 403 => {
            return Err(
                "Anthropic refused the Claude Code sign-in: open Claude Code once to renew it"
                    .into(),
            );
        }
        s => return Err(format!("Anthropic answered HTTP {s}")),
    }
    let v: Value = serde_json::from_str(&r.text()).map_err(|_| "unexpected answer")?;
    limits(&v, Some(unix_ms()), Source::Anthropic)
        .ok_or_else(|| "no plan usage in Anthropic's answer".into())
}

/// `None` when live usage is off; otherwise the last answer, or why there is none.
pub(super) fn live_limits(now: i64) -> Option<Result<Limits, String>> {
    if !LIVE.load(Ordering::Relaxed) {
        return None;
    }
    if let Some((at, r)) = CACHE.lock().as_ref() {
        let limited = r.as_ref().err().is_some_and(|e| e.contains("429"));
        if now - at < if limited { LIVE_BACKOFF } else { LIVE_EVERY } {
            return Some(r.clone());
        }
    }
    let r = token(now).and_then(|t| fetch(&t));
    // Turned off meanwhile: nothing is kept.
    if LIVE.load(Ordering::Relaxed) {
        *CACHE.lock() = Some((now, r.clone()));
    }
    Some(r)
}

const NO_WINDOW: u32 = 0x0800_0000;

/// Claude Code's executable: on PATH, or where its installer puts it.
fn claude_exe() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>());
    let local = home().map(|h| h.join(".local").join("bin"));
    on_path
        .chain(local)
        .flat_map(|dir| ["claude.exe", "claude.cmd"].map(|n| dir.join(n)))
        .find(|p| p.is_file())
}

/// Without consent, the sign-in's file is only checked to exist.
pub(super) fn account() -> Account {
    let Some(file) = home().map(|h| h.join(".claude").join(".credentials.json")) else {
        return Account::NotInstalled;
    };
    if !file.is_file() {
        let installed =
            claude_exe().is_some() || home().is_some_and(|h| h.join(".claude").is_dir());
        return if installed {
            Account::NotSignedIn
        } else {
            Account::NotInstalled
        };
    }
    if !CONSENT.load(Ordering::Relaxed) {
        return Account::SignedIn { plan: None };
    }
    let oauth = read_json(&file).and_then(|c| c.get("claudeAiOauth").cloned());
    let text = |k: &str| {
        oauth
            .as_ref()
            .and_then(|o| o.get(k)?.as_str())
            .filter(|s| !s.is_empty())
    };
    if text("accessToken").is_none() {
        Account::NotSignedIn
    } else if token(unix_ms()).is_err() {
        Account::Expired
    } else {
        Account::SignedIn {
            plan: text("subscriptionType").map(|p| {
                let mut c = p.chars();
                let first = c.next().map(|c| c.to_uppercase().to_string());
                format!("Claude {}{}", first.unwrap_or_default(), c.as_str())
            }),
        }
    }
}

/// Opens Claude Code in a console: its first run signs in, and a run with an
/// expired sign-in renews it.
pub(super) fn sign_in() {
    let exe = claude_exe().map_or("claude".into(), |p| p.display().to_string());
    if let Err(e) = Command::new("cmd")
        .args(["/c", "start", "Claude Code", "cmd", "/k", &exe])
        .creation_flags(NO_WINDOW)
        .spawn()
    {
        log::warn!("could not open Claude Code: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn limits_come_from_the_local_sources() {
        let config = json!({
            "oauthAccount": { "accountUuid": "a" },
            "cachedUsageUtilization": {
                "fetchedAtMs": 1_000,
                "accountUuid": "a",
                "utilization": {
                    "five_hour": { "utilization": 29, "resets_at": "1970-01-01T00:00:10.000+00:00" },
                    "seven_day": { "utilization": 31.5, "resets_at": null }
                }
            }
        });
        let l = from_claude_config(&config).unwrap();
        assert_eq!(l.five_hour.resets_at, Some(10_000));
        assert!((l.five_hour.used - 0.29).abs() < 1e-6);
        assert!((l.seven_day.unwrap().used - 0.315).abs() < 1e-6);
        assert_eq!(l.updated, 1_000);
        // Another account's is not shown.
        let mut other = config.clone();
        other["oauthAccount"]["accountUuid"] = json!("b");
        assert!(from_claude_config(&other).is_none());

        let line =
            json!({ "five_hour": { "used_percentage": 12, "resets_at": 20 }, "updated_at": 5 });
        let l = from_status_line(&line).unwrap();
        assert_eq!((l.five_hour.resets_at, l.updated), (Some(20_000), 5_000));
        assert!(l.seven_day.is_none());
    }

    #[test]
    fn live_usage_needs_consent() {
        assert!(live_limits(0).is_none());
        set_live(false, true);
        assert!(live_limits(0).is_none());
    }
}
