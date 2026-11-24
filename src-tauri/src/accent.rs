//! "Accent from wallpaper": the most prominent vivid colour of a picture.
//!
//! Any picture works: a data URL (the desktop preview from `wallpaper_current`,
//! a Wallpaper Engine preview, PNG, JPEG, GIF, BMP...) or a file path. Windows'
//! own decoders (WIC) read it and shrink it to a few thousand pixels, then a
//! hue histogram weighted by chroma picks the colour. Everything stays on this
//! PC. The page adjusts the colour for contrast (src/lib/accentColor.ts), so
//! this side only answers "which colour is this picture about".

use std::hash::{Hash, Hasher};

use parking_lot::Mutex;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, GUID_WICPixelFormat32bppRGBA,
    IWICBitmapDecoder, IWICBitmapSource, IWICFormatConverter, IWICImagingFactory, IWICPalette,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::core::{GUID, Interface};

use crate::win;

/// Longest side the picture is shrunk to before counting. Enough to find the
/// main colour (a smooth downscale averages small details away) and quick.
const SAMPLE: u32 = 48;
/// Below this chroma (max − min channel, 0–255) a pixel reads as grey.
const MIN_CHROMA: u8 = 28;
/// Darker than this (brightest channel) a pixel reads as black, whatever its hue.
const MIN_VALUE: u8 = 40;
/// Hue histogram resolution (10° per bin).
const HUE_BINS: usize = 36;
/// Fewer colourful pixels than this share of the picture: it has no colour to
/// give (black and white photo, grey gradient) and the page keeps the user's accent.
const MIN_COLORFUL: f64 = 0.03;

/// The accent of a picture as `#rrggbb`, or None when it has no clear colour.
/// `source`: a data URL or a file path; missing: the current desktop picture.
#[tauri::command]
pub async fn wallpaper_accent(source: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let source = match source {
            Some(s) => s,
            None => crate::controls::wallpaper_preview()?,
        };
        accent_of(&source)
    })
    .await
    .ok()
    .flatten()
}

/// `accent_from` with the last answer kept: the page asks every minute and the
/// picture rarely changes, so most calls cost one hash of the source.
fn accent_of(source: &str) -> Option<String> {
    type Memo = Option<(u64, Option<String>)>;
    static LAST: Mutex<Memo> = Mutex::new(None);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut h);
    let key = h.finish();
    if let Some((at, hex)) = LAST.lock().as_ref()
        && *at == key
    {
        return hex.clone();
    }
    let hex = accent_from(source);
    *LAST.lock() = Some((key, hex.clone()));
    hex
}

fn accent_from(source: &str) -> Option<String> {
    let rgba = match source.strip_prefix("data:") {
        Some(rest) => sample_bytes(&data_url_bytes(rest)?),
        None => sample_file(source),
    }?;
    dominant(&rgba).map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// The bytes of a base64 data URL (after its `data:`), whatever its type.
fn data_url_bytes(rest: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let (meta, payload) = rest.split_once(',')?;
    if !meta.ends_with(";base64") {
        return None;
    }
    base64::engine::general_purpose::STANDARD
        .decode(payload.trim())
        .ok()
}

fn factory() -> Option<IWICImagingFactory> {
    unsafe {
        // spawn_blocking threads may not have COM yet; a second call is harmless.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()
    }
}

fn sample_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    let wic = factory()?;
    unsafe {
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = wic
            .CreateDecoderFromStream(
                &stream,
                std::ptr::null::<GUID>(),
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        sample(&wic, &decoder)
    }
}

fn sample_file(path: &str) -> Option<Vec<u8>> {
    let wic = factory()?;
    let wpath = win::wide(path);
    unsafe {
        let decoder = wic
            .CreateDecoderFromFilename(
                win::pcwstr(&wpath),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        sample(&wic, &decoder)
    }
}

/// The first frame (a GIF's first picture) as straight RGBA, at most SAMPLE px a side.
unsafe fn sample(wic: &IWICImagingFactory, decoder: &IWICBitmapDecoder) -> Option<Vec<u8>> {
    unsafe {
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        let convert = |src: &IWICBitmapSource, to: &GUID| -> Option<IWICFormatConverter> {
            let c = wic.CreateFormatConverter().ok()?;
            c.Initialize(
                src,
                to,
                WICBitmapDitherTypeNone,
                None::<&IWICPalette>,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
            Some(c)
        };
        // The scaler takes WIC's native premultiplied BGRA (not indexed GIF frames)
        // and hands back whatever layout suits it, so the conversion to straight
        // RGBA comes last, where its output is guaranteed.
        let native = convert(&frame.cast().ok()?, &GUID_WICPixelFormat32bppPBGRA)?;
        let k = (SAMPLE as f64 / w.max(h) as f64).min(1.0);
        let (sw, sh) = (
            ((w as f64 * k).round() as u32).max(1),
            ((h as f64 * k).round() as u32).max(1),
        );
        let small = wic.CreateBitmapScaler().ok()?;
        small
            .Initialize(&native, sw, sh, WICBitmapInterpolationModeFant)
            .ok()?;
        let rgba = convert(&small.cast().ok()?, &GUID_WICPixelFormat32bppRGBA)?;
        let mut buf = vec![0u8; (sw * sh * 4) as usize];
        rgba.CopyPixels(std::ptr::null(), sw * 4, &mut buf).ok()?;
        Some(buf)
    }
}

/// Hue of an RGB colour in degrees (0..360), given its max channel and chroma (> 0).
fn hue(r: u8, g: u8, b: u8, max: u8, chroma: u8) -> f64 {
    let (r, g, b, c) = (r as f64, g as f64, b as f64, chroma as f64);
    let h = if max as f64 == r {
        ((g - b) / c).rem_euclid(6.0)
    } else if max as f64 == g {
        (b - r) / c + 2.0
    } else {
        (r - g) / c + 4.0
    };
    h * 60.0
}

/// The picture's main vivid colour, from straight RGBA pixels.
///
/// Every colourful pixel votes for its hue, weighted by chroma squared: a wide
/// muted sky still beats a small bright flower (area counts), but grey, black
/// and white pixels never vote, and among similar areas the vivid one wins.
/// The winning hue (with its two neighbours, so a colour split across a bin
/// edge is not undercounted) is then averaged back into one RGB colour.
pub fn dominant(rgba: &[u8]) -> Option<[u8; 3]> {
    let mut bins = [0f64; HUE_BINS];
    let mut votes: Vec<(usize, f64, [u8; 3])> = Vec::new();
    let mut seen = 0usize;
    for px in rgba.as_chunks::<4>().0 {
        if px[3] < 128 {
            continue; // transparent: not part of the picture
        }
        seen += 1;
        let (r, g, b) = (px[0], px[1], px[2]);
        let max = r.max(g).max(b);
        let chroma = max - r.min(g).min(b);
        if chroma < MIN_CHROMA || max < MIN_VALUE {
            continue;
        }
        let bin =
            ((hue(r, g, b, max, chroma) / 360.0 * HUE_BINS as f64) as usize).min(HUE_BINS - 1);
        let weight = (chroma as f64).powi(2);
        bins[bin] += weight;
        votes.push((bin, weight, [r, g, b]));
    }
    if seen == 0 || (votes.len() as f64) < seen as f64 * MIN_COLORFUL {
        return None;
    }
    let around = |i: usize| {
        bins[(i + HUE_BINS - 1) % HUE_BINS] * 0.5 + bins[i] + bins[(i + 1) % HUE_BINS] * 0.5
    };
    let peak = (0..HUE_BINS).max_by(|&a, &b| around(a).total_cmp(&around(b)))?;
    let near = |bin: usize| {
        let d = bin.abs_diff(peak);
        d.min(HUE_BINS - d) <= 1
    };
    let (mut sum, mut total) = ([0f64; 3], 0f64);
    for (_, w, rgb) in votes.iter().filter(|v| near(v.0)) {
        for (s, c) in sum.iter_mut().zip(rgb) {
            *s += *c as f64 * w;
        }
        total += w;
    }
    (total > 0.0).then(|| sum.map(|s| (s / total).round().clamp(0.0, 255.0) as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An RGBA picture made of (colour, pixel count) runs.
    fn picture(runs: &[([u8; 3], usize)]) -> Vec<u8> {
        runs.iter()
            .flat_map(|&(c, n)| std::iter::repeat_n([c[0], c[1], c[2], 255], n).flatten())
            .collect()
    }

    fn hue_of(c: [u8; 3]) -> f64 {
        let max = c[0].max(c[1]).max(c[2]);
        hue(c[0], c[1], c[2], max, max - c[0].min(c[1]).min(c[2]))
    }

    fn hue_gap(a: f64, b: f64) -> f64 {
        let d = (a - b).abs() % 360.0;
        d.min(360.0 - d)
    }

    #[test]
    fn a_single_colour_comes_back() {
        assert_eq!(
            dominant(&picture(&[([20, 110, 220], 400)])),
            Some([20, 110, 220])
        );
    }

    #[test]
    fn grey_black_and_white_have_no_colour() {
        assert_eq!(
            dominant(&picture(&[
                ([128, 128, 128], 300),
                ([0, 0, 0], 300),
                ([255, 255, 255], 300)
            ])),
            None
        );
        // A trace of colour is not enough either.
        assert_eq!(
            dominant(&picture(&[([128, 128, 128], 990), ([255, 0, 0], 10)])),
            None
        );
    }

    #[test]
    fn grey_does_not_dilute_the_colour() {
        let c = dominant(&picture(&[([90, 90, 90], 800), ([230, 40, 40], 200)])).unwrap();
        assert_eq!(c, [230, 40, 40]);
    }

    #[test]
    fn a_wide_muted_area_beats_a_small_vivid_one() {
        // Sky over most of the picture, a small red flower.
        let c = dominant(&picture(&[([70, 110, 170], 700), ([235, 30, 40], 40)])).unwrap();
        assert!(hue_gap(hue_of(c), hue_of([70, 110, 170])) < 15.0, "{c:?}");
    }

    #[test]
    fn among_equal_areas_the_vivid_one_wins() {
        let c = dominant(&picture(&[([150, 120, 100], 500), ([20, 200, 90], 500)])).unwrap();
        assert!(hue_gap(hue_of(c), hue_of([20, 200, 90])) < 10.0, "{c:?}");
    }

    #[test]
    fn reds_either_side_of_zero_count_together() {
        // 355° and 5°: one red, split across the wrap of the hue circle.
        let c = dominant(&picture(&[
            ([220, 20, 40], 300),
            ([220, 40, 20], 300),
            ([30, 160, 60], 400),
        ]))
        .unwrap();
        assert!(hue_gap(hue_of(c), 0.0) < 10.0, "{c:?}");
    }

    #[test]
    fn transparent_pixels_are_ignored() {
        let mut px = picture(&[([240, 140, 20], 100)]);
        px.extend(std::iter::repeat_n([20, 60, 240, 0], 900).flatten());
        assert_eq!(dominant(&px), Some([240, 140, 20]));
    }

    #[test]
    fn dark_pixels_do_not_vote() {
        // Very dark navy covers most of it, but reads as black.
        let c = dominant(&picture(&[([0, 0, 35], 900), ([250, 200, 20], 100)])).unwrap();
        assert_eq!(c, [250, 200, 20]);
    }

    fn png_data_url(w: u32, h: u32, rgb: [u8; 3]) -> String {
        use base64::Engine;
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().unwrap();
            let px: Vec<u8> = std::iter::repeat_n(rgb, (w * h) as usize)
                .flatten()
                .collect();
            wr.write_image_data(&px).unwrap();
        }
        format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(out)
        )
    }

    #[test]
    fn reads_a_data_url_through_windows_decoders() {
        // Larger than SAMPLE, so the downscale runs too.
        assert_eq!(
            accent_from(&png_data_url(300, 120, [200, 60, 160])).as_deref(),
            Some("#c83ca0")
        );
    }

    #[test]
    fn reads_a_file_path() {
        use base64::Engine;
        let url = png_data_url(64, 64, [30, 170, 120]);
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(url.split_once(',').unwrap().1)
            .unwrap();
        let path =
            std::env::temp_dir().join(format!("glint-accent-test-{}.png", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        let got = accent_from(path.to_str().unwrap());
        let _ = std::fs::remove_file(&path);
        assert_eq!(got.as_deref(), Some("#1eaa78"));
    }

    #[test]
    fn bad_sources_give_nothing() {
        assert_eq!(accent_from("data:image/png;base64,not base64!"), None);
        assert_eq!(accent_from("data:text/plain,hello"), None);
        assert_eq!(accent_from("data:image/png;base64,aGVsbG8="), None); // decodes, but is no picture
        assert_eq!(accent_from(r"C:\definitely\not\here.jpg"), None);
    }

    /// By hand, to see what this PC's wallpaper gives:
    /// `cargo test --lib accent::tests::this_desktop -- --ignored --nocapture`
    #[test]
    #[ignore = "reads this PC's wallpaper"]
    fn this_desktop() {
        let preview = crate::controls::wallpaper_preview();
        println!(
            "desktop accent: {:?}",
            preview.as_deref().and_then(accent_from)
        );
    }

    #[test]
    fn the_memo_answers_again_without_decoding() {
        let url = png_data_url(8, 8, [240, 120, 10]);
        assert_eq!(accent_of(&url).as_deref(), Some("#f0780a"));
        assert_eq!(accent_of(&url).as_deref(), Some("#f0780a"));
    }
}
