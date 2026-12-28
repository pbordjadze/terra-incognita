//! What goes on the stage glass over the dye, painted (`toy_kit::paint`): the reef's colonies in ink, their
//! polyps' bundles, the bundles and eggs as drops of tinted oil (each a lens on the projector, so a dark rim
//! and a bright eye), and the fish as black cut-outs laid on the glass and slid by hand.

use crate::reef::{Colony, UNITS};

use crate::water::{Fish, Kind, Water};
use toy_kit::paint::Painter;

const INK: [f32; 4] = [0.018, 0.02, 0.045, 0.97];
/// Each seat's light under its colony (warm white, sea green, gold, lilac).
pub const SEAT: [[f32; 3]; 4] = [
    [1.0, 0.92, 0.75],
    [0.55, 1.0, 0.85],
    [1.0, 0.8, 0.35],
    [0.8, 0.7, 1.0],
];
const BACK_INK: [f32; 4] = [0.05, 0.055, 0.14, 0.72];
const EMBRYO: [f32; 3] = [1.0, 0.8, 0.38];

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
        // a reader's colony: lit round its edge from behind, in the reader's colour
        if let Some(seat) = c.seat {
            let s = SEAT[seat as usize % 4];
            let a = (0.22 + 0.5 * c.glow + if mine { 0.0 } else { 0.08 })
                / (c.segs.len() as f32).sqrt();
            for g in &c.segs {
                p.glow(
                    px(g.a),
                    px(g.b),
                    g.r * u,
                    2.5 * self.ppp,
                    [s[0], s[1], s[2], a],
                );
            }
        }
        let set = c.set.clamp(0.0, 1.0);
        let h = c.hue;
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

    pub fn drops(&self, p: &mut Painter, w: &Water) {
        let k = self.ppp;
        for d in &w.drops {
            let r = d.r * k * (1.0 - d.gone).max(0.0);
            if r < 0.3 {
                continue;
            }
            let at = self.at(d.x, d.y);
            let hue = match d.kind {
                Kind::Embryo => EMBRYO,
                _ => crate::reef::HUES[(d.from as usize) % crate::reef::HUES.len()],
            };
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
                    let tw = 0.7 + 0.3 * (self.t * 3.0 + d.phase * 4.0).sin();
                    p.disc(at, r * 0.9, 0.6 * k, [hue[0], hue[1], hue[2], 0.95]);
                    p.glow(at, at, r * 0.4, r * 2.0, [hue[0], hue[1], hue[2], 0.1 * tw]);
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
        let a = (0.35 * (1.0 - age / 1.2)).max(0.0);
        if a > 0.0 {
            p.glow_ring(at, r, 2.0 * self.ppp, 3.0 * self.ppp, [s[0], s[1], s[2], a]);
        }
    }
}
