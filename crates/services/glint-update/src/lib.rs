// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Updates of Glint (OLD/src-tauri/src/updates.rs, OLD/src/lib/updates.ts).
//!
//! The release feed is a signed `latest.json` (the same feed the previous
//! app read): the new version, its notes, and per platform the installer's
//! address and its minisign signature. The installer is downloaded, checked
//! against the public key built into Glint, and only then started; it
//! replaces the running app and starts it again. Before it runs, the caller
//! puts the desktop back as on a normal quit (the Windows taskbar).
//!
//! A check runs shortly after the launch and every 6 hours; a failure of a
//! background check stays quiet (offline, a feed not published yet).

#![cfg(windows)]
#![forbid(unsafe_code)]

mod feed;
mod notes;
mod signature;

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use glint_platform::http;
use parking_lot::Mutex;

pub use glint_core::product::VERSION;
pub use notes::{Block, WhatsNew, blocks, mark_whats_new_shown, pending_whats_new};

/// The feed, a release asset of the repository.
const ENDPOINT: &str = "https://github.com/iSweat-exe/Glint/releases/latest/download/latest.json";
/// The key the installers are signed with (a minisign public key, as Tauri's
/// updater wrote it).
const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEZBNjkzQUM1RDIyOEJENjUKUldSbHZTalN4VHBwK25weUloTFMvQjMxT0ZkOUk1QU9JbTlSWUR3ek1TblNPZ1l0amlrdXIvcjAK";
const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const FIRST: Duration = Duration::from_secs(15);
/// An installer is some tens of megabytes: on a slow line, a few minutes.
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(15 * 60);

/// A version that is out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub version: String,
    pub notes: Option<String>,
    pub date: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Info),
    /// 0..1, `None` while the size is not known.
    Downloading(Option<f32>),
    Installing,
    Error(String),
}

impl Status {
    /// Something is going on: a new check or install would be a second one.
    pub fn busy(&self) -> bool {
        matches!(
            self,
            Status::Checking | Status::Downloading(_) | Status::Installing
        )
    }
}

static STATE: Mutex<Status> = Mutex::new(Status::Idle);
/// The version found, kept while it downloads.
static FOUND: Mutex<Option<feed::Release>> = Mutex::new(None);
/// Bytes received and total (0 = unknown) of the download.
static RECEIVED: AtomicU64 = AtomicU64::new(0);
static TOTAL: AtomicU64 = AtomicU64::new(0);

pub fn status() -> Status {
    let s = STATE.lock().clone();
    match s {
        Status::Downloading(_) => {
            let (got, total) = (
                RECEIVED.load(Ordering::Relaxed),
                TOTAL.load(Ordering::Relaxed),
            );
            Status::Downloading((total > 0).then(|| (got as f64 / total as f64) as f32))
        }
        s => s,
    }
}

/// The version that can be installed, if one was found.
pub fn available() -> Option<Info> {
    match status() {
        Status::Available(i) => Some(i),
        _ => None,
    }
}

fn set(s: Status) {
    *STATE.lock() = s;
    glint_core::feed::changed();
}

/// Looks for a newer version, in the background. A failure is reported when
/// `manual` (the Check Now button), else it stays quiet.
pub fn check(manual: bool) {
    {
        let mut state = STATE.lock();
        if state.busy() {
            return;
        }
        *state = Status::Checking;
    }
    glint_core::feed::changed();
    std::thread::spawn(move || match find() {
        Ok(Some(release)) => {
            let info = release.info();
            *FOUND.lock() = Some(release);
            set(Status::Available(info));
        }
        Ok(None) => set(Status::UpToDate),
        Err(e) => {
            log::info!("update check: {e}");
            set(if manual {
                Status::Error(e)
            } else {
                Status::Idle
            });
        }
    });
}

fn find() -> Result<Option<feed::Release>, String> {
    let text = http::get(ENDPOINT)
        .timeout(Duration::from_secs(20))
        .text()?;
    feed::newer(&text, VERSION)
}

/// Checks a few seconds after the launch, then every 6 hours.
pub fn start_checks() {
    std::thread::spawn(|| {
        std::thread::sleep(FIRST);
        loop {
            check(false);
            std::thread::sleep(EVERY);
        }
    });
}

/// Downloads the version found, checks its signature, and runs its
/// installer: `before_exit` puts the desktop back first, then Glint ends and
/// the installer starts it again. Progress is in `status()`.
pub fn install(before_exit: fn()) {
    let Some(release) = FOUND.lock().clone() else {
        return;
    };
    {
        let mut state = STATE.lock();
        if !matches!(*state, Status::Available(_)) {
            return;
        }
        *state = Status::Downloading(None);
    }
    RECEIVED.store(0, Ordering::Relaxed);
    TOTAL.store(0, Ordering::Relaxed);
    glint_core::feed::changed();
    std::thread::spawn(move || match download(&release) {
        Ok(path) => {
            // The new version shows its notes once, right after it starts.
            notes::remember(&release.info());
            set(Status::Installing);
            before_exit();
            match std::process::Command::new(&path)
                .args(["/P", "/R", "/UPDATE"])
                .spawn()
            {
                Ok(_) => std::process::exit(0),
                Err(e) => set(Status::Error(format!("cannot start the installer: {e}"))),
            }
        }
        Err(e) => {
            log::warn!("update: {e}");
            set(Status::Error(e));
        }
    });
}

fn download(release: &feed::Release) -> Result<std::path::PathBuf, String> {
    let bytes = http::get(release.url.clone())
        .timeout(DOWNLOAD_LIMIT)
        .on_progress(|got, total| {
            RECEIVED.store(got, Ordering::Relaxed);
            TOTAL.store(total.unwrap_or(0), Ordering::Relaxed);
            glint_core::feed::changed();
        })
        .bytes()?;
    signature::verify(PUBLIC_KEY, &release.signature, &bytes)?;
    let dir = std::env::temp_dir().join(format!("Glint-update-{}", release.version));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("Glint_{}_x64-setup.exe", release.version));
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(path)
}
