// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A mascot at rest, cut to what is drawn: for a preview of it.

use crate::life::Act;
use crate::pack::{self, Run};

pub struct Portrait {
    /// The pictures of `idle`, from the art's top left corner.
    frames: Vec<Vec<Run>>,
    fps: f32,
    width: u32,
    height: u32,
}

impl Portrait {
    /// `None` when the mascot's folder does not load.
    pub fn of(id: &str) -> Option<Self> {
        let pack = pack::load(id)
            .inspect_err(|e| log::warn!("mascot {id}: {e}"))
            .ok()?;
        let idle = pack.strip(Act::Idle);
        Some(Self::cut(idle.frames.clone(), idle.fps, pack.ground))
    }

    /// Without the room around the art, nor what is under the ground.
    fn cut(mut frames: Vec<Vec<Run>>, fps: f32, ground: u32) -> Self {
        for frame in &mut frames {
            frame.retain(|r| r.y <= ground);
        }
        let all = || frames.iter().flatten();
        let top = all().map(|r| r.y).min().unwrap_or(ground);
        let left = all().map(|r| r.x).min().unwrap_or(0);
        let right = all().map(|r| r.x + r.len).max().unwrap_or(left);
        for run in frames.iter_mut().flatten() {
            run.x -= left;
            run.y -= top;
        }
        Self {
            frames,
            fps,
            width: right - left,
            height: ground + 1 - top,
        }
    }

    /// Its width and height, in art pixels; its feet are at the bottom.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// The picture showing `seconds` in.
    pub fn frame(&self, seconds: f32) -> &[Run] {
        &self.frames[(seconds * self.fps) as usize % self.frames.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_cut_to_the_art() {
        let run = |x, y| Run {
            x,
            y,
            len: 2,
            color: Default::default(),
        };
        let frames = vec![vec![run(5, 9), run(7, 12)], vec![run(4, 10), run(4, 15)]];
        let art = Portrait::cut(frames, 2.0, 12);
        assert_eq!(art.size(), (5, 4));
        assert_eq!(art.frame(0.0), [run(1, 0), run(3, 3)]);
        assert_eq!(art.frame(0.5), [run(0, 1)]);
        assert_eq!(art.frame(1.0), art.frame(0.0));
    }

    #[test]
    fn every_built_in_mascot_has_one() {
        for (id, _) in pack::packs() {
            let (w, h) = Portrait::of(&id).expect(&id).size();
            assert!(w > 0 && h > 0, "{id}");
        }
    }
}
