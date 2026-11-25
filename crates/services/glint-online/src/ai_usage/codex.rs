// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Codex: its session logs under `~/.codex/sessions` hold the plan's limits.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::logs::jsonl_files;
use super::{Codex, CodexLimit, DAY, home};

/// Lines containing `needle` near the end of a file, newest first. The file is
/// read from its end in growing chunks (256 KB, then x4, up to 8 MB) until one
/// matches: the logs can be very large.
fn lines_near_end(path: &Path, needle: &str) -> Vec<String> {
    const FIRST: u64 = 256 * 1024;
    const MAX: u64 = 8 * 1024 * 1024;
    let Ok(mut f) = File::open(path) else {
        return Vec::new();
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut window = FIRST;
    loop {
        let start = len.saturating_sub(window);
        let mut buf = Vec::new();
        if f.seek(SeekFrom::Start(start)).is_err()
            || (&mut f).take(len - start).read_to_end(&mut buf).is_err()
        {
            return Vec::new();
        }
        let text = String::from_utf8_lossy(&buf);
        let mut lines = text.lines();
        if start > 0 {
            lines.next(); // cut in the middle
        }
        let found: Vec<String> = lines
            .rev()
            .filter(|l| l.contains(needle))
            .map(str::to_string)
            .collect();
        if !found.is_empty() || start == 0 || window >= MAX {
            return found;
        }
        window *= 4;
    }
}

/// The limits of the last session that recorded some.
pub(super) fn read() -> Option<Codex> {
    let root = home()?.join(".codex").join("sessions");
    let since = SystemTime::now() - Duration::from_millis(60 * DAY as u64);
    let mut files = Vec::new();
    jsonl_files(&root, 4, since, &mut files);
    let mut dated: Vec<(Option<SystemTime>, PathBuf)> = files
        .into_iter()
        .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).ok(), p))
        .collect();
    dated.sort_by_key(|d| std::cmp::Reverse(d.0));
    dated
        .iter()
        .take(30)
        .flat_map(|(_, p)| lines_near_end(p, "\"rate_limits\""))
        .find_map(|l| parse(&serde_json::from_str(&l).ok()?))
}

fn parse(line: &Value) -> Option<Codex> {
    let limits = line
        .pointer("/payload/rate_limits")
        .filter(|r| r.is_object())?;
    let limit = |k: &str| {
        let l = limits.get(k)?;
        Some(CodexLimit {
            used: (l.get("used_percent")?.as_f64()? / 100.0) as f32,
            window_minutes: l.get("window_minutes")?.as_i64()?,
            resets_at: l.get("resets_at").and_then(Value::as_i64).map(|s| s * 1000),
        })
    };
    let list: Vec<CodexLimit> = ["primary", "secondary"]
        .into_iter()
        .filter_map(limit)
        .collect();
    (!list.is_empty()).then(|| Codex {
        plan: limits
            .get("plan_type")
            .and_then(Value::as_str)
            .map(str::to_string),
        limits: list,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn limits_are_read() {
        let c = parse(&json!({ "payload": { "rate_limits": { "plan_type": "free",
            "primary": { "used_percent": 46.0, "window_minutes": 10080, "resets_at": 20 },
            "secondary": null } } }))
        .unwrap();
        assert_eq!(c.plan.as_deref(), Some("free"));
        assert_eq!(c.limits.len(), 1);
        assert_eq!(c.limits[0].resets_at, Some(20_000));
        assert!(parse(&json!({ "payload": { "rate_limits": {} } })).is_none());
    }
}
