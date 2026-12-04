// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! PostHog, for the widgets: an event (unique users, events, users so far)
//! over a period, or a saved insight (OLD/src-tauri/src/online/posthog.rs).
//! The queries are built here from fixed pieces: the event's name is the only
//! text that comes from the settings, checked before it is quoted.

use std::time::Duration;

use glint_core::polls::{Polls, Reading};
use glint_platform::http;
use serde_json::{Value, json};

use crate::social::{json_of, key};

/// What a widget asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub eu: bool,
    pub project: String,
    pub event: String,
    /// "users", "events", "cumulative".
    pub metric: String,
    /// "24h", "7d", "30d", "all".
    pub period: String,
    /// Its id or link: used instead of the event.
    pub insight: String,
    /// Also where the users come from (the panel).
    pub detail: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub value: f64,
    /// Percent.
    pub change: Option<f64>,
    /// The oldest first.
    pub curve: Vec<f32>,
    /// An insight's name.
    pub insight: Option<String>,
    /// What a point of the curve is: "hour", "day" or "week".
    pub unit: &'static str,
    /// A curve that only grows (users so far).
    pub cumulative: bool,
    /// Users who arrived during the period (cumulative only).
    pub gained: Option<f64>,
    /// An insight's date for each point of the curve, as PostHog says it.
    pub labels: Vec<String>,
    /// An insight's breakdown, the biggest first.
    pub slices: Vec<(String, f64)>,
    /// Where the users come from (country code, users), and their systems.
    pub countries: Option<Vec<(String, f64)>>,
    pub systems: Option<Vec<(String, f64)>>,
}

/// A saved insight of the project, to pick from.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub id: String,
    pub name: String,
}

static STATS: Polls<Stats> = Polls::new("posthog-widget", Duration::from_secs(900), |key| {
    let parts: Vec<&str> = key.split('\n').collect();
    let [host, project, event, metric, period, insight, detail] = parts[..] else {
        return Err("invalid".into());
    };
    read(host, project, event, metric, period, insight, detail == "1")
});

static SAVED: Polls<Vec<Saved>> =
    Polls::new("posthog-insights", Duration::from_secs(1800), |key| {
        let (host, project) = key.split_once('\n').ok_or("invalid")?;
        saved(host, project)
    });

/// The project's saved insights (the panel's list).
pub fn insights(q: &Query) -> Reading<Vec<Saved>> {
    if q.project.is_empty() {
        return Reading {
            value: None,
            error: None,
        };
    }
    SAVED.get(&format!(
        "{}\n{}",
        if q.eu { "eu" } else { "us" },
        q.project.trim()
    ))
}

fn saved(host: &str, project: &str) -> Result<Vec<Saved>, String> {
    if project.is_empty() || !project.bytes().all(|b| b.is_ascii_digit()) {
        return Err("the project ID is a number".into());
    }
    let k = key(crate::accounts::POSTHOG_KEY)?;
    let host = if host == "eu" { "eu" } else { "us" };
    let found = json_of(
        http::get(format!(
            "https://{host}.posthog.com/api/projects/{project}/insights/\
             ?saved=true&basic=true&limit=100&order=-last_modified_at"
        ))
        .bearer(&k),
    )?;
    Ok(found["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| {
            let id = i["short_id"].as_str()?.to_string();
            let name = i["name"]
                .as_str()
                .filter(|n| !n.trim().is_empty())
                .or(i["derived_name"].as_str())
                .unwrap_or(&id)
                .to_string();
            Some(Saved { id, name })
        })
        .collect())
}

pub fn stats(q: &Query) -> Reading<Stats> {
    let clean = |s: &str| s.trim().replace('\n', " ");
    STATS.get(
        &[
            if q.eu { "eu" } else { "us" }.to_string(),
            clean(&q.project),
            clean(&q.event),
            clean(&q.metric),
            clean(&q.period),
            clean(&q.insight),
            if q.detail { "1" } else { "0" }.to_string(),
        ]
        .join("\n"),
    )
}

pub(crate) fn keys_changed() {
    STATS.refresh();
}

/// What a period draws (the unit and number of its points) and counts.
struct Window {
    unit: &'static str,
    points: u32,
    /// None: all time.
    span: Option<(u32, &'static str)>,
}

fn window(period: &str) -> Window {
    let (unit, points, span) = match period {
        "24h" => ("hour", 24, Some((24, "HOUR"))),
        "30d" => ("day", 30, Some((30, "DAY"))),
        // Ten years of weeks: the empty ones before the first are left out.
        "all" => ("week", 520, None),
        // Two weeks drawn, one counted.
        _ => ("day", 14, Some((7, "DAY"))),
    };
    Window { unit, points, span }
}

/// `''` counts every event.
fn event_filter(event: &str) -> Result<String, String> {
    if event.is_empty() {
        return Ok("1 = 1".into());
    }
    let ok = event.chars().count() <= 100
        && event
            .chars()
            .all(|c| c.is_alphanumeric() || " $_-.:/()#@+&!?".contains(c));
    ok.then(|| format!("event = '{event}'"))
        .ok_or_else(|| "invalid event name".into())
}

/// The curve as rows of [points back, value]; [total, total before, users
/// before the curve].
fn queries(event: &str, metric: &str, w: &Window) -> (String, String) {
    let (unit, n) = (w.unit, w.points);
    let back = n - 1;
    let start = match unit {
        "hour" => format!("toStartOfHour(now()) - INTERVAL {back} HOUR"),
        "day" => format!("toStartOfDay(now()) - INTERVAL {back} DAY"),
        _ => format!("toStartOfWeek(now()) - INTERVAL {back} WEEK"),
    };
    let split = match w.span {
        Some((n, u)) => format!("now() - INTERVAL {n} {u}"),
        None => "now() - INTERVAL 30 DAY".into(),
    };
    if metric == "cumulative" {
        let first = format!(
            "(SELECT person_id, min(timestamp) AS first FROM events WHERE {event} GROUP BY person_id)"
        );
        return (
            format!(
                "SELECT dateDiff('{unit}', first, now()) AS back, count() FROM {first} \
                 WHERE first >= {start} GROUP BY back HAVING back < {n} ORDER BY back"
            ),
            format!(
                "SELECT count(), countIf(first < {split}), countIf(first < {start}) FROM {first}"
            ),
        );
    }
    let users = metric != "events";
    let all = if users {
        "count(DISTINCT person_id)"
    } else {
        "count()"
    };
    let part = |op: &str| {
        if users {
            format!("count(DISTINCT if(timestamp {op} {split}, person_id, NULL))")
        } else {
            format!("countIf(timestamp {op} {split})")
        }
    };
    let now = if w.span.is_some() {
        part(">=")
    } else {
        all.into()
    };
    let lower = w.span.map_or(String::new(), |(k, u)| {
        format!(" AND timestamp >= now() - INTERVAL {} {u}", k * 2)
    });
    (
        format!(
            "SELECT dateDiff('{unit}', timestamp, now()) AS back, {all} FROM events \
             WHERE {event} AND timestamp >= {start} GROUP BY back HAVING back < {n} ORDER BY back"
        ),
        format!(
            "SELECT {now}, {}, 0 FROM events WHERE {event}{lower}",
            part("<")
        ),
    )
}

/// The id of an insight in what was pasted: `123`, `AbCd1234`, its link.
fn insight_id(raw: &str) -> Result<Option<String>, String> {
    let raw = raw.trim().trim_end_matches('/');
    if raw.is_empty() {
        return Ok(None);
    }
    let id = match raw.split_once("insights/") {
        Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or(""),
        None => raw,
    };
    let ok = !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_alphanumeric());
    ok.then(|| Some(id.to_string()))
        .ok_or_else(|| "invalid insight".into())
}

fn read(
    host: &str,
    project: &str,
    event: &str,
    metric: &str,
    period: &str,
    insight: &str,
    detail: bool,
) -> Result<Stats, String> {
    if project.is_empty() || !project.bytes().all(|b| b.is_ascii_digit()) {
        return Err("the project ID is a number".into());
    }
    let insight = insight_id(insight)?;
    let filter = event_filter(event)?;
    let k = key(crate::accounts::POSTHOG_KEY)?;
    let host = if host == "eu" { "eu" } else { "us" };
    let api = format!("https://{host}.posthog.com/api/projects/{project}");
    if let Some(id) = insight {
        let get = |path: String| json_of(http::get(format!("{api}/insights/{path}")).bearer(&k));
        let i = if id.bytes().all(|b| b.is_ascii_digit()) {
            get(format!("{id}/?refresh=blocking"))?
        } else {
            let found = get(format!("?short_id={id}&refresh=blocking"))?;
            found["results"].get(0).cloned().ok_or("not found")?
        };
        return insight_of(&i);
    }
    let run = |sql: &str| {
        let body = json!({ "query": { "kind": "HogQLQuery", "query": sql } }).to_string();
        json_of(http::post(format!("{api}/query/")).bearer(&k).json(body))
    };
    let w = window(period);
    let (series, totals) = queries(&filter, metric, &w);
    let (series, totals) = (run(&series)?, run(&totals)?);
    let mut stats = event_of(&series, &totals, metric, &w)?;
    // Where the users come from: a failure only leaves them out.
    if detail {
        let by = |prop: &str| {
            run(&breakdown(&filter, metric, &w, prop))
                .ok()
                .map(|r| slices_of(&r["results"]))
        };
        stats.countries = by("$geoip_country_code");
        stats.systems = by("$os");
    }
    Ok(stats)
}

/// The top values of a property over the period.
fn breakdown(event: &str, metric: &str, w: &Window, prop: &str) -> String {
    let all = if metric == "events" {
        "count()"
    } else {
        "count(DISTINCT person_id)"
    };
    // Cumulative counts everyone ever seen, so all time.
    let lower = match (metric, w.span) {
        ("cumulative", _) | (_, None) => String::new(),
        (_, Some((n, u))) => format!(" AND timestamp >= now() - INTERVAL {n} {u}"),
    };
    format!(
        "SELECT properties.{prop} AS k, {all} AS v FROM events WHERE {event}{lower} \
         GROUP BY k ORDER BY v DESC LIMIT 8"
    )
}

/// Rows of [name, value].
fn slices_of(rows: &Value) -> Vec<(String, f64)> {
    rows.as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            let name = match &r[0] {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                other => other.to_string(),
            };
            (name, r[1].as_f64().unwrap_or(0.0))
        })
        .collect()
}

fn percent(now: f64, before: f64) -> f64 {
    if before > 0.0 {
        ((now - before) / before * 100.0).round()
    } else {
        0.0
    }
}

fn event_of(series: &Value, totals: &Value, metric: &str, w: &Window) -> Result<Stats, String> {
    let row = totals["results"][0]
        .as_array()
        .filter(|r| r.len() >= 3)
        .ok_or("unexpected answer")?;
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    let points = w.points as usize;
    let mut curve = vec![0f32; points];
    for d in series["results"].as_array().into_iter().flatten() {
        let back = d[0].as_u64().unwrap_or(u64::MAX) as usize;
        if back < points {
            curve[points - 1 - back] = n(&d[1]) as f32;
        }
    }
    if metric == "cumulative" {
        let mut sum = n(&row[2]) as f32;
        for v in &mut curve {
            sum += *v;
            *v = sum;
        }
    }
    if w.unit == "week" {
        let first = curve.iter().position(|v| *v != 0.0).unwrap_or(points);
        curve.drain(..first.min(points - 2));
    }
    let cumulative = metric == "cumulative";
    Ok(Stats {
        value: n(&row[0]),
        change: Some(percent(n(&row[0]), n(&row[1]))),
        curve,
        insight: None,
        unit: w.unit,
        cumulative,
        gained: cumulative.then(|| n(&row[0]) - n(&row[1])),
        labels: Vec::new(),
        slices: Vec::new(),
        countries: None,
        systems: None,
    })
}

fn insight_of(i: &Value) -> Result<Stats, String> {
    let text = |v: &Value| {
        v.as_str()
            .filter(|s| !s.trim().is_empty())
            .map(String::from)
    };
    let display = text(&i["query"]["source"]["trendsFilter"]["display"])
        .or(text(&i["filters"]["display"]))
        .unwrap_or_default();
    let cumulative = display.contains("Cumulative");
    let rows: Vec<&Value> = i["result"]
        .as_array()
        .ok_or("the insight has no result yet")?
        .iter()
        .filter(|r| r["data"].is_array() || r["aggregated_value"].is_number())
        .collect();
    if rows.is_empty() {
        return Err("this kind of insight can't be shown".into());
    }
    let rows_len = rows.len();
    let data = |r: &Value| -> Vec<f64> {
        r["data"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| v.as_f64().unwrap_or(0.0))
            .collect()
    };
    let mut value = 0.0;
    let mut curve: Vec<f32> = Vec::new();
    for r in rows {
        let d = data(r);
        value += match (cumulative, d.last()) {
            (true, Some(last)) => *last,
            _ => r["aggregated_value"]
                .as_f64()
                .or(r["count"].as_f64())
                .unwrap_or_else(|| d.iter().sum()),
        };
        // Added up, their last points together.
        if d.len() > curve.len() {
            let mut longer = vec![0.0; d.len() - curve.len()];
            longer.append(&mut curve);
            curve = longer;
        }
        let off = curve.len() - d.len();
        for (j, v) in d.iter().enumerate() {
            curve[off + j] += *v as f32;
        }
    }
    let change = match (curve.first(), curve.last()) {
        (Some(a), Some(b)) if cumulative => Some(percent((*b).into(), (*a).into())),
        _ => None,
    };
    let mut parts: Vec<(String, f64)> = Vec::new();
    if rows_len > 1 {
        parts = series_parts(i, cumulative);
        value = parts.iter().map(|p| p.1).sum();
    }
    let labels = i["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r["days"].as_array())
        .max_by_key(|d| d.len())
        .map(|d| {
            let skip = d.len().saturating_sub(curve.len());
            d.iter()
                .skip(skip)
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default();
    Ok(Stats {
        value,
        change,
        curve,
        insight: Some(
            text(&i["name"])
                .or(text(&i["derived_name"]))
                .unwrap_or_else(|| "Insight".into()),
        ),
        unit: "day",
        cumulative,
        gained: None,
        labels,
        slices: parts,
        countries: None,
        systems: None,
    })
}

/// Several series of an insight, one slice each, the biggest first.
fn series_parts(i: &Value, cumulative: bool) -> Vec<(String, f64)> {
    let mut parts: Vec<(String, f64)> = i["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["data"].is_array() || r["aggregated_value"].is_number())
        .map(|r| {
            let data: Vec<f64> = r["data"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| v.as_f64().unwrap_or(0.0))
                .collect();
            let value = match (cumulative, data.last()) {
                (true, Some(last)) => *last,
                _ => r["aggregated_value"]
                    .as_f64()
                    .or(r["count"].as_f64())
                    .unwrap_or_else(|| data.iter().sum()),
            };
            let label = match &r["breakdown_value"] {
                Value::String(s) => s.clone(),
                Value::Array(a) => a
                    .iter()
                    .map(|v| v.as_str().map_or(v.to_string(), String::from))
                    .collect::<Vec<_>>()
                    .join(", "),
                _ => r["label"].as_str().unwrap_or_default().to_string(),
            };
            (label, value)
        })
        .collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_never_break_out_of_their_quotes() {
        assert!(event_filter("App Started").is_ok());
        for bad in ["a'b", "a\\b", "{x}", "a;b\"c"] {
            assert!(event_filter(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn insights_come_as_ids_or_links() {
        assert_eq!(insight_id("AbC1").unwrap().as_deref(), Some("AbC1"));
        let link = "https://eu.posthog.com/project/1/insights/AbC1/edit";
        assert_eq!(insight_id(link).unwrap().as_deref(), Some("AbC1"));
        assert_eq!(insight_id(" ").unwrap(), None);
        assert!(insight_id("a b").is_err());
    }

    #[test]
    fn a_curve_goes_to_today() {
        let w = window("7d");
        let series = json!({ "results": [[0, 4], [13, 1]] });
        let totals = json!({ "results": [[30, 20, 0]] });
        let s = event_of(&series, &totals, "users", &w).unwrap();
        assert_eq!((s.value, s.change), (30.0, Some(50.0)));
        assert_eq!((s.curve[0], s.curve[13], s.curve.len()), (1.0, 4.0, 14));
    }

    #[test]
    fn an_insight_s_series_are_added_up() {
        let i = json!({ "name": "N", "result": [
            { "data": [1, 2], "count": 3 }, { "data": [5], "count": 5 }] });
        let s = insight_of(&i).unwrap();
        assert_eq!((s.value, s.curve.as_slice()), (8.0, &[1.0, 7.0][..]));
        assert_eq!(s.insight.as_deref(), Some("N"));
    }
}
