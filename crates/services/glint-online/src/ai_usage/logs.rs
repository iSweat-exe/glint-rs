// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude Code's local logs: one JSON line per message under
//! `~/.claude/projects`, with the model and the tokens. They are append-only:
//! read from where the last read stopped.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::hash::Hasher;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use glint_platform::time::unix_ms;
use parking_lot::{MappedMutexGuard, Mutex, MutexGuard};
use serde::Deserialize;

use super::{DAY, HOUR, home, parse_iso};

pub(super) const BLOCK: i64 = 5 * HOUR;
const HISTORY: i64 = 14 * DAY;

#[derive(Clone)]
pub(super) struct Entry {
    pub(super) ts: i64,
    /// Interned: one allocation per model name, not one per response.
    pub(super) model: Arc<str>,
    pub(super) tokens: u64,
    /// Hash of the message id and request id (a resumed session repeats lines).
    pub(super) key: u64,
}

/// The fields of a Claude Code log line we need. Everything else (message
/// content, tool results, inlined images) is skipped by serde without being
/// allocated: a line can weigh megabytes.
#[derive(Deserialize)]
struct LogLine {
    timestamp: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<LogMessage>,
}

#[derive(Deserialize)]
struct LogMessage {
    id: Option<String>,
    model: Option<String>,
    usage: Option<LogUsage>,
}

#[derive(Deserialize)]
struct LogUsage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
}

/// One logged API response: when, which model, how many tokens, its estimated cost.
struct Usage {
    ts: i64,
    key: u64,
    model: Arc<str>,
    tokens: u64,
    usd: f64,
}

fn intern(model: &str) -> Arc<str> {
    static MODELS: Mutex<Vec<Arc<str>>> = Mutex::new(Vec::new());
    let mut models = MODELS.lock();
    if let Some(m) = models.iter().find(|m| &***m == model) {
        return m.clone();
    }
    let m: Arc<str> = Arc::from(model);
    models.push(m.clone());
    m
}

fn response_key(id: &str, request: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    h.write(id.as_bytes());
    h.write_u8(b':');
    h.write(request.as_bytes());
    h.finish()
}

fn parse_usage(line: &str) -> Option<Usage> {
    if !line.contains("\"usage\"") {
        return None;
    }
    let l: LogLine = serde_json::from_str(line).ok()?;
    let msg = l.message?;
    let u = msg.usage?;
    let model = msg.model.as_deref().unwrap_or("unknown");
    if model.starts_with('<') {
        return None; // synthetic messages
    }
    let (input, output) = (u.input_tokens.unwrap_or(0), u.output_tokens.unwrap_or(0));
    let (write, read) = (
        u.cache_creation_input_tokens.unwrap_or(0),
        u.cache_read_input_tokens.unwrap_or(0),
    );
    let tokens = input + output + write + read;
    if tokens == 0 {
        return None;
    }
    let (pi, po, pw, pr) = price(model);
    let usd = (input as f64 * pi + output as f64 * po + write as f64 * pw + read as f64 * pr) / 1e6;
    Some(Usage {
        ts: parse_iso(l.timestamp.as_deref()?)?,
        key: response_key(
            msg.id.as_deref().unwrap_or(""),
            l.request_id.as_deref().unwrap_or(""),
        ),
        model: intern(model),
        tokens,
        usd,
    })
}

/// API list prices in USD per million tokens: input, output, cache write
/// (5-minute), cache read. From Anthropic's pricing table (cached 2026-11-03);
/// an estimate of what the same use would cost on the API, not a bill.
fn price(model: &str) -> (f64, f64, f64, f64) {
    let m = model.to_lowercase();
    let has = |k: &str| m.contains(k);
    if has("fable-5-2") || has("mythos-5-2") {
        (8.0, 40.0, 10.0, 0.20)
    } else if has("fable") || has("mythos") {
        (10.0, 50.0, 12.5, 1.0)
    } else if has("opus-5-5") {
        (4.0, 20.0, 5.0, 0.20)
    } else if has("opus-5")
        || has("opus-4-8")
        || has("opus-4-7")
        || has("opus-4-6")
        || has("opus-4-5")
    {
        (5.0, 25.0, 6.25, 0.50)
    } else if has("opus") {
        (15.0, 75.0, 18.75, 1.50)
    } else if has("sonnet-5-5") {
        (2.0, 10.0, 2.5, 0.10)
    } else if has("sonnet-5") {
        (2.0, 10.0, 2.5, 0.20)
    } else if has("haiku-5-5") {
        (0.10, 0.50, 0.125, 0.01)
    } else if has("haiku-4-5") {
        (1.0, 5.0, 1.25, 0.10)
    } else if has("haiku") {
        (0.80, 4.0, 1.0, 0.08)
    } else {
        (3.0, 15.0, 3.75, 0.30)
    }
}

#[derive(Default)]
struct LogFile {
    /// Bytes already read (logs are append-only).
    offset: u64,
    /// This file's responses of the last `HISTORY`, for the 5-hour blocks and
    /// weekly sums. Older ones are dropped on every poll.
    recent: Vec<Entry>,
}

/// Everything read so far: the totals are kept as they are read.
#[derive(Default)]
pub(super) struct ClaudeLogs {
    files: HashMap<PathBuf, LogFile>,
    /// Responses already in the totals: a resumed session repeats the lines
    /// of the one it continues, in another file.
    counted: HashSet<u64>,
    /// Estimated USD per hour since 1970.
    pub(super) hours: BTreeMap<i64, f64>,
    /// Estimated USD per model id.
    pub(super) models: BTreeMap<Arc<str>, f64>,
}

/// A log was written in the last `within`.
pub(super) fn written(within: std::time::Duration) -> bool {
    let (Some(home), Some(since)) = (home(), SystemTime::now().checked_sub(within)) else {
        return false;
    };
    let mut files = Vec::new();
    jsonl_files(&home.join(".claude").join("projects"), 3, since, &mut files);
    !files.is_empty()
}

/// Reads what was appended to the logs since the last poll.
pub(super) fn claude_logs() -> Option<MappedMutexGuard<'static, ClaudeLogs>> {
    static LOGS: Mutex<Option<ClaudeLogs>> = Mutex::new(None);
    let root = home()?.join(".claude").join("projects");
    if !root.is_dir() {
        return None;
    }
    let mut files = Vec::new();
    jsonl_files(&root, 3, SystemTime::UNIX_EPOCH, &mut files);
    let mut logs = MutexGuard::map(LOGS.lock(), |l| l.get_or_insert_with(ClaudeLogs::default));

    // A log that got shorter was rewritten: its lines may already be in the
    // totals, so everything is counted again from scratch.
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    if files
        .iter()
        .any(|p| logs.files.get(p).is_some_and(|f| size(p) < f.offset))
    {
        *logs = ClaudeLogs::default();
    }
    // Deleted logs: their offset goes, what they cost stays counted.
    let wanted: HashSet<&PathBuf> = files.iter().collect();
    logs.files.retain(|p, _| wanted.contains(p));

    let cutoff = unix_ms() - HISTORY;
    let ClaudeLogs {
        files: known,
        counted,
        hours,
        models,
    } = &mut *logs;
    for path in &files {
        let state = known.entry(path.clone()).or_default();
        let Ok(mut f) = File::open(path) else {
            continue;
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len == state.offset || f.seek(SeekFrom::Start(state.offset)).is_err() {
            continue;
        }
        let mut reader = BufReader::new(f);
        let mut line = String::new();
        let mut consumed = state.offset;
        while let Ok(n) = reader.read_line(&mut line) {
            if n == 0 || !line.ends_with('\n') {
                break; // EOF or a line still being written
            }
            consumed += n as u64;
            if let Some(u) = parse_usage(&line) {
                if counted.insert(u.key) {
                    *hours.entry(u.ts / HOUR).or_default() += u.usd;
                    *models.entry(u.model.clone()).or_default() += u.usd;
                }
                if u.ts >= cutoff {
                    state.recent.push(Entry {
                        ts: u.ts,
                        model: u.model,
                        tokens: u.tokens,
                        key: u.key,
                    });
                }
            }
            line.clear();
            // One huge line (an inlined image) must not keep its buffer for the rest of the file.
            if line.capacity() > 1 << 20 {
                line = String::new();
            }
        }
        state.offset = consumed;
    }
    for f in known.values_mut() {
        f.recent.retain(|e| e.ts >= cutoff);
        f.recent.shrink_to_fit();
    }
    Some(logs)
}

/// Responses of the last `HISTORY`, each once, oldest first.
pub(super) fn recent_entries(logs: &ClaudeLogs) -> Vec<Entry> {
    let mut seen = HashSet::new();
    let mut all: Vec<Entry> = logs
        .files
        .values()
        .flat_map(|f| f.recent.iter())
        .filter(|e| seen.insert(e.key))
        .cloned()
        .collect();
    all.sort_by_key(|e| e.ts);
    all
}

pub(super) fn jsonl_files(dir: &Path, depth: usize, since: SystemTime, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() && depth > 0 {
            jsonl_files(&p, depth - 1, since, out);
        } else if p.extension().is_some_and(|x| x == "jsonl")
            && meta.modified().is_ok_and(|m| m >= since)
        {
            out.push(p);
        }
    }
}

/// 5-hour blocks: (start, end, tokens).
pub(super) fn blocks(entries: &[Entry]) -> Vec<(i64, i64, u64)> {
    let mut out: Vec<(i64, i64, u64)> = Vec::new();
    for e in entries {
        match out.last_mut() {
            Some(b) if e.ts < b.1 => b.2 += e.tokens,
            _ => {
                let start = e.ts - e.ts.rem_euclid(HOUR);
                out.push((start, start + BLOCK, e.tokens));
            }
        }
    }
    out
}
