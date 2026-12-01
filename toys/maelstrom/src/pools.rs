//! The whirlpools as the brush makes them out of the water itself: the board's own wet strokes pulled
//! round in torn, uneven arcs (a dry brush dragged through the paint, carrying it), each whirlpool drawn
//! out a little along the stream; where the spin pulls the surface down, a sunken funnel, its near wall
//! hidden in shadow and its far wall catching the sky; and on the strong ones a broken edge of foam. They
//! turn as fast as the water in them goes round, and shrink into the distance as everything does. And a
//! finger's rock: the water heaped white against it and its wake.

use crate::brush::{hash, mix, vary, Hand};
use crate::flow::{Flow, Rock, Vortex};
use crate::scene::{DEEP, FOAM};
use crate::view::Camera;
use std::f64::consts::TAU;

const SWIRL: [f32; 3] = [0.16, 0.30, 0.30];
const FUNNEL: [f32; 3] = [0.03, 0.07, 0.08];

pub fn paint(hand: &mut Hand, cam: &Camera, flow: &Flow, sky: [f32; 3], phase: u32) {
    let dip_on = flow.on[crate::flow::DIP];
    // the far ones first, so the near ones lie over them
    let mut order: Vec<usize> = (0..flow.vortices.len()).collect();
    order.sort_by(|&a, &b| {
        flow.vortices[b]
            .y
            .partial_cmp(&flow.vortices[a].y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for i in order {
        let v = &flow.vortices[i];
        let Some((c, k)) = cam.sea(v.x, v.y) else {
            continue;
        };
        let size = 2.6 * v.r * k;
        if size < 1.5 || c[0] < -size || c[0] > cam.size[0] + size || c[1] > cam.size[1] + size {
            continue;
        }
        let pool = Pool::new(v, cam, k, phase);
        pool.arms(hand);
        if pool.strength > 0.5 && size > 9.0 {
            pool.foam(hand);
        }
        if dip_on {
            pool.eye(hand, sky);
        }
    }
}

/// One whirlpool as the brush sees it this phase.
struct Pool<'a> {
    v: &'a Vortex,
    cam: &'a Camera,
    /// points per metre there
    k: f64,
    /// 0.15..1: the speed of its swirl against the race's
    strength: f32,
    /// which way it turns (+1 anticlockwise seen from above)
    sign: f64,
    /// drawn out along the stream, and a little askew
    stretch: f64,
    skew: f64,
    phase: u32,
}

impl<'a> Pool<'a> {
    fn new(v: &'a Vortex, cam: &'a Camera, k: f64, phase: u32) -> Pool<'a> {
        Pool {
            v,
            cam,
            k,
            strength: (v.swirl() / 4.0).clamp(0.15, 1.0) as f32,
            sign: v.g.signum(),
            stretch: 1.1 + 0.45 * hash(v.id, 91) as f64,
            skew: (hash(v.id, 92) as f64 - 0.5) * 0.7,
            phase,
        }
    }

    /// A point `rad` core radii out at angle `a` (from its turning), drawn out along the stream.
    fn at(&self, rad: f64, a: f64) -> Option<[f32; 2]> {
        let (c, s) = (a.cos(), a.sin());
        let (x, y) = (c / self.stretch.sqrt(), s * self.stretch);
        let (x, y) = (x + y * self.skew * 0.3, y + x * self.skew * 0.3);
        let r = rad * self.v.r;
        self.cam
            .sea(self.v.x + r * x, self.v.y + r * y)
            .map(|(p, _)| [p[0] as f32, p[1] as f32])
    }

    /// A spiral arc from `r0` to `r1` core radii, starting at `a0`, `turns` round, wound the way it spins.
    fn arc(&self, r0: f64, r1: f64, a0: f64, turns: f64) -> Vec<[f32; 2]> {
        let n = ((turns * 20.0).ceil() as usize).clamp(4, 22);
        (0..n)
            .filter_map(|j| {
                let u = j as f64 / (n - 1) as f64;
                let a = self.v.turn + a0 + self.sign * u * turns * TAU;
                self.at(r0 + (r1 - r0) * u, a)
            })
            .collect()
    }

    fn width(&self, f: f64) -> f32 {
        (self.v.r * self.k * f).clamp(1.2, 34.0) as f32
    }

    fn h(&self, salt: u32) -> f32 {
        hash(
            self.v.id.wrapping_mul(31).wrapping_add(salt),
            self.phase / 3,
        )
    }

    /// The water pulled round: the board's own strokes dragged in torn arcs that wind in toward the eye.
    fn arms(&self, hand: &mut Hand) {
        let s = self.strength as f64;
        let n = 3 + (s * 4.0) as u32;
        for a in 0..n {
            // torn: now and then an arm is missing this phase
            if self.h(a) < 0.18 {
                continue;
            }
            let r0 = 1.4 + 1.6 * s * (0.5 + 0.5 * hash(self.v.id, a + 40) as f64);
            let r1 = 0.35 + 0.5 * hash(self.v.id, a + 50) as f64;
            let a0 = a as f64 * 2.4 + hash(self.v.id, a + 60) as f64 * 1.5;
            let turns = 0.35 + 0.55 * s * (0.4 + 0.6 * hash(self.v.id, a + 70) as f64);
            let pts = self.arc(r0, r1, a0, turns);
            let tint = if a % 3 == 2 {
                mix(SWIRL, FOAM, 0.35 * self.strength)
            } else {
                mix(SWIRL, DEEP, 0.3)
            };
            let wd = self.width(0.55 + 0.6 * hash(self.v.id, a + 80) as f64);
            hand.smear(&pts, wd, tint, 0.8, 0.12 + 0.12 * self.strength);
        }
        // a dark seam where the water goes down, wound into the middle
        if s > 0.3 {
            let pts = self.arc(1.5, 0.25, self.h(9) as f64 * TAU, 0.8 + 0.4 * s);
            hand.smear(&pts, self.width(0.35), mix(SWIRL, DEEP, 0.7), 0.6, 0.35);
        }
    }

    /// Its edge of foam, broken: flecks of a dryish brush along part of the rim, going round with it.
    fn foam(&self, hand: &mut Hand) {
        let s = self.strength as f64;
        let flecks = 3 + (self.h(20) * 5.0) as u32;
        let side = hash(self.v.id, 21) as f64 * TAU;
        for f in 0..flecks {
            let a0 = side + f as f64 * (0.45 + 0.4 * hash(self.v.id, f + 22) as f64);
            let r = 1.7 + 0.9 * hash(self.v.id, f + 23) as f64 * s;
            let turns = 0.04 + 0.08 * hash(self.v.id ^ (self.phase / 2), f) as f64;
            let pts = self.arc(r, r * 0.92, a0, turns);
            hand.stroke(
                &pts,
                self.width(0.3 + 0.35 * hash(self.v.id, f + 24) as f64),
                vary(FOAM, hash(self.v.id ^ f, self.phase), 0.05),
                0.3 + 0.3 * self.strength,
                0.35,
            );
        }
        // foam drawn round and in, smeared into the water
        if s > 0.75 && self.h(25) < 0.7 {
            let pts = self.arc(2.0, 0.9, self.h(26) as f64 * TAU, 0.45);
            hand.smear(&pts, self.width(0.3), FOAM, 0.6, 0.45);
        }
    }

    /// The funnel: the surface pulled down into it, the near wall hidden in shadow, the far wall lit by
    /// the sky, the bottom out of sight.
    fn eye(&self, hand: &mut Hand, sky: [f32; 3]) {
        let deep = (self.v.dip() / 3.5).clamp(0.0, 1.0) as f32;
        if deep < 0.06 {
            return;
        }
        let d = deep as f64;
        // (an eye is never wider than the measured whirlpools' 10 m, however big the swirl round it)
        let rim = (0.55 + 0.35 * d).min(4.5 / self.v.r);
        // the near wall: a crescent of shadow on the side toward us, wound with the spin
        let near: Vec<[f32; 2]> = (0..9)
            .filter_map(|j| {
                let u = j as f64 / 8.0;
                let a = -std::f64::consts::FRAC_PI_2 + (u - 0.5) * 2.6 + self.sign * 0.3;
                self.at(rim * (0.95 - 0.25 * (u - 0.5).abs()), a)
            })
            .collect();
        hand.smear(&near, self.width(0.6 * rim), FUNNEL, 0.5, 0.2 + 0.2 * deep);
        // the throat: the dark dragged round and down, feathered into the water round it, and a thin
        // twist of a dark brush in it, worked wet into what is there
        let throat = self.arc(rim * 0.9, 0.12, self.h(30) as f64 * TAU, 0.7);
        hand.smear(
            &throat,
            self.width(0.7 * rim),
            FUNNEL,
            0.7,
            0.3 + 0.2 * deep,
        );
        let twist = self.arc(rim * 0.7, 0.05, self.h(32) as f64 * TAU, 0.8);
        hand.stroke(
            &twist,
            self.width(0.22 * rim),
            vary(mix(SWIRL, FUNNEL, 0.4 + 0.3 * deep), self.h(31), 0.05),
            0.6,
            0.6,
        );
        // the far wall, seen across the funnel, the sky on it
        let far: Vec<[f32; 2]> = (0..7)
            .filter_map(|j| {
                let u = j as f64 / 6.0;
                let a = std::f64::consts::FRAC_PI_2 + (u - 0.5) * 2.2;
                self.at(rim * 0.75, a)
            })
            .collect();
        hand.smear(
            &far,
            self.width(0.35 * rim),
            mix(SWIRL, sky, 0.6),
            0.4,
            0.2 + 0.3 * deep,
        );
    }
}

/// A finger in the water: a rock with the race heaped white against its face and torn off its sides in
/// two curling wakes.
pub fn rocks(hand: &mut Hand, cam: &Camera, rocks: &[Rock], phase: u32) {
    for (i, r) in rocks.iter().enumerate() {
        let Some((c, k)) = cam.sea(r.at[0], r.at[1]) else {
            continue;
        };
        let s = (r.past[0] * r.past[0] + r.past[1] * r.past[1]).sqrt();
        let (ex, ey) = if s > 0.2 {
            (r.past[0] / s, r.past[1] / s)
        } else {
            (0.0, 1.0)
        };
        let at = |along: f64, across: f64| {
            cam.sea(
                r.at[0] + ex * along - ey * across,
                r.at[1] + ey * along + ex * across,
            )
            .map(|(p, _)| [p[0] as f32, p[1] as f32])
        };
        let strength = (s / 8.0).clamp(0.25, 1.0);
        // heaped against its face: a horseshoe of foam
        let face: Vec<[f32; 2]> = (0..9)
            .filter_map(|j| {
                let a = (j as f64 / 8.0 - 0.5) * 3.4;
                at(-3.6 * a.cos() + 0.6, 3.6 * a.sin())
            })
            .collect();
        let w = (k * 2.2).clamp(3.0, 22.0) as f32;
        hand.stroke(
            &face,
            w,
            vary(FOAM, hash(i as u32, phase), 0.04),
            0.95,
            0.15,
        );
        // the wakes, torn into pieces, curling outward the further they go
        let len = 8.0 + 24.0 * strength;
        for side in [-1.0f64, 1.0] {
            for piece in 0..4u32 {
                let a0 = piece as f64 / 4.0;
                let a1 = a0 + 0.22;
                let pts: Vec<[f32; 2]> = (0..4)
                    .filter_map(|j| {
                        let u = a0 + (a1 - a0) * j as f64 / 3.0;
                        let along = u * len;
                        let across =
                            side * (2.0 + along * 0.5 + (u * 5.0 + phase as f64 * 0.7).sin() * 0.6);
                        at(along, across)
                    })
                    .collect();
                let h = hash(i as u32 * 7 + piece + (side > 0.0) as u32 * 3, phase);
                if h < 0.85 {
                    hand.stroke(
                        &pts,
                        w * (1.0 - 0.25 * piece as f32),
                        vary(FOAM, h, 0.06),
                        0.8,
                        0.3,
                    );
                }
            }
        }
        let rr = (k * 2.6).clamp(4.0, 28.0) as f32;
        hand.dab(
            [c[0] as f32, c[1] as f32],
            rr,
            vary(FOAM, hash(i as u32, phase ^ 5), 0.05),
            0.2,
        );
    }
}
