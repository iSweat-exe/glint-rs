// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Steam's Web API: the games of the last two weeks, the friends online
//! (OLD/src-tauri/src/online/steam.rs). Steam hides parts of a profile by its
//! privacy settings: each is told apart from an error.

use std::sync::Arc;
use std::time::Duration;

use glint_core::polls::{Polls, Reading};
use glint_platform::{http, process};
use serde_json::Value;

use crate::pictures;
use crate::social::{json_of, key};

const API: &str = "https://api.steampowered.com";
/// GetPlayerSummaries takes at most 100 ids.
const BATCH: usize = 100;
const MAX_FRIENDS: usize = 500;

#[derive(Clone, Debug, PartialEq)]
pub struct Steam {
    /// The profile can be seen.
    pub public: bool,
    /// The most played first; none when they are hidden.
    pub games: Option<Vec<Game>>,
    /// Those online; none when they are hidden.
    pub friends: Option<Vec<Friend>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub id: u64,
    pub name: String,
    pub icon: Option<Arc<Vec<u8>>>,
    pub minutes_2weeks: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Friend {
    pub name: String,
    pub avatar: Option<Arc<Vec<u8>>>,
    /// Steam's: 1 online, 2 busy, 3 away, 4 snooze, 5 trade, 6 play.
    pub state: i64,
    pub game: Option<String>,
}

static STEAM: Polls<Steam> = Polls::new("steam", Duration::from_secs(300), read);

/// Of a SteamID64.
pub fn steam(id: &str) -> Reading<Steam> {
    STEAM.get(id)
}

pub(crate) fn keys_changed() {
    STEAM.refresh();
}

/// Starts a game.
pub fn play(id: u64) {
    process::open(&format!("steam://rungameid/{id}"));
}

/// The SteamID64 in what was pasted (it, or a profile's link).
pub fn id_of(raw: &str) -> Option<&str> {
    let id = raw.trim().trim_end_matches('/').rsplit('/').next()?;
    let ok = id.len() == 17 && id.starts_with("7656119") && id.bytes().all(|b| b.is_ascii_digit());
    ok.then_some(id)
}

fn read(id: &str) -> Result<Steam, String> {
    let id = id_of(id).ok_or("invalid SteamID64")?;
    let k = http::encode(&key("steam.key")?);
    let get = |path: String| json_of(http::get(format!("{API}/{path}")));
    let summaries = |ids: &str| -> Result<Vec<Value>, String> {
        let a = get(format!(
            "ISteamUser/GetPlayerSummaries/v2/?key={k}&steamids={ids}"
        ))?;
        Ok(a["response"]["players"]
            .as_array()
            .cloned()
            .unwrap_or_default())
    };
    // First: it checks the key, whose refusal then can only mean "hidden".
    let me = summaries(id)?.into_iter().next().ok_or("not found")?;
    let recent = get(format!(
        "IPlayerService/GetRecentlyPlayedGames/v1/?key={k}&steamid={id}&count=10"
    ))?;
    let list = get(format!(
        "ISteamUser/GetFriendList/v1/?key={k}&steamid={id}&relationship=friend"
    ));
    let friends = match list {
        Ok(list) => {
            let ids: Vec<String> = list["friendslist"]["friends"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f["steamid"].as_str())
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                .take(MAX_FRIENDS)
                .map(String::from)
                .collect();
            let mut all = Vec::new();
            for part in ids.chunks(BATCH) {
                all.extend(summaries(&part.join(","))?);
            }
            Some(online(&all))
        }
        Err(e) if e == "the key was refused" => None,
        Err(e) => return Err(e),
    };
    let mut steam = Steam {
        public: me["communityvisibilitystate"].as_i64() == Some(3),
        games: games(&recent["response"]),
        friends: friends.map(|f| f.iter().map(friend).collect()),
    };
    // Only what is shown has its picture.
    for g in steam.games.iter_mut().flatten().take(2) {
        let hash = recent["response"]["games"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|v| v["appid"].as_u64() == Some(g.id))
            .and_then(|v| v["img_icon_url"].as_str())
            .filter(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()));
        g.icon = hash.and_then(|h| {
            pictures::get(&format!(
                "https://media.steampowered.com/steamcommunity/public/images/apps/{}/{h}.jpg",
                g.id
            ))
        });
    }
    Ok(steam)
}

/// None when the profile hides them: Steam then leaves `total_count` out.
fn games(response: &Value) -> Option<Vec<Game>> {
    response.get("total_count")?;
    let games = response["games"].as_array().into_iter().flatten();
    Some(
        games
            .filter_map(|g| {
                Some(Game {
                    id: g["appid"].as_u64()?,
                    name: g["name"].as_str().unwrap_or("?").into(),
                    icon: None,
                    minutes_2weeks: g["playtime_2weeks"].as_u64().unwrap_or(0),
                })
            })
            .collect(),
    )
}

/// The friends online: in a game first, then online, then away; by name.
fn online(all: &[Value]) -> Vec<Value> {
    let state = |p: &Value| p["personastate"].as_i64().unwrap_or(0);
    let rank = |p: &Value| match (p["gameextrainfo"].is_string(), state(p)) {
        (true, _) => 0,
        (_, 1 | 5 | 6) => 1,
        (_, 2) => 2,
        _ => 3,
    };
    let mut on: Vec<Value> = all.iter().filter(|p| state(p) > 0).cloned().collect();
    on.sort_by_cached_key(|p| {
        let name = p["personaname"].as_str().unwrap_or("").to_lowercase();
        (rank(p), name)
    });
    on
}

fn friend(p: &Value) -> Friend {
    Friend {
        name: p["personaname"].as_str().unwrap_or("?").into(),
        avatar: p["avatar"]
            .as_str()
            .filter(|u| u.starts_with("https://"))
            .and_then(pictures::get),
        state: p["personastate"].as_i64().unwrap_or(0),
        game: p["gameextrainfo"].as_str().map(String::from),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_come_alone_or_in_a_link() {
        let id = "76561197960287930";
        assert_eq!(id_of(id), Some(id));
        assert_eq!(
            id_of("https://steamcommunity.com/profiles/76561197960287930/"),
            Some(id)
        );
        assert_eq!(id_of("gaben"), None);
    }

    #[test]
    fn hidden_games_are_not_no_games() {
        assert_eq!(games(&json!({})), None);
        assert_eq!(games(&json!({ "total_count": 0 })), Some(vec![]));
    }

    #[test]
    fn friends_in_a_game_come_first() {
        let all = [
            json!({ "personaname": "b", "personastate": 3 }),
            json!({ "personaname": "z", "personastate": 1, "gameextrainfo": "G" }),
            json!({ "personaname": "a", "personastate": 1 }),
            json!({ "personaname": "off", "personastate": 0 }),
        ];
        let names: Vec<_> = online(&all)
            .iter()
            .map(|p| p["personaname"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(names, ["z", "a", "b"]);
    }
}
