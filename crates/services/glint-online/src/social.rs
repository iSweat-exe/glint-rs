// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The accounts of the analytics and social widgets: GitHub, LeetCode,
//! YouTube, X, TikTok, Instagram, Plausible, Dub; and Binance's prices
//! (OLD/src-tauri/src/online.rs, web.rs). The keys are in the Windows
//! Credential Manager.

use std::collections::HashMap;
use std::time::Duration;

use glint_core::polls::{Polls, Reading};
use glint_platform::{http, secrets};
use serde_json::{Value, json};

/// The error of a widget whose key is missing.
pub const NO_KEY: &str = "unconfigured";

pub(crate) fn json_of(r: http::Request) -> Result<Value, String> {
    let text = r.header("Accept", "application/json").text()?;
    serde_json::from_str(&text).map_err(|_| "unexpected answer".into())
}

pub(crate) fn key(name: &str) -> Result<String, String> {
    secrets::get_filled(name).ok_or_else(|| NO_KEY.into())
}

/// A name that goes in an address: letters, digits, `-_.`.
fn plain(v: &str) -> Result<&str, String> {
    let v = v.trim().trim_start_matches('@');
    let ok = !v.is_empty()
        && v.len() <= 100
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    ok.then_some(v).ok_or_else(|| "invalid name".into())
}

// GitHub

#[derive(Clone, Debug, PartialEq)]
pub struct GitHub {
    pub stars: u64,
    /// With a token only.
    pub unread: Option<u64>,
    pub pull_requests: Option<u64>,
}

static GITHUB: Polls<GitHub> = Polls::new("github", Duration::from_secs(300), |user| {
    const API: &str = "https://api.github.com";
    let user = plain(user)?;
    let token = secrets::get_filled("github.token");
    let get = |path: String| {
        let r = http::get(format!("{API}/{path}"));
        json_of(match &token {
            Some(t) => r.bearer(t),
            None => r,
        })
    };
    let repos = get(format!("users/{user}/repos?per_page=100&type=owner"))?;
    let stars = repos.as_array().map_or(0, |all| {
        all.iter()
            .filter_map(|r| r["stargazers_count"].as_u64())
            .sum()
    });
    let (mut unread, mut pull_requests) = (None, None);
    if token.is_some() {
        let n = get("notifications?per_page=50".into())?;
        unread = n.as_array().map(|a| a.len() as u64);
        let prs = get(format!(
            "search/issues?q=is:pr+is:open+author:{user}&per_page=1"
        ))?;
        pull_requests = prs["total_count"].as_u64();
    }
    Ok(GitHub {
        stars,
        unread,
        pull_requests,
    })
});

pub fn github(user: &str) -> Reading<GitHub> {
    GITHUB.get(user)
}

/// A day of contributions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contribution {
    /// "2026-11-25".
    pub date: String,
    pub count: u32,
    /// 0..=4.
    pub level: u8,
}

static CONTRIBUTIONS: Polls<Vec<Contribution>> =
    Polls::new("github-activity", Duration::from_secs(1800), |user| {
        let user = plain(user)?;
        let html = http::get(format!("https://github.com/users/{user}/contributions")).text()?;
        let days = contributions_of(&html);
        if days.is_empty() {
            return Err("not found".into());
        }
        Ok(days)
    });

/// The past year, oldest first.
pub fn contributions(user: &str) -> Reading<Vec<Contribution>> {
    CONTRIBUTIONS.get(user)
}

/// An attribute of an HTML tag.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let rest = &tag[start..];
    Some(&rest[..rest.find('"')?])
}

fn contributions_of(html: &str) -> Vec<Contribution> {
    // The tips say how many: `<tool-tip for="...">3 contributions on ...`.
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for part in html.split("<tool-tip").skip(1) {
        let Some((tag, rest)) = part.split_once('>') else {
            continue;
        };
        let n = rest
            .split_whitespace()
            .next()
            .and_then(|w| w.replace(',', "").parse().ok())
            .unwrap_or(0);
        if let Some(id) = attribute(tag, "for") {
            counts.insert(id, n);
        }
    }
    let mut days: Vec<Contribution> = html
        .split('<')
        .filter_map(|part| {
            let tag = part.split('>').next()?;
            let date = attribute(tag, "data-date")?;
            let level = attribute(tag, "data-level")
                .and_then(|l| l.parse().ok())
                .unwrap_or(0);
            let count = attribute(tag, "id").and_then(|id| counts.get(id).copied());
            Some(Contribution {
                date: date.into(),
                count: count.unwrap_or(u32::from(level > 0)),
                level,
            })
        })
        .collect();
    days.sort_by(|a, b| a.date.cmp(&b.date));
    days
}

// LeetCode

#[derive(Clone, Debug, PartialEq)]
pub struct LeetCode {
    pub solved: u64,
    /// Submissions by UTC day (days since 1970).
    pub days: HashMap<i64, u32>,
}

static LEETCODE: Polls<LeetCode> = Polls::new("leetcode", Duration::from_secs(1800), |user| {
    let query = "query($u:String!){matchedUser(username:$u){\
                 submitStatsGlobal{acSubmissionNum{difficulty count}}\
                 userCalendar{streak submissionCalendar}}}";
    let body = json!({ "query": query, "variables": { "u": plain(user)? } }).to_string();
    let answer = json_of(
        http::post("https://leetcode.com/graphql")
            .header("Referer", "https://leetcode.com")
            .json(body),
    )?;
    leetcode_of(&answer)
});

pub fn leetcode(user: &str) -> Reading<LeetCode> {
    LEETCODE.get(user)
}

fn leetcode_of(answer: &Value) -> Result<LeetCode, String> {
    let user = &answer["data"]["matchedUser"];
    if user.is_null() {
        return Err("not found".into());
    }
    let solved = user["submitStatsGlobal"]["acSubmissionNum"]
        .as_array()
        .and_then(|a| a.iter().find(|d| d["difficulty"] == "All"))
        .and_then(|d| d["count"].as_u64())
        .unwrap_or(0);
    let calendar = user["userCalendar"]["submissionCalendar"]
        .as_str()
        .unwrap_or("{}");
    let calendar: HashMap<String, u32> = serde_json::from_str(calendar).unwrap_or_default();
    let mut days = HashMap::new();
    for (at, n) in calendar {
        if let Ok(at) = at.parse::<i64>() {
            *days.entry(at.div_euclid(86_400)).or_default() += n;
        }
    }
    Ok(LeetCode { solved, days })
}

// Followers

/// Who, and how many follow.
#[derive(Clone, Debug, PartialEq)]
pub struct Followers {
    /// "@name", when the service says it.
    pub name: Option<String>,
    pub count: f64,
}

fn followers_of(count: &Value, name: &Value) -> Result<Followers, String> {
    let count = count
        .as_f64()
        .or_else(|| count.as_str()?.parse().ok())
        .ok_or("not found")?;
    let name = name
        .as_str()
        .map(|n| format!("@{}", n.trim_start_matches('@')));
    Ok(Followers { name, count })
}

static YOUTUBE: Polls<Followers> = Polls::new("youtube", Duration::from_secs(900), |channel| {
    let (handle, k) = (plain(channel)?, key("youtube.key")?);
    let a = json_of(http::get(format!(
        "https://www.googleapis.com/youtube/v3/channels?part=statistics,snippet\
         &forHandle=%40{handle}&key={}",
        http::encode(&k)
    )))?;
    let c = &a["items"][0];
    followers_of(
        &c["statistics"]["subscriberCount"],
        &c["snippet"]["customUrl"],
    )
});

pub fn youtube(channel: &str) -> Reading<Followers> {
    YOUTUBE.get(channel)
}

static X: Polls<Followers> = Polls::new("x", Duration::from_secs(900), |user| {
    let (user, k) = (plain(user)?, key("x.token")?);
    let url = format!("https://api.x.com/2/users/by/username/{user}?user.fields=public_metrics");
    let a = json_of(http::get(url).bearer(&k))?;
    followers_of(
        &a["data"]["public_metrics"]["followers_count"],
        &Value::Null,
    )
});

pub fn x(user: &str) -> Reading<Followers> {
    X.get(user)
}

static TIKTOK: Polls<Followers> = Polls::new("tiktok", Duration::from_secs(900), |_| {
    let k = key("tiktok.token")?;
    let a = json_of(
        http::get(
            "https://open.tiktokapis.com/v2/user/info/\
             ?fields=follower_count,username,display_name",
        )
        .bearer(&k),
    )?;
    let user = &a["data"]["user"];
    let name = if user["username"].is_string() {
        &user["username"]
    } else {
        &user["display_name"]
    };
    followers_of(&user["follower_count"], name)
});

pub fn tiktok() -> Reading<Followers> {
    TIKTOK.get("")
}

static INSTAGRAM: Polls<Followers> = Polls::new("instagram", Duration::from_secs(900), |_| {
    let k = key("instagram.token")?;
    let a = json_of(http::get(format!(
        "https://graph.instagram.com/me?fields=username,followers_count&access_token={}",
        http::encode(&k)
    )))?;
    followers_of(&a["followers_count"], &a["username"])
});

pub fn instagram() -> Reading<Followers> {
    INSTAGRAM.get("")
}

// Visitors and clicks

/// A count, how it changed (percent), its days.
#[derive(Clone, Debug, PartialEq)]
pub struct Traffic {
    pub count: f64,
    pub change: f64,
    pub days: Vec<f32>,
}

static PLAUSIBLE: Polls<Traffic> = Polls::new("plausible", Duration::from_secs(900), |site| {
    const API: &str = "https://plausible.io/api/v1/stats";
    let (site, k) = (plain(site)?, key("plausible.key")?);
    let get = |what: &str| {
        let url = format!("{API}/{what}&site_id={site}&period=7d&metrics=visitors");
        json_of(http::get(url).bearer(&k))
    };
    let all = get("aggregate?compare=previous_period")?;
    let days = get("timeseries?")?;
    plausible_of(&all, &days)
});

pub fn plausible(site: &str) -> Reading<Traffic> {
    PLAUSIBLE.get(site)
}

fn plausible_of(all: &Value, days: &Value) -> Result<Traffic, String> {
    let v = &all["results"]["visitors"];
    Ok(Traffic {
        count: v["value"].as_f64().ok_or("unexpected answer")?,
        change: v["change"].as_f64().unwrap_or(0.0),
        days: days["results"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|d| d["visitors"].as_f64().unwrap_or(0.0) as f32)
                    .collect()
            })
            .unwrap_or_default(),
    })
}

static DUB: Polls<Traffic> = Polls::new("dub", Duration::from_secs(900), |_| {
    let k = key("dub.key")?;
    let a = json_of(
        http::get("https://api.dub.co/analytics?event=clicks&groupBy=timeseries&interval=30d")
            .bearer(&k),
    )?;
    dub_of(&a)
});

pub fn dub() -> Reading<Traffic> {
    DUB.get("")
}

/// The clicks of the week, against the week before.
fn dub_of(a: &Value) -> Result<Traffic, String> {
    let days: Vec<f64> = a
        .as_array()
        .ok_or("unexpected answer")?
        .iter()
        .map(|d| d["clicks"].as_f64().unwrap_or(0.0))
        .collect();
    let n = days.len();
    if n < 14 {
        return Err("unexpected answer".into());
    }
    let week: f64 = days[n - 7..].iter().sum();
    let before: f64 = days[n - 14..n - 7].iter().sum();
    Ok(Traffic {
        count: week,
        change: if before > 0.0 {
            (week - before) / before * 100.0
        } else {
            0.0
        },
        days: days[n - 14..].iter().map(|d| *d as f32).collect(),
    })
}

// Prices

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub price: f64,
    /// Percent, over 24 h.
    pub change: f64,
    /// Closing prices of the last 24 h.
    pub line: Vec<f32>,
}

static CRYPTO: Polls<Quote> = Polls::new("crypto", Duration::from_secs(30), |symbol| {
    const API: &str = "https://api.binance.com/api/v3";
    let symbol = plain(symbol)?;
    let t =
        json_of(http::get(format!("{API}/ticker/24hr?symbol={symbol}"))).map_err(|e| {
            match e.as_str() {
                "error 400" => "not found".into(),
                _ => e,
            }
        })?;
    let k = json_of(http::get(format!(
        "{API}/klines?symbol={symbol}&interval=30m&limit=48"
    )))
    .unwrap_or_default();
    let n = |v: &Value| v.as_str().and_then(|s| s.parse::<f64>().ok());
    Ok(Quote {
        price: n(&t["lastPrice"]).ok_or("unexpected answer")?,
        change: n(&t["priceChangePercent"]).unwrap_or(0.0),
        line: k
            .as_array()
            .map(|a| a.iter().filter_map(|c| Some(n(&c[4])? as f32)).collect())
            .unwrap_or_default(),
    })
});

/// A pair of Binance ("BTCUSDT").
pub fn crypto(symbol: &str) -> Reading<Quote> {
    CRYPTO.get(symbol)
}

/// A key was stored or forgotten.
pub(crate) fn keys_changed() {
    GITHUB.refresh();
    YOUTUBE.refresh();
    X.refresh();
    TIKTOK.refresh();
    INSTAGRAM.refresh();
    PLAUSIBLE.refresh();
    DUB.refresh();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_are_not_are_refused() {
        assert_eq!(plain(" @me-2 "), Ok("me-2"));
        for bad in ["", "a b", "a/b", "a?b", "é"] {
            assert!(plain(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn contributions_are_read_from_the_page() {
        let html = r#"<td data-date="2026-11-25" id="c-1" data-level="2" class="x"></td>
            <td data-date="2026-11-24" id="c-0" data-level="0"></td>
            <tool-tip for="c-1" class="y">1,203 contributions on November 25th.</tool-tip>
            <tool-tip for="c-0">No contributions on November 24th.</tool-tip>"#;
        let days = contributions_of(html);
        let got: Vec<_> = days
            .iter()
            .map(|d| (d.date.as_str(), d.count, d.level))
            .collect();
        assert_eq!(got, [("2026-11-24", 0, 0), ("2026-11-25", 1203, 2)]);
    }

    #[test]
    fn leetcode_s_days_are_counted() {
        let a = json!({ "data": { "matchedUser": {
            "submitStatsGlobal": { "acSubmissionNum": [{ "difficulty": "All", "count": 7 }] },
            "userCalendar": { "streak": 1, "submissionCalendar": "{\"86400\": 2, \"90000\": 1}" } } } });
        let l = leetcode_of(&a).unwrap();
        assert_eq!((l.solved, l.days.get(&1)), (7, Some(&3)));
        assert!(leetcode_of(&json!({ "data": { "matchedUser": null } })).is_err());
    }

    #[test]
    fn followers_come_as_numbers_or_texts() {
        let f = followers_of(&json!("1200"), &json!("@me")).unwrap();
        assert_eq!((f.count, f.name.as_deref()), (1200.0, Some("@me")));
        assert!(followers_of(&Value::Null, &Value::Null).is_err());
    }

    #[test]
    fn a_week_is_compared_with_the_one_before() {
        let days: Vec<Value> = (0..30)
            .map(|i| json!({ "clicks": if i < 23 { 10 } else { 20 } }))
            .collect();
        let t = dub_of(&Value::Array(days)).unwrap();
        assert_eq!((t.count, t.change, t.days.len()), (140.0, 100.0, 14));
        assert!(dub_of(&json!([])).is_err());
    }

    /// `cargo test -p glint-online social -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let wait = |f: &dyn Fn() -> Option<String>| {
            let start = std::time::Instant::now();
            while start.elapsed() < Duration::from_secs(20) {
                if let Some(s) = f() {
                    println!("{s}");
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            println!("nothing");
        };
        wait(&|| {
            crypto("BTCUSDT")
                .value
                .map(|q| format!("{} {} {}", q.price, q.change, q.line.len()))
        });
        wait(&|| {
            contributions("torvalds")
                .value
                .map(|d| format!("{:?}", d.last()))
        });
        wait(&|| github("torvalds").value.map(|g| format!("{g:?}")));
        wait(&|| {
            leetcode("lee215")
                .value
                .map(|l| format!("{} {}", l.solved, l.days.len()))
        });
    }
}
