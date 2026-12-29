//! The tree on its cel, painted as the Balet y Blay painters painted a figure: the tracer's pen round
//! each shape on the front of the sheet, thick and thin as the hand pressed, and flat gouache on the
//! back, each tone a hard-edged mass of its own, never blended and never stamped. The crown is a few big
//! masses of leaves, each outlined as a whole, its edge feathered into the narrow points of olive leaves,
//! its paint laid in three flat tones (the shade on its lower side, the body, the light on its upper
//! left); the trunk is twisted limbs, each a tapered shape inked down both sides, its bark's light laid
//! in a flat stripe and its fissures drawn with the pen. A shaken crown turns its leaves over, and the
//! silver of their undersides shows (olive leaves are grey-white beneath), each turned leaf a small inked cel.

use crate::cels::{mix, Cel};
use crate::tree::{At, Tree};
use std::f32::consts::TAU;

const BARK: [f32; 3] = [0.45, 0.39, 0.32];
const BARK_LIT: [f32; 3] = [0.63, 0.57, 0.47];
const BARK_DEEP: [f32; 3] = [0.30, 0.25, 0.20];
/// The crown's three tones (shade, body, light), and the silver of a leaf turned over.
const SHADE: [f32; 3] = [0.21, 0.28, 0.19];
const BODY: [f32; 3] = [0.38, 0.46, 0.32];
const LIGHT: [f32; 3] = [0.58, 0.64, 0.50];
const SILVER: [f32; 3] = [0.80, 0.83, 0.74];
/// Points round a leaf mass's outline.
const ROUND: usize = 60;

/// A small pseudo-random number from a seed and an index, 0..1.
fn hash(seed: f32, i: usize) -> f32 {
    let x = (seed * 127.1 + i as f32 * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The outline of a leaf mass: a lumpy oval, its rim feathered into leaf points if `leafy`, `scale` of
/// its size, shifted by `off` (px); written into `out`, clockwise on the screen.
fn outline(
    c: [f32; 2],
    r: f32,
    seed: f32,
    scale: f32,
    off: [f32; 2],
    leafy: bool,
    out: &mut [[f32; 2]; ROUND],
) {
    let (p1, p2, p3) = (seed * 3.1, seed * 5.7 + 1.0, seed * 1.9 + 2.0);
    for (i, q) in out.iter_mut().enumerate() {
        let a = TAU * i as f32 / ROUND as f32;
        let mut k = 1.0
            + 0.11 * (3.0 * a + p1).sin()
            + 0.07 * (5.0 * a + p2).sin()
            + 0.05 * (2.0 * a + p3).sin();
        if leafy {
            // every fourth point a leaf's tip, a little longer or shorter each
            k += match i % 3 {
                0 => 0.03 + 0.04 * hash(seed, i),
                1 => -0.01,
                _ => 0.0,
            };
        }
        let rr = r * scale * k;
        *q = [
            c[0] + off[0] + a.cos() * rr * 1.1,
            c[1] + off[1] + a.sin() * rr * 0.84,
        ];
    }
}

impl Cel<'_> {
    /// The tree: its limbs, the crown's masses over them, the olives still on it.
    pub fn tree(&mut self, t: &Tree, x0: f32) {
        self.trunk(t, x0);
        // how hard the crown is moving: its leaves turn and show their silver
        let stir = (t.sway_v[0].abs() * 2.2 + t.sway[0].abs() * 4.0).min(1.0);
        for (i, m) in t.masses.iter().enumerate() {
            let d = t.offset(i);
            let c = self.v.px(x0 + m.c[0] + d[0], m.c[1] + d[1], 0.35);
            let deep = 1.0 - 0.18 * m.shade;
            self.mass(c, m.r * self.v.s, m.phase, deep, stir);
        }
        for o in &t.olives {
            if o.at == At::Tree {
                let h = t.hanging(o);
                let c = self.v.px(x0 + h[0], h[1], 0.35);
                self.olive(c, o.ripe, o.size, o.turn + 1.2);
            }
        }
    }

    /// One mass of leaves: three flat tones, the pen round it, a few tufts drawn inside, and the
    /// silver of turned leaves as it is shaken.
    fn mass(&mut self, c: [f32; 2], r: f32, seed: f32, deep: f32, stir: f32) {
        let tone = |col: [f32; 3]| [col[0] * deep, col[1] * deep, col[2] * deep];
        let mut pts = [[0.0; 2]; ROUND];
        outline(c, r, seed, 1.0, [0.0, 0.0], true, &mut pts);
        self.fill(&pts, tone(SHADE));
        let mut inner = [[0.0; 2]; ROUND];
        outline(
            c,
            r,
            seed + 0.37,
            0.88,
            [-0.06 * r, -0.09 * r],
            false,
            &mut inner,
        );
        self.fill(&inner, tone(BODY));
        outline(
            c,
            r,
            seed + 0.71,
            0.44,
            [-0.26 * r, -0.3 * r],
            false,
            &mut inner,
        );
        self.fill(&inner, tone(LIGHT));
        self.trace(&pts, true, 1.0);
        // sprays of leaves hanging in the shade along the mass's lower rim, a stroke of the pen each
        for k in 0..5 {
            let a = 0.35 + 2.4 * (k as f32 + hash(seed, 40 + k)) / 5.0;
            let q = [c[0] + a.cos() * r * 0.85, c[1] + a.sin() * r * 0.62];
            let w = r * 0.12;
            let lean = (a.cos() * 0.8, 1.0);
            let spray = [q, [q[0] + lean.0 * w, q[1] + lean.1 * w * 0.9]];
            self.trace(&spray, false, 0.5);
        }
        // the leaves a shake turns over: a few of silver, more the harder the crown moves, each a little
        // shape of its own inked round as the masses are (none while the crown is still)
        let n = (stir * 12.0) as usize;
        for k in 0..n {
            let a = TAU * hash(seed, 60 + k);
            let d = r * (0.25 + 0.65 * hash(seed, 80 + k));
            let q = [c[0] + a.cos() * d * 1.05, c[1] + a.sin() * d * 0.8];
            let tilt = 0.5 + 1.2 * hash(seed, 100 + k) + stir * (k as f32 * 1.3).sin();
            let (along, across) = (
                [tilt.cos(), tilt.sin() * 0.6],
                [-tilt.sin() * 0.6, tilt.cos()],
            );
            let (l, w) = (r * 0.14, r * 0.035);
            // a leaf: long and narrow, pointed at both ends
            let leaf = [
                [q[0] - along[0] * l, q[1] - along[1] * l],
                [
                    q[0] + across[0] * w - along[0] * l * 0.3,
                    q[1] + across[1] * w - along[1] * l * 0.3,
                ],
                [
                    q[0] + across[0] * w + along[0] * l * 0.4,
                    q[1] + across[1] * w + along[1] * l * 0.4,
                ],
                [q[0] + along[0] * l, q[1] + along[1] * l],
                [
                    q[0] - across[0] * w + along[0] * l * 0.3,
                    q[1] - across[1] * w + along[1] * l * 0.3,
                ],
                [
                    q[0] - across[0] * w - along[0] * l * 0.4,
                    q[1] - across[1] * w - along[1] * l * 0.4,
                ],
            ];
            // at rest the leaves show their green tops; shaken, their silver undersides
            let col = mix(
                mix(BODY, LIGHT, 0.7),
                SILVER,
                (stir * 1.6 - k as f32 * 0.08).clamp(0.0, 1.0),
            );
            self.fill(&leaf, col);
            self.trace(&leaf, true, 0.4);
        }
    }

    /// The trunk and limbs: a flared foot, each limb a tapered, slightly swollen shape, filled with the
    /// bark's paint, its lit side a flat stripe, inked down both sides; the bole's fissures with the pen.
    fn trunk(&mut self, t: &Tree, x0: f32) {
        let v = self.v;
        let give = |g: f32| [t.sway[0] * g, t.sway[1] * g];
        let at = |p: [f32; 2], g: f32| v.px(x0 + p[0] + give(g)[0], p[1] + give(g)[1], 0.35);
        // the foot, flaring into its roots on the earth
        let f = |x: f32, h: f32| v.px(x0 + x, h, 0.35);
        let foot = [
            f(-0.62, -0.02),
            f(-0.36, 0.1),
            f(-0.27, 0.34),
            f(0.25, 0.34),
            f(0.33, 0.12),
            f(0.6, -0.02),
            f(0.2, 0.03),
            f(-0.05, -0.03),
        ];
        // clockwise on the screen: reversed (it was listed left to right along the top)
        let mut foot_cw = foot;
        foot_cw.reverse();
        self.fill(&foot_cw, BARK);
        let mut shapes = [[[0.0; 2]; 6]; 24];
        let n = t.limbs.len().min(shapes.len());
        for (k, l) in t.limbs.iter().take(n).enumerate() {
            let (a, b) = (at(l.a, l.give[0]), at(l.b, l.give[1]));
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            let nn = [d[1] / len, -d[0] / len];
            let (wa, wb) = (l.w * v.s * 0.5, l.w * v.s * 0.43);
            let wm = 0.5 * (wa + wb) * 1.12;
            let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            // the knots: each limb bends a little at its middle
            let kink = (hash(l.a[0] + l.b[1], k) - 0.5) * wm * 0.6;
            let m = [m[0] + nn[0] * kink, m[1] + nn[1] * kink];
            let side = |p: [f32; 2], w: f32| {
                [
                    [p[0] + nn[0] * w, p[1] + nn[1] * w],
                    [p[0] - nn[0] * w, p[1] - nn[1] * w],
                ]
            };
            let (a1, a2) = (side(a, wa)[0], side(a, wa)[1]);
            let (m1, m2) = (side(m, wm)[0], side(m, wm)[1]);
            let (b1, b2) = (side(b, wb)[0], side(b, wb)[1]);
            shapes[k] = [a1, m1, b1, b2, m2, a2];
        }
        for s in &shapes[..n] {
            self.fill(s, BARK);
        }
        // the light down the side that faces the upper left
        for (k, l) in t.limbs.iter().take(n).enumerate() {
            let s = shapes[k];
            let lit_first = (s[1][0] - s[4][0]) * 0.6 + (s[1][1] - s[4][1]) * 0.8 < 0.0;
            let (e, o) = if lit_first {
                ([s[0], s[1], s[2]], [s[5], s[4], s[3]])
            } else {
                ([s[5], s[4], s[3]], [s[0], s[1], s[2]])
            };
            let lerp = |p: [f32; 2], q: [f32; 2], u: f32| {
                [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
            };
            let stripe = [
                lerp(e[0], o[0], 0.1),
                lerp(e[1], o[1], 0.1),
                lerp(e[2], o[2], 0.1),
                lerp(e[2], o[2], 0.38),
                lerp(e[1], o[1], 0.42),
                lerp(e[0], o[0], 0.38),
            ];
            self.fill(&stripe, BARK_LIT);
            if l.w > 0.3 {
                // the bole's fissures, twisting up it
                for u in [0.55, 0.78] {
                    let line = [
                        lerp(e[0], o[0], u),
                        lerp(e[1], o[1], u - 0.12),
                        lerp(e[2], o[2], u - 0.2),
                    ];
                    for j in 0..2 {
                        self.pen(line[j], line[j + 1], 0.8, BARK_DEEP);
                    }
                }
            }
        }
        for s in &shapes[..n] {
            self.trace(&[s[0], s[1], s[2]], false, 1.1);
            self.trace(&[s[3], s[4], s[5]], false, 1.1);
        }
        self.trace(&foot_cw[..7], false, 1.15);
    }
}
