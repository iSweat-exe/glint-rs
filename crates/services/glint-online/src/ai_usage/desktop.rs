// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The last usage Claude Desktop was given, from its HTTP cache: read only,
//! with no sign-in and no request. Both formats are Chromium's own, not public
//! ones: whatever does not look right is left.
//!
//! Current Desktop keeps the cache in SQLite (`sqldb0`…) and holds those files
//! **locked while it runs**: they can only be read once Desktop has quit (from
//! the tray: closing its window leaves it running). So the limits are those of
//! the last time it showed them, and they are picked up when it quits.
//! Older versions use one file per entry (Chromium's "Simple Cache"), readable
//! at any time: kept for them.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use glint_platform::sqlite::{Database, Value as Column};
use parking_lot::Mutex;
use serde_json::Value;

/// How an entry starts.
const MAGIC: u64 = 0xfcfb_6d1b_a772_5c30;
/// The header before the key.
const HEADER: usize = 24;
/// Longer is not a usage entry.
const MAX_KEY: usize = 8 * 1024;
const MAX_FILE: u64 = 512 * 1024;
const MAX_BODY: u64 = 256 * 1024;
/// The newest entries looked at.
const MAX_SCANNED: usize = 4000;
/// Between two looks at the whole cache.
const RESCAN_MS: i64 = 5 * 60_000;

/// The organization a cache key asks the usage of.
fn organization(key: &str) -> Option<&str> {
    let (_, rest) = key.split_once("claude.ai/api/organizations/")?;
    let (org, after) = rest.split_once("/usage")?;
    let usage = after.is_empty() || after.starts_with('?');
    (usage && !org.is_empty() && !org.contains('/')).then_some(org)
}

/// An entry's key, and what follows it (the body, then Chromium's own notes).
fn split(entry: &[u8]) -> Option<(&str, &[u8])> {
    if entry.get(..8)? != MAGIC.to_le_bytes() {
        return None;
    }
    let len = u32::from_le_bytes(entry.get(12..16)?.try_into().ok()?) as usize;
    if len > MAX_KEY {
        return None;
    }
    let key = std::str::from_utf8(entry.get(HEADER..HEADER + len)?).ok()?;
    Some((key, &entry[HEADER + len..]))
}

fn unpacked(source: impl Read) -> Option<Value> {
    let mut text = Vec::new();
    source.take(MAX_BODY).read_to_end(&mut text).ok()?;
    serde_json::from_slice(&text).ok()
}

/// The JSON of a body as the server sent it. `brotli`: what the response's
/// headers say, needed for Brotli, which nothing in the bytes tells.
fn json(body: &[u8], brotli: bool) -> Option<Value> {
    if body.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        let mut source = body;
        unpacked(ruzstd::decoding::StreamingDecoder::new(&mut source).ok()?)
    } else if body.starts_with(&[0x1f, 0x8b]) {
        unpacked(flate2::read::GzDecoder::new(body))
    } else if body.first() == Some(&b'{') {
        // What follows the object is Chromium's.
        serde_json::Deserializer::from_slice(body)
            .into_iter()
            .next()?
            .ok()
    } else if brotli {
        unpacked(brotli_decompressor::Decompressor::new(body, 4096))
    } else {
        None
    }
}

/// The response's stored headers say Brotli.
fn says_brotli(head: &[u8]) -> bool {
    head.to_ascii_lowercase()
        .windows(20)
        .any(|w| w == b"content-encoding: br" || w == b"content-encoding:br\0")
}

/// An organization, its usage, and when it was given (ms).
type Found = (String, Value, i64);

/// Chromium counts microseconds from 1601.
fn unix_ms(chromium: i64) -> i64 {
    chromium / 1000 - 11_644_473_600_000
}

/// The usage answers of one of the SQLite cache's files. `resources` holds the
/// entries (their key and headers), `blobs` their bodies, in pieces.
fn read_database(path: &Path) -> Result<Vec<Found>, String> {
    let db = Database::open_immutable(path)?;
    let entries = db.query(
        c"SELECT res_id, cache_key, last_used, head, body_end FROM resources
          WHERE doomed = 0 AND cache_key LIKE '%claude.ai/api/organizations/%/usage%'",
    )?;
    let mut found = Vec::new();
    for entry in entries {
        let [
            Column::Int(id),
            Column::Bytes(key),
            Column::Int(used),
            head,
            Column::Int(length),
        ] = &entry[..]
        else {
            continue;
        };
        let Some(org) = std::str::from_utf8(key).ok().and_then(organization) else {
            continue;
        };
        if *length <= 0 || *length as u64 > MAX_BODY {
            continue;
        }
        let pieces = std::ffi::CString::new(format!(
            "SELECT blob FROM blobs WHERE res_id = {id} ORDER BY start"
        ))
        .map_err(|_| "a zero byte")?;
        let mut body: Vec<u8> = db
            .query(&pieces)?
            .into_iter()
            .filter_map(|row| match row.into_iter().next() {
                Some(Column::Bytes(b)) => Some(b),
                _ => None,
            })
            .flatten()
            .collect();
        body.truncate(*length as usize);
        let brotli = matches!(head, Column::Bytes(h) if says_brotli(h));
        if let Some(usage) = json(&body, brotli) {
            found.push((org.to_string(), usage, unix_ms(*used)));
        }
    }
    Ok(found)
}

/// What each SQLite file gave, at the size and date it then had.
type Stamped = ((u64, SystemTime), Vec<Found>);
static DATABASES: Mutex<Option<HashMap<PathBuf, Stamped>>> = Mutex::new(None);

/// The usage answers of the SQLite caches. A file Desktop holds cannot be
/// opened: what it gave the last time is kept.
fn databases() -> Vec<Found> {
    let mut known = DATABASES.lock();
    let known = known.get_or_insert_default();
    let files = folders()
        .into_iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.strip_prefix("sqldb")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(|e| e.path());
    for path in files {
        // Fails while Desktop runs: it holds the file for itself.
        if std::fs::File::open(&path).is_err() {
            continue;
        }
        let Some(stamp) = std::fs::metadata(&path)
            .ok()
            .and_then(|m| Some((m.len(), m.modified().ok()?)))
        else {
            continue;
        };
        if known.get(&path).is_some_and(|k| k.0 == stamp) {
            continue;
        }
        match read_database(&path) {
            Ok(found) => {
                known.insert(path, (stamp, found));
            }
            Err(e) => log::debug!("Claude Desktop's cache: {e}"),
        }
    }
    known.values().flat_map(|k| k.1.clone()).collect()
}

/// Where Claude Desktop keeps its cache: installed, from the Store, or newer.
fn folders() -> Vec<PathBuf> {
    let env = |name| std::env::var_os(name).map(PathBuf::from);
    let inside = |d: PathBuf| d.join("Cache").join("Cache_Data");
    let each = |d: PathBuf| {
        std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
    };
    let mut all: Vec<PathBuf> = env("APPDATA")
        .map(|d| inside(d.join("Claude")))
        .into_iter()
        .collect();
    if let Some(local) = env("LOCALAPPDATA") {
        all.extend(each(local.join("Claude-Data")).map(inside));
        all.extend(
            each(local.join("Packages"))
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("Claude_"))
                })
                .map(|p| inside(p.join("LocalCache").join("Roaming").join("Claude"))),
        );
    }
    all.retain(|d| d.is_dir());
    all
}

/// The entry at `path`, if it is a usage one.
fn usage_entry(path: &PathBuf) -> Option<(String, Value)> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    // The key first: most entries are something else.
    let mut file = file.take(MAX_FILE);
    file.by_ref()
        .take((HEADER + MAX_KEY) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    organization(split(&bytes)?.0)?;
    file.read_to_end(&mut bytes).ok()?;
    let (key, rest) = split(&bytes)?;
    Some((organization(key)?.to_string(), json(rest, false)?))
}

fn written(path: &PathBuf) -> Option<i64> {
    let at = std::fs::metadata(path).ok()?.modified().ok()?;
    let since = at.duration_since(SystemTime::UNIX_EPOCH).ok()?;
    Some(since.as_millis() as i64)
}

/// The usage entries known, and when the cache was last looked through.
static SEEN: Mutex<(i64, Vec<PathBuf>)> = Mutex::new((0, Vec::new()));

fn scan() -> Vec<PathBuf> {
    let mut files: Vec<(SystemTime, PathBuf)> = folders()
        .into_iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        // `_0` holds the answer's body.
        .filter(|e| e.file_name().to_string_lossy().ends_with("_0"))
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            (meta.len() <= MAX_FILE).then_some((meta.modified().ok()?, e.path()))
        })
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    files
        .into_iter()
        .take(MAX_SCANNED)
        .map(|(_, path)| path)
        .filter(|p| usage_entry(p).is_some())
        .collect()
}

/// The newest answer and when it was written (ms). `organization`: the one
/// Claude Code is signed in to; without it, only if there is a single one.
pub(super) fn last_usage(organization: Option<&str>, now: i64) -> Option<(Value, i64)> {
    let paths = {
        let mut seen = SEEN.lock();
        if now - seen.0 >= RESCAN_MS {
            *seen = (now, scan());
        }
        seen.1.clone()
    };
    let mut found: Vec<Found> = paths
        .iter()
        .filter_map(|p| {
            let (org, v) = usage_entry(p)?;
            Some((org, v, written(p)?))
        })
        .collect();
    found.extend(databases());
    newest(found, organization)
}

fn newest(found: Vec<Found>, wanted: Option<&str>) -> Option<(Value, i64)> {
    // Never another account's: showing nothing is better.
    let only = found.first().map(|f| f.0.clone())?;
    if wanted.is_none() && found.iter().any(|f| f.0 != only) {
        return None;
    }
    found
        .into_iter()
        .filter(|f| wanted.is_none_or(|w| f.0 == w))
        .max_by_key(|f| f.2)
        .map(|(_, v, at)| (v, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(key: &str, body: &[u8]) -> Vec<u8> {
        let mut e = MAGIC.to_le_bytes().to_vec();
        e.extend(5u32.to_le_bytes());
        e.extend((key.len() as u32).to_le_bytes());
        e.resize(HEADER, 0);
        e.extend(key.as_bytes());
        e.extend(body);
        e.extend(b"\x01\x02 chromium's notes");
        e
    }

    #[test]
    fn a_usage_answer_is_read_compressed_or_not() {
        let key = "1/0/_dk_https://claude.ai https://claude.ai/api/organizations/abc/usage?x=1";
        let text = br#"{"five_hour":{"utilization":60}}"#;
        let zstd = ruzstd::encoding::compress_to_vec(
            &text[..],
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        for body in [&text[..], &zstd] {
            let bytes = entry(key, body);
            let (key, rest) = split(&bytes).unwrap();
            assert_eq!(organization(key), Some("abc"));
            assert_eq!(json(rest, false).unwrap()["five_hour"]["utilization"], 60);
        }
    }

    #[test]
    fn the_sqlite_cache_is_read() {
        let path = std::env::temp_dir().join(format!("glint-sqldb{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let db = Database::create(&path).unwrap();
        for sql in [
            c"CREATE TABLE resources(res_id INTEGER, last_used INTEGER, doomed INTEGER, body_end INTEGER, cache_key TEXT, head BLOB)",
            c"CREATE TABLE blobs(res_id INTEGER, start INTEGER, blob BLOB)",
            c"INSERT INTO resources VALUES (1, 11644473601000000, 0, 7, '1/0/_dk_x https://claude.ai/api/organizations/abc/usage?pace=1', X'00')",
            // {"a":1} in two pieces, the last one first.
            c"INSERT INTO blobs VALUES (1, 4, X'3A317D')",
            c"INSERT INTO blobs VALUES (1, 0, X'7B226122')",
        ] {
            db.query(sql).unwrap();
        }
        drop(db);
        let found = read_database(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(found.unwrap(), [("abc".into(), json!({ "a": 1 }), 1_000)]);
        assert!(says_brotli(b"HTTP/1.1 200\0Content-Encoding: br\0"));
    }

    #[test]
    fn only_usage_keys_count() {
        assert!(organization("https://claude.ai/api/organizations/abc/usage").is_some());
        assert!(organization("https://claude.ai/api/organizations/abc/usage_x").is_none());
        assert!(organization("https://claude.ai/api/organizations/abc/members").is_none());
        assert!(organization("https://other.example/api/organizations/abc/usage").is_none());
        assert!(split(b"not a cache entry at all, not at all").is_none());
    }

    #[test]
    fn another_account_is_never_shown() {
        let two = || vec![("a".into(), json!(1), 10), ("b".into(), json!(2), 20)];
        assert!(newest(two(), None).is_none());
        assert_eq!(newest(two(), Some("a")), Some((json!(1), 10)));
        assert!(newest(two(), Some("c")).is_none());
        assert!(newest(Vec::new(), None).is_none());
    }
}
