//! `clipboard` provider: the Windows clipboard history (the Win+V list), read
//! with the official WinRT `Clipboard` API. It works without package identity:
//! Glint is a plain Win32 app and Windows serves it the same list as Win+V.
//! Changes arrive as Windows events (`HistoryChanged`), so the poll is slow.
//!
//! `Clipboard` is a single-threaded (STA) class: every call goes through one
//! dedicated STA thread, which also pumps the messages its events arrive with.
//!
//! Pins are Glint's own: Windows has no API to pin a history item, and its
//! history is cleared at restart. A pin keeps the full text in a file under
//! `%LOCALAPPDATA%\app.glint.dock`, encrypted for the current Windows user
//! (DPAPI), so another account or a copied disk can't read it.
//!
//! Privacy: clipboard text often holds passwords. Nothing here goes online,
//! nothing is logged, and no clipboard text is ever put in an error message
//! (errors reach the UI, which logs them).

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{OnceLock, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use windows::ApplicationModel::DataTransfer::{
    Clipboard, ClipboardHistoryItem, ClipboardHistoryItemsResultStatus as ListStatus, DataPackage,
    DataPackageView, SetHistoryItemAsContentStatus as SetStatus, StandardDataFormats,
};
use windows::Foundation::EventHandler;
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode,
};
use windows::Win32::Foundation::{HLOCAL, LPARAM, LocalFree, WPARAM};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::{RO_INIT_SINGLETHREADED, RoInitialize};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    TranslateMessage, WM_APP,
};
use windows::core::HSTRING;

use super::Provider;

type R<T> = windows::core::Result<T>;

/// FILETIME epoch (1601) → Unix epoch, in 100 ns ticks.
const EPOCH_DIFF: i64 = 116_444_736_000_000_000;
/// Characters of each item sent to the UI: enough for a few lines of preview.
const PREVIEW_CHARS: usize = 500;
/// Thumbnails fit in this box (CSS pixels at 2x for the panel's rows).
const THUMB_W: u32 = 224;
const THUMB_H: u32 = 128;
/// Pins: how many, and how long each (bigger texts aren't snippets).
const MAX_PINS: usize = 50;
const MAX_PIN_BYTES: usize = 256 * 1024;

// ---------------------------------------------------------------- history

/// What we keep of a history item. Windows never changes an item's content
/// under the same id, so each one is read (and its image scaled) only once.
#[derive(Clone)]
pub(crate) struct Entry {
    kind: &'static str,
    preview: String,
    /// Hash of the full text, to hide history items that are also pinned.
    hash: Option<u64>,
    thumb: Option<String>,
    ts: u64,
}

fn cache() -> &'static Mutex<HashMap<String, Entry>> {
    static C: OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

// ---------------------------------------------------------------- STA thread

type Job = Box<dyn FnOnce() + Send>;

struct Worker {
    jobs: mpsc::Sender<Job>,
    thread: u32,
}

/// The thread every `Clipboard` call runs on, started on first use.
fn worker() -> Option<&'static Worker> {
    static W: OnceLock<Option<Worker>> = OnceLock::new();
    W.get_or_init(|| {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel();
        std::thread::Builder::new()
            .name("glint-clipboard".into())
            .spawn(move || unsafe {
                if RoInitialize(RO_INIT_SINGLETHREADED).is_err() {
                    let _ = ready.send(None);
                    return;
                }
                let mut msg = MSG::default();
                // Creates this thread's message queue before anyone posts to it.
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                hook();
                let _ = ready.send(Some(GetCurrentThreadId()));
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if msg.hwnd.is_invalid() && msg.message == WM_APP {
                        while let Ok(job) = inbox.try_recv() {
                            // A failing job must not take the thread (and every later call) with it.
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                        }
                        continue;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            })
            .ok()?;
        let thread = started.recv().ok()??;
        Some(Worker { jobs, thread })
    })
    .as_ref()
}

/// Runs `f` on the clipboard thread and waits for it (None if it can't run
/// or takes too long). Never call it from that thread itself.
fn on_sta<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let w = worker()?;
    let (tx, rx) = mpsc::channel();
    w.jobs
        .send(Box::new(move || {
            let _ = tx.send(f());
        }))
        .ok()?;
    unsafe { PostThreadMessageW(w.thread, WM_APP, WPARAM(0), LPARAM(0)).ok()? };
    rx.recv_timeout(Duration::from_secs(10)).ok()
}

/// Windows tells us when an item is copied, removed or pasted from Win+V,
/// and when the user turns the history on or off. Runs on the STA thread,
/// whose message loop delivers these events.
fn hook() {
    let _ = Clipboard::HistoryChanged(&EventHandler::new(|_, _| {
        super::wake("clipboard");
        Ok(())
    }));
    let _ = Clipboard::HistoryEnabledChanged(&EventHandler::new(|_, _| {
        super::wake("clipboard");
        Ok(())
    }));
}

/// The history items, newest first; None when Windows refuses access.
fn history_items() -> R<Option<Vec<ClipboardHistoryItem>>> {
    let res = Clipboard::GetHistoryItemsAsync()?.get()?;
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

fn has_id(item: &ClipboardHistoryItem, id: &str) -> bool {
    item.Id().map(|x| x == id).unwrap_or(false)
}

fn find_item(id: &str) -> R<Option<ClipboardHistoryItem>> {
    Ok(history_items()?
        .unwrap_or_default()
        .into_iter()
        .find(|i| has_id(i, id)))
}

fn unix_ms(item: &ClipboardHistoryItem) -> u64 {
    item.Timestamp()
        .map(|t| ((t.UniversalTime - EPOCH_DIFF) / 10_000).max(0) as u64)
        .unwrap_or(0)
}

pub(crate) fn text_hash(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

fn preview(text: &str) -> String {
    text.chars().take(PREVIEW_CHARS).collect()
}

fn read_entry(item: &ClipboardHistoryItem) -> R<Entry> {
    let view = item.Content()?;
    let ts = unix_ms(item);
    if view.Contains(&StandardDataFormats::Text()?)? {
        let text = view.GetTextAsync()?.get()?.to_string();
        return Ok(Entry {
            kind: "text",
            preview: preview(&text),
            hash: Some(text_hash(&text)),
            thumb: None,
            ts,
        });
    }
    if view.Contains(&StandardDataFormats::Bitmap()?)? {
        // Right after a copy Windows may still be busy with the clipboard
        // and the first read can fail: one more try a moment later.
        let thumb = thumbnail(&view)
            .or_else(|_| {
                std::thread::sleep(Duration::from_millis(250));
                thumbnail(&view)
            })
            .ok();
        return Ok(Entry {
            kind: "image",
            preview: String::new(),
            hash: None,
            thumb,
            ts,
        });
    }
    if view.Contains(&StandardDataFormats::Html()?)? {
        // Web content copied without a plain-text version: its words, for the preview.
        let html = view.GetHtmlFormatAsync()?.get()?.to_string();
        return Ok(Entry {
            kind: "html",
            preview: preview(&html_text(&html)),
            hash: None,
            thumb: None,
            ts,
        });
    }
    if view.Contains(&StandardDataFormats::StorageItems()?)? {
        // Copied files: their names only (as Win+V shows them).
        let names: Vec<String> = view
            .GetStorageItemsAsync()?
            .get()
            .map(|v| {
                (0..v.Size().unwrap_or(0))
                    .filter_map(|i| v.GetAt(i).ok()?.Name().ok().map(|n| n.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        return Ok(Entry {
            kind: "files",
            preview: preview(&names.join("\n")),
            hash: None,
            thumb: None,
            ts,
        });
    }
    Ok(Entry {
        kind: "other",
        preview: String::new(),
        hash: None,
        thumb: None,
        ts,
    })
}

/// The visible words of a CF_HTML clip: the copied fragment without its
/// tags, the common entities decoded and whitespace collapsed.
pub(crate) fn html_text(clip: &str) -> String {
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
pub(crate) fn fit(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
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

/// A copied image, scaled down by Windows' own decoder, as a PNG data URL.
fn thumbnail(view: &DataPackageView) -> R<String> {
    let stream = view.GetBitmapAsync()?.get()?.OpenReadAsync()?.get()?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
    let (w, h) = fit(
        decoder.PixelWidth()?,
        decoder.PixelHeight()?,
        THUMB_W,
        THUMB_H,
    );
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(w)?;
    transform.SetScaledHeight(h)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let pixels = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Rgba8,
            BitmapAlphaMode::Straight,
            &transform,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .get()?
        .DetachPixelData()?;
    let png = encode_png(w, h, &pixels)
        .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(out)
}

/// The history as the UI shows it; entries come from the cache when known.
fn read_history() -> R<Option<Vec<(String, Entry)>>> {
    let Some(items) = history_items()? else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(items.len());
    let mut c = cache().lock();
    let mut seen = HashMap::with_capacity(items.len());
    for item in &items {
        let Ok(id) = item.Id().map(|i| i.to_string()) else {
            continue;
        };
        let entry = match c.get(&id) {
            Some(e) => e.clone(),
            None => match read_entry(item) {
                Ok(e) => e,
                // Gone between the list and the read, or a format we can't open.
                Err(_) => continue,
            },
        };
        // An image read while the clipboard was busy has no thumbnail yet:
        // left out of the cache, it is read again next time.
        if entry.kind != "image" || entry.thumb.is_some() {
            seen.insert(id.clone(), entry.clone());
        }
        out.push((id, entry));
    }
    // Forget removed items: their text must not linger in memory.
    *c = seen;
    Ok(Some(out))
}

// ---------------------------------------------------------------- pins

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub(crate) struct Pin {
    pub id: String,
    pub text: String,
    /// Unix ms when it was pinned.
    pub at: u64,
}

fn pins_path() -> PathBuf {
    crate::migrate::local_dir().join("clipboard-pins.bin")
}

fn pins() -> &'static Mutex<Option<Vec<Pin>>> {
    static P: OnceLock<Mutex<Option<Vec<Pin>>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(None))
}

/// Runs `f` on the pin list, loading it from disk the first time.
fn with_pins<T>(f: impl FnOnce(&mut Vec<Pin>) -> T) -> T {
    let mut g = pins().lock();
    let list = g.get_or_insert_with(|| load_pins(&pins_path()));
    f(list)
}

pub(crate) fn load_pins(path: &std::path::Path) -> Vec<Pin> {
    std::fs::read(path)
        .ok()
        .and_then(|b| unprotect(&b))
        .and_then(|j| serde_json::from_slice(&j).ok())
        .unwrap_or_default()
}

pub(crate) fn save_pins(path: &std::path::Path, list: &[Pin]) -> Result<(), String> {
    let json = serde_json::to_vec(list).map_err(|_| "couldn't save the pins".to_string())?;
    let sealed = protect(&json).ok_or("couldn't encrypt the pins")?;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Write then rename: a crash mid-write must not lose every pin.
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, sealed)
        .and_then(|_| std::fs::rename(&tmp, path))
        .map_err(|_| "couldn't save the pins".to_string())
}

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    }
}

/// Copies DPAPI's output and frees it.
unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    unsafe {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(out.pbData as _)));
        v
    }
}

/// Encrypts for the current Windows user (DPAPI).
pub(crate) fn protect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            windows::core::w!("Glint clipboard pins"),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .ok()?;
        Some(take(out))
    }
}

pub(crate) fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .ok()?;
        Some(take(out))
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Adds a pin for `text` (moved to the top if already pinned).
pub(crate) fn add_pin(list: &mut Vec<Pin>, text: String, at: u64) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("only text can be pinned".into());
    }
    if text.len() > MAX_PIN_BYTES {
        return Err("this text is too long to pin".into());
    }
    list.retain(|p| p.text != text);
    if list.len() >= MAX_PINS {
        return Err(format!("you can pin up to {MAX_PINS} items"));
    }
    list.insert(
        0,
        Pin {
            id: format!("pin:{at:x}"),
            text,
            at,
        },
    );
    Ok(())
}

// ---------------------------------------------------------------- snapshot

/// Pinned items first, then the history, newest first. A history item whose
/// text is pinned is shown once, as the pin.
pub(crate) fn merge(pins: &[Pin], history: &[(String, Entry)]) -> Vec<Value> {
    let pinned: std::collections::HashSet<u64> = pins.iter().map(|p| text_hash(&p.text)).collect();
    let mut out: Vec<Value> = pins
        .iter()
        .map(|p| json!({ "id": p.id, "kind": "text", "text": preview(&p.text), "thumb": null, "ts": p.at, "pinned": true }))
        .collect();
    out.extend(history.iter().filter(|(_, e)| !e.hash.is_some_and(|h| pinned.contains(&h))).map(|(id, e)| {
        json!({ "id": id, "kind": e.kind, "text": e.preview, "thumb": e.thumb, "ts": e.ts, "pinned": false })
    }));
    out
}

pub struct ClipboardProvider;

impl Provider for ClipboardProvider {
    fn id(&self) -> &'static str {
        "clipboard"
    }

    /// A slow safety net: changes arrive as Windows events (see `init`).
    fn default_interval(&self) -> Duration {
        Duration::from_secs(15)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let (status, history) = on_sta(|| {
            if !Clipboard::IsHistoryEnabled().unwrap_or(false) {
                // Off in Settings: drop what we read before it was turned off.
                cache().lock().clear();
                return ("disabled", Vec::new());
            }
            match read_history() {
                Ok(Some(h)) => ("ok", h),
                Ok(None) => ("denied", Vec::new()),
                Err(_) => ("unavailable", Vec::new()),
            }
        })
        .unwrap_or(("unavailable", Vec::new()));
        let items = with_pins(|p| merge(p, &history));
        Ok(json!({ "status": status, "items": items }))
    }
}

// ---------------------------------------------------------------- commands

/// Errors carry no clipboard content, only what went wrong.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let out = on_sta(f).unwrap_or_else(|| Err("the clipboard didn't answer".into()));
        super::wake("clipboard");
        out
    })
    .await
    .map_err(|_| "the clipboard didn't answer".to_string())?
}

fn set_text(text: &str) -> R<()> {
    let pkg = DataPackage::new()?;
    pkg.SetText(&HSTRING::from(text))?;
    Clipboard::SetContent(&pkg)?;
    // Keeps the text on the clipboard after Glint quits.
    Clipboard::Flush()
}

/// Puts an item back on the clipboard: a pin's text, or a history item as is
/// (with its formatting, image or files).
#[tauri::command]
pub async fn clipboard_use(id: String) -> Result<(), String> {
    blocking(move || {
        if id.starts_with("pin:") {
            let text = with_pins(|p| p.iter().find(|x| x.id == id).map(|x| x.text.clone()))
                .ok_or("this pin no longer exists")?;
            return set_text(&text).map_err(|_| "couldn't copy to the clipboard".into());
        }
        let item = find_item(&id)
            .map_err(|_| "couldn't read the clipboard history")?
            .ok_or("this item is no longer in the history")?;
        match Clipboard::SetHistoryItemAsContent(&item) {
            Ok(SetStatus::Success) => Ok(()),
            Ok(SetStatus::ItemDeleted) => Err("this item is no longer in the history".into()),
            _ => Err(crate::i18n::tr(crate::i18n::Msg::ClipCopyRefused)),
        }
    })
    .await
}

/// Pins a history item (its full text) or unpins a pin.
#[tauri::command]
pub async fn clipboard_pin(id: String, pinned: bool) -> Result<(), String> {
    blocking(move || {
        if !pinned {
            let path = pins_path();
            return with_pins(|p| {
                p.retain(|x| x.id != id);
                save_pins(&path, p)
            });
        }
        let item = find_item(&id)
            .map_err(|_| "couldn't read the clipboard history")?
            .ok_or("this item is no longer in the history")?;
        let view = item.Content().map_err(|_| "couldn't read this item")?;
        let has_text = StandardDataFormats::Text()
            .and_then(|f| view.Contains(&f))
            .unwrap_or(false);
        if !has_text {
            return Err("only text can be pinned".into());
        }
        let text = view
            .GetTextAsync()
            .and_then(|op| op.get())
            .map_err(|_| "couldn't read this item")?
            .to_string();
        let path = pins_path();
        with_pins(|p| {
            let before = p.clone();
            add_pin(p, text, now_ms())?;
            save_pins(&path, p).inspect_err(|_| *p = before)
        })
    })
    .await
}

/// Removes an item: from the Windows history, or a pin (with the copies of
/// its text still in the history, so it really goes away).
#[tauri::command]
pub async fn clipboard_delete(id: String) -> Result<(), String> {
    blocking(move || {
        let items = history_items().ok().flatten().unwrap_or_default();
        if id.starts_with("pin:") {
            let path = pins_path();
            let removed = with_pins(|p| {
                let gone = p.iter().find(|x| x.id == id).map(|x| text_hash(&x.text));
                p.retain(|x| x.id != id);
                save_pins(&path, p).map(|_| gone)
            })?;
            if let Some(h) = removed {
                let c = cache().lock().clone();
                for item in &items {
                    let same = item
                        .Id()
                        .ok()
                        .and_then(|i| c.get(&i.to_string()).and_then(|e| e.hash))
                        == Some(h);
                    if same {
                        let _ = Clipboard::DeleteItemFromHistory(item);
                    }
                }
            }
            return Ok(());
        }
        let item = items
            .into_iter()
            .find(|i| has_id(i, &id))
            .ok_or("this item is no longer in the history")?;
        match Clipboard::DeleteItemFromHistory(&item) {
            Ok(true) => Ok(()),
            _ => Err(crate::i18n::tr(crate::i18n::Msg::ClipDeleteRefused)),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str) -> Entry {
        Entry {
            kind: "text",
            preview: preview(text),
            hash: Some(text_hash(text)),
            thumb: None,
            ts: 1,
        }
    }

    #[test]
    fn thumbnails_fit_without_upscaling() {
        assert_eq!(fit(1920, 1080, 224, 128), (224, 126));
        assert_eq!(fit(100, 50, 224, 128), (100, 50));
        assert_eq!(fit(10, 4000, 224, 128), (1, 128));
        assert_eq!(fit(0, 10, 224, 128), (1, 1));
    }

    #[test]
    fn web_clips_read_as_plain_words() {
        let clip = "Version:0.9\r\nStartHTML:1\r\n<html><body><!--StartFragment--><p>Fish &amp; chips</p><ul><li>one</li><li>two</li></ul>&nbsp;<!--EndFragment--></body></html>";
        assert_eq!(html_text(clip), "Fish & chips one two");
        assert_eq!(
            html_text("<b>bo</b>ld, no markers<br>next"),
            "bold, no markers next"
        );
        assert_eq!(html_text("<img src=\"x.png\">"), "");
    }

    #[test]
    fn pinned_text_is_shown_once_on_top() {
        let pins = vec![Pin {
            id: "pin:1".into(),
            text: "hello".into(),
            at: 5,
        }];
        let history = vec![
            ("a".to_string(), entry("world")),
            ("b".to_string(), entry("hello")),
        ];
        let out = merge(&pins, &history);
        let ids: Vec<&str> = out.iter().map(|v| v["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["pin:1", "a"]);
        assert_eq!(out[0]["pinned"], true);
        assert_eq!(out[1]["pinned"], false);
    }

    #[test]
    fn previews_are_cut_but_pins_keep_everything() {
        let long = "x".repeat(PREVIEW_CHARS * 3);
        let pins = vec![Pin {
            id: "pin:1".into(),
            text: long.clone(),
            at: 5,
        }];
        let out = merge(&pins, &[("a".to_string(), entry(&long))]);
        assert_eq!(out.len(), 1, "the long history copy is hidden by its pin");
        assert_eq!(
            out[0]["text"].as_str().unwrap().chars().count(),
            PREVIEW_CHARS
        );
    }

    #[test]
    fn pins_move_to_the_top_and_have_limits() {
        let mut list = Vec::new();
        add_pin(&mut list, "a".into(), 1).unwrap();
        add_pin(&mut list, "b".into(), 2).unwrap();
        add_pin(&mut list, "a".into(), 3).unwrap();
        assert_eq!(
            list.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert!(add_pin(&mut list, "  ".into(), 4).is_err());
        assert!(add_pin(&mut list, "y".repeat(MAX_PIN_BYTES + 1), 5).is_err());
        let mut full: Vec<Pin> = (0..MAX_PINS)
            .map(|i| Pin {
                id: format!("pin:{i}"),
                text: i.to_string(),
                at: i as u64,
            })
            .collect();
        assert!(add_pin(&mut full, "one more".into(), 9).is_err());
    }

    #[test]
    fn pins_are_encrypted_on_disk() {
        let dir = std::env::temp_dir().join(format!("glint-pins-test-{}", std::process::id()));
        let path = dir.join("clipboard-pins.bin");
        let list = vec![Pin {
            id: "pin:1".into(),
            text: "secret value 42".into(),
            at: 7,
        }];
        save_pins(&path, &list).unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert!(
            !raw.windows(6).any(|w| w == b"secret"),
            "the text must not be readable in the file"
        );
        assert_eq!(load_pins(&path), list);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(load_pins(&path).is_empty());
    }

    /// Exercises the real Windows history: copies a probe text, waits for the
    /// HistoryChanged event, uses, then deletes it, and restores the previous
    /// clipboard item. It changes the clipboard, hence ignored by default:
    /// `cargo test --lib clipboard -- --ignored`.
    #[test]
    #[ignore]
    fn live_history_round_trip() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        let probe = format!("glint clipboard probe {}", now_ms());
        let fired = Arc::new(AtomicBool::new(false));
        let (f, text) = (fired.clone(), probe.clone());
        // Sets the probe; the event must then arrive through the thread's message loop.
        let (before, token) = on_sta(move || {
            assert!(
                Clipboard::IsHistoryEnabled().unwrap(),
                "turn on the clipboard history first"
            );
            let before = history_items().unwrap().expect("history access denied");
            let token = Clipboard::HistoryChanged(&EventHandler::new(move |_, _| {
                f.store(true, Ordering::SeqCst);
                Ok(())
            }))
            .unwrap();
            set_text(&text).expect("SetContent");
            (
                before
                    .first()
                    .and_then(|i| i.Id().ok())
                    .map(|i| i.to_string()),
                token,
            )
        })
        .expect("clipboard thread");
        let mut found = None;
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(100));
            let p = probe.clone();
            found = on_sta(move || {
                history_items().unwrap().unwrap().into_iter().find_map(|i| {
                    let t = i.Content().and_then(|v| v.GetTextAsync()?.get()).ok()?;
                    (t == p).then(|| i.Id().unwrap().to_string())
                })
            })
            .flatten();
            if found.is_some() && fired.load(Ordering::SeqCst) {
                break;
            }
        }
        let id = found.expect("probe not in history");
        assert!(fired.load(Ordering::SeqCst), "HistoryChanged never fired");
        on_sta(move || {
            let _ = Clipboard::RemoveHistoryChanged(token);
            let item = find_item(&id).unwrap().unwrap();
            assert_eq!(read_entry(&item).unwrap().kind, "text");
            assert!(Clipboard::DeleteItemFromHistory(&item).unwrap());
            // Puts back what was on the clipboard before the test.
            if let Some(prev) = before.and_then(|b| find_item(&b).unwrap()) {
                assert_eq!(
                    Clipboard::SetHistoryItemAsContent(&prev).unwrap(),
                    SetStatus::Success
                );
            }
        })
        .expect("clipboard thread");
    }

    /// Reads every item of the real history (copy an image first to check
    /// thumbnails). Prints only the kinds, never the content.
    #[test]
    #[ignore]
    fn live_reads_every_item() {
        let kinds = on_sta(|| {
            read_history()
                .unwrap()
                .expect("history access denied")
                .into_iter()
                .map(|(_, e)| (e.kind, e.thumb.is_some()))
                .collect::<Vec<_>>()
        })
        .expect("clipboard thread");
        println!("{kinds:?}");
        for (kind, thumb) in kinds {
            assert_eq!(
                kind == "image",
                thumb,
                "images, and only images, have a thumbnail"
            );
        }
    }
}
