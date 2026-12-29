//! What goes on the stage glass over the dye, painted (`toy_kit::paint`): the reef's colonies in ink, their
//! polyps' bundles, the bundles and eggs as drops of tinted oil (each a lens on the projector, so a dark rim
//! and a bright eye), and the fish as black cut-outs laid on the glass and slid by hand.

use crate::reef::{Colony, UNITS};

use crate::water::{Fish, Kind, Water};
use toy_kit::paint::Painter;

const INK: [f32; 4] = [0.018, 0.02, 0.045, 0.97];
/// Each seat's colour, the same on every phone: its colony's light, its bundles, its oil (rose, gold, green,
/// orange). The first seat (alone, the reader) is rose.
pub const SEAT: [[f32; 3]; 4] = [
    [1.0, 0.36, 0.7],
    [1.0, 0.84, 0.22],
    [0.42, 0.95, 0.58],
    [1.0, 0.52, 0.2],
];
/// The same colours as dyes in the dish (cyan, magenta, yellow), for the oil and the water.
pub const TINT: [[f32; 3]; 4] = [
    [0.04, 1.35, 0.18],
    [0.0, 0.16, 1.45],
    [0.95, 0.04, 1.1],
    [0.0, 0.85, 1.35],
];
/// The reef's own colonies' oil: nearly clear, a little peach.
pub const REEF_TINT: [f32; 3] = [0.0, 0.14, 0.12];
const BACK_INK: [f32; 4] = [0.05, 0.055, 0.14, 0.72];
/// A fertilised egg: the lamp's light let through, white-gold.
const EMBRYO: [f32; 3] = [1.0, 0.95, 0.8];

/// A colony's colour now: its reader's, or the reef's own bundles' (pale, from `reef::HUES`).
pub fn colour(c: &Colony) -> [f32; 3] {
    match c.seat.or(c.was) {
        Some(s) => SEAT[s as usize % 4],
        None => {
            let h = c.hue;
            [0.6 + 0.4 * h[0], 0.6 + 0.4 * h[1], 0.6 + 0.4 * h[2]]
        }
    }
}

/// A colony's dye in the dish.
pub fn tint(c: &Colony) -> [f32; 3] {
    match c.seat {
        Some(s) => TINT[s as usize % 4],
        // (the reef's own: nearly clear, a little of its bundles' pink or salmon)
        None => [
            REEF_TINT[0],
            REEF_TINT[1] + 0.5 * (1.0 - c.hue[1]),
            REEF_TINT[2] + 0.4 * (1.0 - c.hue[2]),
        ],
    }
}

/// An egg met by sperm, flaring for a moment: where (pixels), the two colonies' colours, its age.
#[derive(Clone, Copy, Debug)]
pub struct Flare {
    pub at: [f32; 2],
    pub egg: [f32; 3],
    pub sperm: [f32; 3],
    pub age: f32,
}

pub const FLARE_S: f32 = 1.1;

pub struct Stage {
    /// pixels a point, and the target's size in pixels
    pub ppp: f32,
    pub size: [f32; 2],
    pub t: f32,
}

impl Stage {
    fn unit(&self) -> f32 {
        self.size[0] / UNITS
    }

    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [x * self.size[0], y * self.size[1]]
    }

    pub fn colony(&self, p: &mut Painter, c: &Colony, mine: bool) {
        let u = c.unit(self.size[0]);
        let foot = c.foot([self.size[0], self.size[1]]);
        let px = |q: [f32; 2]| [foot[0] + q[0] * u, foot[1] + q[1] * u];
        let ink = if c.back { BACK_INK } else { INK };
        for s in &c.segs {
            p.line(px(s.a), px(s.b), s.r * u, 0.9 * self.ppp, ink);
        }
        // a reader's colony: lit round its edge from behind, in the reader's colour; a friend's that left
        // fades back to the reef's; one being held breathes
        let lit = if c.seat.is_some() { 1.0 } else { c.leaving };
        if let Some(seat) = c.seat.or(c.was).filter(|_| lit > 0.0) {
            let s = SEAT[seat as usize % 4];
            let breath = if c.holding {
                0.25 + 0.25 * (self.t * 5.0).sin()
            } else {
                0.0
            };
            let a = (0.55 + 0.6 * c.glow + breath + if mine { 0.15 } else { 0.0 }) * lit
                / (c.segs.len() as f32).sqrt();
            for g in &c.segs {
                p.glow(
                    px(g.a),
                    px(g.b),
                    g.r * u,
                    (4.0 + 6.0 * c.glow) * self.ppp,
                    [s[0], s[1], s[2], a.min(0.9)],
                );
            }
            if c.holding || c.glow > 0.05 {
                let head = px([0.0, c.top() * 0.55]);
                let r = (c.top().abs() * 0.75 + 6.0) * u * (1.0 + 0.06 * (self.t * 5.0).sin());
                let w = (0.35 * c.glow + if c.holding { 0.3 } else { 0.0 }) * lit;
                p.glow_ring(
                    head,
                    r,
                    1.6 * self.ppp,
                    5.0 * self.ppp,
                    [s[0], s[1], s[2], w],
                );
            }
        }
        let set = c.set.clamp(0.0, 1.0);
        let h = colour(c);
        let dim = if c.back { 0.7 } else { 1.0 };
        for (i, q) in c.polyps.iter().enumerate() {
            let at = px(*q);
            if c.spawned && c.to_emit <= 0.0 {
                p.disc(at, 0.45 * u, 0.6 * self.ppp, [0.25, 0.22, 0.32, 0.6 * dim]);
                continue;
            }
            let wink = 0.85 + 0.15 * (self.t * 2.0 + i as f32 * 1.7).sin();
            let r = (0.5 + 0.9 * set) * u;
            let col = [
                0.35 + (h[0] - 0.35) * set,
                0.3 + (h[1] - 0.3) * set,
                0.42 + (h[2] - 0.42) * set,
                (0.7 + 0.25 * set) * dim,
            ];
            p.disc(at, r, 0.6 * self.ppp, col);
            if set > 0.05 {
                p.glow(
                    at,
                    at,
                    r * 0.6,
                    r * 1.6,
                    [h[0], h[1], h[2], 0.3 * set * wink * dim],
                );
            }
        }
    }

    /// The bundles and eggs, each in its colony's colour (`colours`, a colony each).
    pub fn drops(&self, p: &mut Painter, w: &Water, colours: &[[f32; 3]]) {
        let k = self.ppp;
        let of = |i: u8| colours.get(i as usize).copied().unwrap_or([1.0, 0.8, 0.8]);
        for d in &w.drops {
            let r = d.r * k * (1.0 - d.gone).max(0.0);
            if r < 0.3 {
                continue;
            }
            let at = self.at(d.x, d.y);
            let hue = of(d.from);
            match d.kind {
                Kind::Bundle => {
                    p.ring(at, r * 0.92, r * 0.36, 0.7 * k, [0.06, 0.02, 0.05, 0.7]);
                    p.disc(at, r * 0.78, 0.7 * k, [hue[0], hue[1], hue[2], 0.92]);
                    p.glow(
                        [at[0] - r * 0.3, at[1] - r * 0.32],
                        [at[0] - r * 0.3, at[1] - r * 0.32],
                        r * 0.18,
                        r * 0.3,
                        [1.0, 0.95, 0.9, 0.55],
                    );
                    p.glow(at, at, r, r * 1.8, [hue[0], hue[1], hue[2], 0.06]);
                }
                Kind::Egg => {
                    p.ring(at, r, r * 0.4, 0.6 * k, [0.08, 0.02, 0.06, 0.4]);
                    p.disc(at, r * 0.8, 0.6 * k, [hue[0], hue[1], hue[2], 0.7]);
                }
                Kind::Embryo => {
                    // the light let through the egg, ringed in its mother's colour and its father's
                    let tw = 0.7 + 0.3 * (self.t * 3.0 + d.phase * 4.0).sin();
                    let dad = of(d.by);
                    p.ring(
                        at,
                        r * 1.25,
                        r * 0.45,
                        0.6 * k,
                        [dad[0], dad[1], dad[2], 0.75],
                    );
                    p.disc(at, r * 0.95, 0.6 * k, [hue[0], hue[1], hue[2], 0.95]);
                    p.disc(
                        at,
                        r * 0.5,
                        0.6 * k,
                        [EMBRYO[0], EMBRYO[1], EMBRYO[2], 0.95],
                    );
                    p.glow(
                        at,
                        at,
                        r * 0.4,
                        r * 2.4,
                        [EMBRYO[0], EMBRYO[1], EMBRYO[2], 0.12 * tw],
                    );
                }
            }
        }
    }

    pub fn fish(&self, p: &mut Painter, f: &Fish) {
        let k = self.unit();
        let at = self.at(f.x, f.y);
        let dir = if f.vx >= 0.0 { 1.0 } else { -1.0 };
        let tilt = (f.vy / f.vx.abs().max(0.02)).clamp(-0.6, 0.6) * 0.5;
        let len = 17.0 * f.size * k;
        let deep = 4.6 * f.size * k * (1.0 + f.full * 0.2);
        let (c, s) = (tilt.cos(), tilt.sin());
        let along =
            |d: f32, up: f32| [at[0] + dir * (d * c - up * s), at[1] + d * s * dir + up * c];
        let soft = 0.8 * self.ppp;
        // the body: a damselfish's deep oval, cut as discs along its length
        for (u, r) in [
            (0.42, 0.42),
            (0.28, 0.8),
            (0.1, 1.0),
            (-0.08, 0.92),
            (-0.24, 0.66),
            (-0.36, 0.36),
        ] {
            p.disc(along(u * len, 0.0), r * deep, soft, INK);
        }
        let swish = (self.t * (5.0 + 9.0 * f.bite) + f.wander * 3.0).sin() * 0.18 + f.bite * 0.25;
        let peduncle = along(-0.4 * len, 0.0);
        let fin = len * 0.3;
        for side in [-1.0f32, 1.0] {
            let tip = along(-0.4 * len - fin, side * fin * 0.62 + swish * fin);
            p.line(peduncle, tip, 1.3 * f.size * k, soft, INK);
        }
        p.line(
            along(0.15 * len, -deep * 0.8),
            along(-0.3 * len, -deep * 0.55),
            1.4 * f.size * k,
            soft,
            INK,
        );
        p.line(
            along(0.0, deep * 0.8),
            along(-0.25 * len, deep * 0.5),
            1.1 * f.size * k,
            soft,
            INK,
        );
    }

    /// A finger pressed on the dish: the liquid spreads from under it in a ring.
    pub fn press(&self, p: &mut Painter, at: [f32; 2], age: f32, seat: u8) {
        let s = SEAT[seat as usize % 4];
        let r = (8.0 + age * 60.0) * self.ppp;
        let a = (0.6 * (1.0 - age / 1.2)).max(0.0);
        if a > 0.0 {
            p.glow_ring(at, r, 2.0 * self.ppp, 3.0 * self.ppp, [s[0], s[1], s[2], a]);
        }
    }
}

impl Stage {
    /// An egg fertilised: a flash of the lamp let through, ringed outward in the sperm's colony's colour,
    /// over a glow of the egg's.
    pub fn flare(&self, p: &mut Painter, f: &Flare) {
        let k = self.ppp;
        let x = (f.age / FLARE_S).clamp(0.0, 1.0);
        let a = (1.0 - x) * (1.0 - x);
        let r = (3.0 + 16.0 * x.sqrt()) * k;
        p.glow(
            f.at,
            f.at,
            1.5 * k,
            (10.0 + 8.0 * x) * k,
            [f.egg[0], f.egg[1], f.egg[2], 0.45 * a],
        );
        p.glow_ring(
            f.at,
            r,
            1.3 * k,
            2.5 * k,
            [f.sperm[0], f.sperm[1], f.sperm[2], 0.85 * a],
        );
        p.disc(
            f.at,
            (2.6 - 1.6 * x) * k,
            0.8 * k,
            [1.0, 0.97, 0.9, 0.9 * a],
        );
    }

    /// A friend's touch, or their colony's arrival or leaving: a ring spreading (or, `inward`, closing).
    pub fn call(&self, p: &mut Painter, at: [f32; 2], age: f32, seat: u8, inward: bool) {
        let s = SEAT[seat as usize % 4];
        let x = (age / 2.0).clamp(0.0, 1.0);
        let grow = if inward { 1.0 - x } else { x };
        let r = (12.0 + 110.0 * grow) * self.ppp;
        let a = 0.7 * (1.0 - x);
        p.glow_ring(at, r, 3.0 * self.ppp, 6.0 * self.ppp, [s[0], s[1], s[2], a]);
        p.glow_ring(
            at,
            r * 0.6,
            1.5 * self.ppp,
            4.0 * self.ppp,
            [s[0], s[1], s[2], a * 0.6],
        );
    }
}

impl Stage {
    /// The dawn's count: beads laid one by one along the sky's glass, `age` seconds after they began.
    pub fn tally(&self, p: &mut Painter, beads: &[[f32; 3]], age: f32, surface: f32) {
        let k = self.ppp;
        let gap = (self.size[0] * 0.84 / beads.len().max(16) as f32).min(18.0 * k);
        let x0 = self.size[0] * 0.5 - gap * (beads.len() as f32 - 1.0) * 0.5;
        let y = self.size[1] * surface * 0.55;
        for (i, c) in beads.iter().enumerate() {
            let a = ((age - i as f32 * 0.06) / 0.3).clamp(0.0, 1.0);
            if a <= 0.0 {
                break;
            }
            let at = [x0 + gap * i as f32, y];
            let r = gap * 0.36 * (0.6 + 0.4 * a);
            p.ring(at, r, r * 0.3, 0.7 * k, [0.06, 0.02, 0.05, 0.6 * a]);
            p.disc(at, r * 0.85, 0.7 * k, [c[0], c[1], c[2], 0.95 * a]);
            p.glow(at, at, r * 0.5, r * 1.6, [c[0], c[1], c[2], 0.2 * a]);
            let eye = [at[0] - r * 0.3, at[1] - r * 0.3];
            p.glow(eye, eye, r * 0.15, r * 0.3, [1.0, 0.97, 0.92, 0.6 * a]);
        }
    }
}
