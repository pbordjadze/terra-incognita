//! The catch's basins at the front and each pull's mark where it was made, painted with the rest of a
//! drawing (scene.rs).

use crate::brush::Brush;
use crate::figures::SEAT;
use crate::game::{self, hash, Pull};
use crate::scene::{with_a, Frame, SILVER};

impl Frame<'_> {
    /// The twelve basins at the front: empty while the net is out, filled one by one as the catch comes in.
    pub(crate) fn basins(&self, b: &mut Brush) {
        let l = &self.lay;
        let filled = self.g.filled();
        for k in 0..usize::from(game::BASINS) {
            let (x, z) = l.basin(k);
            let m = l.m(z);
            let c = l.at(x, z);
            let r = 0.3 * m;
            let ink = (0.014 * m).max(0.6);
            // a round aluminium headpan seen from up the beach: its shadow, the outside of its near wall
            // below the rim, the rolled rim drawn round in the line, and inside it the bowl's depth, the
            // far wall in shade and the floor catching the sky
            b.dab(
                [c[0] - r * 0.6, c[1] + r * 0.4],
                [c[0] + r * 0.95, c[1] + r * 0.45],
                r * 0.45,
                [0.30, 0.16, 0.08, 0.35],
            );
            b.form(
                [c[0] - r * 0.4, c[1] + r * 0.16],
                [c[0] + r * 0.4, c[1] + r * 0.16],
                [r * 0.46, r * 0.4],
                [0.58, 0.60, 0.62, 1.0],
                ink,
            );
            b.form(
                [c[0] - r * 0.47, c[1] - r * 0.1],
                [c[0] + r * 0.47, c[1] - r * 0.1],
                [r * 0.5, r * 0.5],
                [0.92, 0.92, 0.90, 1.0],
                ink,
            );
            b.fill(
                [c[0] - r * 0.4, c[1] - r * 0.12],
                [c[0] + r * 0.4, c[1] - r * 0.12],
                [r * 0.38, r * 0.38],
                [0.36, 0.38, 0.42, 1.0],
            );
            if (k as u8) < filled {
                // heaped with fish, silver, a few catching the sun as they flip
                let frame = (self.t * 12.0) as u32;
                b.dab(
                    [c[0] - r * 0.4, c[1] - r * 0.2],
                    [c[0] + r * 0.4, c[1] - r * 0.2],
                    r * 0.42,
                    SILVER,
                );
                for j in 0..7u32 {
                    let u = hash(j, k as u32, 41) - 0.5;
                    let q = [
                        c[0] + u * r * 1.1,
                        c[1] - r * (0.15 + 0.45 * hash(j, k as u32, 40)),
                    ];
                    let flip = hash(j, k as u32 ^ frame, 42) > 0.85;
                    let dir = if j % 2 == 0 { 1.0 } else { -1.0 };
                    crate::scene::fish(b, q, r * 0.7, u, dir, flip, (0.008 * m).max(0.4));
                }
            } else {
                // the empty floor, lit, below the far wall's shade
                b.fill(
                    [c[0] - r * 0.3, c[1] - r * 0.02],
                    [c[0] + r * 0.3, c[1] - r * 0.02],
                    [r * 0.27, r * 0.24],
                    [0.70, 0.74, 0.78, 1.0],
                );
            }
            b.dab(
                [c[0] - r * 0.75, c[1] - r * 0.3],
                [c[0] - r * 0.35, c[1] - r * 0.55],
                r * 0.07,
                [1.0, 1.0, 0.95, 0.85],
            );
        }
    }

    /// Each pull's mark where it was made: a burst of strokes from the hands in the puller's colour and sand
    /// kicked up at the feet; a slack pull a wriggle in the rope.
    pub(crate) fn marks(&self, b: &mut Brush) {
        for mk in &self.g.m {
            let age = (self.t - mk.t) as f32;
            if !(0.0..game::MARK as f32).contains(&age) {
                continue;
            }
            let (line, place) = game::place_of(mk.s);
            let h = self.hauler(line, place);
            let k = 1.0 - age / game::MARK as f32;
            let col = SEAT[usize::from(mk.s) % 4];
            let hand = h.hands();
            let m = h.m();
            let rope = h.rope_dir();
            let foot = h.foot_px();
            match mk.pull() {
                Some(Pull::Good) | Some(Pull::Near) => {
                    let n = if mk.pull() == Some(Pull::Good) { 5 } else { 3 };
                    for j in 0..n {
                        let ang = -1.1 + j as f32 * (2.2 / (n - 1) as f32) + std::f32::consts::PI;
                        let dir = [ang.cos() * -rope[0].signum(), ang.sin()];
                        let r0 = (0.18 + age * 0.6) * m;
                        let r1 = r0 + 0.28 * m * k;
                        let a = [hand[0] + dir[0] * r0, hand[1] + dir[1] * r0];
                        let c = [hand[0] + dir[0] * r1, hand[1] + dir[1] * r1];
                        b.flat(a, c, [0.05 * m * k + 0.5, 0.02 * m], with_a(col, k), 0.2);
                        b.line(a, c, 0.012 * m * k + 0.3, with_a([1.0, 1.0, 0.92, 1.0], k));
                    }
                    for j in 0..6u32 {
                        let u = hash(j, (mk.t * 100.0) as u32, 51) - 0.5;
                        let back = -rope[0].signum();
                        let p = [
                            foot[0] + back * (0.2 + age * 1.4 + u * 0.3) * m,
                            foot[1] - (age * 2.2 - age * age * 3.0 + 0.05 + u * 0.1) * m * 0.5,
                        ];
                        b.dab(
                            p,
                            [p[0] + 0.04 * m, p[1]],
                            0.035 * m * k + 0.4,
                            with_a([0.86, 0.68, 0.40, 1.0], k),
                        );
                    }
                }
                Some(Pull::Slack) => {
                    let prev = [hand[0] + rope[0] * 0.9 * m, hand[1] + rope[1] * 0.9 * m];
                    let mut a = hand;
                    for j in 1..=6 {
                        let f = j as f32 / 6.0;
                        let wob = (f * 9.0 + age * 20.0).sin() * 0.1 * m * k;
                        let c = [
                            hand[0] + (prev[0] - hand[0]) * f - rope[1] * wob,
                            hand[1]
                                + (prev[1] - hand[1]) * f
                                + rope[0] * wob
                                + 0.12 * m * k * (f * std::f32::consts::PI).sin(),
                        ];
                        b.line(a, c, 0.03 * m + 0.4, with_a(col, k));
                        a = c;
                    }
                }
                None => {
                    b.dab(
                        hand,
                        [hand[0], hand[1] - 0.1 * m],
                        0.06 * m * k + 0.4,
                        with_a(col, k * 0.8),
                    );
                }
            }
        }
    }
}
