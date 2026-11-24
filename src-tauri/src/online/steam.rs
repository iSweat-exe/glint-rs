//! Steam Web API (api.steampowered.com, the official one): the player's
//! profile, the games played in the last two weeks and the friends who are
//! online, in one answer for the Steam widget.
//!
//! Steam hides parts of a profile depending on its privacy settings and says
//! so in different ways: a private profile has `communityvisibilitystate` 1,
//! hidden game details answer an empty `response`, a hidden friends list
//! answers 401. Each is reported as its own flag so the widget can say exactly
//! which setting to change instead of showing an error.

use serde_json::{Value, json};

use super::{enc, key, request};

const API: &str = "https://api.steampowered.com";

/// GetPlayerSummaries takes at most 100 ids per call.
const SUMMARY_BATCH: usize = 100;

/// Friends looked up per refresh. Enough for any real friends list, and
/// keeps one refresh under a handful of calls.
const MAX_FRIENDS: usize = 500;

/// A SteamID64: 17 digits, all of them in the 7656119… individual range.
/// A profile link (`steamcommunity.com/profiles/<id>`) is accepted too.
pub(super) fn steam_id(p: &Value) -> Result<String, String> {
    let raw = p
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let id = raw.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    if id.len() == 17 && id.starts_with("7656119") && id.chars().all(|c| c.is_ascii_digit()) {
        Ok(id.to_string())
    } else {
        Err("missing or invalid SteamID64".into())
    }
}

pub(super) fn fetch(p: &Value) -> Result<Value, String> {
    let id = steam_id(p)?;
    let k = enc(&key("steam.key")?);

    // The profile first: it checks the key (403 when refused) before the
    // friends list, whose own 401 then can only mean "hidden".
    let me = summaries(&k, std::slice::from_ref(&id))?;
    let me = me.into_iter().next().ok_or("SteamID not found")?;
    let public = me["communityvisibilitystate"].as_i64() == Some(3);

    let recent = request(
        "GET",
        &format!("{API}/IPlayerService/GetRecentlyPlayedGames/v1/?key={k}&steamid={id}&count=10"),
        &[],
        None,
    )?;
    let games = games(&recent["response"]);

    let friends = match request(
        "GET",
        &format!("{API}/ISteamUser/GetFriendList/v1/?key={k}&steamid={id}&relationship=friend"),
        &[],
        None,
    ) {
        Ok(list) => {
            let ids: Vec<String> = list["friendslist"]["friends"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|f| f["steamid"].as_str())
                        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
                        .map(String::from)
                        .take(MAX_FRIENDS)
                        .collect()
                })
                .unwrap_or_default();
            let mut all = Vec::with_capacity(ids.len());
            for chunk in ids.chunks(SUMMARY_BATCH) {
                all.extend(summaries(&k, chunk)?);
            }
            Some((ids.len(), online_friends(&all)))
        }
        // The key passed a moment ago, so this is the privacy setting.
        Err(e) if e == "the key was refused" => None,
        Err(e) => return Err(e),
    };

    Ok(json!({
        "user": player(&me),
        "public": public,
        "games": games,
        "friends": friends.as_ref().map(|(_, online)| online),
        "friend_count": friends.as_ref().map(|(n, _)| n),
    }))
}

fn summaries(k: &str, ids: &[String]) -> Result<Vec<Value>, String> {
    let url = format!(
        "{API}/ISteamUser/GetPlayerSummaries/v2/?key={k}&steamids={}",
        ids.join(",")
    );
    let answer = request("GET", &url, &[], None)?;
    Ok(answer["response"]["players"]
        .as_array()
        .cloned()
        .unwrap_or_default())
}

/// The fields the widget shows. `state` is Steam's personastate: 0 offline,
/// 1 online, 2 busy, 3 away, 4 snooze, 5 looking to trade, 6 looking to play.
fn player(p: &Value) -> Value {
    json!({
        "steamid": p["steamid"],
        "name": p["personaname"],
        "avatar": p["avatarmedium"],
        "state": p["personastate"].as_i64().unwrap_or(0),
        "game": p["gameextrainfo"],
        "appid": p["gameid"].as_str().and_then(|g| g.parse::<u64>().ok()),
    })
}

/// Online friends, in game first, then online, then away; by name within each.
fn online_friends(all: &[Value]) -> Vec<Value> {
    let rank = |p: &Value| match (
        p["gameextrainfo"].is_string(),
        p["personastate"].as_i64().unwrap_or(0),
    ) {
        (true, _) => 0,
        (_, 1 | 5 | 6) => 1,
        (_, 2) => 2,
        _ => 3,
    };
    let mut on: Vec<&Value> = all
        .iter()
        .filter(|p| p["personastate"].as_i64().unwrap_or(0) > 0)
        .collect();
    on.sort_by_cached_key(|p| {
        (
            rank(p),
            p["personaname"].as_str().unwrap_or("").to_lowercase(),
        )
    });
    on.into_iter().map(player).collect()
}

/// Recent games, or null when the profile hides its game details: Steam then
/// answers an empty `response`, without the `total_count` it always sends
/// otherwise (0 when nothing was played in two weeks).
fn games(response: &Value) -> Value {
    if response.get("total_count").is_none() {
        return Value::Null;
    }
    let list = response["games"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    Value::Array(
        list.iter()
            .filter_map(|g| {
                let appid = g["appid"].as_u64()?;
                // The icon is a hash in the answer; this is where Steam serves it.
                let icon = g["img_icon_url"]
                    .as_str()
                    .filter(|h| !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit()))
                    .map(|h| format!("https://media.steampowered.com/steamcommunity/public/images/apps/{appid}/{h}.jpg"));
                Some(json!({
                    "appid": appid,
                    "name": g["name"].as_str().unwrap_or("Unknown game"),
                    "icon": icon,
                    "minutes_2weeks": g["playtime_2weeks"].as_u64().unwrap_or(0),
                    "minutes_total": g["playtime_forever"].as_u64().unwrap_or(0),
                }))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ids_and_profile_links() {
        let id = "76561197960287930";
        assert_eq!(steam_id(&json!({ "id": id })).unwrap(), id);
        assert_eq!(
            steam_id(&json!({ "id": format!(" https://steamcommunity.com/profiles/{id}/ ") }))
                .unwrap(),
            id
        );
        for bad in [
            "",
            "gabelogannewell",
            "7656119796028793",
            "12345678901234567",
            "7656119796028793x",
            "76561197960287930&key=x",
        ] {
            assert!(steam_id(&json!({ "id": bad })).is_err(), "{bad}");
        }
        assert!(steam_id(&json!({})).is_err());
    }

    #[test]
    fn hidden_game_details_are_null_not_empty() {
        assert_eq!(games(&json!({})), Value::Null);
        assert_eq!(games(&json!({ "total_count": 0 })), json!([]));
        let g = games(&json!({ "total_count": 1, "games": [
            { "appid": 620, "name": "Portal 2", "playtime_2weeks": 90, "playtime_forever": 1200, "img_icon_url": "2e478fc6874d06ae5baf0d147f6f21203291aa02" },
            { "appid": 10, "name": "No icon", "img_icon_url": "../../evil" },
        ] }));
        assert_eq!(
            g[0]["icon"],
            "https://media.steampowered.com/steamcommunity/public/images/apps/620/2e478fc6874d06ae5baf0d147f6f21203291aa02.jpg"
        );
        assert_eq!(g[0]["minutes_2weeks"], 90);
        assert_eq!(g[1]["icon"], Value::Null);
    }

    #[test]
    fn friends_in_game_first_then_online_then_away() {
        let all = [
            json!({ "steamid": "1", "personaname": "zed", "personastate": 1 }),
            json!({ "steamid": "2", "personaname": "Off", "personastate": 0 }),
            json!({ "steamid": "3", "personaname": "away", "personastate": 3 }),
            json!({ "steamid": "4", "personaname": "Bob", "personastate": 1, "gameextrainfo": "Portal 2", "gameid": "620" }),
            json!({ "steamid": "5", "personaname": "amy", "personastate": 6 }),
        ];
        let names: Vec<_> = online_friends(&all)
            .iter()
            .map(|p| p["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(names, ["Bob", "amy", "zed", "away"]);
        assert_eq!(online_friends(&all)[0]["appid"], 620);
    }
}
