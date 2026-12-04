// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The release feed (`latest.json`): which version is out and where its
//! installer is.

use serde_json::Value;

use crate::Info;

/// A release, for this platform.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Release {
    pub version: String,
    pub notes: Option<String>,
    pub date: Option<String>,
    /// The installer.
    pub url: String,
    /// Its minisign signature, as the feed gives it (base64 of the file).
    pub signature: String,
}

impl Release {
    pub fn info(&self) -> Info {
        Info {
            version: self.version.clone(),
            notes: self.notes.clone(),
            date: self.date.clone(),
        }
    }
}

/// The feed's release when it is newer than `current`.
pub(crate) fn newer(feed: &str, current: &str) -> Result<Option<Release>, String> {
    let v: Value = serde_json::from_str(feed).map_err(|_| "the update feed is unreadable")?;
    let version = v["version"]
        .as_str()
        .ok_or("the update feed has no version")?
        .trim_start_matches('v')
        .to_string();
    let (Some(new), Some(now)) = (parse(&version), parse(current)) else {
        return Err("the update feed has a version Glint cannot read".into());
    };
    if new <= now {
        return Ok(None);
    }
    // The NSIS installer first, as Tauri's updater does.
    let platforms = &v["platforms"];
    let target = ["windows-x86_64-nsis", "windows-x86_64"]
        .into_iter()
        .map(|k| &platforms[k])
        .find(|p| p["url"].is_string() && p["signature"].is_string())
        .ok_or("this version has no installer for this PC")?;
    let url = target["url"].as_str().unwrap_or_default().to_string();
    if !url.starts_with("https://") {
        return Err("the installer is not offered over HTTPS".into());
    }
    Ok(Some(Release {
        version,
        notes: v["notes"]
            .as_str()
            .map(str::to_string)
            .filter(|n| !n.trim().is_empty()),
        date: v["pub_date"].as_str().map(str::to_string),
        url,
        signature: target["signature"].as_str().unwrap_or_default().to_string(),
    }))
}

/// `1.2.3` or `1.2.3-beta.1`: the numbers, and whether it is a final release
/// (a pre-release comes before the release it leads to).
fn parse(v: &str) -> Option<(u64, u64, u64, bool)> {
    let (core, pre) = match v.split_once('-') {
        Some((c, _)) => (c, true),
        None => (v, false),
    };
    let core = core.split_once('+').map_or(core, |(c, _)| c);
    let mut n = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((
        n.next()??,
        n.next().flatten().unwrap_or(0),
        n.next().flatten().unwrap_or(0),
        !pre,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"{
        "version": "v0.2.0", "notes": "- Faster", "pub_date": "2026-11-01T10:00:00Z",
        "platforms": { "windows-x86_64": { "signature": "c2ln", "url": "https://example.com/g.exe" } }
    }"#;

    #[test]
    fn a_newer_version_is_offered() {
        let r = newer(FEED, "0.1.0").unwrap().unwrap();
        assert_eq!(r.version, "0.2.0");
        assert_eq!(r.notes.as_deref(), Some("- Faster"));
        assert_eq!(r.url, "https://example.com/g.exe");
    }

    #[test]
    fn the_same_or_an_older_one_is_not() {
        assert!(newer(FEED, "0.2.0").unwrap().is_none());
        assert!(newer(FEED, "1.0.0").unwrap().is_none());
    }

    #[test]
    fn a_release_follows_its_pre_release() {
        assert!(parse("0.2.0").unwrap() > parse("0.2.0-beta.1").unwrap());
        assert!(parse("0.10.0").unwrap() > parse("0.9.9").unwrap());
    }

    #[test]
    fn an_unusable_feed_is_an_error() {
        assert!(newer("nope", "0.1.0").is_err());
        assert!(newer(r#"{"version":"9.0.0","platforms":{}}"#, "0.1.0").is_err());
        let http = FEED.replace("https://", "http://");
        assert!(newer(&http, "0.1.0").is_err());
    }
}
