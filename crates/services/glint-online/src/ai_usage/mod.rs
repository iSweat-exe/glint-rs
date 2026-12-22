// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude and Codex usage: their local logs, and (connected) the Claude
//! plan's 5-hour and weekly limits.

mod codex;
mod desktop;
mod logs;
mod plan;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

pub use glint_claude::Activity;
use glint_core::feed::Feed;
use glint_platform::time::{days_from_civil, local_of, unix_ms};

use logs::{BLOCK, ClaudeLogs, Entry};

pub(crate) const HOUR: i64 = 3_600_000;
pub(crate) const DAY: i64 = 24 * HOUR;

/// Who is signed in to Claude Code on this PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Account {
    NotInstalled,
    NotSignedIn,
    /// Claude Code renews it when it runs.
    Expired,
    SignedIn {
        /// "Claude Max", once the user agreed to its being read.
        plan: Option<String>,
    },
}

/// A limit of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// 0..1.
    pub used: f32,
    /// Ms since 1970.
    pub resets_at: Option<i64>,
}

impl Window {
    /// Minutes until it resets.
    pub fn resets_min(&self) -> Option<u32> {
        self.resets_at
            .map(|at| ((at - unix_ms()).max(0) / 60_000) as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Anthropic,
    ClaudeCode,
    ClaudeDesktop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Limits {
    pub five_hour: Window,
    pub seven_day: Option<Window>,
    pub updated: i64,
    pub source: Source,
}

/// Claude Code on this PC.
#[derive(Clone, Debug, PartialEq)]
pub struct Claude {
    pub limits: Option<Limits>,
    /// Why the live limits could not be read.
    pub live_error: Option<String>,
    /// The model used the most this week, and its tokens.
    pub top_model: Option<(String, u64)>,
    /// Tokens: of the current 5-hour session, of the biggest of the last two weeks.
    pub session: u64,
    pub session_resets: Option<i64>,
    pub session_peak: u64,
    pub week: u64,
    pub last_week: u64,
    pub cost: Cost,
}

/// Claude's estimated API cost, in US dollars.
#[derive(Clone, Debug, PartialEq)]
pub struct Cost {
    pub today: f32,
    /// From Monday.
    pub week: f32,
    pub month: f32,
    pub all: f32,
    /// The last 30 days, today last.
    pub days: [f32; 30],
    /// (model, cost), the costliest first.
    pub models: Vec<(String, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodexLimit {
    /// 0..1.
    pub used: f32,
    pub window_minutes: i64,
    pub resets_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Codex {
    pub plan: Option<String>,
    pub limits: Vec<CodexLimit>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    /// None: Claude Code was never used here.
    pub claude: Option<Claude>,
    pub codex: Option<Codex>,
}

static FEED: Feed<Usage> = Feed::new("ai-usage", Duration::from_secs(60), || Ok(read()));
static ACCOUNT: Feed<Account> = Feed::new("claude-account", Duration::from_secs(5), || {
    Ok(plan::account())
});

/// Without the hooks: a log written this recently means Claude Code is at work.
const WORKING: Duration = Duration::from_secs(60);

static ACTIVITY: Feed<Activity> = Feed::new("claude-activity", Duration::from_secs(1), || {
    Ok(if glint_claude::installed() {
        glint_claude::activity()
    } else {
        Activity {
            working: logs::written(WORKING),
            ..Activity::default()
        }
    })
});

/// What Claude Code is doing on this PC (read every second, while asked):
/// from its hooks, or else only "at work", from its logs.
pub fn claude_activity() -> Activity {
    ACTIVITY.get().map_or_else(Activity::default, |a| *a)
}

pub fn usage() -> Option<Arc<Usage>> {
    FEED.get()
}

pub fn account() -> Option<Arc<Account>> {
    ACCOUNT.get()
}

/// Opens Claude Code to sign in.
pub fn sign_in() {
    plan::sign_in();
}

/// Reads the plan's limits from Anthropic every 2 minutes, if the user agreed.
pub fn set_live(consent: bool, live: bool) {
    if plan::set_live(consent, live) {
        FEED.refresh();
        ACCOUNT.refresh();
    }
}

/// Asks the installed `claude` for `/usage` every 5 minutes.
pub fn set_usage_command(on: bool) {
    if plan::set_command(on) {
        FEED.refresh();
    }
}

/// Reads the last usage Claude Desktop was given, from its cache.
pub fn set_desktop_cache(on: bool) {
    if plan::set_desktop(on) {
        FEED.refresh();
    }
}

/// The last `/usage` could not be read.
pub fn usage_command_failed() -> bool {
    plan::command_failed()
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from)
}

fn read() -> Usage {
    let now = unix_ms();
    // The logs are let go of before the (optional) request.
    let logs = logs::claude_logs().map(|l| (cost(&l, now), logs::recent_entries(&l)));
    // Claude Desktop without Claude Code: no logs, only the limits.
    let logs = logs.or_else(|| plan::local_limits().map(|_| (no_cost(), Vec::new())));
    let claude = logs.map(|(cost, entries)| {
        let live = plan::live_limits(now);
        let mut c = summary(&entries, cost, now);
        c.live_error = live.as_ref().and_then(|l| l.as_ref().err().cloned());
        c.limits = match live {
            Some(Ok(l)) => Some(l),
            _ => plan::local_limits(),
        };
        c
    });
    Usage {
        claude,
        codex: codex::read(),
    }
}

/// The local day (days since 1970) of an instant.
fn day_of(ms: i64) -> i64 {
    let (y, m, d, ..) = local_of(ms);
    days_from_civil(y, m, d)
}

fn no_cost() -> Cost {
    Cost {
        today: 0.0,
        week: 0.0,
        month: 0.0,
        all: 0.0,
        days: [0.0; 30],
        models: Vec::new(),
    }
}

/// The hours by local calendar.
fn cost(logs: &ClaudeLogs, now: i64) -> Cost {
    let today = day_of(now);
    let (y, m, ..) = local_of(now);
    let first = days_from_civil(y, m, 1);
    // 1970-01-01 was a Thursday.
    let monday = today - (today + 3).rem_euclid(7);
    let mut c = no_cost();
    for (hour, usd) in &logs.hours {
        let (day, usd) = (day_of(hour * HOUR), *usd as f32);
        c.all += usd;
        if day >= today {
            c.today += usd;
        }
        if day >= monday {
            c.week += usd;
        }
        if day >= first {
            c.month += usd;
        }
        if let Ok(back @ 0..30) = usize::try_from(today - day) {
            c.days[29 - back] += usd;
        }
    }
    let mut models: HashMap<String, f32> = HashMap::new();
    for (model, usd) in &logs.models {
        *models.entry(model_label(model)).or_default() += *usd as f32;
    }
    c.models = models.into_iter().collect();
    c.models.sort_by(|a, b| b.1.total_cmp(&a.1));
    c
}

fn summary(entries: &[Entry], cost: Cost, now: i64) -> Claude {
    let blocks = logs::blocks(entries);
    let current = blocks.last().filter(|b| now < b.0 + BLOCK);
    let sum = |from: i64, to: i64| -> u64 {
        entries
            .iter()
            .filter(|e| e.ts >= from && e.ts < to)
            .map(|e| e.tokens)
            .sum()
    };
    let mut models: HashMap<&str, u64> = HashMap::new();
    for e in entries.iter().filter(|e| e.ts >= now - 7 * DAY) {
        *models.entry(&*e.model).or_default() += e.tokens;
    }
    Claude {
        limits: None,
        live_error: None,
        top_model: models
            .into_iter()
            .max_by_key(|m| m.1)
            .map(|m| (model_label(m.0), m.1)),
        session: current.map_or(0, |b| b.2),
        session_resets: current.map(|b| b.1),
        session_peak: blocks.iter().map(|b| b.2).max().unwrap_or(0),
        week: sum(now - 7 * DAY, now + 1),
        last_week: sum(now - 14 * DAY, now - 7 * DAY),
        cost,
    }
}

/// "2026-11-18T14:39:17.574Z" -> ms since 1970 (UTC, as both tools write).
fn parse_iso(s: &str) -> Option<i64> {
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let days = days_from_civil(num(0..4)?, num(5..7)?, num(8..10)?);
    let secs = days * 86_400 + num(11..13)? * 3600 + num(14..16)? * 60 + num(17..19)?;
    let ms = match s.get(19..).and_then(|r| r.strip_prefix('.')) {
        Some(f) => {
            let f: String = f.chars().take_while(char::is_ascii_digit).take(3).collect();
            format!("{f:0<3}").parse().unwrap_or(0)
        }
        None => 0,
    };
    Some(secs * 1000 + ms)
}

/// "claude-opus-5-5" -> "Opus 5.5", "claude-sonnet-4-5-20250929" -> "Sonnet 4.5".
fn model_label(id: &str) -> String {
    let rest = id.strip_prefix("claude-").unwrap_or(id);
    let mut parts: Vec<&str> = rest
        .split('-')
        .filter(|p| !(p.len() == 8 && p.chars().all(|c| c.is_ascii_digit())))
        .collect();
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

#[cfg(test)]
mod tests {
    use super::*;
    use glint_platform::time;

    #[test]
    fn dates_and_models() {
        assert_eq!(parse_iso("1970-01-01T00:00:01.500Z"), Some(1500));
        assert_eq!(
            parse_iso("2026-11-18T14:39:17.574Z"),
            Some(1_795_012_757_574)
        );
        assert_eq!(parse_iso("no"), None);
        assert_eq!(model_label("claude-opus-5-5"), "Opus 5.5");
        assert_eq!(model_label("claude-sonnet-4-5-20250929"), "Sonnet 4.5");
    }

    #[test]
    fn sessions_last_five_hours() {
        let e = |h: f64, tokens: u64| Entry {
            ts: (h * HOUR as f64) as i64,
            model: "m".into(),
            tokens,
            key: (h * 1000.0) as u64,
        };
        // 10:20 opens 10:00-15:00; 14:59 is inside; 15:30 opens 15:00-20:00.
        let list = [e(10.33, 5), e(14.98, 7), e(15.5, 1)];
        assert_eq!(
            logs::blocks(&list),
            [(10 * HOUR, 15 * HOUR, 12), (15 * HOUR, 20 * HOUR, 1)]
        );
        let c = summary(&list, cost(&ClaudeLogs::default(), 0), 16 * HOUR);
        assert_eq!((c.session, c.session_peak), (1, 12));
        assert_eq!(c.session_resets, Some(20 * HOUR));
    }

    #[test]
    fn costs_go_to_their_day() {
        let now = time::unix_of_local(2026, 11, 25, 15, 0, 0);
        let mut l = ClaudeLogs::default();
        for (d, h, usd) in [(25, 9, 1.0), (24, 23, 2.0), (1, 12, 4.0)] {
            let at = time::unix_of_local(2026, 11, d, h, 0, 0);
            l.hours.insert(at / HOUR, usd);
        }
        l.hours.insert(0, 8.0);
        let c = cost(&l, now);
        // 25 November 2026 is a Wednesday.
        assert_eq!((c.today, c.week, c.month, c.all), (1.0, 3.0, 7.0, 15.0));
        assert_eq!((c.days[29], c.days[28], c.days[5]), (1.0, 2.0, 4.0));
    }

    /// Reads this PC's logs: `cargo test -p glint-online ai_usage -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let start = std::time::Instant::now();
        let u = read();
        println!("{u:#?} in {:?}", start.elapsed());
        println!("{:?}", plan::account());
    }
}
