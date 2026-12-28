//! The objects on the table, set out for one frame (camera.rs photographs them): the nest's hole, the ant
//! (a model, far bigger than life, its legs set in a new step each frame), the dead fly, a school pencil that
//! points the way and draws its line, and the players' marks drawn in pencil. What a hand moved between two
//! frames is never put back quite where it was meant to go (`View::jig`); what no one touched stays exactly.
//! All in the sheet's pixels.

use toy_kit::paint::Painter;

/// Players' marks: a cross, a ring, a triangle, a square.
pub const SIGNS: usize = 4;

const INK: [f32; 4] = [0.07, 0.065, 0.06, 1.0];
const GRAPHITE: [f32; 4] = [0.27, 0.27, 0.28, 0.9];

pub struct View {
    pub center: [f64; 2],
    /// Sheet pixels a metre.
    pub scale: f64,
    pub size: [f32; 2],
    /// Sheet pixels a point.
    pub pt: f32,
    /// Toward the lamp, on the table (unit).
    pub sun: [f32; 2],
    /// The frame's number, for the hand's small misplacings; None holds them still (Reduce Motion).
    pub n: Option<u32>,
}

fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl View {
    pub fn px(&self, w: [f64; 2]) -> [f32; 2] {
        [
            ((w[0] - self.center[0]) * self.scale) as f32 + self.size[0] * 0.5,
            ((w[1] - self.center[1]) * self.scale) as f32 + self.size[1] * 0.5,
        ]
    }

    /// The small misplacing of object `id` by the hand that set it this frame: pixels and radians.
    pub fn jig(&self, id: u32) -> ([f32; 2], f32) {
        let Some(n) = self.n else {
            return ([0.0, 0.0], 0.0);
        };
        let r = |k: u32| hash(n, id * 7 + k) - 0.5;
        ([r(1) * 0.9 * self.pt, r(2) * 0.9 * self.pt], r(3) * 0.035)
    }
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn at(o: [f32; 2], f: [f32; 2], along: f32, across: f32) -> [f32; 2] {
    [
        o[0] + f[0] * along - f[1] * across,
        o[1] + f[1] * along + f[0] * across,
    ]
}

fn shade(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// The nest: a hole in the crust with the grains carried out round it.
pub fn nest(p: &mut Painter, v: &View) {
    let c = v.px([0.0, 0.0]);
    let r = (0.05 * v.scale as f32).max(1.6 * v.pt);
    for i in 0..14 {
        let a = i as f32 * 2.399;
        let d = r * (1.4 + 0.9 * hash(i, 3));
        p.disc(
            [c[0] + a.cos() * d, c[1] + a.sin() * d],
            r * (0.18 + 0.12 * hash(i, 5)),
            0.6,
            [0.62, 0.6, 0.57, 0.8],
        );
    }
    p.disc(
        add(c, [v.sun[0] * r * 0.3, v.sun[1] * r * 0.3]),
        r * 1.1,
        1.0,
        [0.5, 0.49, 0.47, 0.7],
    );
    p.disc(c, r, 0.8, INK);
}

/// A path walked, as the experimenters traced it: dotted out, a thin line home.
pub fn trace(p: &mut Painter, v: &View, pts: &[[f64; 2]], dotted: bool, alpha: f32) {
    let r = 0.7 * v.pt;
    if dotted && pts.len() == 2 {
        // a straight run: dots along it
        let (a, b) = (v.px(pts[0]), v.px(pts[1]));
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let n = ((l / (3.5 * v.pt)) as u32).min(600);
        for i in 1..=n {
            let u = i as f32 / n as f32;
            p.disc(
                [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u],
                r,
                0.7,
                shade(GRAPHITE, alpha * 0.8),
            );
        }
        return;
    }
    let mut last: Option<[f32; 2]> = None;
    let mut gap = 0.0;
    for w in pts {
        let q = v.px(*w);
        if let Some(l) = last {
            if dotted {
                gap += ((q[0] - l[0]).powi(2) + (q[1] - l[1]).powi(2)).sqrt();
                if gap > 3.5 * v.pt {
                    gap = 0.0;
                    p.disc(q, r, 0.7, shade(GRAPHITE, alpha * 0.8));
                }
            } else {
                p.line(l, q, r * 0.8, 0.7, shade(GRAPHITE, alpha * 0.5));
            }
        }
        last = Some(q);
    }
}

/// The reader's line, drawn by the pencil: graphite, darker where it pressed.
pub fn pencil_line(p: &mut Painter, v: &View, a: [f64; 2], b: [f64; 2], seed: u32) {
    let (pa, pb) = (v.px(a), v.px(b));
    let d = [pb[0] - pa[0], pb[1] - pa[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let n = ((l / (6.0 * v.pt)).ceil() as u32).clamp(1, 400);
    let r = (0.012 * v.scale as f32).max(0.8 * v.pt);
    for i in 0..n {
        let (u0, u1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let press = 0.7 + 0.3 * hash(seed, i);
        p.line(
            [pa[0] + d[0] * u0, pa[1] + d[1] * u0],
            [pa[0] + d[0] * u1, pa[1] + d[1] * u1],
            r,
            0.6,
            shade(GRAPHITE, press),
        );
    }
}

/// A player's mark, `k` of `SIGNS`, centred at `c`, `s` pixels across.
pub fn sign(p: &mut Painter, k: usize, c: [f32; 2], s: f32, col: [f32; 4]) {
    let h = s * 0.5;
    let w = (s * 0.09).max(0.9);
    match k % SIGNS {
        0 => {
            p.line([c[0] - h, c[1] - h], [c[0] + h, c[1] + h], w, 0.7, col);
            p.line([c[0] - h, c[1] + h], [c[0] + h, c[1] - h], w, 0.7, col);
        }
        1 => p.ring(c, h * 0.9, w * 2.0, 0.7, col),
        2 => {
            let t = [
                [c[0], c[1] - h],
                [c[0] + h, c[1] + h * 0.8],
                [c[0] - h, c[1] + h * 0.8],
            ];
            for i in 0..3 {
                p.line(t[i], t[(i + 1) % 3], w, 0.7, col);
            }
        }
        _ => {
            let q = [
                [c[0] - h, c[1] - h],
                [c[0] + h, c[1] - h],
                [c[0] + h, c[1] + h],
                [c[0] - h, c[1] + h],
            ];
            for i in 0..4 {
                p.line(q[i], q[(i + 1) % 4], w, 0.7, col);
            }
        }
    }
}

/// The ant's model: `len` pixels long, at `c` facing `dir`, its legs in step `stride`, risen `up` out of the
/// hole (0..1).
pub struct AntPose {
    pub c: [f32; 2],
    pub dir: f32,
    pub len: f32,
    pub stride: f32,
    pub up: f32,
    pub carrying: bool,
}

pub fn ant(p: &mut Painter, v: &View, a: &AntPose) {
    if a.up <= 0.01 {
        return;
    }
    let l = a.len * (0.55 + 0.45 * a.up);
    let f = [a.dir.cos(), a.dir.sin()];
    // its shadow first, the lamp's: thrown a little off on the salt
    let off = [-v.sun[0] * l * 0.12, -v.sun[1] * l * 0.12];
    body(
        p,
        add(a.c, off),
        f,
        l,
        a.stride,
        [0.0, 0.0, 0.0, 0.22 * a.up],
        1.8,
    );
    body(p, a.c, f, l, a.stride, shade(INK, a.up), 0.7);
    // the lamp on its gaster's polish
    let g = at(a.c, f, -0.26 * l, 0.0);
    p.disc(
        add(g, [v.sun[0] * l * 0.05, v.sun[1] * l * 0.05]),
        l * 0.035,
        1.0,
        [0.8, 0.8, 0.78, 0.5 * a.up],
    );
    if a.carrying {
        fly(p, v, at(a.c, f, 0.55 * l, 0.0), a.dir + 0.4, l * 0.62);
    }
}

fn body(p: &mut Painter, c: [f32; 2], f: [f32; 2], l: f32, stride: f32, col: [f32; 4], soft: f32) {
    // gaster, petiole, thorax, head
    p.disc(at(c, f, -0.2 * l, 0.0), 0.11 * l, soft, col);
    p.disc(at(c, f, -0.31 * l, 0.0), 0.095 * l, soft, col);
    p.disc(at(c, f, -0.07 * l, 0.0), 0.035 * l, soft, col);
    p.line(
        at(c, f, -0.02 * l, 0.0),
        at(c, f, 0.2 * l, 0.0),
        0.045 * l,
        soft,
        col,
    );
    p.disc(at(c, f, 0.31 * l, 0.0), 0.075 * l, soft, col);
    // mandibles and antennae
    for s in [-1.0f32, 1.0] {
        p.line(
            at(c, f, 0.36 * l, s * 0.03 * l),
            at(c, f, 0.43 * l, s * 0.012 * l),
            0.012 * l,
            soft,
            col,
        );
        let elbow = at(c, f, 0.5 * l, s * 0.1 * l);
        p.line(at(c, f, 0.35 * l, s * 0.03 * l), elbow, 0.01 * l, soft, col);
        p.line(elbow, at(c, f, 0.66 * l, s * 0.2 * l), 0.009 * l, soft, col);
    }
    // six long legs, a tripod at a time: front and hind of one side with the middle of the other
    let phase = stride * std::f32::consts::PI;
    let roots = [0.17f32, 0.1, 0.03];
    let swing = [0.75f32, 0.0, -0.8];
    for (i, (r, s0)) in roots.iter().zip(swing).enumerate() {
        for side in [-1.0f32, 1.0] {
            let group = if (i % 2 == 0) == (side > 0.0) {
                1.0
            } else {
                -1.0
            };
            let a = s0 + 0.32 * group * phase.sin();
            let out = [a.sin(), a.cos()];
            let root = at(c, f, r * l, side * 0.03 * l);
            let knee = at(root, f, out[0] * 0.24 * l, side * out[1] * 0.24 * l);
            let foot = at(
                knee,
                f,
                out[0] * 0.34 * l + s0 * 0.05 * l,
                side * out[1] * 0.2 * l,
            );
            p.line(root, knee, 0.016 * l, soft, col);
            p.line(knee, foot, 0.011 * l, soft, col);
        }
    }
}

/// A dead fly, as the ant finds it: on its back, legs folded, wings spread on the salt.
pub fn fly(p: &mut Painter, v: &View, c: [f32; 2], dir: f32, l: f32) {
    let f = [dir.cos(), dir.sin()];
    let off = [-v.sun[0] * l * 0.08, -v.sun[1] * l * 0.08];
    for s in [-1.0f32, 1.0] {
        let tip = at(c, f, -0.42 * l, s * 0.42 * l);
        p.line(
            add(at(c, f, 0.0, s * 0.05 * l), off),
            add(tip, off),
            0.14 * l,
            2.0,
            [0.0, 0.0, 0.0, 0.12],
        );
        p.line(
            at(c, f, 0.0, s * 0.05 * l),
            tip,
            0.14 * l,
            1.0,
            [0.86, 0.86, 0.84, 0.55],
        );
        for k in 0..3 {
            let root = at(c, f, 0.08 * l - k as f32 * 0.08 * l, s * 0.06 * l);
            p.line(
                root,
                at(root, f, 0.1 * l, s * 0.12 * l),
                0.02 * l,
                0.8,
                [0.15, 0.14, 0.13, 1.0],
            );
        }
    }
    p.disc(
        add(at(c, f, -0.1 * l, 0.0), off),
        0.2 * l,
        2.0,
        [0.0, 0.0, 0.0, 0.18],
    );
    p.disc(
        at(c, f, -0.12 * l, 0.0),
        0.17 * l,
        0.9,
        [0.22, 0.21, 0.2, 1.0],
    );
    p.disc(
        at(c, f, 0.1 * l, 0.0),
        0.13 * l,
        0.9,
        [0.16, 0.15, 0.15, 1.0],
    );
    p.disc(at(c, f, 0.27 * l, 0.0), 0.1 * l, 0.9, [0.3, 0.12, 0.1, 1.0]);
}

/// The school pencil: its point at `tip`, pointing along `dir`, `len` pixels long, raised `lift` (its
/// shadow farther off), with the player's mark `who` inked near its end.
pub fn pencil(
    p: &mut Painter,
    v: &View,
    tip: [f32; 2],
    dir: f32,
    len: f32,
    lift: f32,
    who: Option<usize>,
) {
    let f = [dir.cos(), dir.sin()];
    let w = 5.5 * v.pt;
    let back = |d: f32| at(tip, f, -d, 0.0);
    let s = (2.0 + 6.0 * lift) * v.pt;
    let off = [-v.sun[0] * s, -v.sun[1] * s];
    p.line(
        add(back(len * 0.1), off),
        add(back(len), off),
        w,
        2.5 * v.pt,
        [0.0, 0.0, 0.0, 0.2],
    );
    // the sharpened wood and its lead
    let cone = len * 0.12;
    for k in 0..8 {
        let u = k as f32 / 7.0;
        p.disc(
            back(cone * (0.15 + 0.85 * u)),
            w * (0.18 + 0.82 * u),
            0.6,
            [0.86, 0.74, 0.56, 1.0],
        );
    }
    p.line(tip, back(cone * 0.25), w * 0.2, 0.5, [0.18, 0.18, 0.2, 1.0]);
    // the painted, six-sided body: a darker facet and a lit one
    let (a, b) = (back(cone), back(len * 0.88));
    // (black lacquer with its edges lit, as a school pencil was)
    p.line(a, b, w, 0.6, [0.13, 0.12, 0.12, 1.0]);
    p.line(
        at(a, f, 0.0, w * 0.55),
        at(b, f, 0.0, w * 0.55),
        w * 0.3,
        0.6,
        [0.06, 0.06, 0.06, 1.0],
    );
    p.line(
        at(a, f, 0.0, -w * 0.42),
        at(b, f, 0.0, -w * 0.42),
        w * 0.14,
        0.6,
        [0.62, 0.6, 0.58, 1.0],
    );
    // the ferrule and the rubber
    p.line(
        back(len * 0.88),
        back(len * 0.94),
        w * 1.04,
        0.6,
        [0.72, 0.72, 0.7, 1.0],
    );
    p.line(
        back(len * 0.94),
        back(len),
        w * 0.98,
        0.6,
        [0.78, 0.42, 0.42, 1.0],
    );
    if let Some(k) = who {
        sign(p, k, back(len * 0.74), w * 1.1, [0.95, 0.94, 0.9, 1.0]);
    }
}
