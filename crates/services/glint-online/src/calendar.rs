// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Calendar events from iCal links: Google, Outlook and iCloud publish one
//! per calendar (OLD/src-tauri/src/web.rs). The links are secrets: they are
//! in the Windows Credential Manager, and never logged.

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_core::paths;
use glint_platform::time::{self, civil_from_days, days_from_civil};
use glint_platform::{http, secrets};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub title: String,
    /// Ms since 1970.
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    pub color: u32,
    pub location: String,
    /// Where it comes from ("calendar.google.com"); empty for this PC's own.
    pub source: String,
    /// Set for an event of this PC (see `add_local`).
    pub local: Option<u64>,
}

impl Event {
    /// The first and the last local day (as days from 1970) it covers: a
    /// whole-day event ends the evening before its end.
    pub fn span(&self) -> (i64, i64) {
        let day = |ms: i64| {
            let (y, m, d, ..) = time::local_of(ms);
            days_from_civil(y, m, d)
        };
        let first = day(self.start);
        let last = if self.end > self.start {
            day(self.end - 1)
        } else {
            first
        };
        (first, last.max(first))
    }

    /// It covers the local day `day` (days from 1970).
    pub fn covers(&self, day: i64) -> bool {
        let (first, last) = self.span();
        (first..=last).contains(&day)
    }

    /// Days from today (0 = today; before, when it already started).
    pub fn day(&self) -> i64 {
        let day = |ms: i64| {
            let (y, m, d, ..) = time::local_of(ms);
            days_from_civil(y, m, d)
        };
        day(self.start) - day(time::unix_ms())
    }

    /// The local date it starts.
    pub fn date(&self) -> (i64, i64, i64) {
        let (y, m, d, ..) = time::local_of(self.start);
        (y, m, d)
    }

    /// The local hour and minute it starts; none for a whole day.
    pub fn time(&self) -> Option<(i64, i64)> {
        let (.., h, mi, _) = time::local_of(self.start);
        (!self.all_day).then_some((h, mi))
    }
}

/// The links, one per line.
const SECRET: &str = "calendar.urls";

/// The calendars' colours, in their order.
const COLORS: [u32; 6] = [0x0a84ff, 0x30d158, 0xff9f0a, 0xbf5af2, 0xff375f, 0x64d2ff];

const DAY: i64 = 86_400_000;
const HORIZON: i64 = 60 * DAY;
/// Occurrences of one recurring event kept at most, and events in all.
const PER_EVENT: usize = 60;
const MAX_EVENTS: usize = 300;

static FEED: Feed<Vec<Event>> = Feed::new("calendar", Duration::from_secs(900), || {
    let now = time::unix_ms();
    let (mut out, mut error, mut read) = (Vec::new(), None, false);
    for (i, url) in links().iter().enumerate() {
        match http::get(url).text() {
            Ok(text) => {
                read = true;
                parse_ics(
                    &text,
                    COLORS[i % COLORS.len()],
                    &http::host_of(url),
                    now,
                    now + HORIZON,
                    &mut out,
                );
            }
            // Its host only: the link itself is a secret.
            Err(e) => error = Some(format!("{}: {e}", http::host_of(url))),
        }
    }
    if let (false, Some(e)) = (read, error) {
        return Err(e);
    }
    out.sort_by(|a, b| (a.start, &a.title, a.end).cmp(&(b.start, &b.title, b.end)));
    // The same event in two calendars shows once.
    out.dedup_by(|a, b| a.start == b.start && a.end == b.end && a.title == b.title);
    out.truncate(MAX_EVENTS);
    Ok(out)
});

/// Events not ended yet, for the next 60 days, soonest first: those of the
/// calendars, and this PC's own.
pub fn events() -> Option<Arc<Vec<Event>>> {
    let now = time::unix_ms();
    let own: Vec<Event> = local_events().into_iter().filter(|e| e.end > now).collect();
    match (FEED.get(), own.is_empty()) {
        (feed, true) => feed,
        (None, false) => Some(Arc::new(own)),
        (Some(feed), false) => {
            let mut all: Vec<Event> = feed.iter().cloned().chain(own).collect();
            all.sort_by_key(|e| e.start);
            Some(Arc::new(all))
        }
    }
}

/// Reads the calendars again now (after a failure).
pub fn retry() {
    FEED.refresh();
}

/// An event of this PC, stored in `calendar-local.json` (the previous app kept
/// them in the widget's settings).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Own {
    id: u64,
    title: String,
    /// Ms since 1970.
    start: i64,
    all_day: bool,
}

static OWN: Mutex<Option<Vec<Own>>> = Mutex::new(None);

fn own_file() -> Option<std::path::PathBuf> {
    paths::config_dir().map(|d| d.join("calendar-local.json"))
}

fn with_own<T>(f: impl FnOnce(&mut Vec<Own>) -> T) -> T {
    let mut guard = OWN.lock();
    let all = guard.get_or_insert_with(|| {
        own_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    });
    f(all)
}

fn save_own(all: &[Own]) {
    let Some(path) = own_file() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match serde_json::to_string(all) {
        Ok(text) => {
            if let Err(e) = std::fs::write(&path, text) {
                log::warn!("calendar: {e}");
            }
        }
        Err(e) => log::warn!("calendar: {e}"),
    }
}

fn local_events() -> Vec<Event> {
    with_own(|all| {
        all.iter()
            .map(|o| Event {
                title: o.title.clone(),
                start: o.start,
                end: o.start + if o.all_day { DAY } else { DAY / 24 },
                all_day: o.all_day,
                color: OWN_COLOR,
                location: String::new(),
                source: String::new(),
                local: Some(o.id),
            })
            .collect()
    })
}

/// Some event of this PC exists.
pub fn has_local() -> bool {
    with_own(|all| !all.is_empty())
}

/// Adds an event of this PC on a local day, at a time (a whole day if none).
pub fn add_local(title: &str, day: (i64, i64, i64), at: Option<(i64, i64)>) {
    let title = title.trim();
    if title.is_empty() {
        return;
    }
    let (h, m) = at.unwrap_or((0, 0));
    let start = time::unix_of_local(day.0, day.1, day.2, h, m, 0);
    with_own(|all| {
        let id = time::unix_ms() as u64;
        all.push(Own {
            id,
            title: title.chars().take(120).collect(),
            start,
            all_day: at.is_none(),
        });
        save_own(all);
    });
}

pub fn remove_local(id: u64) {
    with_own(|all| {
        all.retain(|o| o.id != id);
        save_own(all);
    });
}

const OWN_COLOR: u32 = 0xff9f0a;

pub fn error() -> Option<String> {
    FEED.error()
}

fn links() -> Vec<String> {
    secrets::get_filled(SECRET)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The calendars followed, by where they are ("calendar.google.com").
pub fn calendars() -> Vec<String> {
    links().iter().map(|l| http::host_of(l)).collect()
}

pub fn add(link: &str) -> Result<(), String> {
    let link = normalized(link).ok_or("not an https or webcal link")?;
    let mut all = links();
    if !all.contains(&link) {
        all.push(link);
    }
    store(&all)
}

pub fn remove(index: usize) -> Result<(), String> {
    let mut all = links();
    if index < all.len() {
        all.remove(index);
    }
    store(&all)
}

fn store(all: &[String]) -> Result<(), String> {
    if all.is_empty() {
        secrets::delete(SECRET);
    } else {
        secrets::set(SECRET, &all.join("\n"))?;
    }
    FEED.clear();
    Ok(())
}

fn normalized(link: &str) -> Option<String> {
    let link = link.trim();
    let https = match link.strip_prefix("webcal://") {
        Some(rest) => format!("https://{rest}"),
        None => link.to_string(),
    };
    let ok = https.starts_with("https://")
        && https.len() > "https://".len()
        && !https.contains(|c: char| c.is_whitespace() || c.is_control());
    ok.then_some(https)
}

#[derive(Clone, Copy)]
struct Stamp {
    y: i64,
    mo: i64,
    d: i64,
    h: i64,
    mi: i64,
    s: i64,
    utc: bool,
    date_only: bool,
}

impl Stamp {
    fn parse(v: &str) -> Option<Self> {
        let v = v.trim();
        let num = |a: usize, b: usize| v.get(a..b)?.parse::<i64>().ok();
        let mut out = Self {
            y: num(0, 4)?,
            mo: num(4, 6)?,
            d: num(6, 8)?,
            h: 0,
            mi: 0,
            s: 0,
            utc: false,
            date_only: v.len() == 8,
        };
        if !out.date_only {
            (out.h, out.mi, out.s) = (num(9, 11)?, num(11, 13)?, num(13, 15).unwrap_or(0));
            out.utc = v.ends_with('Z');
        }
        Some(out)
    }

    /// Times without `Z` are taken as local ones (the zone of nearly every
    /// personal calendar is the user's).
    fn unix_ms(&self) -> i64 {
        if self.utc {
            let days = days_from_civil(self.y, self.mo, self.d);
            (days * 86_400 + self.h * 3600 + self.mi * 60 + self.s) * 1000
        } else {
            time::unix_of_local(self.y, self.mo, self.d, self.h, self.mi, self.s)
        }
    }

    fn add_days(mut self, n: i64) -> Self {
        (self.y, self.mo, self.d) = civil_from_days(days_from_civil(self.y, self.mo, self.d) + n);
        self
    }

    fn add_months(mut self, n: i64) -> Self {
        let total = self.y * 12 + (self.mo - 1) + n;
        self.y = total.div_euclid(12);
        self.mo = total.rem_euclid(12) + 1;
        self
    }

    /// The date exists (31 February does not).
    fn exists(&self) -> bool {
        civil_from_days(days_from_civil(self.y, self.mo, self.d)) == (self.y, self.mo, self.d)
    }

    /// 0 = Monday.
    fn weekday(&self) -> i64 {
        (days_from_civil(self.y, self.mo, self.d) + 3).rem_euclid(7)
    }
}

/// A recurrence rule, its simple parts.
struct Rule<'a> {
    freq: &'a str,
    interval: i64,
    count: i64,
    until: i64,
    /// Of a weekly rule, 0 = Monday.
    weekdays: Vec<i64>,
}

impl<'a> Rule<'a> {
    fn parse(rule: &'a str) -> Self {
        let mut r = Rule {
            freq: "",
            interval: 1,
            count: i64::MAX,
            until: i64::MAX,
            weekdays: Vec::new(),
        };
        for part in rule.split(';') {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            match k {
                "FREQ" => r.freq = v,
                "INTERVAL" => r.interval = v.parse().unwrap_or(1).max(1),
                "COUNT" => r.count = v.parse().unwrap_or(i64::MAX),
                "UNTIL" => {
                    r.until = Stamp::parse(v).map_or(i64::MAX, |s| {
                        s.unix_ms() + if s.date_only { DAY } else { 0 }
                    });
                }
                "BYDAY" => {
                    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
                    r.weekdays = v
                        .split(',')
                        .filter_map(|d| DAYS.iter().position(|x| *x == d).map(|i| i as i64))
                        .collect();
                    r.weekdays.sort_unstable();
                }
                _ => {}
            }
        }
        if r.freq != "WEEKLY" {
            r.weekdays.clear();
        }
        r
    }
}

/// The occurrences not ended by `now` that start before `until`, at most
/// `limit`. Weekly lists of days are expanded; other lists are not.
fn occurrences(
    start: Stamp,
    length: i64,
    rule: Option<&str>,
    now: i64,
    until: i64,
    limit: usize,
) -> Vec<i64> {
    let first = start.unix_ms();
    let Some(rule) = rule else {
        return if first + length > now && first < until {
            vec![first]
        } else {
            vec![]
        };
    };
    let rule = Rule::parse(rule);
    let mut out = Vec::new();
    let mut i = 0i64;
    // One occurrence: kept or not; false when the series is over.
    let take = |s: Stamp, i: i64, out: &mut Vec<i64>| {
        let t = s.unix_ms();
        if i >= rule.count || t > rule.until || t >= until || out.len() >= limit {
            return false;
        }
        if t + length > now {
            out.push(t);
        }
        true
    };
    match rule.freq {
        "WEEKLY" if rule.weekdays.len() > 1 => {
            // From the first week's Monday; days before the start do not count.
            let mut monday = start.add_days(-start.weekday());
            let weeks = (now - length - first).div_euclid(7 * rule.interval * DAY) - 1;
            if weeks > 0 && rule.count == i64::MAX {
                monday = monday.add_days(weeks * 7 * rule.interval);
            }
            for _ in 0..2000 {
                for d in &rule.weekdays {
                    let day = monday.add_days(*d);
                    if day.unix_ms() < first {
                        continue;
                    }
                    if !take(day, i, &mut out) {
                        return out;
                    }
                    i += 1;
                }
                monday = monday.add_days(7 * rule.interval);
            }
        }
        "DAILY" | "WEEKLY" => {
            let step = rule.interval * if rule.freq == "WEEKLY" { 7 } else { 1 };
            // A series started long ago: close to `now` at once (in civil days,
            // so that summer time does not move the hour).
            let skip = ((now - length - first).div_euclid(step * DAY) - 1)
                .clamp(0, rule.count.saturating_sub(1).max(0));
            i = skip;
            let mut at = start.add_days(skip * step);
            for _ in 0..4000 {
                if !take(at, i, &mut out) {
                    break;
                }
                at = at.add_days(step);
                i += 1;
            }
        }
        "MONTHLY" | "YEARLY" => {
            let step = rule.interval * if rule.freq == "YEARLY" { 12 } else { 1 };
            for n in 0..4000 {
                let at = start.add_months(n * step);
                // The 31st of a shorter month does not happen.
                if !at.exists() {
                    continue;
                }
                if !take(at, i, &mut out) {
                    break;
                }
                i += 1;
            }
        }
        _ => {}
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("\\n", " ")
        .replace("\\N", " ")
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

/// An event being read.
#[derive(Default)]
struct Draft {
    title: String,
    start: Option<Stamp>,
    end: Option<Stamp>,
    rule: Option<String>,
    cancelled: bool,
    location: String,
    /// Occurrences taken out of the series.
    except: Vec<i64>,
}

fn parse_ics(text: &str, color: u32, source: &str, now: i64, horizon: i64, out: &mut Vec<Event>) {
    // A line starting with a space or a tab continues the previous one (RFC 5545).
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let l = raw.trim_end_matches('\r');
        match (l.strip_prefix([' ', '\t']), lines.last_mut()) {
            (Some(more), Some(last)) => last.push_str(more),
            _ => lines.push(l.to_string()),
        }
    }
    let mut event: Option<Draft> = None;
    for l in &lines {
        match l.as_str() {
            "BEGIN:VEVENT" => event = Some(Draft::default()),
            "END:VEVENT" => {
                if let Some(d) = event.take().filter(|d| !d.cancelled) {
                    finish(d, color, source, now, horizon, out);
                }
            }
            _ => {
                let Some((d, (key, value))) = event.as_mut().zip(l.split_once(':')) else {
                    continue;
                };
                match key.split(';').next().unwrap_or(key) {
                    "SUMMARY" => d.title = unescape(value),
                    "LOCATION" => d.location = unescape(value),
                    "DTSTART" => d.start = Stamp::parse(value),
                    "DTEND" => d.end = Stamp::parse(value),
                    "RRULE" => d.rule = Some(value.to_string()),
                    "EXDATE" => d.except.extend(
                        value
                            .split(',')
                            .filter_map(Stamp::parse)
                            .map(|s| s.unix_ms()),
                    ),
                    "STATUS" => d.cancelled = value.eq_ignore_ascii_case("CANCELLED"),
                    _ => {}
                }
            }
        }
    }
}

fn finish(d: Draft, color: u32, source: &str, now: i64, horizon: i64, out: &mut Vec<Event>) {
    let Some(start) = d.start else { return };
    let length = d
        .end
        .map(|e| e.unix_ms() - start.unix_ms())
        .filter(|l| *l > 0)
        .unwrap_or(if start.date_only { DAY } else { DAY / 24 });
    for at in occurrences(start, length, d.rule.as_deref(), now, horizon, PER_EVENT) {
        if !d.except.contains(&at) {
            out.push(Event {
                title: d.title.clone(),
                start: at,
                end: at + length,
                all_day: start.date_only,
                color,
                location: d.location.clone(),
                source: source.to_string(),
                local: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next(s: Stamp, rule: &str, now: i64) -> Option<i64> {
        occurrences(s, 3_600_000, Some(rule), now, i64::MAX, 1)
            .first()
            .copied()
    }

    #[test]
    fn a_weekly_rule_finds_the_next() {
        let s = Stamp::parse("20250106T100000Z").unwrap(); // a Monday
        let now = s.unix_ms() + 21 * DAY + 2 * 3_600_000; // the third has ended
        assert_eq!(next(s, "FREQ=WEEKLY", now), Some(s.unix_ms() + 28 * DAY));
        assert_eq!(next(s, "FREQ=WEEKLY;COUNT=2", now), None);
    }

    #[test]
    fn a_weekly_list_of_days_is_expanded() {
        let s = Stamp::parse("20250106T100000Z").unwrap(); // a Monday
        let all = occurrences(
            s,
            3_600_000,
            Some("FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=5"),
            s.unix_ms() - 1,
            i64::MAX,
            100,
        );
        let days: Vec<i64> = all.iter().map(|t| (t - s.unix_ms()) / DAY).collect();
        assert_eq!(days, [0, 2, 4, 7, 9]);
    }

    #[test]
    fn an_old_daily_series_is_still_found_and_expanded() {
        let s = Stamp::parse("20100104T090000Z").unwrap();
        let now = s.unix_ms() + 5000 * DAY + 10 * 3_600_000;
        assert_eq!(next(s, "FREQ=DAILY", now), Some(s.unix_ms() + 5001 * DAY));
        let all = occurrences(s, 3_600_000, Some("FREQ=DAILY"), now, now + 7 * DAY, 100);
        assert_eq!(all.len(), 7);
        assert_eq!(next(s, "FREQ=DAILY;COUNT=10", now), None);
    }

    #[test]
    fn months_without_the_day_are_skipped() {
        let s = Stamp::parse("20250131T090000Z").unwrap();
        let all = occurrences(s, 3_600_000, Some("FREQ=MONTHLY;COUNT=3"), 0, i64::MAX, 10);
        let dates: Vec<_> = all
            .iter()
            .map(|t| civil_from_days(t.div_euclid(DAY)).1)
            .collect();
        assert_eq!(dates, [1, 3, 5]);
    }

    #[test]
    fn events_are_read_folded_escaped_and_without_the_cancelled() {
        let ics = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:Déjeuner\\, \r\n Paris\r\nDTSTART:20260101T110000Z\r\nDTEND:20260101T123000Z\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:Non\r\nSTATUS:CANCELLED\r\nDTSTART:20260101T110000Z\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:Chaque jour\r\nDTSTART:20260101T080000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEXDATE:20260102T080000Z\r\nEND:VEVENT\r\nEND:VCALENDAR";
        let mut out = Vec::new();
        parse_ics(ics, 1, "", 0, i64::MAX, &mut out);
        let titles: Vec<_> = out.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["Déjeuner, Paris", "Chaque jour", "Chaque jour"]);
        assert_eq!(out[0].end - out[0].start, 90 * 60_000);
    }

    #[test]
    fn only_private_safe_links_are_taken() {
        assert_eq!(
            normalized(" webcal://p01.icloud.com/x ").as_deref(),
            Some("https://p01.icloud.com/x")
        );
        assert_eq!(normalized("http://a.com/x"), None);
        assert_eq!(normalized("https://a.com/x\nhttps://b"), None);
        assert_eq!(normalized("file:///c:/x"), None);
    }
}
