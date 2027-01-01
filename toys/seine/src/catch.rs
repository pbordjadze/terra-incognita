//! The catch's basins at the front and each pull's mark where it was made, painted with the rest of a
//! drawing (scene.rs).

use crate::brush::Brush;
use crate::figures::{self, SEAT, WRAPS};
use crate::game::{self, hash, Phase, Pull};

const BASINS_N: usize = game::BASINS as usize;
/// A woman's walk between up the beach (off the glass) and her basin, her lifting or setting it down, and
/// how far apart they come (s); where up the beach they come from (m), and her stride (s).
const WALK: f64 = 1.4;
const LIFT: f64 = 0.4;
const EVERY: f64 = 0.22;
const Z_OFF: f32 = -11.4;
const STRIDE: f32 = 0.55;

/// Where a basin is now.
#[derive(Clone, Copy)]
enum Carry {
    None,
    /// on the sand: full or not
    Ground(bool),
    /// a woman bringing or taking it: where she is, her stride, how far up it is (0 on the sand, 1 on her
    /// head; on the sand she has yet to lift it or has set it down), whether it is full
    Woman {
        x: f32,
        z: f32,
        step: f32,
        lift: f32,
        full: bool,
    },
}
use crate::scene::{with_a, Frame, SILVER};

impl Frame<'_> {
    /// The twelve basins at the front, and the market women who bring them and carry them off: brought
    /// down empty on their heads as the bag comes up the sand, set down and filled one by one as the catch
    /// comes in, and carried off full to market as the canoe takes the next net out, so the sand is clear
    /// while it is hauled. Read from the shared haul's phase and clock alone, so both phones agree.
    pub(crate) fn basins(&self, b: &mut Brush) {
        let l = &self.lay;
        // (far to near: what is nearer is drawn over)
        let mut seen: [(f32, usize, Carry); BASINS_N] = [(0.0, 0, Carry::None); BASINS_N];
        for (k, s) in seen.iter_mut().enumerate() {
            let c = self.carry(k);
            let z = match c {
                Carry::Ground(_) => l.basin(k).1,
                Carry::Woman { z, .. } => z - 0.01,
                Carry::None => f32::MAX,
            };
            *s = (z, k, c);
        }
        seen.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, k, c) in seen {
            let (bx, bz) = l.basin(k);
            match c {
                Carry::None => {}
                Carry::Ground(full) => {
                    let m = l.m(bz);
                    self.pan(b, l.at(bx, bz), m, k, full, true);
                }
                Carry::Woman {
                    x,
                    z,
                    step,
                    lift,
                    full,
                } => {
                    let m = l.m(z);
                    let g = l.at(bx, bz);
                    let gm = l.m(bz);
                    if lift < 0.01 {
                        // the pan on the sand, she beside it or walking from it
                        self.pan(b, g, gm, k, full, true);
                        figures::woman(b, l.at(x, z), m, step, WRAPS[k % WRAPS.len()], 0.0);
                        continue;
                    }
                    let top = figures::woman(b, l.at(x, z), m, step, WRAPS[k % WRAPS.len()], lift);
                    let head = [top[0], top[1] + 0.06 * m];
                    let at = [
                        g[0] + (head[0] - g[0]) * lift,
                        g[1] + (head[1] - g[1]) * lift,
                    ];
                    self.pan(b, at, gm + (m - gm) * lift, k, full, false);
                }
            }
        }
    }

    /// Where basin `k` is: on the sand (full or empty), on a woman's head or beside her as she lifts it
    /// or sets it down, or gone to market.
    fn carry(&self, k: usize) -> Carry {
        let g = self.g;
        let n = usize::from(game::BASINS);
        let (bx, bz) = self.lay.basin(k);
        // the procession's clock for her, and whether she takes it away (else brings it)
        let (s, away, full) = match g.ph {
            Phase::Haul => return Carry::None,
            Phase::Set if g.n == 0 => return Carry::None,
            // the nearest first, so none walks back through a full pan
            Phase::Set => (g.c - (n - 1 - k) as f64 * EVERY, true, (k as u8) < g.last),
            Phase::Beach => (g.c - k as f64 * EVERY, false, false),
            Phase::Catch => (
                g.c + game::BEACH - k as f64 * EVERY,
                false,
                (k as u8) < g.filled(),
            ),
        };
        let there = if away {
            Carry::Ground(full)
        } else {
            Carry::None
        };
        let after = if away {
            Carry::None
        } else {
            Carry::Ground(full)
        };
        if s < 0.0 {
            return there;
        }
        if s >= 2.0 * WALK + LIFT {
            return after;
        }
        let side = if k % 4 < 2 { -0.42 } else { 0.42 };
        let x = bx + side;
        let walking = |u: f64| -> (f32, f32) {
            let u = u.clamp(0.0, 1.0) as f32;
            let e = u * u * (3.0 - 2.0 * u);
            (Z_OFF + (bz - Z_OFF) * e, (u * WALK as f32 / STRIDE).fract())
        };
        let (z, step, lift) = if s < WALK {
            // walking down from up the beach: to the pan on the sand, or with it on her head
            let (z, st) = walking(s / WALK);
            (z, st, if away { 0.0 } else { 1.0 })
        } else if s < WALK + LIFT {
            let u = ((s - WALK) / LIFT) as f32;
            (bz, 0.0, if away { u } else { 1.0 - u })
        } else {
            // and back up the beach: with it to market, or leaving it on the sand
            let (z, st) = walking(1.0 - (s - WALK - LIFT) / WALK);
            (z, st, if away { 1.0 } else { 0.0 })
        };
        Carry::Woman {
            x,
            z,
            step,
            lift,
            full,
        }
    }

    /// A round aluminium headpan at `c` (`m` pixels a metre), full of fish or empty.
    fn pan(&self, b: &mut Brush, c: [f32; 2], m: f32, k: usize, full: bool, shadow: bool) {
        let r = 0.3 * m;
        let ink = (0.014 * m).max(0.6);
        // seen from up the beach: its shadow, the outside of its near wall below the rim, the rolled rim
        // drawn round in the line, and inside it the bowl's depth, the far wall in shade and the floor
        // catching the sky
        if shadow {
            b.dab(
                [c[0] - r * 0.6, c[1] + r * 0.4],
                [c[0] + r * 0.95, c[1] + r * 0.45],
                r * 0.45,
                [0.30, 0.16, 0.08, 0.35],
            );
        }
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
        if full {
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
