// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The last usage Claude Desktop was given, from its HTTP cache: read only,
//! with no sign-in and no request. The cache is Chromium's own format
//! ("Simple Cache"), not a public one: whatever does not look right is left.

use std::io::Read;
use std::path::PathBuf;
use std::time::SystemTime;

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

/// The JSON of a body, as sent (zstd) or plain.
fn json(body: &[u8]) -> Option<Value> {
    if body.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        let mut source = body;
        let decoder = ruzstd::decoding::StreamingDecoder::new(&mut source).ok()?;
        let mut text = Vec::new();
        decoder.take(MAX_BODY).read_to_end(&mut text).ok()?;
        serde_json::from_slice(&text).ok()
    } else if body.first() == Some(&b'{') {
        // What follows the object is Chromium's.
        serde_json::Deserializer::from_slice(body)
            .into_iter()
            .next()?
            .ok()
    } else {
        None
    }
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
    Some((organization(key)?.to_string(), json(rest)?))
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
    let found: Vec<(String, Value, i64)> = paths
        .iter()
        .filter_map(|p| {
            let (org, v) = usage_entry(p)?;
            Some((org, v, written(p)?))
        })
        .collect();
    newest(found, organization)
}

fn newest(found: Vec<(String, Value, i64)>, wanted: Option<&str>) -> Option<(Value, i64)> {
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
            assert_eq!(json(rest).unwrap()["five_hour"]["utilization"], 60);
        }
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
