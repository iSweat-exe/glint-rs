//! Web data for widgets that the page cannot fetch itself (no CORS):
//! a GitHub contribution calendar, and upcoming events from iCal links
//! (Google, Outlook and iCloud all publish one per calendar).
//!
//! Requests go through Windows' own HTTP client (`Windows.Web.Http`), so no
//! extra dependency is needed. Inputs are validated: a GitHub user name, and
//! https/webcal URLs only.

use std::sync::OnceLock;

use serde::Serialize;
use windows::Foundation::Uri;
use windows::Web::Http::Filters::{
    HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior,
};
use windows::Web::Http::HttpClient;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::Time::TzSpecificLocalTimeToSystemTime;
use windows::core::HSTRING;

/// The app's one HTTP client. Windows.Web.Http clients are meant to be reused:
/// each new one opens its own session (connection pool, TLS state), and one
/// per request piled them up as the widgets polled. Responses are not cached:
/// every caller wants fresh data, and nothing needs keeping around.
pub(crate) fn http() -> Result<HttpClient, String> {
    static CLIENT: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c.clone());
    }
    let make = || -> windows::core::Result<HttpClient> {
        let filter = HttpBaseProtocolFilter::new()?;
        let cache = filter.CacheControl()?;
        cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
        cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        HttpClient::Create(&filter)
    };
    let client = make().map_err(|e| e.to_string())?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

pub(crate) fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    use windows::Storage::Streams::DataReader;
    let uri = Uri::CreateUri(&HSTRING::from(url)).map_err(|e| e.to_string())?;
    let client = http()?;
    let buf = client
        .GetBufferAsync(&uri)
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| format!("request failed: {e}"))?;
    let len = buf.Length().map_err(|e| e.to_string())? as usize;
    let reader = DataReader::FromBuffer(&buf).map_err(|e| e.to_string())?;
    let mut out = vec![0u8; len];
    reader.ReadBytes(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

pub(crate) fn get_text(url: &str) -> Result<String, String> {
    let uri = Uri::CreateUri(&HSTRING::from(url)).map_err(|e| e.to_string())?;
    let client = http()?;
    let op = client.GetStringAsync(&uri).map_err(|e| e.to_string())?;
    op.get()
        .map(|s| s.to_string())
        .map_err(|e| format!("request failed: {e}"))
}

// ---------------------------------------------------------------- dates

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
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
        let (y, mo, d) = (num(0, 4)?, num(4, 6)?, num(6, 8)?);
        if v.len() == 8 {
            return Some(Self {
                y,
                mo,
                d,
                h: 0,
                mi: 0,
                s: 0,
                utc: false,
                date_only: true,
            });
        }
        let (h, mi, s) = (num(9, 11)?, num(11, 13)?, num(13, 15).unwrap_or(0));
        Some(Self {
            y,
            mo,
            d,
            h,
            mi,
            s,
            utc: v.ends_with('Z'),
            date_only: false,
        })
    }

    /// Unix ms. Times without `Z` are taken as local time (TZID is assumed to
    /// be the user's own zone, true for nearly every personal calendar).
    fn epoch_ms(&self) -> i64 {
        let naive = (days_from_civil(self.y, self.mo, self.d) * 86400
            + self.h * 3600
            + self.mi * 60
            + self.s)
            * 1000;
        if self.utc {
            return naive;
        }
        let local = SYSTEMTIME {
            wYear: self.y as u16,
            wMonth: self.mo as u16,
            wDay: self.d as u16,
            wHour: self.h as u16,
            wMinute: self.mi as u16,
            wSecond: self.s as u16,
            ..Default::default()
        };
        let mut utc = SYSTEMTIME::default();
        if unsafe { TzSpecificLocalTimeToSystemTime(None, &local, &mut utc) }.is_err() {
            return naive;
        }
        (days_from_civil(utc.wYear as i64, utc.wMonth as i64, utc.wDay as i64) * 86400
            + utc.wHour as i64 * 3600
            + utc.wMinute as i64 * 60
            + utc.wSecond as i64)
            * 1000
    }

    fn add_days(mut self, n: i64) -> Self {
        let (y, m, d) = civil_from_days(days_from_civil(self.y, self.mo, self.d) + n);
        (self.y, self.mo, self.d) = (y, m, d);
        self
    }

    fn add_months(mut self, n: i64) -> Self {
        let total = self.y * 12 + (self.mo - 1) + n;
        self.y = total.div_euclid(12);
        self.mo = total.rem_euclid(12) + 1;
        self
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------- iCal

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    /// google | outlook | icloud | ics
    pub source: &'static str,
}

fn source_of(url: &str) -> &'static str {
    let u = url.to_lowercase();
    if u.contains("google.com") {
        "google"
    } else if u.contains("outlook") || u.contains("office365") || u.contains("live.com") {
        "outlook"
    } else if u.contains("icloud.com") {
        "icloud"
    } else {
        "ics"
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", " ")
        .replace("\\N", " ")
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

/// Occurrences that have not ended by `now` and start before `until_ms`,
/// following simple RRULEs (FREQ, INTERVAL, COUNT, UNTIL), at most `limit`.
/// BYDAY lists are not expanded.
fn occurrences(
    start: Stamp,
    dur: i64,
    rrule: Option<&str>,
    now: i64,
    until_ms: i64,
    limit: usize,
) -> Vec<i64> {
    let first = start.epoch_ms();
    let Some(rule) = rrule else {
        return if first + dur > now && first < until_ms {
            vec![first]
        } else {
            vec![]
        };
    };
    let mut freq = "";
    let (mut interval, mut count, mut until) = (1i64, i64::MAX, i64::MAX);
    for part in rule.split(';') {
        let (k, v) = part.split_once('=').unwrap_or((part, ""));
        match k {
            "FREQ" => freq = v,
            "INTERVAL" => interval = v.parse().unwrap_or(1).max(1),
            "COUNT" => count = v.parse().unwrap_or(i64::MAX),
            "UNTIL" => {
                until = Stamp::parse(v)
                    .map(|s| s.epoch_ms() + if s.date_only { 86_400_000 } else { 0 })
                    .unwrap_or(i64::MAX)
            }
            _ => {}
        }
    }
    let step_days = match freq {
        "DAILY" => Some(interval),
        "WEEKLY" => Some(7 * interval),
        "MONTHLY" | "YEARLY" => None,
        _ => return vec![],
    };
    let (mut occ, mut i) = (start, 0i64);
    // Daily and weekly series started long ago: jump close to `now` at once
    // (civil days, so DST shifts don't drift the time of day).
    if let Some(days) = step_days {
        let skip = (now - dur - first).div_euclid(days * 86_400_000) - 1;
        if skip > 0 {
            let skip = skip.min(count.saturating_sub(1));
            occ = occ.add_days(skip * days);
            i = skip;
        }
    }
    let mut out = Vec::new();
    for _ in 0..4000 {
        if i >= count || out.len() >= limit {
            break;
        }
        let t = occ.epoch_ms();
        if t > until || t >= until_ms {
            break;
        }
        if t + dur > now {
            out.push(t);
        }
        occ = match step_days {
            Some(days) => occ.add_days(days),
            None if freq == "MONTHLY" => occ.add_months(interval),
            None => occ.add_months(12 * interval),
        };
        i += 1;
    }
    out
}

#[cfg(test)]
fn next_occurrence(start: Stamp, dur: i64, rrule: Option<&str>, now: i64) -> Option<i64> {
    occurrences(start, dur, rrule, now, i64::MAX, 1)
        .first()
        .copied()
}

/// Occurrences of one recurring event kept at most (a daily stand-up over 60 days).
const PER_EVENT: usize = 60;

fn parse_ics(
    text: &str,
    source: &'static str,
    now: i64,
    horizon: i64,
    out: &mut Vec<CalendarEvent>,
) {
    // Unfold continuation lines (RFC 5545: a line starting with space/tab continues the previous one).
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let l = raw.trim_end_matches('\r');
        if (l.starts_with(' ') || l.starts_with('\t')) && !lines.is_empty() {
            lines.last_mut().unwrap().push_str(&l[1..]);
        } else {
            lines.push(l.to_string());
        }
    }
    let (mut inside, mut title, mut start, mut end, mut rrule, mut cancelled) =
        (false, String::new(), None, None, None, false);
    for l in &lines {
        match l.as_str() {
            "BEGIN:VEVENT" => {
                (inside, title, start, end, rrule, cancelled) =
                    (true, String::new(), None, None, None, false);
                continue;
            }
            "END:VEVENT" => {
                inside = false;
                let Some(s): Option<Stamp> = start else {
                    continue;
                };
                if cancelled {
                    continue;
                }
                let s_ms = s.epoch_ms();
                let dur = end
                    .map(|e: Stamp| e.epoch_ms() - s_ms)
                    .filter(|d| *d > 0)
                    .unwrap_or(if s.date_only { 86_400_000 } else { 3_600_000 });
                let name = if title.is_empty() {
                    "Busy"
                } else {
                    title.as_str()
                };
                for at in occurrences(s, dur, rrule.as_deref(), now, horizon, PER_EVENT) {
                    out.push(CalendarEvent {
                        title: name.to_string(),
                        start: at,
                        end: at + dur,
                        all_day: s.date_only,
                        source,
                    });
                }
                continue;
            }
            _ => {}
        }
        if !inside {
            continue;
        }
        let Some((key, value)) = l.split_once(':') else {
            continue;
        };
        let name = key.split(';').next().unwrap_or(key);
        match name {
            "SUMMARY" => title = unescape(value),
            "DTSTART" => start = Stamp::parse(value),
            "DTEND" => end = Stamp::parse(value),
            "RRULE" => rrule = Some(value.to_string()),
            "STATUS" => cancelled = value.eq_ignore_ascii_case("CANCELLED"),
            _ => {}
        }
    }
}

/// Most events returned: enough for the month view of the calendar panel.
const MAX_EVENTS: usize = 300;

/// Upcoming events (not ended yet, next 60 days, recurring ones expanded)
/// from iCal links, soonest first.
#[tauri::command]
pub async fn calendar_events(urls: Vec<String>) -> Result<Vec<CalendarEvent>, String> {
    let urls: Vec<String> = urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .map(|u| {
            if let Some(rest) = u.strip_prefix("webcal://") {
                format!("https://{rest}")
            } else {
                u
            }
        })
        .collect();
    if let Some(bad) = urls.iter().find(|u| !u.starts_with("https://")) {
        return Err(format!("not an https or webcal link: {bad}"));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let now = now_ms();
        let horizon = now + 60 * 86_400_000;
        let mut out = Vec::new();
        let mut errors = Vec::new();
        for u in &urls {
            match get_text(u) {
                Ok(text) => parse_ics(&text, source_of(u), now, horizon, &mut out),
                Err(e) => {
                    // The link itself is a secret (private iCal address): log its host only.
                    log::warn!(
                        "calendar: {} failed: {}",
                        crate::diagnostics::host_of(u),
                        crate::diagnostics::redact(&e)
                    );
                    errors.push(e)
                }
            }
        }
        if out.is_empty() && !errors.is_empty() {
            return Err(errors.join("; "));
        }
        out.retain(|e| e.start < horizon);
        out.sort_by_key(|e| e.start);
        out.truncate(MAX_EVENTS);
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------- GitHub

#[derive(Serialize)]
pub struct ContributionDay {
    pub date: String,
    pub count: u32,
    pub level: u8,
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')? + i;
    Some(&tag[i..j])
}

fn parse_contributions(html: &str) -> Vec<ContributionDay> {
    use std::collections::HashMap;
    // Tooltips carry the counts: <tool-tip for="contribution-day-component-0-0">3 contributions on …</tool-tip>
    let mut counts: HashMap<&str, u32> = HashMap::new();
    let mut rest = html;
    while let Some(i) = rest.find("<tool-tip") {
        rest = &rest[i..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[..close];
        let Some(end) = rest.find("</tool-tip>") else {
            break;
        };
        let text = rest[close + 1..end].trim();
        if let Some(id) = attr(tag, "for") {
            let n = text
                .split_whitespace()
                .next()
                .and_then(|w| w.replace(',', "").parse().ok())
                .unwrap_or(0);
            counts.insert(id, n);
        }
        rest = &rest[end..];
    }
    let mut days = Vec::new();
    let mut rest = html;
    while let Some(i) = rest.find("data-date=\"") {
        let start = rest[..i].rfind('<').unwrap_or(0);
        let end = rest[i..].find('>').map_or(rest.len(), |e| e + i);
        let tag = &rest[start..end];
        if let Some(date) = attr(tag, "data-date") {
            let level = attr(tag, "data-level")
                .and_then(|l| l.parse().ok())
                .unwrap_or(0);
            let count = attr(tag, "id")
                .and_then(|id| counts.get(id).copied())
                .unwrap_or(if level > 0 { 1 } else { 0 });
            days.push(ContributionDay {
                date: date.to_string(),
                count,
                level,
            });
        }
        rest = &rest[end.min(rest.len())..];
        if end >= rest.len() && rest.is_empty() {
            break;
        }
    }
    days.sort_by(|a, b| a.date.cmp(&b.date));
    days.dedup_by(|a, b| a.date == b.date);
    days
}

/// A user's public contribution calendar (the past year, oldest first).
#[tauri::command]
pub async fn github_contributions(user: String) -> Result<Vec<ContributionDay>, String> {
    let user = user.trim().trim_start_matches('@').to_string();
    if user.is_empty()
        || user.len() > 39
        || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err("not a GitHub user name".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let html = get_text(&format!("https://github.com/users/{user}/contributions"))?;
        let days = parse_contributions(&html);
        if days.is_empty() {
            return Err("no contribution data (unknown user?)".into());
        }
        Ok(days)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_round_trip() {
        for d in [-1000, 0, 19000, 20410] {
            let (y, m, dd) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, dd), d);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
    }

    #[test]
    fn weekly_rule_finds_next() {
        let s = Stamp::parse("20250106T100000Z").unwrap(); // a Monday
        let week = 7 * 86_400_000;
        let now = s.epoch_ms() + 3 * week + 2 * 3_600_000; // the 3rd one has ended
        let next = next_occurrence(s, 3_600_000, Some("FREQ=WEEKLY"), now).unwrap();
        assert_eq!(next, s.epoch_ms() + 4 * week);
        assert!(next_occurrence(s, 3_600_000, Some("FREQ=WEEKLY;COUNT=2"), now).is_none());
    }

    #[test]
    fn old_daily_series_still_found_and_expanded() {
        let s = Stamp::parse("20100104T090000Z").unwrap();
        let day = 86_400_000;
        let now = s.epoch_ms() + 5000 * day + 10 * 3_600_000; // 19:00 UTC, ~13.7 years later
        let next = next_occurrence(s, 3_600_000, Some("FREQ=DAILY"), now).unwrap();
        assert_eq!(next, s.epoch_ms() + 5001 * day);
        let all = occurrences(s, 3_600_000, Some("FREQ=DAILY"), now, now + 7 * day, 100);
        assert_eq!(all.len(), 7);
        assert_eq!(all[1] - all[0], day);
        // COUNT is still honoured after the jump.
        assert!(next_occurrence(s, 3_600_000, Some("FREQ=DAILY;COUNT=10"), now).is_none());
    }

    #[test]
    fn parses_github_markup() {
        let html = r#"<td data-date="2025-11-17" id="contribution-day-component-1-0" data-level="2" class="x"></td>
<td data-date="2025-11-18" id="contribution-day-component-2-0" data-level="0"></td>
<tool-tip for="contribution-day-component-1-0">5 contributions on November 17th.</tool-tip>
<tool-tip for="contribution-day-component-2-0">No contributions on November 18th.</tool-tip>"#;
        let d = parse_contributions(html);
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].count, d[0].level), (5, 2));
        assert_eq!(d[1].count, 0);
    }
}
