//! `ai-usage` provider: Claude Code and Codex usage, read from their local
//! logs (no network, no credentials), plus one opt-in live source.
//!
//! - Claude Code writes one JSONL line per message under ~/.claude/projects,
//!   with the model and token usage. We rebuild the 5-hour session blocks
//!   (a block starts at the hour of the first message after the previous
//!   block ended) and aggregate tokens. The plan percentages (5-hour and
//!   weekly) come from Claude Code's own cache in ~/.claude.json, or from the
//!   status-line bridge, whichever is newer; without either, the UI compares
//!   the current session with the user's biggest one of the last 14 days.
//! - Codex records the plan's rate limits (used %, window, reset) in its
//!   session logs under ~/.codex/sessions: those are real percentages.
//! - Optional, off by default ("Live Claude plan usage" in Settings): the plan
//!   usage is asked to Anthropic with Claude Code's own sign-in, as Claude
//!   Desktop does. The token is read from ~/.claude/.credentials.json and sent
//!   only to api.anthropic.com; it is never stored, logged nor refreshed.
//!
//! Logs are append-only, so files are parsed incrementally from the last offset.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use parking_lot::Mutex;
use serde_json::{json, Value};

use super::Provider;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const BLOCK: i64 = 5 * HOUR;
const HISTORY: i64 = 14 * DAY;

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

/// "2026-11-18T14:39:17.574Z" → Unix ms (UTC only, which is what both tools write).
pub fn parse_iso(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let ms = if b.get(19) == Some(&b'.') {
        let frac: String = s[20..].chars().take_while(|c| c.is_ascii_digit()).take(3).collect();
        format!("{frac:0<3}").parse::<i64>().unwrap_or(0)
    } else {
        0
    };
    // Days from civil (Howard Hinnant).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 24 + h) * 60 + mi) * 60_000 + se * 1000 + ms)
}

/// "claude-opus-5-5" → "Opus 5.5", "claude-sonnet-4-5-20250929" → "Sonnet 4.5".
pub fn model_label(id: &str) -> String {
    let rest = id.strip_prefix("claude-").unwrap_or(id);
    let mut parts: Vec<&str> = rest.split('-').filter(|p| !(p.len() == 8 && p.chars().all(|c| c.is_ascii_digit()))).collect();
    if parts.is_empty() {
        return id.to_string();
    }
    let family = parts.remove(0);
    let mut name = family[..1].to_uppercase() + &family[1..];
    if !parts.is_empty() {
        name.push(' ');
        name.push_str(&parts.join("."));
    }
    name
}

// ---------------------------------------------------------------- Claude

#[derive(Clone)]
struct Entry {
    ts: i64,
    model: String,
    tokens: u64,
    key: String,
}

#[derive(Default)]
struct FileState {
    offset: u64,
    entries: Vec<Entry>,
}

fn parse_line(line: &str) -> Option<Entry> {
    if !line.contains("\"usage\"") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let msg = v.get("message")?;
    let u = msg.get("usage")?;
    let n = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
    let tokens = n("input_tokens") + n("output_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens");
    if tokens == 0 {
        return None;
    }
    let model = msg.get("model").and_then(Value::as_str).unwrap_or("unknown").to_string();
    if model.starts_with('<') {
        return None; // synthetic messages
    }
    let id = msg.get("id").and_then(Value::as_str).unwrap_or("");
    let req = v.get("requestId").and_then(Value::as_str).unwrap_or("");
    Some(Entry { ts: parse_iso(v.get("timestamp")?.as_str()?)?, model, tokens, key: format!("{id}:{req}") })
}

fn jsonl_files(dir: &Path, depth: usize, since: SystemTime, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() && depth > 0 {
            jsonl_files(&p, depth - 1, since, out);
        } else if p.extension().is_some_and(|x| x == "jsonl") && meta.modified().is_ok_and(|m| m >= since) {
            out.push(p);
        }
    }
}

fn claude_entries() -> Option<Vec<Entry>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, FileState>>> = OnceLock::new();
    let root = home()?.join(".claude").join("projects");
    if !root.is_dir() {
        return None;
    }
    let since = SystemTime::now() - Duration::from_millis(HISTORY as u64);
    let mut files = Vec::new();
    jsonl_files(&root, 3, since, &mut files);

    let mut cache = CACHE.get_or_init(Default::default).lock();
    let wanted: HashSet<&PathBuf> = files.iter().collect();
    cache.retain(|p, _| wanted.contains(p));
    for path in &files {
        let state = cache.entry(path.clone()).or_default();
        let Ok(mut f) = File::open(path) else { continue };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len < state.offset {
            *state = FileState::default(); // rewritten
        }
        if len == state.offset || f.seek(SeekFrom::Start(state.offset)).is_err() {
            continue;
        }
        let mut reader = BufReader::new(f);
        let mut line = String::new();
        let mut consumed = state.offset;
        while let Ok(n) = reader.read_line(&mut line) {
            if n == 0 || !line.ends_with('\n') {
                break; // EOF or a line still being written
            }
            consumed += n as u64;
            if let Some(e) = parse_line(&line) {
                state.entries.push(e);
            }
            line.clear();
        }
        state.offset = consumed;
    }

    let cutoff = now_ms() - HISTORY;
    let mut seen = HashSet::new();
    let mut all: Vec<Entry> = cache
        .values()
        .flat_map(|s| s.entries.iter())
        .filter(|e| e.ts >= cutoff && seen.insert(e.key.clone()))
        .cloned()
        .collect();
    all.sort_by_key(|e| e.ts);
    Some(all)
}

/// 5-hour blocks: (start, end, tokens).
fn blocks(entries: &[Entry]) -> Vec<(i64, i64, u64)> {
    let mut out: Vec<(i64, i64, u64)> = Vec::new();
    for e in entries {
        match out.last_mut() {
            Some(b) if e.ts < b.1 => b.2 += e.tokens,
            _ => {
                let start = e.ts - e.ts.rem_euclid(HOUR);
                out.push((start, start + BLOCK, e.tokens));
            }
        }
    }
    out
}

fn claude_summary(entries: &[Entry], now: i64) -> Value {
    let bl = blocks(entries);
    let current = bl.last().filter(|b| now < b.1);
    let peak = bl.iter().map(|b| b.2).max().unwrap_or(0);
    let sum = |from: i64, to: i64| entries.iter().filter(|e| e.ts >= from && e.ts < to).map(|e| e.tokens).sum::<u64>();
    let week = sum(now - 7 * DAY, now + 1);
    let previous = sum(now - 14 * DAY, now - 7 * DAY);

    let mut by_model: HashMap<&str, u64> = HashMap::new();
    for e in entries.iter().filter(|e| e.ts >= now - 7 * DAY) {
        *by_model.entry(e.model.as_str()).or_default() += e.tokens;
    }
    let top = by_model.into_iter().max_by_key(|(_, t)| *t);

    json!({
        "session": {
            "tokens": current.map(|b| b.2).unwrap_or(0),
            "startedAt": current.map(|b| b.0),
            "resetsAt": current.map(|b| b.1),
        },
        "sessionPeak": peak,
        "week": { "tokens": week, "previous": previous },
        "topModel": top.map(|(m, t)| json!({ "name": model_label(m), "tokens": t })),
        "lastActivity": entries.last().map(|e| e.ts),
    })
}

/// One plan window (`five_hour`, `seven_day`) as the UI wants it. Both sources
/// give `resets_at` as Unix seconds or an ISO string, and the percentage as
/// `used_percentage` (status line) or `utilization` (Claude Code's cache).
fn plan_window(w: Option<&Value>) -> Value {
    let Some(w) = w.filter(|w| w.is_object()) else { return Value::Null };
    let Some(used) = w.get("used_percentage").or_else(|| w.get("utilization")).and_then(Value::as_f64) else {
        return Value::Null;
    };
    let resets = w.get("resets_at").and_then(|r| r.as_i64().map(|s| s * 1000).or_else(|| r.as_str().and_then(parse_iso)));
    json!({ "usedPercent": used, "resetsAt": resets })
}

/// `claude-limits.json`, written by the user's Claude Code status line (the
/// `rate_limits` object Claude Code passes to it, plus `updated_at` in Unix
/// seconds). See README, "Claude plan percentages".
pub fn limits_from_status_line(v: &Value) -> Option<Value> {
    let five = plan_window(v.get("five_hour"));
    if five.is_null() {
        return None;
    }
    Some(json!({
        "fiveHour": five,
        "sevenDay": plan_window(v.get("seven_day")),
        "updatedAt": v.get("updated_at").and_then(Value::as_i64).map(|s| s * 1000),
        "source": "status-line",
    }))
}

/// `~/.claude.json`: Claude Code (CLI, desktop and IDE) caches the plan usage
/// it fetches from Anthropic in `cachedUsageUtilization`, the same 5-hour and
/// weekly percentages Claude Desktop shows. Nothing to set up, no network, no
/// credentials read. Ignored when it belongs to another account than the one
/// signed in.
pub fn limits_from_claude_config(v: &Value) -> Option<Value> {
    let c = v.get("cachedUsageUtilization")?;
    let signed_in = v.pointer("/oauthAccount/accountUuid").and_then(Value::as_str);
    let owner = c.get("accountUuid").and_then(Value::as_str);
    if let (Some(a), Some(b)) = (signed_in, owner) {
        if a != b {
            return None;
        }
    }
    let u = c.get("utilization")?;
    let five = plan_window(u.get("five_hour"));
    if five.is_null() {
        return None;
    }
    Some(json!({
        "fiveHour": five,
        "sevenDay": plan_window(u.get("seven_day")),
        "updatedAt": c.get("fetchedAtMs").and_then(Value::as_i64),
        "source": "claude-code",
    }))
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// Plan limits from whichever local source is the most recent.
fn claude_limits() -> Option<Value> {
    let bridge = std::env::var_os("APPDATA")
        .map(|d| PathBuf::from(d).join("dev.opendock.app").join("claude-limits.json"))
        .and_then(|p| read_json(&p))
        .and_then(|v| limits_from_status_line(&v));
    let cache = home().and_then(|h| read_json(&h.join(".claude.json"))).and_then(|v| limits_from_claude_config(&v));
    let at = |v: &Option<Value>| v.as_ref().and_then(|v| v["updatedAt"].as_i64()).unwrap_or(0);
    if at(&bridge) >= at(&cache) {
        bridge.or(cache)
    } else {
        cache
    }
}

// ---------------------------------------------------------------- live plan usage (opt-in)

/// Settings > General > "Live Claude plan usage". Off by default: only when it
/// is on does Open Dock read Claude Code's sign-in and ask Anthropic.
static LIVE: AtomicBool = AtomicBool::new(false);
/// Last answer (or error) and when Anthropic was asked: at most every
/// `LIVE_EVERY`, whatever the polling rate.
static LIVE_CACHE: Mutex<Option<(i64, Result<Value, String>)>> = Mutex::new(None);
const LIVE_EVERY: i64 = 2 * 60_000;
const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

#[tauri::command]
pub fn ai_usage_set_live(enabled: bool) {
    LIVE.store(enabled, Ordering::Relaxed);
    *LIVE_CACHE.lock() = None;
}

/// Anthropic's plan usage answer (what Claude Code's `/usage` and Claude
/// Desktop show): `five_hour` / `seven_day`, `utilization` in % and `resets_at`.
pub fn limits_from_usage_api(v: &Value, now: i64) -> Option<Value> {
    let five = plan_window(v.get("five_hour"));
    if five.is_null() {
        return None;
    }
    Some(json!({ "fiveHour": five, "sevenDay": plan_window(v.get("seven_day")), "updatedAt": now, "source": "anthropic" }))
}

/// Claude Code's OAuth access token, if still valid. Never refreshed here:
/// refreshing would rotate the token Claude Code itself relies on.
fn claude_code_token(now: i64) -> Result<String, String> {
    let path = home().ok_or("no home folder")?.join(".claude").join(".credentials.json");
    let v = read_json(&path).ok_or("not signed in to Claude Code")?;
    let o = v.get("claudeAiOauth").ok_or("Claude Code is not signed in with a Claude account")?;
    let token = o.get("accessToken").and_then(Value::as_str).filter(|t| !t.is_empty()).ok_or("no Claude Code sign-in")?;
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

#[cfg(windows)]
fn fetch_usage(token: &str) -> Result<Value, String> {
    use windows::core::HSTRING;
    use windows::Foundation::Uri;
    use windows::Web::Http::{HttpClient, HttpMethod, HttpRequestMessage};
    let err = |e: windows::core::Error| e.message().to_string();
    let uri = Uri::CreateUri(&HSTRING::from(USAGE_URL)).map_err(err)?;
    let msg = HttpRequestMessage::Create(&HttpMethod::Get().map_err(err)?, &uri).map_err(err)?;
    let headers = msg.Headers().map_err(err)?;
    for (k, v) in [
        ("Authorization", format!("Bearer {token}")),
        ("anthropic-beta", "oauth-2025-04-20".to_string()),
        ("Accept", "application/json".to_string()),
        ("Cache-Control", "no-cache".to_string()),
    ] {
        headers.TryAppendWithoutValidation(&HSTRING::from(k), &HSTRING::from(v)).map_err(err)?;
    }
    let client = HttpClient::new().map_err(err)?;
    let resp = client
        .SendRequestAsync(&msg)
        .map_err(err)?
        .get()
        .map_err(|e| format!("request failed: {}", e.message()))?;
    let status = resp.StatusCode().map_err(err)?.0;
    if status == 401 || status == 403 {
        return Err("Anthropic refused the Claude Code sign-in: open Claude Code once to renew it".into());
    }
    if !resp.IsSuccessStatusCode().map_err(err)? {
        return Err(format!("Anthropic answered HTTP {status}"));
    }
    let text = resp.Content().map_err(err)?.ReadAsStringAsync().map_err(err)?.get().map_err(err)?;
    serde_json::from_str(&text.to_string()).map_err(|e| format!("unexpected answer: {e}"))
}

#[cfg(not(windows))]
fn fetch_usage(_token: &str) -> Result<Value, String> {
    Err("live usage is only available on Windows".into())
}

/// `None` when the option is off; otherwise the (cached) live answer or error.
fn live_limits(now: i64) -> Option<Result<Value, String>> {
    if !LIVE.load(Ordering::Relaxed) {
        return None;
    }
    if let Some((at, r)) = LIVE_CACHE.lock().as_ref() {
        if now - at < LIVE_EVERY {
            return Some(r.clone());
        }
    }
    let r = claude_code_token(now)
        .and_then(|t| fetch_usage(&t))
        .and_then(|v| limits_from_usage_api(&v, now).ok_or_else(|| "no plan usage in Anthropic's answer".to_string()));
    *LIVE_CACHE.lock() = Some((now, r.clone()));
    Some(r)
}

// ---------------------------------------------------------------- Codex

fn codex_summary() -> Option<Value> {
    let root = home()?.join(".codex").join("sessions");
    let since = SystemTime::now() - Duration::from_millis(60 * DAY as u64);
    let mut files = Vec::new();
    jsonl_files(&root, 4, since, &mut files);
    // One metadata call per file, not one per comparison.
    let mut dated: Vec<(Option<SystemTime>, PathBuf)> =
        files.into_iter().map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).ok(), p)).collect();
    dated.sort_by_key(|d| std::cmp::Reverse(d.0));

    for (_, path) in dated.iter().take(30) {
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        for line in text.lines().rev().filter(|l| l.contains("\"rate_limits\"")) {
            let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
            let Some(rl) = v.pointer("/payload/rate_limits").filter(|r| r.is_object()) else { continue };
            let limit = |k: &str| {
                let l = rl.get(k)?.as_object()?;
                let minutes = l.get("window_minutes")?.as_i64()?;
                Some(json!({
                    "usedPercent": l.get("used_percent")?.as_f64()?,
                    "windowMinutes": minutes,
                    "resetsAt": l.get("resets_at").and_then(Value::as_i64).map(|s| s * 1000),
                }))
            };
            let limits: Vec<Value> = ["primary", "secondary"].into_iter().filter_map(limit).collect();
            if limits.is_empty() {
                continue;
            }
            return Some(json!({
                "plan": rl.get("plan_type").and_then(Value::as_str),
                "limits": limits,
                "updatedAt": v.get("timestamp").and_then(Value::as_str).and_then(parse_iso),
            }));
        }
    }
    None
}

// ---------------------------------------------------------------- provider

pub struct AiUsageProvider;

impl Provider for AiUsageProvider {
    fn id(&self) -> &'static str {
        "ai-usage"
    }

    fn default_interval(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let now = now_ms();
        Ok(json!({
            "claude": claude_entries().map(|e| {
                let mut summary = claude_summary(&e, now);
                // Live answer first (option on), else the newest local reading.
                let live = live_limits(now);
                summary["liveError"] = match &live {
                    Some(Err(e)) => json!(e),
                    _ => Value::Null,
                };
                summary["limits"] = match live {
                    Some(Ok(v)) => v,
                    _ => claude_limits().unwrap_or(Value::Null),
                };
                summary
            }),
            "codex": codex_summary(),
            "now": now,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_and_models() {
        assert_eq!(parse_iso("1970-01-01T00:00:01.500Z"), Some(1500));
        assert_eq!(parse_iso("2026-11-18T14:39:17.574Z"), Some(1_795_012_757_574));
        assert_eq!(model_label("claude-opus-5-5"), "Opus 5.5");
        assert_eq!(model_label("claude-sonnet-4-5-20250929"), "Sonnet 4.5");
        assert_eq!(model_label("claude-haiku-5-5"), "Haiku 5.5");
    }

    #[test]
    fn five_hour_blocks() {
        let e = |h: f64, t: u64| Entry { ts: (h * HOUR as f64) as i64, model: "m".into(), tokens: t, key: format!("{h}") };
        // 10:20 opens a 10:00–15:00 block; 14:59 is inside; 15:30 opens 15:00–20:00.
        let b = blocks(&[e(10.33, 5), e(14.98, 7), e(15.5, 1)]);
        assert_eq!(b, vec![(10 * HOUR, 15 * HOUR, 12), (15 * HOUR, 20 * HOUR, 1)]);
        let s = claude_summary(&[e(10.33, 5), e(14.98, 7), e(15.5, 1)], 16 * HOUR);
        assert_eq!(s["session"]["tokens"], 1);
        assert_eq!(s["sessionPeak"], 12);
        assert_eq!(s["session"]["resetsAt"], 20 * HOUR);
    }

    #[test]
    fn plan_limits_from_both_sources() {
        let cfg = json!({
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
        let l = limits_from_claude_config(&cfg).unwrap();
        assert_eq!(l["fiveHour"]["usedPercent"], 29.0);
        assert_eq!(l["fiveHour"]["resetsAt"], 10_000);
        assert_eq!(l["sevenDay"]["usedPercent"], 31.5);
        assert_eq!(l["updatedAt"], 1_000);

        // Another account's cache is not shown.
        let mut other = cfg.clone();
        other["oauthAccount"]["accountUuid"] = json!("b");
        assert!(limits_from_claude_config(&other).is_none());

        let bridge = json!({ "five_hour": { "used_percentage": 12, "resets_at": 20 }, "updated_at": 5 });
        let b = limits_from_status_line(&bridge).unwrap();
        assert_eq!(b["fiveHour"]["resetsAt"], 20_000);
        assert_eq!(b["updatedAt"], 5_000);
        assert!(b["sevenDay"].is_null());
    }

    #[test]
    fn plan_limits_from_the_api() {
        let v = json!({
            "five_hour": { "utilization": 29.0, "resets_at": "1970-01-01T00:01:00+00:00" },
            "seven_day": { "utilization": 31.0, "resets_at": null }
        });
        let l = limits_from_usage_api(&v, 42).unwrap();
        assert_eq!(l["fiveHour"]["usedPercent"], 29.0);
        assert_eq!(l["fiveHour"]["resetsAt"], 60_000);
        assert_eq!(l["sevenDay"]["usedPercent"], 31.0);
        assert_eq!(l["updatedAt"], 42);
        assert!(limits_from_usage_api(&json!({}), 0).is_none());
    }

    #[test]
    fn live_is_off_by_default() {
        assert!(live_limits(0).is_none());
    }

    /// Real logs of this machine: `cargo test --lib ai_usage -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_snapshot() {
        let v = AiUsageProvider.snapshot().unwrap();
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
    }
}
