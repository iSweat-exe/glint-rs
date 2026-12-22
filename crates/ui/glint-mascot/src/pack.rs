// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A mascot is a folder: `mascot.json` and one PNG strip per animation, one
//! image pixel per art pixel. Some come with Glint (`assets/mascots/` of
//! glint-assets), the others from the user's `%APPDATA%\Glint\mascots\`.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui::{AssetSource, Rgba};
use serde::Deserialize;

use crate::life::Act;

/// The largest cell, px: a mascot is small.
const MAX_CELL: u32 = 64;
/// The longest strip.
const MAX_FRAMES: u32 = 200;

#[derive(Deserialize)]
struct Manifest {
    name: String,
    /// The width and height of one frame.
    cell: [u32; 2],
    /// The row the feet stand on.
    ground: u32,
    animations: HashMap<String, Animation>,
    /// Animations of its own, played now and then between two walks.
    #[serde(default)]
    pauses: Vec<String>,
    /// The side its pictures look to; drawn in profile, it is turned round
    /// when it walks the other way.
    #[serde(default)]
    faces: Option<Side>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Side {
    Left,
    Right,
}

#[derive(Deserialize)]
struct Animation {
    fps: f32,
}

/// Pixels of one colour in a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Run {
    pub x: u32,
    pub y: u32,
    pub len: u32,
    pub color: Rgba,
}

pub(crate) struct Strip {
    pub fps: f32,
    pub frames: Vec<Vec<Run>>,
}

pub(crate) struct Pack {
    pub cell: (u32, u32),
    pub ground: u32,
    /// How high it stands, from its feet: the first picture of `idle`.
    pub tall: u32,
    pub faces: Option<Side>,
    /// How many breaks it has: `Act::Pause(0..pauses)`.
    pub pauses: u8,
    /// Only what the folder has; `idle` always.
    strips: HashMap<Act, Strip>,
}

impl Pack {
    /// The strip for an act, `idle`'s when the mascot has none.
    pub fn strip(&self, act: Act) -> &Strip {
        self.strips.get(&act).unwrap_or(&self.strips[&Act::Idle])
    }

    pub fn has(&self, act: Act) -> bool {
        self.strips.contains_key(&act)
    }

    /// Whether its pictures are to be turned round, going `left` or not.
    pub fn turned(&self, left: bool) -> bool {
        self.faces.is_some_and(|side| left != (side == Side::Left))
    }
}

/// A frame `width` px wide, seen in a mirror.
pub(crate) fn mirror(runs: &mut [Run], width: u32) {
    for run in runs {
        run.x = width - run.x - run.len;
    }
}

/// Where the user's mascots go.
pub fn user_folder() -> Option<PathBuf> {
    Some(glint_core::paths::config_dir()?.join("mascots"))
}

/// A file of a mascot: the user's folder first.
fn read(id: &str, file: &str) -> Option<Vec<u8>> {
    let user = user_folder().map(|f| f.join(id).join(file));
    if let Some(bytes) = user.and_then(|p| std::fs::read(p).ok()) {
        return Some(bytes);
    }
    let path = format!("mascots/{id}/{file}");
    glint_assets::Assets
        .load(&path)
        .ok()
        .flatten()
        .map(|b| b.into_owned())
}

/// The mascots there are: (folder, name), by name.
pub fn packs() -> Vec<(String, String)> {
    let mut ids: Vec<String> = glint_assets::Assets
        .list("mascots/")
        .unwrap_or_default()
        .iter()
        .filter_map(|p| p.strip_prefix("mascots/")?.strip_suffix("/mascot.json"))
        .map(str::to_owned)
        .collect();
    if let Some(Ok(folders)) = user_folder().map(std::fs::read_dir) {
        ids.extend(
            folders
                .flatten()
                .filter(|f| f.path().join("mascot.json").is_file())
                .map(|f| f.file_name().to_string_lossy().into_owned()),
        );
    }
    ids.sort();
    ids.dedup();
    let mut out: Vec<(String, String)> = ids
        .into_iter()
        .filter_map(|id| {
            let manifest: Manifest = serde_json::from_slice(&read(&id, "mascot.json")?).ok()?;
            Some((id, manifest.name))
        })
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

/// A strip's frames, as runs of pixels.
fn frames(png: &[u8], (w, h): (u32, u32)) -> Result<Vec<Vec<Run>>, String> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(png), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_CELL * MAX_FRAMES);
    limits.max_image_height = Some(MAX_CELL);
    reader.limits(limits);
    let strip = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
    if strip.height() != h || strip.width() < w || strip.width() % w != 0 {
        return Err(format!("not a strip of {w}x{h} frames"));
    }
    Ok((0..strip.width() / w)
        .map(|i| {
            let mut runs: Vec<Run> = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let [r, g, b, a] = strip.get_pixel(i * w + x, y).0;
                    if a == 0 {
                        continue;
                    }
                    let f = |v: u8| f32::from(v) / 255.0;
                    let color = Rgba {
                        r: f(r),
                        g: f(g),
                        b: f(b),
                        a: f(a),
                    };
                    match runs.last_mut() {
                        Some(run) if run.y == y && run.x + run.len == x && run.color == color => {
                            run.len += 1;
                        }
                        _ => runs.push(Run {
                            x,
                            y,
                            len: 1,
                            color,
                        }),
                    }
                }
            }
            runs
        })
        .collect())
}

pub(crate) fn load(id: &str) -> Result<Pack, String> {
    // A folder's name, never a path.
    if id.is_empty() || id.contains(['/', '\\', ':', '.']) {
        return Err("not a mascot's name".into());
    }
    let json = read(id, "mascot.json").ok_or("no mascot.json")?;
    let manifest: Manifest = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
    let [w, h] = manifest.cell;
    if !(1..=MAX_CELL).contains(&w) || !(1..=MAX_CELL).contains(&h) || manifest.ground >= h {
        return Err("a cell of 1 to 64 px, with the ground inside".into());
    }
    let strip = |name: &str| -> Result<Option<Strip>, String> {
        let Some(animation) = manifest.animations.get(name) else {
            return Ok(None);
        };
        // A file of this folder, never a path.
        if name.contains(['/', '\\', ':', '.']) {
            return Err(format!("{name}: not an animation's name"));
        }
        let png = read(id, &format!("{name}.png")).ok_or(format!("no {name}.png"))?;
        let frames = frames(&png, (w, h)).map_err(|e| format!("{name}.png: {e}"))?;
        let fps = animation.fps.clamp(0.5, 30.0);
        Ok(Some(Strip { fps, frames }))
    };
    let mut strips = HashMap::new();
    for act in Act::BASE {
        if let Some(found) = strip(act.name())? {
            strips.insert(act, found);
        }
    }
    let mut pauses = 0u8;
    for name in manifest.pauses.iter().take(32) {
        if let Some(found) = strip(name)? {
            strips.insert(Act::Pause(pauses), found);
            pauses += 1;
        }
    }
    if !strips.contains_key(&Act::Idle) {
        return Err("no idle animation".into());
    }
    let head = strips[&Act::Idle].frames[0].iter().map(|r| r.y).min();
    Ok(Pack {
        cell: (w, h),
        ground: manifest.ground,
        tall: (manifest.ground + 1).saturating_sub(head.unwrap_or(0)),
        faces: manifest.faces,
        pauses,
        strips,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_mascot_is_complete() {
        let pack = load("clawd").expect("clawd");
        assert_eq!(pack.pauses, 6);
        for act in Act::BASE.into_iter().chain((0..6).map(Act::Pause)) {
            assert!(pack.has(act), "{act:?}");
            assert!(pack.strip(act).frames.iter().all(|f| !f.is_empty()));
        }
        assert!(
            packs()
                .iter()
                .any(|(id, name)| id == "clawd" && name == "Clawd")
        );
    }

    #[test]
    fn every_built_in_mascot_loads() {
        let all = packs();
        assert!(all.len() >= 8);
        for (id, _) in all {
            let pack = load(&id).expect(&id);
            assert!((1..=pack.cell.1).contains(&pack.tall), "{id}");
            assert!(pack.has(Act::Idle), "{id}");
        }
        assert_eq!(load("clawd").expect("clawd").tall, 10);
    }

    #[test]
    fn a_profile_is_turned_round_to_walk_the_other_way() {
        let wolf = load("wolf").expect("wolf");
        assert!(wolf.turned(true) && !wolf.turned(false));
        assert!(!load("clawd").expect("clawd").turned(true));
        let color = Rgba::default();
        let mut runs = [Run {
            x: 1,
            y: 0,
            len: 3,
            color,
        }];
        mirror(&mut runs, 16);
        assert_eq!(runs[0].x, 12);
    }

    #[test]
    fn a_name_is_not_a_path() {
        assert!(load("../clawd").is_err());
        assert!(load("").is_err());
    }
}
