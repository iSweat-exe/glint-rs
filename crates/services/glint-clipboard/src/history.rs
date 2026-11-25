// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The items of the history, read from Windows.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use glint_platform::winrt::{Operation, wait};
use parking_lot::Mutex;
use windows::ApplicationModel::DataTransfer::{
    Clipboard, ClipboardHistoryItem, ClipboardHistoryItemsResultStatus as ListStatus,
    DataPackageView, StandardDataFormats,
};
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode,
};
use windows::Win32::Foundation::E_FAIL;

use crate::Kind;

pub(crate) type R<T> = windows::core::Result<T>;

/// From 1601 (Windows' clock) to 1970, in 100 ns.
const EPOCH: i64 = 116_444_736_000_000_000;
/// How much of a text the panel shows.
const PREVIEW_CHARS: usize = 500;
/// Pictures fit in this box (twice the rows' size).
const THUMB: (u32, u32) = (224, 128);

/// The result of an operation, on the clipboard's thread. An error says
/// nothing of what the clipboard holds.
pub(crate) fn done<O: Operation>(op: R<O>) -> R<O::Output> {
    wait(&op?, Duration::from_secs(5)).map_err(|_| E_FAIL.into())
}

/// Windows never changes an item under the same id: each is read once.
#[derive(Clone)]
pub(crate) struct Item {
    pub(crate) kind: Kind,
    pub(crate) preview: String,
    /// Of the whole text, to hide items that are also pinned.
    pub(crate) hash: Option<u64>,
    pub(crate) thumb: Option<Arc<Vec<u8>>>,
    pub(crate) at: i64,
}

static CACHE: Mutex<Option<HashMap<String, Item>>> = Mutex::new(None);

/// What was read (the history was turned off).
pub(crate) fn forget() {
    *CACHE.lock() = None;
}

pub(crate) fn known() -> HashMap<String, Item> {
    CACHE.lock().clone().unwrap_or_default()
}

/// The items, newest first; `None` when Windows refuses.
pub(crate) fn items() -> R<Option<Vec<ClipboardHistoryItem>>> {
    let res = done(Clipboard::GetHistoryItemsAsync())?;
    if res.Status()? != ListStatus::Success {
        return Ok(None);
    }
    let list = res.Items()?;
    Ok(Some(
        (0..list.Size()?)
            .filter_map(|i| list.GetAt(i).ok())
            .collect(),
    ))
}

pub(crate) fn has_id(item: &ClipboardHistoryItem, id: &str) -> bool {
    item.Id().is_ok_and(|x| x == id)
}

pub(crate) fn find(id: &str) -> R<Option<ClipboardHistoryItem>> {
    Ok(items()?
        .unwrap_or_default()
        .into_iter()
        .find(|i| has_id(i, id)))
}

pub(crate) fn text_hash(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

pub(crate) fn preview(text: &str) -> String {
    text.chars().take(PREVIEW_CHARS).collect()
}

fn read_item(item: &ClipboardHistoryItem) -> R<Item> {
    let view = item.Content()?;
    let mut out = Item {
        kind: Kind::Other,
        preview: String::new(),
        hash: None,
        thumb: None,
        at: item
            .Timestamp()
            .map_or(0, |t| ((t.UniversalTime - EPOCH) / 10_000).max(0)),
    };
    if view.Contains(&StandardDataFormats::Text()?)? {
        let text = done(view.GetTextAsync())?.to_string();
        out.kind = Kind::Text;
        out.preview = preview(&text);
        out.hash = Some(text_hash(&text));
    } else if view.Contains(&StandardDataFormats::Bitmap()?)? {
        out.kind = Kind::Image;
        // Right after a copy Windows may still be busy with the clipboard:
        // one more try a moment later.
        out.thumb = thumbnail(&view)
            .or_else(|_| {
                std::thread::sleep(Duration::from_millis(250));
                thumbnail(&view)
            })
            .ok()
            .map(Arc::new);
    } else if view.Contains(&StandardDataFormats::Html()?)? {
        // Web content copied without a plain text: its words.
        let html = done(view.GetHtmlFormatAsync())?.to_string();
        out.kind = Kind::Html;
        out.preview = preview(&html_text(&html));
    } else if view.Contains(&StandardDataFormats::StorageItems()?)? {
        // Copied files: their names only, as Win+V shows them.
        let names: Vec<String> = done(view.GetStorageItemsAsync())
            .map(|v| {
                (0..v.Size().unwrap_or(0))
                    .filter_map(|i| v.GetAt(i).ok()?.Name().ok().map(|n| n.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        out.kind = Kind::Files;
        out.preview = preview(&names.join("\n"));
    }
    Ok(out)
}

/// The visible words of a CF_HTML clip: the copied fragment without its
/// tags, the common entities decoded and whitespace collapsed.
fn html_text(clip: &str) -> String {
    let body = match (
        clip.find("<!--StartFragment-->"),
        clip.find("<!--EndFragment-->"),
    ) {
        (Some(a), Some(b)) if a < b => &clip[a + "<!--StartFragment-->".len()..b],
        _ => clip,
    };
    let mut text = String::with_capacity(body.len().min(PREVIEW_CHARS * 4));
    const BLOCKS: [&str; 14] = [
        "p",
        "div",
        "br",
        "li",
        "ul",
        "ol",
        "tr",
        "td",
        "th",
        "table",
        "h1",
        "h2",
        "h3",
        "blockquote",
    ];
    let mut tag: Option<String> = None;
    for c in body.chars() {
        match (&mut tag, c) {
            (None, '<') => tag = Some(String::new()),
            (Some(t), '>') => {
                // A block ends a word ("<li>a</li><li>b</li>" reads "a b"); "<b>bo</b>ld" stays "bold".
                let name: String = t
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect::<String>()
                    .to_ascii_lowercase();
                if BLOCKS.contains(&name.as_str()) {
                    text.push(' ');
                }
                tag = None;
            }
            (Some(t), _) => {
                if t.len() < 16 {
                    t.push(c);
                }
            }
            (None, _) => text.push(c),
        }
        if text.len() > PREVIEW_CHARS * 8 {
            break;
        }
    }
    let text = text
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Largest size that fits in `max_w`×`max_h`, never upscaled, at least 1×1.
fn fit(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1, 1);
    }
    let k = (max_w as f64 / w as f64)
        .min(max_h as f64 / h as f64)
        .min(1.0);
    (
        ((w as f64 * k).round() as u32).max(1),
        ((h as f64 * k).round() as u32).max(1),
    )
}

/// A copied picture, scaled down by Windows' own decoder, as a PNG.
fn thumbnail(view: &DataPackageView) -> R<Vec<u8>> {
    let stream = done(done(view.GetBitmapAsync())?.OpenReadAsync())?;
    let decoder = done(BitmapDecoder::CreateAsync(&stream))?;
    let (w, h) = fit(
        decoder.PixelWidth()?,
        decoder.PixelHeight()?,
        THUMB.0,
        THUMB.1,
    );
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(w)?;
    transform.SetScaledHeight(h)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let pixels = done(decoder.GetPixelDataTransformedAsync(
        BitmapPixelFormat::Rgba8,
        BitmapAlphaMode::Straight,
        &transform,
        ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage,
    ))?
    .DetachPixelData()?;
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_raw(w, h, pixels.to_vec())
        .and_then(|i| i.write_to(&mut png, image::ImageFormat::Png).ok())
        .ok_or(E_FAIL)?;
    Ok(png.into_inner())
}

/// The history, known items not read again.
pub(crate) fn read() -> R<Option<Vec<(String, Item)>>> {
    let Some(items) = items()? else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(items.len());
    let mut cache = CACHE.lock();
    let known = cache.take().unwrap_or_default();
    let mut seen = HashMap::with_capacity(items.len());
    for item in &items {
        let Ok(id) = item.Id().map(|i| i.to_string()) else {
            continue;
        };
        let read = match known.get(&id) {
            Some(e) => e.clone(),
            None => match read_item(item) {
                Ok(e) => e,
                // Gone meanwhile, or a format that cannot be opened.
                Err(_) => continue,
            },
        };
        // A picture read while the clipboard was busy is read again next time.
        if read.kind != Kind::Image || read.thumb.is_some() {
            seen.insert(id.clone(), read.clone());
        }
        out.push((id, read));
    }
    // Removed items are forgotten: their text must not linger in memory.
    *cache = Some(seen);
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnails_fit_without_upscaling() {
        assert_eq!(fit(1920, 1080, 224, 128), (224, 126));
        assert_eq!(fit(100, 50, 224, 128), (100, 50));
        assert_eq!(fit(10, 4000, 224, 128), (1, 128));
        assert_eq!(fit(0, 10, 224, 128), (1, 1));
    }

    #[test]
    fn web_clips_read_as_plain_words() {
        let clip = "Version:0.9\r\n<html><body><!--StartFragment--><p>Fish &amp; chips</p><ul><li>one</li><li>two</li></ul>&nbsp;<!--EndFragment--></body></html>";
        assert_eq!(html_text(clip), "Fish & chips one two");
        assert_eq!(
            html_text("<b>bo</b>ld, no markers<br>next"),
            "bold, no markers next"
        );
        assert_eq!(html_text("<img src=\"x.png\">"), "");
    }
}
