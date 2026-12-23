// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Pictures that come from services: covers, wallpapers, copied images, tray
//! icons. Windows decodes them, off the interface's thread, at the size they
//! are drawn; they are dropped when they leave the screen.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crate::screen::Shown;
use glint_platform::picture;
use gpui::{
    App, Bounds, Corners, IntoElement, Pixels, RenderImage, Styled, Window, canvas, point, px, size,
};

/// Where a picture is.
#[derive(Clone, Debug)]
pub enum Photo {
    /// A picture file's bytes: the same `Arc` is the same picture.
    Bytes(Arc<Vec<u8>>),
    /// A file, and when it last changed.
    File(String, Option<SystemTime>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    Bytes(usize),
    File(String, Option<SystemTime>),
}

impl Photo {
    fn key(&self) -> Key {
        match self {
            Photo::Bytes(b) => Key::Bytes(Arc::as_ptr(b) as usize),
            Photo::File(p, at) => Key::File(p.clone(), *at),
        }
    }

    fn read(&self, side: u32) -> Option<picture::Picture> {
        match self {
            Photo::Bytes(b) => picture::from_bytes(b, side),
            Photo::File(p, _) => picture::from_file(p, side),
        }
    }
}

enum State {
    Loading,
    Ready(Arc<RenderImage>),
    /// Not a picture.
    Failed,
}

struct Entry {
    state: State,
    /// Its longest side was made for this many px.
    side: u32,
    drawn: Instant,
    shown: Shown,
    /// Keeps the bytes where they are: their place is the key.
    _photo: Photo,
}

/// A picture not drawn for this long is dropped.
const KEPT: Duration = Duration::from_secs(2);

type Done = (Key, u32, Option<picture::Picture>);
static DONE: parking_lot::Mutex<Vec<Done>> = parking_lot::Mutex::new(Vec::new());

thread_local! {
    static PHOTOS: RefCell<HashMap<Key, Entry>> = RefCell::default();
    static GONE: RefCell<Vec<Arc<RenderImage>>> = RefCell::default();
    static SWEPT: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// How a picture fills its place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// All of the place, its edges cut.
    Cover,
    /// All of the picture.
    Contain,
}

/// A picture over its parent (absolute, full size), its corners rounded by
/// `radius`; nothing until it is decoded.
pub fn photo(photo: Photo, fit: Fit, radius: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| paint(&photo, fit, radius, bounds, window, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn paint(
    photo: &Photo,
    fit: Fit,
    radius: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    _: &mut App,
) {
    let (bw, bh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if bw < 1.0 || bh < 1.0 {
        return;
    }
    // A cover may be much wider than its place: room for 16/9 in a square.
    let room = if fit == Fit::Cover { 1.8 } else { 1.0 };
    let side = ((bw.max(bh) * window.scale_factor() * room) as u32).clamp(16, 1600);
    let Some(image) = ready(photo, side, window) else {
        return;
    };
    let pixels = image.size(0);
    let (w, h) = (pixels.width.0.max(1) as f32, pixels.height.0.max(1) as f32);
    let k = match fit {
        Fit::Cover => (bw / w).max(bh / h),
        Fit::Contain => (bw / w).min(bh / h),
    };
    let drawn = size(px(w * k), px(h * k));
    let at = point(
        bounds.center().x - drawn.width / 2.0,
        bounds.center().y - drawn.height / 2.0,
    );
    let place = Bounds::new(at, drawn);
    let clip = match fit {
        Fit::Cover => bounds,
        Fit::Contain => place,
    };
    // The corners are those of the part seen.
    if let Err(e) = window.paint_image(clip, place, Corners::all(px(radius)), image, 0, false) {
        log::debug!("photo: {e:#}");
    }
}

fn ready(photo: &Photo, side: u32, window: &Window) -> Option<Arc<RenderImage>> {
    take_done();
    let key = photo.key();
    PHOTOS.with_borrow_mut(|all| {
        if let Some(e) = all.get_mut(&key) {
            e.drawn = Instant::now();
            e.shown.mark(window);
            // Asked larger by much: made again, the old one shown meanwhile.
            if e.side * 5 < side * 4 && !matches!(e.state, State::Failed) {
                e.side = side;
                load(photo.clone(), key, side);
            }
            return match &e.state {
                State::Ready(i) => Some(i.clone()),
                _ => None,
            };
        }
        let mut shown = Shown::default();
        shown.mark(window);
        all.insert(
            key.clone(),
            Entry {
                state: State::Loading,
                side,
                drawn: Instant::now(),
                shown,
                _photo: photo.clone(),
            },
        );
        load(photo.clone(), key, side);
        None
    })
}

fn load(photo: Photo, key: Key, side: u32) {
    std::thread::spawn(move || {
        let read = photo.read(side);
        DONE.lock().push((key, side, read));
        glint_core::feed::changed();
    });
}

fn take_done() {
    for (key, side, read) in std::mem::take(&mut *DONE.lock()) {
        PHOTOS.with_borrow_mut(|all| {
            let Some(e) = all.get_mut(&key).filter(|e| e.side == side) else {
                return;
            };
            let new = match read.and_then(image) {
                Some(i) => State::Ready(i),
                None => State::Failed,
            };
            if let State::Ready(old) = std::mem::replace(&mut e.state, new) {
                GONE.with_borrow_mut(|g| g.push(old));
            }
        });
    }
}

fn image(p: picture::Picture) -> Option<Arc<RenderImage>> {
    let mut bgra = p.rgba;
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    let pixels = image::RgbaImage::from_raw(p.width, p.height, bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// Drops the pictures that left the screen (called now and then).
pub fn drop_unseen_photos(window: &mut Window, cx: &mut App) {
    take_done();
    let now = Instant::now();
    if SWEPT.get().is_some_and(|at| now - at < KEPT) {
        return;
    }
    SWEPT.set(Some(now));
    let mut gone = GONE.take();
    PHOTOS.with_borrow_mut(|all| {
        all.retain(|_, e| {
            if e.shown.on_screen() || now - e.drawn < KEPT {
                return true;
            }
            if let State::Ready(i) = &e.state {
                gone.push(i.clone());
            }
            false
        });
    });
    for image in gone {
        cx.drop_image(image, Some(window));
    }
}
