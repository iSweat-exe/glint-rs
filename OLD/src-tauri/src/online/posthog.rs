//! PostHog (us/eu.posthog.com): what the PostHog widgets and their panel show.
//!
//! Two ways in, picked by the widget's settings:
//!
//! - an **event** (`$pageview` by default, any event name otherwise), counted
//!   as unique users, as events, or as users so far (cumulative), over a
//!   period: HogQL queries built here from fixed pieces, the event name being
//!   the only text that comes from the page, checked before it is quoted;
//! - a saved **insight**, by its id or short id: PostHog computes it and the
//!   series (or the breakdown slices) come back trimmed to what is drawn.
//!
//! `action: "insights"` lists the project's saved insights for the panel.

use serde_json::{Value, json};

use super::{key, param, request};

/// What a period draws and compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Window {
    /// `dateDiff` unit of one point of the curve.
    pub unit: &'static str,
    /// Points on the curve, the newest last.
    pub buckets: u32,
    /// The period counted in the total (`None`: all time), as (count, SQL unit).
    pub span: Option<(u32, &'static str)>,
}

pub(super) fn window(period: &str) -> Result<Window, String> {
    Ok(match period {
        "24h" => Window {
            unit: "hour",
            buckets: 24,
            span: Some((24, "HOUR")),
        },
        // Two weeks drawn for one week counted: what the widgets always showed.
        "7d" => Window {
            unit: "day",
            buckets: 14,
            span: Some((7, "DAY")),
        },
        "30d" => Window {
            unit: "day",
            buckets: 30,
            span: Some((30, "DAY")),
        },
        // Ten years of weeks; the page drops the empty ones before the first event.
        "all" => Window {
            unit: "week",
            buckets: 520,
            span: None,
        },
        _ => return Err("invalid period".into()),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Metric {
    Users,
    Events,
    Cumulative,
}

pub(super) fn metric(m: &str) -> Result<Metric, String> {
    match m {
        "users" => Ok(Metric::Users),
        "events" => Ok(Metric::Events),
        "cumulative" => Ok(Metric::Cumulative),
        _ => Err("invalid metric".into()),
    }
}

/// The `WHERE` clause for an event name: `''` counts every event. Names are
/// letters, digits, spaces and a few signs (`$pageview`, `App Started`,
/// `user:signed-up`); quotes, backslashes and braces never get in.
pub(super) fn event_filter(event: &str) -> Result<String, String> {
    let e = event.trim();
    if e.is_empty() {
        return Ok("1 = 1".into());
    }
    let ok = e.chars().count() <= 100
        && e.chars()
            .all(|c| c.is_alphanumeric() || " $_-.:/()#@+&!?".contains(c));
    if ok {
        Ok(format!("event = '{e}'"))
    } else {
        Err("invalid event name".into())
    }
}

/// Start of the curve: the first point's hour, day or week.
fn curve_start(w: &Window) -> String {
    let n = w.buckets - 1;
    match w.unit {
        "hour" => format!("toStartOfHour(now()) - INTERVAL {n} HOUR"),
        "day" => format!("toStartOfDay(now()) - INTERVAL {n} DAY"),
        _ => format!("toStartOfWeek(now()) - INTERVAL {n} WEEK"),
    }
}

/// The point before which "before" is counted: the period's start, or 30
/// days ago for all time (the change then reads as the last month's growth).
fn split(w: &Window) -> String {
    match w.span {
        Some((n, u)) => format!("now() - INTERVAL {n} {u}"),
        None => "now() - INTERVAL 30 DAY".into(),
    }
}

/// The HogQL queries of one event, metric and period: the curve as rows of
/// `[points back, value]`, then one row `[total, total before, base]`
/// (`base`: users first seen before the curve starts, cumulative only).
pub(super) fn queries(ev: &str, m: Metric, w: &Window) -> (String, String) {
    let unit = w.unit;
    let n = w.buckets;
    let start = curve_start(w);
    let split = split(w);
    match m {
        Metric::Users | Metric::Events => {
            let agg = if m == Metric::Users {
                "count(DISTINCT person_id)"
            } else {
                "count()"
            };
            let series = format!(
                "SELECT dateDiff('{unit}', timestamp, now()) AS back, {agg} FROM events WHERE {ev} AND timestamp >= {start} GROUP BY back HAVING back < {n} ORDER BY back"
            );
            let (now, before) = match (m, w.span) {
                (Metric::Users, Some(_)) => (
                    format!("count(DISTINCT if(timestamp >= {split}, person_id, NULL))"),
                    format!("count(DISTINCT if(timestamp < {split}, person_id, NULL))"),
                ),
                (Metric::Users, None) => (
                    "count(DISTINCT person_id)".into(),
                    format!("count(DISTINCT if(timestamp < {split}, person_id, NULL))"),
                ),
                (_, Some(_)) => (
                    format!("countIf(timestamp >= {split})"),
                    format!("countIf(timestamp < {split})"),
                ),
                (_, None) => ("count()".into(), format!("countIf(timestamp < {split})")),
            };
            let lower = match w.span {
                Some((k, u)) => format!(" AND timestamp >= now() - INTERVAL {} {u}", k * 2),
                None => String::new(),
            };
            let totals = format!("SELECT {now}, {before}, 0 FROM events WHERE {ev}{lower}");
            (series, totals)
        }
        Metric::Cumulative => {
            let first = format!(
                "(SELECT person_id, min(timestamp) AS first FROM events WHERE {ev} GROUP BY person_id)"
            );
            let series = format!(
                "SELECT dateDiff('{unit}', first, now()) AS back, count() FROM {first} WHERE first >= {start} GROUP BY back HAVING back < {n} ORDER BY back"
            );
            let totals = format!(
                "SELECT count(), countIf(first < {split}), countIf(first < {start}) FROM {first}"
            );
            (series, totals)
        }
    }
}

/// Top values of a property over the period (the panel's breakdowns).
pub(super) fn breakdown(ev: &str, m: Metric, w: &Window, prop: &str) -> String {
    let agg = if m == Metric::Events {
        "count()"
    } else {
        "count(DISTINCT person_id)"
    };
    // Cumulative counts everyone ever seen, so all time.
    let lower = match (m, w.span) {
        (Metric::Cumulative, _) | (_, None) => String::new(),
        (_, Some((n, u))) => format!(" AND timestamp >= now() - INTERVAL {n} {u}"),
    };
    format!(
        "SELECT properties.{prop} AS k, {agg} AS v FROM events WHERE {ev}{lower} GROUP BY k ORDER BY v DESC LIMIT 8"
    )
}

/// An insight's id from what was pasted: `123`, `AbCd1234`, or its link
/// (`…/insights/AbCd1234/edit`). Numbers are ids, the rest short ids.
pub(super) fn insight_ref(raw: &str) -> Result<Option<(bool, String)>, String> {
    let raw = raw.trim().trim_end_matches('/');
    if raw.is_empty() {
        return Ok(None);
    }
    let id = match raw.find("insights/") {
        Some(i) => raw[i + "insights/".len()..]
            .split(['/', '?', '#'])
            .next()
            .unwrap_or(""),
        None => raw,
    };
    if id.is_empty() || id.len() > 40 || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("invalid insight id (the end of its link, like AbCd1234)".into());
    }
    Ok(Some((
        id.chars().all(|c| c.is_ascii_digit()),
        id.to_string(),
    )))
}

/// Keeps what the widgets draw from an insight: its name, how it is shown,
/// and each series' label, breakdown value, points and totals.
pub(super) fn trim_insight(i: &Value) -> Result<Value, String> {
    let result = i
        .get("result")
        .filter(|r| !r.is_null())
        .ok_or("the insight has no result yet: open it once in PostHog")?;
    let rows = result
        .as_array()
        .ok_or("this kind of insight can't be shown (trends and breakdowns only)")?;
    let num_list = |v: &Value, max: usize| -> Value {
        let a = v
            .as_array()
            .map(|a| a.iter().rev().take(max).rev().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        Value::Array(a)
    };
    let series: Vec<Value> = rows
        .iter()
        .filter(|r| {
            r.is_object() && (r.get("data").is_some() || r.get("aggregated_value").is_some())
        })
        .take(50)
        .map(|r| {
            json!({
                "label": r.get("label").cloned().unwrap_or(Value::Null),
                "breakdown": r.get("breakdown_value").cloned().unwrap_or(Value::Null),
                "data": num_list(&r["data"], 400),
                "days": num_list(&r["days"], 400),
                "count": r.get("count").cloned().unwrap_or(Value::Null),
                "aggregated": r.get("aggregated_value").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    if series.is_empty() {
        return Err("this kind of insight can't be shown (trends and breakdowns only)".into());
    }
    let name = [&i["name"], &i["derived_name"]]
        .into_iter()
        .find_map(|v| v.as_str().filter(|s| !s.trim().is_empty()))
        .unwrap_or("");
    let display = [
        &i["query"]["source"]["trendsFilter"]["display"],
        &i["filters"]["display"],
    ]
    .into_iter()
    .find_map(Value::as_str)
    .unwrap_or("");
    Ok(json!({ "mode": "insight", "name": name, "display": display, "series": series }))
}

pub(super) fn fetch(p: &Value) -> Result<Value, String> {
    let host = match p.get("host").and_then(Value::as_str) {
        Some("eu") => "https://eu.posthog.com",
        _ => "https://us.posthog.com",
    };
    let project = param(p, "project")?;
    if !project.chars().all(|c| c.is_ascii_digit()) {
        return Err("the project ID is a number (PostHog > Project settings)".into());
    }
    let s = |name: &str, default: &'static str| {
        p.get(name)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| default.to_string())
    };
    // Checked before the key is read, so a bad setting says so even without a key.
    let insight = insight_ref(&s("insight", ""))?;
    let action = s("action", "");
    let k = key("posthog.key")?;
    let auth = [("Authorization", format!("Bearer {k}"))];
    let api = format!("{host}/api/projects/{project}");

    if action == "insights" {
        let list = request(
            "GET",
            &format!("{api}/insights/?saved=true&basic=true&limit=100&order=-last_modified_at"),
            &auth,
            None,
        )?;
        let items: Vec<Value> = list["results"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|i| !i["deleted"].as_bool().unwrap_or(false))
                    .map(|i| {
                        let name = [&i["name"], &i["derived_name"]]
                            .into_iter()
                            .find_map(|v| v.as_str().filter(|s| !s.trim().is_empty()))
                            .unwrap_or("");
                        json!({ "id": i["id"], "short_id": i["short_id"], "name": name })
                    })
                    .collect()
            })
            .unwrap_or_default();
        return Ok(json!({ "insights": items }));
    }

    if let Some((numeric, id)) = insight {
        let i = if numeric {
            request(
                "GET",
                &format!("{api}/insights/{id}/?refresh=blocking"),
                &auth,
                None,
            )?
        } else {
            let found = request(
                "GET",
                &format!("{api}/insights/?short_id={id}&refresh=blocking"),
                &auth,
                None,
            )?;
            found["results"]
                .get(0)
                .cloned()
                .ok_or("insight not found")?
        };
        return trim_insight(&i);
    }

    let ev = event_filter(&s("event", "$pageview"))?;
    let m = metric(&s("metric", "users"))?;
    let w = window(&s("period", "7d"))?;
    let url = format!("{api}/query/");
    let run = |sql: &str| {
        request(
            "POST",
            &url,
            &auth,
            Some(json!({ "query": { "kind": "HogQLQuery", "query": sql } }).to_string()),
        )
    };
    let (series_sql, totals_sql) = queries(&ev, m, &w);
    let series = run(&series_sql)?;
    let totals = run(&totals_sql)?;
    let mut out = json!({
        "mode": "event",
        "unit": w.unit,
        "buckets": w.buckets,
        "series": series["results"],
        "totals": totals["results"][0],
    });
    // The panel asks for where the users come from too.
    if s("detail", "") == "1" {
        for (name, prop) in [("country", "$geoip_country_code"), ("os", "$os")] {
            out[name] = run(&breakdown(&ev, m, &w, prop))
                .map(|r| r["results"].clone())
                .unwrap_or(Value::Null);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names_are_checked_before_quoting() {
        assert_eq!(event_filter("$pageview").unwrap(), "event = '$pageview'");
        assert_eq!(
            event_filter(" App Started ").unwrap(),
            "event = 'App Started'"
        );
        assert_eq!(event_filter("").unwrap(), "1 = 1");
        for bad in ["a' OR 1=1 --", "x\\", "{evil}", &"a".repeat(101)] {
            assert!(event_filter(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn periods_and_metrics() {
        assert_eq!(
            window("7d").unwrap(),
            Window {
                unit: "day",
                buckets: 14,
                span: Some((7, "DAY"))
            }
        );
        assert_eq!(window("24h").unwrap().unit, "hour");
        assert_eq!(window("all").unwrap().span, None);
        assert!(window("1y").is_err());
        assert_eq!(metric("cumulative").unwrap(), Metric::Cumulative);
        assert!(metric("sum").is_err());
    }

    #[test]
    fn default_is_last_week_against_the_one_before() {
        let (series, totals) =
            queries("event = '$pageview'", Metric::Users, &window("7d").unwrap());
        assert!(series.contains("dateDiff('day', timestamp, now())"));
        assert!(series.contains("toStartOfDay(now()) - INTERVAL 13 DAY"));
        assert!(series.contains("count(DISTINCT person_id)"));
        assert!(
            totals.contains(
                "count(DISTINCT if(timestamp >= now() - INTERVAL 7 DAY, person_id, NULL))"
            )
        );
        assert!(totals.contains("timestamp >= now() - INTERVAL 14 DAY"));
    }

    #[test]
    fn all_time_has_no_lower_bound() {
        let (series, totals) = queries("1 = 1", Metric::Events, &window("all").unwrap());
        assert!(series.contains("dateDiff('week'"));
        assert!(totals.starts_with("SELECT count(), countIf(timestamp < now() - INTERVAL 30 DAY)"));
        assert!(!totals.contains("INTERVAL 60"));
    }

    #[test]
    fn cumulative_counts_first_seen() {
        let (series, totals) = queries(
            "event = 'App Started'",
            Metric::Cumulative,
            &window("30d").unwrap(),
        );
        assert!(series.contains("min(timestamp) AS first"));
        assert!(series.contains("dateDiff('day', first, now())"));
        assert!(totals.contains("countIf(first < toStartOfDay(now()) - INTERVAL 29 DAY)"));
        assert!(
            breakdown("1 = 1", Metric::Cumulative, &window("24h").unwrap(), "$os")
                .starts_with("SELECT properties.$os AS k, count(DISTINCT person_id)")
        );
        assert!(
            !breakdown("1 = 1", Metric::Cumulative, &window("24h").unwrap(), "$os")
                .contains("INTERVAL")
        );
        assert!(
            breakdown("1 = 1", Metric::Events, &window("24h").unwrap(), "$os")
                .contains("INTERVAL 24 HOUR")
        );
    }

    #[test]
    fn insight_ids_from_links() {
        assert_eq!(insight_ref("").unwrap(), None);
        assert_eq!(insight_ref("123").unwrap(), Some((true, "123".into())));
        assert_eq!(
            insight_ref("AbCd1234").unwrap(),
            Some((false, "AbCd1234".into()))
        );
        assert_eq!(
            insight_ref("https://eu.posthog.com/project/1/insights/AbCd1234/edit?x=1").unwrap(),
            Some((false, "AbCd1234".into()))
        );
        assert!(insight_ref("../../users").is_err());
    }

    #[test]
    fn insights_are_trimmed() {
        let i = json!({
            "name": null, "derived_name": "App Started by country",
            "filters": { "display": "WorldMap" },
            "result": [
                { "label": "FR", "breakdown_value": "FR", "aggregated_value": 40, "persons_urls": ["…"], "action": {} },
                { "label": "US", "breakdown_value": "US", "aggregated_value": 60 },
                "junk",
            ]
        });
        let t = trim_insight(&i).unwrap();
        assert_eq!(t["name"], "App Started by country");
        assert_eq!(t["display"], "WorldMap");
        assert_eq!(t["series"].as_array().unwrap().len(), 2);
        assert!(t["series"][0].get("persons_urls").is_none());
        assert!(trim_insight(&json!({ "result": null })).is_err());
        assert!(trim_insight(&json!({ "result": { "funnel": 1 } })).is_err());
    }
}
