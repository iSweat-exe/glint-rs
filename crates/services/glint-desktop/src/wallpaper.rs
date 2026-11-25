// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Desktop wallpaper: the current picture, Bing's pictures of the last eight
//! days, applying one (OLD/src-tauri/src/controls.rs), and Wallpaper Engine.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use glint_core::feed::Feed;
use glint_platform::{http, process, winrt};
use parking_lot::Mutex;
use serde_json::Value;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

pub use crate::wallpaper_engine::{Control, Engine};
use crate::{accent, wallpaper_engine};
use glint_platform::text::{from_wide, wide};

/// What is on the desktop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desktop {
    /// Covers the picture while it runs.
    pub engine: Option<Engine>,
    /// The file of the picture seen, and when it last changed.
    pub picture: Option<(String, Option<SystemTime>)>,
}

/// One of Bing's pictures of the day.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// 0 = today's.
    pub index: usize,
    pub title: String,
    pub copyright: String,
    /// A small version, as a JPEG.
    pub thumb: Option<Arc<Vec<u8>>>,
    /// It is the desktop's picture.
    pub current: bool,
}

/// Bing keeps its pictures for the last eight days.
const DAYS: usize = 8;

static DESKTOP: Feed<Desktop> = Feed::new("wallpaper", Duration::from_secs(5), || {
    let engine = wallpaper_engine::current();
    let path = match &engine {
        Some(e) => e.preview.as_ref().map(|p| p.to_string_lossy().into_owned()),
        None => current_file(),
    };
    let picture = path.map(|p| {
        let changed = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
        (p, changed)
    });
    Ok(Desktop { engine, picture })
});

static GALLERY: Feed<Vec<Picture>> = Feed::new("bing", Duration::from_secs(3600), gallery_now);

pub fn desktop() -> Option<Arc<Desktop>> {
    DESKTOP.get()
}

pub fn gallery() -> Option<Arc<Vec<Picture>>> {
    GALLERY.get()
}

/// Why there is no gallery.
pub fn gallery_error() -> Option<String> {
    GALLERY.error()
}

/// The picture being fetched and set.
static APPLYING: Mutex<Option<usize>> = Mutex::new(None);

pub fn applying() -> Option<usize> {
    *APPLYING.lock()
}

/// The file seen on the desktop: the picture, or Wallpaper Engine's preview.
pub(crate) fn shown_picture() -> Option<String> {
    match wallpaper_engine::current() {
        Some(e) => e.preview.map(|p| p.to_string_lossy().into_owned()),
        None => current_file(),
    }
}

fn current_file() -> Option<String> {
    let mut buf = [0u16; 520];
    unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .ok()?;
    Some(from_wide(&buf)).filter(|p| !p.is_empty())
}

fn archive() -> Result<Vec<Value>, String> {
    let url =
        format!("https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n={DAYS}&mkt=en-US");
    let v: Value = serde_json::from_str(&http::get(url).text()?).map_err(|e| e.to_string())?;
    Ok(v["images"].as_array().cloned().unwrap_or_default())
}

/// A picture's address, checked to stay on bing.com.
fn address(image: &Value) -> Result<&str, String> {
    image["urlbase"]
        .as_str()
        .filter(|b| b.starts_with("/th?id="))
        .ok_or("unexpected picture address".into())
}

/// The picture's file, named by what it is: the same one has the same name
/// every day.
fn file(address: &str) -> Option<PathBuf> {
    let id: String = address
        .trim_start_matches("/th?id=")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c))
        .take(80)
        .collect();
    Some(
        glint_core::paths::local_dir()?
            .join("wallpapers")
            .join(format!("{id}.jpg")),
    )
}

fn gallery_now() -> Result<Vec<Picture>, String> {
    let now = current_file().unwrap_or_default();
    let before = GALLERY.peek();
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    Ok(archive()?
        .iter()
        .enumerate()
        .filter_map(|(index, image)| {
            let base = address(image).ok()?;
            let title = text(&image["title"]);
            // Already fetched: the same picture, one day older.
            let known = before.as_ref().and_then(|b| {
                let p = b.iter().find(|p| p.title == title)?;
                p.thumb.clone()
            });
            let thumb = known.or_else(|| {
                http::get(format!("https://www.bing.com{base}_400x240.jpg"))
                    .bytes()
                    .ok()
                    .map(Arc::new)
            });
            Some(Picture {
                index,
                copyright: text(&image["copyright"]),
                thumb,
                current: is_current(base, &now),
                title,
            })
        })
        .collect())
}

fn is_current(address: &str, now: &str) -> bool {
    file(address).is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(now))
}

/// Sets one of the gallery's pictures as the wallpaper, in the background.
pub fn apply(index: usize) {
    {
        let mut applying = APPLYING.lock();
        if applying.is_some() {
            return;
        }
        *applying = Some(index);
    }
    glint_core::feed::changed();
    std::thread::spawn(move || {
        winrt::multithreaded();
        match apply_now(index) {
            Ok(()) => GALLERY.update(|g| {
                for p in g {
                    p.current = p.index == index;
                }
            }),
            Err(e) => log::warn!("wallpaper: {e}"),
        }
        *APPLYING.lock() = None;
        DESKTOP.refresh();
        accent::refresh();
        glint_core::feed::changed();
    });
}

/// The next of the pictures, in turn.
pub fn next() {
    static LAST: AtomicUsize = AtomicUsize::new(usize::MAX);
    let now = GALLERY
        .peek()
        .and_then(|g| g.iter().find(|p| p.current).map(|p| p.index));
    let from = now.unwrap_or_else(|| LAST.load(Ordering::Relaxed));
    let to = from.wrapping_add(1) % DAYS;
    LAST.store(to, Ordering::Relaxed);
    apply(to);
}

fn apply_now(index: usize) -> Result<(), String> {
    let images = archive()?;
    let base = address(images.get(index).ok_or("no such picture")?)?;
    let file = file(base).ok_or("no folder for the pictures")?;
    if !file.is_file() {
        let bytes = http::get(format!("https://www.bing.com{base}_UHD.jpg")).bytes()?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    }
    set(&file.to_string_lossy())
}

fn set(path: &str) -> Result<(), String> {
    let w = wide(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(w.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| e.message())
}

/// Pauses or mutes Wallpaper Engine.
pub fn control(c: Control) {
    DESKTOP.update(|d| {
        if let Some(e) = &mut d.engine {
            match c {
                Control::Pause(on) => e.paused = on,
                Control::Mute(on) => e.muted = on,
            }
        }
    });
    std::thread::spawn(move || wallpaper_engine::control(c));
}

/// Windows' wallpaper settings.
pub fn open_settings() {
    process::open("ms-settings:personalization-background");
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_bing_s_pictures_are_fetched() {
        assert!(address(&json!({ "urlbase": "/th?id=OHR.Fox_EN-US1" })).is_ok());
        assert!(address(&json!({ "urlbase": "//evil.example/th?id=x" })).is_err());
        assert!(address(&json!({})).is_err());
        let f = file("/th?id=OHR.Fox_EN-US1/../../x").unwrap();
        assert!(f.ends_with("OHR.Fox_EN-US1....x.jpg"), "{f:?}");
    }

    /// Reads this PC and bing.com: `cargo test -p glint-desktop -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        println!("{:?} {:?}", shown_picture(), wallpaper_engine::current());
        println!("{:?}", crate::accent::wallpaper_accent(false));
        for p in gallery_now().unwrap() {
            println!(
                "{} {:?} {} bytes {}",
                p.index,
                p.title,
                p.thumb.map_or(0, |t| t.len()),
                p.current
            );
        }
    }
}
