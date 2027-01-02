//! The river, repainted every frame as the painter would: water can't be left standing in clay, so each
//! frame its moving parts are pressed again a little further on, over the ghost of the frame before. The
//! falls' face in long white presses moving down at the speed water reaches after a 1.8 m drop (about
//! 6 m/s); the churn at its foot dabbed fresh in new places; the slack water above sliding toward the lip
//! and the pool's foam lines drifting toward us.

use crate::board::{self, CHURN, FOOT, LIP, POOL, UPPER};
use crate::canvas::{Canvas, Dab, Rng, NX, NY};
use std::f32::consts::FRAC_PI_2;

/// The face's falling speed (cells a second: sqrt(2 g 1.8 m) = 5.9 m/s).
pub const FALL: f32 = 5.9 * board::M;
const STREAKS: usize = 110;

pub struct Water {
    rng: Rng,
    /// each streak on the face: where across, where it began its fall, how long, its colour's pick
    streaks: Vec<[f32; 4]>,
    /// how far the slack water and the pool have slid (cells)
    slide: f32,
}

impl Default for Water {
    fn default() -> Self {
        Self::new()
    }
}

impl Water {
    pub fn new() -> Water {
        let mut rng = Rng::new(58);
        let streaks = (0..STREAKS)
            .map(|_| {
                [
                    rng.range(0.0, NX as f32),
                    rng.range(0.0, 1.0),
                    rng.range(10.0, 24.0),
                    rng.unit(),
                ]
            })
            .collect();
        Water {
            rng,
            streaks,
            slide: 0.0,
        }
    }

    /// One frame's repainting, `t` seconds in; `churn` 0..1 is how hard the falls are working the pool
    /// (fish leaving and landing add to it). In two halves, so a frame's work can be spread.
    pub fn frame(&mut self, c: &mut Canvas, t: f32, churn: f32) {
        self.lay_back(c);
        self.face(c, t);
        self.pool(c, t, churn);
    }

    /// The slack water above and the falls' face.
    pub fn face(&mut self, c: &mut Canvas, t: f32) {
        let span = FOOT - LIP;
        // the face: each streak falls from the lip, speeding up, and starts again at the top
        for s in &mut self.streaks {
            let p = (s[1] + t * FALL / span * 0.8).fract();
            let y = LIP + 3.0 + span * p * p.sqrt();
            // the sheet parts under the rocks and closes again lower down
            let dry = p < 0.06 && board::ROCKS.iter().any(|(x, w)| (s[0] - x).abs() < w * 0.5);
            if dry {
                continue;
            }
            let col = if s[3] < 0.3 {
                board::SHADOW
            } else {
                board::WHITE
            };
            let d = Dab::new([s[0], y], [s[2] * (0.6 + p), 3.0], FRAC_PI_2, col)
                .cover(0.9)
                .seed(s[3] * 9.0);
            c.dab(&d);
        }
        // the slack water above slides toward the lip
        self.slide = t * 14.0;
        for k in 0..10 {
            let x = (k as f32 * 37.0 + self.slide * 0.4) % (NX as f32 + 40.0) - 20.0;
            let y = UPPER + 4.0 + ((k as f32 * 7.3 + self.slide * 0.3) % (LIP - UPPER - 8.0));
            c.dab(
                &Dab::new([x, y], [16.0, 1.0], 0.02, board::GLINT)
                    .cover(0.6)
                    .seed(k as f32),
            );
        }
    }

    /// The old frame's water laid back toward the scene, part of the way: its ghost stays (before `face`
    /// and `pool` press the new).
    pub fn lay_back(&mut self, c: &mut Canvas) {
        c.repaint_rows(UPPER as usize, (LIP - 2.0) as usize, 0.25);
        c.repaint_rows((LIP + 3.0) as usize, (FOOT + 2.0) as usize, 0.45);
        c.repaint_rows((FOOT + 2.0) as usize, NY, 0.3);
    }

    /// The churn at the foot and the pool coming on toward us.
    pub fn pool(&mut self, c: &mut Canvas, t: f32, churn: f32) {
        // the churn: new boils of foam each frame
        let boils = 26 + (40.0 * churn) as usize;
        for _ in 0..boils {
            let x = self.rng.range(-4.0, NX as f32 + 4.0);
            let y = self.rng.range(FOOT - 2.0, CHURN);
            let col = match (self.rng.unit() * 3.0) as u32 {
                0 => board::SHADOW,
                1 => board::WHITE,
                _ => board::FOAM,
            };
            let d = Dab::new(
                [x, y],
                [self.rng.range(3.0, 9.0), self.rng.range(2.0, 4.0)],
                self.rng.range(-0.3, 0.3),
                col,
            )
            .cover(0.8)
            .seed(self.rng.unit() * 9.0);
            c.dab(&d);
        }
        // the pool's foam flecks drift on toward us
        for k in 0..16 {
            let x = (k as f32 * 53.7) % NX as f32 + 8.0 * (t * 0.3 + k as f32).sin();
            let y = CHURN + ((k as f32 * 29.0 + self.slide * 1.6) % (NY as f32 - CHURN));
            let fade = 1.0 - (y - CHURN) / (NY as f32 - CHURN);
            let d = Dab::new(
                [x, y],
                [4.0 + 4.0 * (1.0 - fade), 1.2],
                0.15 * (k as f32).sin(),
                [0.70, 0.80, 0.80],
            )
            .cover(0.35 * fade + 0.1)
            .seed(k as f32);
            c.dab(&d);
        }
        // a few long drags of the finger down the pool, the way current pulls the clay
        for k in 0..4 {
            let x = self.rng.range(0.0, NX as f32);
            let y = self.rng.range(CHURN + 24.0, POOL);
            c.smear(
                [x, y],
                [x + self.rng.range(-3.0, 3.0), y + 10.0 + k as f32],
                2.0,
                0.35,
            );
        }
    }
}
