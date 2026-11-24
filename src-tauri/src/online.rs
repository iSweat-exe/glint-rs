//! Online accounts for the analytics and social widgets.
//!
//! The page asks for a *service* by name with a few plain parameters (a user
//! name, a site); Rust builds the request itself, adds the key from the
//! Windows Credential Manager, and returns the service's JSON. The page can
//! never choose the address or read a key. Only the services below exist.

use serde_json::{Value, json};
use windows::Foundation::Uri;
use windows::Storage::Streams::UnicodeEncoding;
use windows::Web::Http::{HttpMethod, HttpRequestMessage, HttpStringContent};
use windows::core::HSTRING;

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::secrets;

mod posthog;
mod steam;

const UA: &str = "Glint/0.1 (+https://github.com)";

fn request(
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: Option<String>,
) -> Result<Value, String> {
    send(method, url, headers, body.map(|b| (b, "application/json")))
}

/// `body` is the text and its media type (JSON, or a form for OAuth token exchanges).
fn send(
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: Option<(String, &str)>,
) -> Result<Value, String> {
    let uri = Uri::CreateUri(&HSTRING::from(url)).map_err(|e| e.to_string())?;
    let m = if method == "POST" {
        HttpMethod::Post()
    } else {
        HttpMethod::Get()
    }
    .map_err(|e| e.to_string())?;
    let msg = HttpRequestMessage::Create(&m, &uri).map_err(|e| e.to_string())?;
    let h = msg.Headers().map_err(|e| e.to_string())?;
    let _ = h.TryAppendWithoutValidation(&HSTRING::from("User-Agent"), &HSTRING::from(UA));
    let _ =
        h.TryAppendWithoutValidation(&HSTRING::from("Accept"), &HSTRING::from("application/json"));
    for (k, v) in headers {
        let _ = h.TryAppendWithoutValidation(&HSTRING::from(*k), &HSTRING::from(v.as_str()));
    }
    if let Some((b, media)) = body {
        let c = HttpStringContent::CreateFromStringWithEncodingAndMediaType(
            &HSTRING::from(b),
            UnicodeEncoding::Utf8,
            &HSTRING::from(media),
        )
        .map_err(|e| e.to_string())?;
        msg.SetContent(&c).map_err(|e| e.to_string())?;
    }
    let client = crate::web::http()?;
    let res = client
        .SendRequestAsync(&msg)
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| format!("request failed: {e}"))?;
    let status = res.StatusCode().map_err(|e| e.to_string())?.0;
    let text = res
        .Content()
        .and_then(|c| c.ReadAsStringAsync())
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?
        .to_string();
    match status {
        200..=299 => serde_json::from_str(&text).map_err(|_| "unexpected answer".into()),
        401 | 403 => Err("the key was refused".into()),
        404 => Err("not found".into()),
        429 => Err("rate limited, try later".into()),
        s => Err(format!("error {s}")),
    }
}

fn key(name: &str) -> Result<String, String> {
    secrets::get(name)
        .filter(|k| !k.trim().is_empty())
        .map(|k| k.trim().to_string())
        .ok_or_else(|| "unconfigured".into())
}

fn param<'a>(p: &'a Value, name: &str) -> Result<&'a str, String> {
    let v = p
        .get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let ok = !v.is_empty()
        && v.len() <= 100
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.@".contains(c));
    if ok {
        Ok(v)
    } else {
        Err(format!("missing or invalid {name}"))
    }
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn fetch(service: &str, p: &Value) -> Result<Value, String> {
    match service {
        // Public: no key.
        "leetcode" => {
            let user = param(p, "user")?;
            let q = "query($u:String!){matchedUser(username:$u){submitStatsGlobal{acSubmissionNum{difficulty count}} userCalendar{streak submissionCalendar}}}";
            let body = json!({ "query": q, "variables": { "u": user } }).to_string();
            request(
                "POST",
                "https://leetcode.com/graphql",
                &[("Referer", "https://leetcode.com".into())],
                Some(body),
            )
        }
        // Stars are public; unread notifications and open PRs need a token.
        "github" => {
            let user = param(p, "user")?.trim_start_matches('@').to_string();
            let token = secrets::get("github.token").filter(|t| !t.trim().is_empty());
            let auth: Vec<(&str, String)> = token
                .iter()
                .map(|t| ("Authorization", format!("Bearer {}", t.trim())))
                .collect();
            let repos = request(
                "GET",
                &format!(
                    "https://api.github.com/users/{}/repos?per_page=100&type=owner",
                    enc(&user)
                ),
                &auth,
                None,
            )?;
            let stars: u64 = repos
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|r| r["stargazers_count"].as_u64())
                        .sum()
                })
                .unwrap_or(0);
            let (unread, prs) = if token.is_some() {
                let n = request(
                    "GET",
                    "https://api.github.com/notifications?per_page=50",
                    &auth,
                    None,
                )?;
                let prs = request(
                    "GET",
                    &format!(
                        "https://api.github.com/search/issues?q=is:pr+is:open+author:{}&per_page=1",
                        enc(&user)
                    ),
                    &auth,
                    None,
                )?;
                (
                    n.as_array().map(|a| a.len() as i64),
                    prs["total_count"].as_i64(),
                )
            } else {
                (None, None)
            };
            Ok(json!({ "stars": stars, "unread": unread, "prs": prs }))
        }
        "youtube" => {
            let handle = param(p, "channel")?.trim_start_matches('@').to_string();
            let k = key("youtube.key")?;
            request(
                "GET",
                &format!(
                    "https://www.googleapis.com/youtube/v3/channels?part=statistics,snippet&forHandle=%40{}&key={}",
                    enc(&handle),
                    enc(&k)
                ),
                &[],
                None,
            )
        }
        "x" => {
            let user = param(p, "user")?.trim_start_matches('@').to_string();
            let k = key("x.token")?;
            request(
                "GET",
                &format!(
                    "https://api.x.com/2/users/by/username/{}?user.fields=public_metrics",
                    enc(&user)
                ),
                &[("Authorization", format!("Bearer {k}"))],
                None,
            )
        }
        "tiktok" => {
            let k = key("tiktok.token")?;
            request(
                "GET",
                "https://open.tiktokapis.com/v2/user/info/?fields=follower_count,username,display_name",
                &[("Authorization", format!("Bearer {k}"))],
                None,
            )
        }
        "instagram" => {
            let k = key("instagram.token")?;
            request(
                "GET",
                &format!(
                    "https://graph.instagram.com/me?fields=username,followers_count&access_token={}",
                    enc(&k)
                ),
                &[],
                None,
            )
        }
        "plausible" => {
            let site = param(p, "site")?;
            let k = key("plausible.key")?;
            let auth = [("Authorization", format!("Bearer {k}"))];
            let agg = request(
                "GET",
                &format!(
                    "https://plausible.io/api/v1/stats/aggregate?site_id={}&period=7d&metrics=visitors&compare=previous_period",
                    enc(site)
                ),
                &auth,
                None,
            )?;
            let ts = request(
                "GET",
                &format!(
                    "https://plausible.io/api/v1/stats/timeseries?site_id={}&period=7d&metrics=visitors",
                    enc(site)
                ),
                &auth,
                None,
            )?;
            Ok(json!({ "aggregate": agg, "timeseries": ts }))
        }
        // PostHog: an event or a saved insight (online/posthog.rs).
        "posthog" => posthog::fetch(p),
        "dub" => {
            let k = key("dub.key")?;
            request(
                "GET",
                "https://api.dub.co/analytics?event=clicks&groupBy=timeseries&interval=30d",
                &[("Authorization", format!("Bearer {k}"))],
                None,
            )
        }
        // osu! API v2: an app token from the client credentials, then the
        // profile, best and recent plays in one answer for all osu! widgets.
        "osu" => osu(p),
        // Steam Web API: profile, recent games and online friends (online/steam.rs).
        "steam" => steam::fetch(p),
        _ => Err(format!("unknown service '{service}'")),
    }
}

/// The client-credentials token, kept until shortly before it expires.
/// Keyed by the client id so a changed client in settings gets a new token.
fn osu_token() -> Result<String, String> {
    static CACHE: OnceLock<Mutex<Option<(String, String, Instant)>>> = OnceLock::new();
    let id = key("osu.client_id")?;
    let secret = key("osu.client_secret")?;
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("the client ID is a number, see osu! settings > OAuth".into());
    }
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some((cid, token, until)) = cache.lock().as_ref()
        && *cid == id
        && Instant::now() < *until
    {
        return Ok(token.clone());
    }
    let form = format!(
        "client_id={}&client_secret={}&grant_type=client_credentials&scope=public",
        enc(&id),
        enc(&secret)
    );
    let answer = send(
        "POST",
        "https://osu.ppy.sh/oauth/token",
        &[],
        Some((form, "application/x-www-form-urlencoded")),
    )?;
    let token = answer["access_token"]
        .as_str()
        .ok_or("no token in osu! answer")?
        .to_string();
    let life = answer["expires_in"]
        .as_u64()
        .unwrap_or(3600)
        .saturating_sub(120);
    *cache.lock() = Some((
        id,
        token.clone(),
        Instant::now() + Duration::from_secs(life),
    ));
    Ok(token)
}

/// osu! names: letters, digits, spaces, `-`, `_`, `[`, `]` (up to 15), or a numeric id.
fn osu_user(p: &Value) -> Result<String, String> {
    let v = p
        .get("user")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let ok = !v.is_empty()
        && v.len() <= 32
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || " -_[]".contains(c));
    if ok {
        Ok(v.to_string())
    } else {
        Err("missing or invalid user".into())
    }
}

fn osu(p: &Value) -> Result<Value, String> {
    let user = osu_user(p)?;
    let mode = match p.get("mode").and_then(Value::as_str).unwrap_or("osu") {
        m @ ("osu" | "taiko" | "fruits" | "mania") => m,
        _ => return Err("invalid mode".into()),
    };
    let auth = [("Authorization", format!("Bearer {}", osu_token()?))];
    const API: &str = "https://osu.ppy.sh/api/v2";
    // `@name` looks a user up by name even when the name is all digits.
    let u = request(
        "GET",
        &format!("{API}/users/{}/{mode}", enc(&format!("@{user}"))),
        &auth,
        None,
    )?;
    let id = u["id"].as_u64().ok_or("user not found")?;
    let scores = |kind: &str, extra: &str| {
        request(
            "GET",
            &format!("{API}/users/{id}/scores/{kind}?mode={mode}&limit=5{extra}"),
            &auth,
            None,
        )
    };
    let best = scores("best", "")?;
    let recent = scores("recent", "&include_fails=1")?;
    let pick = |s: &Value| {
        json!({
            "rank": s["rank"], "pp": s["pp"], "accuracy": s["accuracy"], "max_combo": s["max_combo"],
            "mods": s["mods"], "passed": s["passed"], "created_at": if s["created_at"].is_null() { &s["ended_at"] } else { &s["created_at"] },
            "version": s["beatmap"]["version"], "stars": s["beatmap"]["difficulty_rating"],
            "title": s["beatmapset"]["title"], "artist": s["beatmapset"]["artist"], "cover": s["beatmapset"]["covers"]["list"],
        })
    };
    let list = |v: &Value| {
        Value::Array(
            v.as_array()
                .map(|a| a.iter().map(pick).collect())
                .unwrap_or_default(),
        )
    };
    let st = &u["statistics"];
    Ok(json!({
        "user": {
            "id": id, "username": u["username"], "avatar_url": u["avatar_url"], "country_code": u["country_code"],
            "supporter": u["is_supporter"],
        },
        "mode": mode,
        "stats": {
            "global_rank": st["global_rank"], "country_rank": st["country_rank"], "pp": st["pp"],
            "accuracy": st["hit_accuracy"], "play_count": st["play_count"], "play_time": st["play_time"],
            "level": st["level"]["current"], "level_progress": st["level"]["progress"],
            "grades": st["grade_counts"], "max_combo": st["maximum_combo"], "ranked_score": st["ranked_score"],
        },
        "rank_history": u["rank_history"]["data"],
        "best": list(&best),
        "recent": list(&recent),
    }))
}

#[tauri::command]
pub async fn online_fetch(service: String, params: Value) -> Result<Value, String> {
    let name = service.clone();
    let r = tauri::async_runtime::spawn_blocking(move || fetch(&service, &params))
        .await
        .map_err(|e| e.to_string())?;
    if let Err(e) = &r
        && e != "unconfigured"
    {
        log::warn!("online {name}: {}", crate::diagnostics::redact(e));
    }
    r
}
