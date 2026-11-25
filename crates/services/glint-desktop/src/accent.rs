// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! "Accent from wallpaper": the most prominent vivid colour of the desktop's
//! picture, adjusted to stay readable (OLD/src-tauri/src/accent.rs,
//! OLD/src/lib/accentColor.ts). Everything stays on this PC.

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::picture;

use crate::wallpaper;

/// Longest side the picture is shrunk to before counting. Enough to find the
/// main colour (a smooth downscale averages small details away), and quick.
const SAMPLE: u32 = 48;
/// Below this chroma (max − min channel, 0–255) a pixel reads as grey.
const MIN_CHROMA: u8 = 28;
/// Darker than this (brightest channel) a pixel reads as black, whatever its hue.
const MIN_VALUE: u8 = 40;
/// Hue histogram resolution (10° per bin).
const HUE_BINS: usize = 36;
/// Fewer colourful pixels than this share of the picture: it has no colour to
/// give (black and white photo, grey gradient) and the chosen accent stays.
const MIN_COLORFUL: f64 = 0.03;

/// Follows a picture changed outside Glint (a slideshow, Settings).
static FEED: Feed<Option<[u8; 3]>> = Feed::new("accent", Duration::from_secs(60), || {
    Ok(wallpaper::shown_picture().and_then(|p| of_file(&p)))
});

/// The picture's colour. None: not known yet, or it has no clear colour (the
/// chosen accent is used).
pub fn wallpaper_accent(light: bool) -> Option<u32> {
    let colour: Arc<Option<[u8; 3]>> = FEED.get()?;
    Some(hex(readable((*colour)?, light)))
}

/// The picture changed: read it now.
pub(crate) fn refresh() {
    FEED.refresh();
}

fn of_file(path: &str) -> Option<[u8; 3]> {
    dominant(&picture::from_file(path, SAMPLE)?.rgba)
}

fn hex([r, g, b]: [u8; 3]) -> u32 {
    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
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
fn dominant(rgba: &[u8]) -> Option<[u8; 3]> {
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

// The accent is text and outlines on panels, and a fill under white glyphs: its
// relative luminance (WCAG) is kept in a band. Only the lightness moves (in
// OKLCH, so the hue seen stays); the chroma has a floor, so that a dusty
// picture still gives a vivid accent.

type Rgb = [f64; 3];

const WHITE: Rgb = [1.0, 1.0, 1.0];
/// The lightest dark surface the accent sits on (Clear Glass's panels).
const DARK_PANEL: [u8; 3] = [0x22, 0x22, 0x26];
/// Contrast with white, in the light style: least and most.
const LIGHT: (f64, f64) = (3.4, 7.0);
/// Least contrast with the dark panel, and of white on the accent.
const DARK: (f64, f64) = (3.6, 2.6);
/// Less chroma reads as grey.
const ACCENT_CHROMA: f64 = 0.11;

fn linear(c: [u8; 3]) -> Rgb {
    c.map(|c| {
        let v = f64::from(c) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn srgb(c: Rgb) -> [u8; 3] {
    c.map(|v| {
        let v = v.clamp(0.0, 1.0);
        let s = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round() as u8
    })
}

/// WCAG relative luminance, 0 (black) to 1.
fn luminance([r, g, b]: Rgb) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Lightness, chroma, hue (radians): Björn Ottosson's OKLab, in polar form.
fn to_oklch([r, g, b]: Rgb) -> (f64, f64, f64) {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let light = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
    let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
    (light, a.hypot(b), b.atan2(a))
}

fn oklch_to_linear(light: f64, chroma: f64, hue: f64) -> Rgb {
    let (a, b) = (chroma * hue.cos(), chroma * hue.sin());
    let l = (light + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (light - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (light - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
}

/// A colour out of gamut loses chroma, never its hue or lightness.
fn from_oklch(light: f64, chroma: f64, hue: f64) -> Rgb {
    let fits = |c: f64| {
        oklch_to_linear(light, c, hue)
            .iter()
            .all(|v| (-1e-4..=1.0 + 1e-4).contains(v))
    };
    let mut c = chroma;
    if !fits(c) {
        let (mut low, mut high) = (0.0, chroma);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            if fits(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        c = low;
    }
    oklch_to_linear(light, c, hue).map(|v| v.clamp(0.0, 1.0))
}

/// The luminances an accent may have.
fn band(light: bool) -> (f64, f64) {
    if light {
        let of = |ratio: f64| (luminance(WHITE) + 0.05) / ratio - 0.05;
        (of(LIGHT.1), of(LIGHT.0))
    } else {
        let least = DARK.0 * (luminance(linear(DARK_PANEL)) + 0.05) - 0.05;
        (least, (luminance(WHITE) + 0.05) / DARK.1 - 0.05)
    }
}

/// The colour, as light as the theme needs.
fn readable(colour: [u8; 3], light: bool) -> [u8; 3] {
    let (l, c, h) = to_oklch(linear(colour));
    let chroma = c.max(ACCENT_CHROMA);
    let (least, most) = band(light);
    let at = |l: f64| from_oklch(l, chroma, h);
    let y = luminance(at(l));
    if (least..=most).contains(&y) {
        return srgb(at(l));
    }
    // The closest lightness inside the band.
    let target = if y < least { least } else { most };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        if luminance(at(middle)) < target {
            low = middle;
        } else {
            high = middle;
        }
    }
    srgb(at(if y < least { high } else { low }))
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

    #[test]
    fn accents_stay_readable_in_both_themes() {
        for c in [
            [255, 255, 0],
            [10, 10, 60],
            [200, 30, 40],
            [120, 160, 130],
            [0, 220, 255],
        ] {
            for light in [true, false] {
                let (least, most) = band(light);
                let y = luminance(linear(readable(c, light)));
                // To the rounding of the channels.
                assert!(y > least - 0.01 && y < most + 0.01, "{c:?} {light}: {y}");
            }
        }
    }

    #[test]
    fn a_readable_colour_keeps_its_hue() {
        let c = readable([232, 116, 59], false);
        assert!(hue_gap(hue_of(c), hue_of([232, 116, 59])) < 8.0, "{c:?}");
    }

    #[test]
    fn no_picture_no_colour() {
        assert_eq!(of_file(r"C:\definitely\not\here.jpg"), None);
    }
}
