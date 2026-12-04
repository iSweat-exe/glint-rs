// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! An osu! player in a game mode, for the widgets: the profile, the best and
//! the recent plays, in one reading for all of them.

use std::sync::Arc;
use std::time::Duration;

use glint_core::polls::{Polls, Reading};
use glint_platform::http;
use glint_platform::time::days_from_civil;
use serde_json::Value;

use crate::accounts::{osu_token, osu_user};
use crate::pictures;
use crate::social::json_of;

pub const MODES: [&str; 4] = ["osu", "taiko", "fruits", "mania"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub name: String,
    pub country: String,
    pub avatar: Option<Arc<Vec<u8>>>,
    pub global_rank: Option<u64>,
    pub country_rank: Option<u64>,
    pub pp: f64,
    /// 0..1.
    pub accuracy: f64,
    pub level: u64,
    /// 0..1.
    pub level_progress: f32,
    /// The global rank of the last days, the oldest first.
    pub ranks: Vec<u64>,
    pub best: Vec<Play>,
    pub recent: Vec<Play>,
    pub supporter: bool,
    pub play_count: u64,
    /// Seconds.
    pub play_time: u64,
    pub max_combo: u64,
    pub ranked_score: u64,
    /// SS silver (hidden), SS, S silver, S, A.
    pub grades: [u64; 5],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Play {
    /// "XH", "S"...; "F" when it was failed.
    pub grade: String,
    pub pp: Option<f64>,
    /// 0..1.
    pub accuracy: f64,
    pub combo: u64,
    pub mods: String,
    /// Ms since 1970.
    pub at: Option<i64>,
    pub title: String,
    pub artist: String,
    pub version: String,
    pub stars: f64,
}

static OSU: Polls<Player> = Polls::new("osu-player", Duration::from_secs(600), read);

/// A player, in a mode.
pub fn player(user: &str, mode: &str) -> Reading<Player> {
    OSU.get(&format!("{mode}/{user}"))
}

pub(crate) fn keys_changed() {
    OSU.refresh();
}

fn read(key: &str) -> Result<Player, String> {
    const API: &str = "https://osu.ppy.sh/api/v2";
    let (mode, user) = key.split_once('/').ok_or("invalid")?;
    let mode = MODES.into_iter().find(|m| *m == mode).unwrap_or("osu");
    let user = osu_user(user.trim())?;
    let token = osu_token()?;
    let get = |path: String| json_of(http::get(format!("{API}/{path}")).bearer(&token));
    // `@name` is a name even when it is all digits.
    let u = get(format!(
        "users/{}/{mode}",
        http::encode(&format!("@{user}"))
    ))?;
    let id = u["id"].as_u64().ok_or("not found")?;
    let best = get(format!("users/{id}/scores/best?mode={mode}&limit=5"))?;
    let recent = get(format!(
        "users/{id}/scores/recent?mode={mode}&limit=5&include_fails=1"
    ))?;
    let mut p = player_of(&u, &best, &recent);
    p.avatar = u["avatar_url"]
        .as_str()
        .filter(|a| a.starts_with("https://"))
        .and_then(pictures::get);
    Ok(p)
}

fn player_of(u: &Value, best: &Value, recent: &Value) -> Player {
    let s = &u["statistics"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let plays = |v: &Value| v.as_array().into_iter().flatten().map(play).collect();
    Player {
        name: text(&u["username"]),
        country: text(&u["country_code"]),
        avatar: None,
        global_rank: s["global_rank"].as_u64(),
        country_rank: s["country_rank"].as_u64(),
        pp: s["pp"].as_f64().unwrap_or(0.0),
        accuracy: s["hit_accuracy"].as_f64().unwrap_or(0.0) / 100.0,
        level: s["level"]["current"].as_u64().unwrap_or(0),
        level_progress: s["level"]["progress"].as_f64().unwrap_or(0.0) as f32 / 100.0,
        ranks: u["rank_history"]["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .filter(|r| *r > 0)
            .collect(),
        best: plays(best),
        recent: plays(recent),
        supporter: u["is_supporter"].as_bool().unwrap_or(false),
        play_count: s["play_count"].as_u64().unwrap_or(0),
        play_time: s["play_time"].as_u64().unwrap_or(0),
        max_combo: s["maximum_combo"].as_u64().unwrap_or(0),
        ranked_score: s["ranked_score"].as_u64().unwrap_or(0),
        grades: {
            let g = &s["grade_counts"];
            ["ssh", "ss", "sh", "s", "a"].map(|k| g[k].as_u64().unwrap_or(0))
        },
    }
}

fn play(p: &Value) -> Play {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let at = p["created_at"].as_str().or(p["ended_at"].as_str());
    Play {
        grade: if p["passed"].as_bool() == Some(false) {
            "F".into()
        } else {
            text(&p["rank"])
        },
        pp: p["pp"].as_f64(),
        accuracy: p["accuracy"].as_f64().unwrap_or(0.0),
        combo: p["max_combo"].as_u64().unwrap_or(0),
        mods: p["mods"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str().or(m["acronym"].as_str()))
            .filter(|m| *m != "CL" && *m != "NM")
            .collect(),
        at: at.and_then(unix_of_iso),
        title: text(&p["beatmapset"]["title"]),
        artist: text(&p["beatmapset"]["artist"]),
        version: text(&p["beatmap"]["version"]),
        stars: p["beatmap"]["difficulty_rating"].as_f64().unwrap_or(0.0),
    }
}

/// "2026-10-02T19:12:00Z" (or with an offset), in ms since 1970.
fn unix_of_iso(s: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let day = days_from_civil(n(0..4)?, n(5..7)?, n(8..10)?);
    let seconds = n(11..13)? * 3600 + n(14..16)? * 60 + n(17..19)?;
    // "+02:00" is two hours ahead.
    let tail = s.get(19..)?;
    let offset = match tail.find(['+', '-']) {
        Some(i) => {
            let (h, m) = tail.get(i + 1..)?.split_once(':')?;
            let seconds = h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60;
            if tail.as_bytes()[i] == b'+' {
                seconds
            } else {
                -seconds
            }
        }
        None => 0,
    };
    Some((day * 86_400 + seconds - offset) * 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dates_are_read_with_their_offset() {
        assert_eq!(unix_of_iso("1970-01-02T00:00:01Z"), Some(86_401_000));
        assert_eq!(unix_of_iso("1970-01-02T02:00:00+02:00"), Some(86_400_000));
        assert_eq!(unix_of_iso("no"), None);
    }

    #[test]
    fn a_player_is_read() {
        let u = json!({ "username": "cat", "country_code": "FR",
            "statistics": { "global_rank": 12, "pp": 5412.3, "hit_accuracy": 98.71,
                "level": { "current": 101, "progress": 64 } },
            "rank_history": { "data": [20, 0, 12] } });
        let recent = json!([{ "rank": "A", "passed": false, "accuracy": 0.94, "max_combo": 403,
            "mods": ["HD", { "acronym": "CL" }], "ended_at": "2026-10-02T19:12:00Z",
            "beatmap": { "version": "Extra", "difficulty_rating": 6.3 },
            "beatmapset": { "title": "T" } }]);
        let p = player_of(&u, &json!([]), &recent);
        assert_eq!((p.level, p.ranks.as_slice()), (101, &[20, 12][..]));
        let play = &p.recent[0];
        assert_eq!((play.grade.as_str(), play.mods.as_str()), ("F", "HD"));
        assert!(play.at.is_some() && play.pp.is_none());
    }
}
