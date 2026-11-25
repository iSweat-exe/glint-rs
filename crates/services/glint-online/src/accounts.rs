// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Online services read with the user's keys: osu! and PostHog
//! (OLD/src-tauri/src/online.rs, online/posthog.rs). The keys are in the
//! Windows Credential Manager; the addresses are built here.

use std::sync::Arc;
use std::time::{Duration, Instant};

use glint_core::feed::Feed;
use glint_platform::{http, secrets};
use parking_lot::Mutex;
use serde_json::{Value, json};

/// The secrets, as the Credential Manager names them.
pub const OSU_ID: &str = "osu.client_id";
pub const OSU_SECRET: &str = "osu.client_secret";
pub const POSTHOG_KEY: &str = "posthog.key";

#[derive(Clone, Debug, PartialEq)]
pub struct OsuProfile {
    pub user: String,
    pub global_rank: Option<u64>,
    pub country_rank: Option<u64>,
    pub pp: f64,
    /// 0..1.
    pub accuracy: f64,
    pub play_count: u64,
    pub top: Vec<OsuScore>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OsuScore {
    pub map: String,
    pub mods: String,
    pub pp: f64,
    pub accuracy: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Analytics {
    pub project: String,
    /// Over the last 7 days.
    pub visitors: u64,
    pub pageviews: u64,
    pub events: u64,
    /// Visitors per day, today last.
    pub last_7d: [u64; 7],
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Config {
    osu_user: String,
    posthog_project: String,
    posthog_eu: bool,
}

static CONFIG: Mutex<Option<Config>> = Mutex::new(None);

/// What the settings hold (the keys are elsewhere).
pub fn configure(osu_user: &str, posthog_project: &str, posthog_eu: bool) {
    let new = Config {
        osu_user: osu_user.trim().into(),
        posthog_project: posthog_project.trim().into(),
        posthog_eu,
    };
    let mut config = CONFIG.lock();
    let old = config.replace(new.clone()).unwrap_or_default();
    drop(config);
    if old.osu_user != new.osu_user {
        OSU.clear();
    }
    if (old.posthog_project, old.posthog_eu) != (new.posthog_project, new.posthog_eu) {
        POSTHOG.clear();
    }
}

/// A key was stored or forgotten.
pub fn keys_changed() {
    *TOKEN.lock() = None;
    OSU.clear();
    POSTHOG.clear();
}

fn config() -> Config {
    CONFIG.lock().clone().unwrap_or_default()
}

pub fn osu_configured() -> bool {
    !config().osu_user.is_empty() && secrets::has(OSU_ID) && secrets::has(OSU_SECRET)
}

pub fn posthog_configured() -> bool {
    !config().posthog_project.is_empty() && secrets::has(POSTHOG_KEY)
}

static OSU: Feed<OsuProfile> = Feed::new("osu", Duration::from_secs(300), read_osu);
static POSTHOG: Feed<Analytics> = Feed::new("posthog", Duration::from_secs(300), read_posthog);

pub fn osu() -> Option<Arc<OsuProfile>> {
    OSU.get()
}

pub fn osu_error() -> Option<String> {
    OSU.error()
}

pub fn posthog() -> Option<Arc<Analytics>> {
    POSTHOG.get()
}

pub fn posthog_error() -> Option<String> {
    POSTHOG.error()
}

fn json_of(r: http::Request) -> Result<Value, String> {
    let text = r.header("Accept", "application/json").text()?;
    serde_json::from_str(&text).map_err(|_| "unexpected answer".into())
}

/// The client's id, its token, until when.
static TOKEN: Mutex<Option<(String, String, Instant)>> = Mutex::new(None);

/// An app token, kept until shortly before it expires.
fn osu_token() -> Result<String, String> {
    let id = secrets::get_filled(OSU_ID).ok_or("not connected")?;
    let secret = secrets::get_filled(OSU_SECRET).ok_or("not connected")?;
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("the client ID is a number".into());
    }
    if let Some((of, token, until)) = TOKEN.lock().as_ref()
        && *of == id
        && Instant::now() < *until
    {
        return Ok(token.clone());
    }
    let answer = json_of(http::post("https://osu.ppy.sh/oauth/token").form(format!(
        "client_id={id}&client_secret={}&grant_type=client_credentials&scope=public",
        http::encode(&secret)
    )))?;
    let token = answer["access_token"].as_str().ok_or("unexpected answer")?;
    let life = answer["expires_in"].as_u64().unwrap_or(3600);
    let until = Instant::now() + Duration::from_secs(life.saturating_sub(120));
    *TOKEN.lock() = Some((id, token.into(), until));
    Ok(token.into())
}

/// osu! names: letters, digits, spaces, `-_[]`.
fn osu_user(user: &str) -> Result<&str, String> {
    let ok = !user.is_empty()
        && user.len() <= 32
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " -_[]".contains(c));
    ok.then_some(user).ok_or("invalid user name".into())
}

fn read_osu() -> Result<OsuProfile, String> {
    const API: &str = "https://osu.ppy.sh/api/v2";
    let config = config();
    let user = osu_user(&config.osu_user)?;
    let token = osu_token()?;
    // `@name` is a name even when it is all digits.
    let u = json_of(
        http::get(format!(
            "{API}/users/{}/osu",
            http::encode(&format!("@{user}"))
        ))
        .bearer(&token),
    )?;
    let id = u["id"].as_u64().ok_or("not found")?;
    let best = json_of(
        http::get(format!("{API}/users/{id}/scores/best?mode=osu&limit=5")).bearer(&token),
    )?;
    Ok(osu_profile(&u, &best))
}

fn osu_profile(u: &Value, best: &Value) -> OsuProfile {
    let s = &u["statistics"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    OsuProfile {
        user: text(&u["username"]),
        global_rank: s["global_rank"].as_u64(),
        country_rank: s["country_rank"].as_u64(),
        pp: s["pp"].as_f64().unwrap_or(0.0),
        accuracy: s["hit_accuracy"].as_f64().unwrap_or(0.0) / 100.0,
        play_count: s["play_count"].as_u64().unwrap_or(0),
        top: best
            .as_array()
            .map(|a| a.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|p| OsuScore {
                map: format!(
                    "{} - {} [{}]",
                    text(&p["beatmapset"]["artist"]),
                    text(&p["beatmapset"]["title"]),
                    text(&p["beatmap"]["version"])
                ),
                // Names, or objects with one, depending on the API's version.
                mods: p["mods"]
                    .as_array()
                    .map(|m| m.as_slice())
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|m| m.as_str().or(m["acronym"].as_str()))
                    .filter(|m| *m != "CL")
                    .collect(),
                pp: p["pp"].as_f64().unwrap_or(0.0),
                accuracy: p["accuracy"].as_f64().unwrap_or(0.0),
            })
            .collect(),
    }
}

fn read_posthog() -> Result<Analytics, String> {
    let c = config();
    if c.posthog_project.is_empty() || !c.posthog_project.chars().all(|c| c.is_ascii_digit()) {
        return Err("the project ID is a number".into());
    }
    let key = secrets::get_filled(POSTHOG_KEY).ok_or("not connected")?;
    let host = if c.posthog_eu { "eu" } else { "us" };
    let api = format!(
        "https://{host}.posthog.com/api/projects/{}",
        c.posthog_project
    );
    let query = |sql: &str| {
        let body = json!({ "query": { "kind": "HogQLQuery", "query": sql } }).to_string();
        json_of(http::post(format!("{api}/query/")).bearer(&key).json(body))
    };
    let totals = query(
        "SELECT count(DISTINCT if(event = '$pageview', person_id, NULL)), \
         countIf(event = '$pageview'), count() \
         FROM events WHERE timestamp >= now() - INTERVAL 7 DAY",
    )?;
    let days = query(
        "SELECT dateDiff('day', timestamp, now()) AS back, count(DISTINCT person_id) \
         FROM events WHERE event = '$pageview' \
         AND timestamp >= toStartOfDay(now()) - INTERVAL 6 DAY \
         GROUP BY back HAVING back < 7 ORDER BY back",
    )?;
    // Its name; not every key may read it.
    let name = json_of(http::get(format!("{api}/")).bearer(&key))
        .ok()
        .and_then(|p| p["name"].as_str().map(str::to_string));
    analytics(name.unwrap_or(c.posthog_project), &totals, &days)
}

fn analytics(project: String, totals: &Value, days: &Value) -> Result<Analytics, String> {
    let row = totals["results"][0]
        .as_array()
        .filter(|r| r.len() >= 3)
        .ok_or("unexpected answer")?;
    let n = |v: &Value| v.as_u64().unwrap_or(0);
    let mut last_7d = [0; 7];
    for d in days["results"].as_array().ok_or("unexpected answer")? {
        if let Some(day) = 6usize
            .checked_sub(n(&d[0]) as usize)
            .and_then(|i| last_7d.get_mut(i))
        {
            *day = n(&d[1]);
        }
    }
    Ok(Analytics {
        project,
        visitors: n(&row[0]),
        pageviews: n(&row[1]),
        events: n(&row[2]),
        last_7d,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osu_names_are_checked() {
        assert!(osu_user("WhiteCat").is_ok());
        assert!(osu_user("[ A_b-c ]").is_ok());
        assert!(osu_user("").is_err());
        assert!(osu_user("a/../b").is_err());
    }

    #[test]
    fn a_profile_is_read() {
        let u = json!({ "username": "cat", "statistics": {
            "global_rank": 12, "country_rank": null, "pp": 5412.3, "hit_accuracy": 98.71, "play_count": 9 } });
        let best = json!([{ "pp": 300.4, "accuracy": 0.98, "mods": ["HD", { "acronym": "DT" }, "CL"],
            "beatmap": { "version": "Extra" }, "beatmapset": { "artist": "A", "title": "T" } }]);
        let p = osu_profile(&u, &best);
        assert_eq!((p.global_rank, p.country_rank), (Some(12), None));
        assert!((p.accuracy - 0.9871).abs() < 1e-9);
        assert_eq!(
            (p.top[0].map.as_str(), p.top[0].mods.as_str()),
            ("A - T [Extra]", "HDDT")
        );
    }

    #[test]
    fn days_are_placed_from_today_backwards() {
        let totals = json!({ "results": [[10, 30, 99]] });
        let days = json!({ "results": [[0, 4], [6, 1], [9, 7]] });
        let a = analytics("p".into(), &totals, &days).unwrap();
        assert_eq!(a.last_7d, [1, 0, 0, 0, 0, 0, 4]);
        assert_eq!((a.visitors, a.pageviews, a.events), (10, 30, 99));
        assert!(analytics("p".into(), &json!({}), &days).is_err());
    }
}
