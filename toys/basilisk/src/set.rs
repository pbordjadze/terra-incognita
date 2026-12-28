//! The set, as Laverde built his ecological shorts: "colores sobre papel blanco", a comic strip in colours
//! on white paper, with few things on it and each one chosen. A white paper sweep behind (the camera's
//! shader lays it, and the lamps' shadows on it); on it, cut from coloured card: a sun, the rainforest's
//! big leaves hanging in from above, a band of far trees; in front, the two banks of the creek in ochre
//! card and the water in blue, its surface a paler strip seen at a low angle, and a glass front where
//! the pockets of air under the feet show. Every piece is laid with the kit's painter into the sheet
//! (`toy_kit::paint`); a piece is touched by the animator's hand between exposures, so it sits a little
//! differently in each one (`Hand`).

use crate::run::{Mark, CREEK};
use toy_kit::paint::Painter;

/// Card colours, as a 1979 Eastmancolor print shows them: warm, a little faded.
pub mod card {
    pub const SUN: [f32; 3] = [0.97, 0.72, 0.16];
    pub const LEAF: [f32; 3] = [0.18, 0.52, 0.26];
    pub const LEAF2: [f32; 3] = [0.38, 0.64, 0.2];
    pub const FAR: [f32; 3] = [0.3, 0.55, 0.36];
    pub const EARTH: [f32; 3] = [0.74, 0.52, 0.26];
    pub const EARTH2: [f32; 3] = [0.6, 0.4, 0.2];
    pub const WATER: [f32; 3] = [0.16, 0.42, 0.7];
    pub const DEEP: [f32; 3] = [0.1, 0.27, 0.5];
    pub const SKIN: [f32; 3] = [0.82, 0.92, 0.96];
    pub const FOAM: [f32; 3] = [0.97, 0.98, 0.96];
    pub const FLAG: [f32; 3] = [0.86, 0.16, 0.12];
    pub const STICK: [f32; 3] = [0.42, 0.28, 0.14];
    pub const AIR: [f32; 3] = [0.88, 0.95, 0.99];
}

/// A small seeded random source.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// The camera on the set: metres (x along the creek from the near bank, y up from the water) to pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// pixels a metre
    pub s: f64,
    /// the world point at the middle of the screen
    pub c: [f64; 2],
    pub size: [f64; 2],
    pub ppp: f64,
}

impl View {
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (self.size[0] * 0.5 + (p[0] - self.c[0]) * self.s) as f32,
            (self.size[1] * 0.5 - (p[1] - self.c[1]) * self.s) as f32,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            self.c[0] + (px[0] - self.size[0] * 0.5) / self.s,
            self.c[1] - (px[1] - self.size[1] * 0.5) / self.s,
        ]
    }
    pub fn len(&self, m: f64) -> f32 {
        (m * self.s) as f32
    }
}

/// The animator's hand: each piece moved a hair between exposures, and each colour as the card took it.
pub struct Hand<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    pub rng: Rng,
    /// how far a piece may sit off (px)
    pub nudge: f64,
}

impl<'a> Hand<'a> {
    pub fn new(p: &'a mut Painter, v: View, seed: u64, nudge: f64) -> Hand<'a> {
        Hand {
            p,
            v,
            rng: Rng::new(seed),
            nudge,
        }
    }
    fn off(&mut self) -> [f32; 2] {
        [
            (self.rng.signed() * self.nudge) as f32,
            (self.rng.signed() * self.nudge) as f32,
        ]
    }
    /// A capsule of card from `a` to `b` (m), half as thick as `r` (m), cut cleanly.
    pub fn piece(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f32; 3]) {
        let o = self.off();
        let (pa, pb) = (self.v.px(a), self.v.px(b));
        let soft = 0.7 * self.v.ppp as f32;
        self.p.line(
            [pa[0] + o[0], pa[1] + o[1]],
            [pb[0] + o[0], pb[1] + o[1]],
            self.v.len(r).max(0.4),
            soft,
            [c[0], c[1], c[2], 1.0],
        );
    }
    pub fn disc(&mut self, c: [f64; 2], r: f64, col: [f32; 3]) {
        self.piece(c, c, r, col);
    }
    /// A disc never smaller than `least` points across, however far the camera pulls back.
    pub fn dot(&mut self, c: [f64; 2], r: f64, least: f64, col: [f32; 3]) {
        let r = r.max(least * self.v.ppp / self.v.s);
        self.piece(c, c, r, col);
    }
    /// The same in screen pixels (for what is painted on the far sweep, which the camera doesn't zoom).
    pub fn flat(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 3], alpha: f32) {
        let o = self.off();
        self.p.line(
            [a[0] + o[0], a[1] + o[1]],
            [b[0] + o[0], b[1] + o[1]],
            r,
            0.7 * self.v.ppp as f32,
            [c[0], c[1], c[2], alpha],
        );
    }
}

/// Shades a colour (k < 1 darker).
pub fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    [
        (c[0] * k).min(1.0),
        (c[1] * k).min(1.0),
        (c[2] * k).min(1.0),
    ]
}

/// What hangs on the far sweep: the sun, big leaves in from the top, the far trees over the water. It
/// slides a little against the creek as the camera follows (a far plane), and never zooms.
pub fn far(h: &mut Hand, follow: f64) {
    let (w, ht) = (h.v.size[0] as f32, h.v.size[1] as f32);
    let u = w / 390.0;
    let water_y = h.v.px([0.0, 0.0])[1];
    // the sun, a disc of card high on the right
    h.flat(
        [w * 0.78, ht * 0.14],
        [w * 0.78, ht * 0.14],
        34.0 * u,
        card::SUN,
        1.0,
    );
    // the far trees: a band of scallops of card standing behind the water
    let slide = (follow * 40.0) as f32 * u;
    let step = 46.0 * u;
    let first = (-slide / step).floor() as i32 - 1;
    for k in first..first + (w / step) as i32 + 3 {
        let x = k as f32 * step + slide;
        let hk = ((k as f64 * 12.9898).sin() * 43758.5453).fract().abs() as f32;
        let top = water_y - (40.0 + 46.0 * hk) * u;
        h.flat([x, water_y - 4.0 * u], [x, top], 26.0 * u, card::FAR, 1.0);
    }
    // the big leaves hanging in from the top, each a stalk and a blade of two greens
    let lslide = (follow * 90.0) as f32 * u;
    let lstep = 150.0 * u;
    let lfirst = (-lslide / lstep).floor() as i32 - 1;
    for k in lfirst..lfirst + (w / lstep) as i32 + 3 {
        let x = k as f32 * lstep + lslide;
        let hk = ((k as f64 * 78.233).sin() * 43758.5453).fract().abs() as f32;
        let tip = [x + (hk - 0.5) * 60.0 * u, ht * (0.2 + 0.14 * hk)];
        let col = if k % 2 == 0 { card::LEAF } else { card::LEAF2 };
        h.flat(
            [x, -10.0],
            [x + 6.0 * u, tip[1] * 0.45],
            3.0 * u,
            shade(col, 0.8),
            1.0,
        );
        let mid = [x + 6.0 * u, tip[1] * 0.45];
        for j in 0..5 {
            let f = j as f32 / 4.0;
            let p = [
                mid[0] + (tip[0] - mid[0]) * f,
                mid[1] + (tip[1] - mid[1]) * f,
            ];
            let r = (22.0 * (1.0 - (2.0 * f - 0.8).powi(2)).max(0.15)) * u;
            h.flat(p, p, r, col, 1.0);
        }
    }
}

/// The two banks and the water between, its surface strip, and the glass front's depth.
pub fn creek(h: &mut Hand) {
    let left = h.v.world([0.0, 0.0])[0] - 1.0;
    let right = h.v.world([h.v.size[0], 0.0])[0] + 1.0;
    let bottom = h.v.world([0.0, h.v.size[1]])[1] - 0.5;
    // the water, a sheet of blue card, deeper blue toward the floor
    let depth = -bottom;
    h.piece(
        [left, -depth * 0.5],
        [right, -depth * 0.5],
        depth * 0.5,
        card::WATER,
    );
    h.piece(
        [left, bottom * 0.75],
        [right, bottom * 0.75],
        -bottom * 0.25 + 0.01,
        card::DEEP,
    );
    bed(h, left, right);
    // the surface, a pale strip
    let skin = 0.006;
    h.piece([left, -0.002], [right, -0.002], skin, card::SKIN);
    // the banks: ochre mounds of card
    // the banks: low ledges of ochre card, a darker lip where each meets the water, roots trailing in
    for (edge, flip) in [(-0.08, 1.0), (CREEK + 0.08, -1.0)] {
        let far = edge - flip * 40.0;
        // stacked layers of card, each stepping back from the water, so the bank slopes in
        for j in 0..9 {
            let y = -0.02 - 0.055 * j as f64;
            let end = edge - flip * (0.03 + 0.03 * j as f64);
            let col = if j % 2 == 0 {
                card::EARTH
            } else {
                shade(card::EARTH, 0.93)
            };
            h.piece([far, y], [end, y], 0.05, col);
        }
        h.piece([far, -2.0], [edge - flip * 2.4, -2.0], 1.7, card::EARTH);
        h.piece(
            [edge - flip * 0.06, -0.01],
            [edge - flip * 0.02, -0.05],
            0.012,
            card::EARTH2,
        );
        // grass on its top
        for g in 0..6 {
            let x = edge - flip * (0.03 + 0.07 * g as f64);
            h.piece(
                [x, 0.025],
                [x + 0.012, 0.06 + 0.012 * (g % 3) as f64],
                0.003,
                card::LEAF2,
            );
        }
        for k in 0..3 {
            let x = edge - flip * (0.05 + 0.06 * k as f64);
            h.piece(
                [x, 0.02],
                [x + flip * 0.07, -0.05 - 0.02 * k as f64],
                0.0025,
                card::EARTH2,
            );
        }
    }
}

/// The marks of the run left on the water, and what the last steps threw up. `t` is screen time.
pub fn marks(h: &mut Hand, marks: &[Mark], t: f64, k: f64) {
    for m in marks {
        let r = match m.kind {
            2 => 0.0065,
            3 | 4 => 0.009,
            _ => 0.0045,
        };
        // a sweet step leaves a yellow petal of card, so a streak is a yellow chain along the water
        let col = match m.kind {
            2 => card::SUN,
            3 | 4 => card::SKIN,
            _ => card::FOAM,
        };
        h.dot(
            [m.x, -0.003],
            r * k.sqrt(),
            if m.kind == 2 { 2.2 } else { 1.5 },
            col,
        );
        let age = t - m.t;
        if (0.0..0.4).contains(&age) {
            splash(h, m, age, k);
        }
    }
}

/// A splash's drops on their arcs (`age` s since the foot struck).
fn splash(h: &mut Hand, m: &Mark, age: f64, k: f64) {
    let (n, up) = match m.kind {
        2 => (9, 1.6),
        3 => (6, 0.8),
        4 => (12, 2.2),
        _ => (5, 1.0),
    };
    let mut r = Rng::new((m.t * 1000.0) as u64 ^ 0x5EA);
    for _ in 0..n {
        let a = 0.5 + 2.1 * r.unit();
        let sp = (0.25 + 0.3 * r.unit()) * up * k.sqrt();
        let x = m.x + a.cos() * sp * age * 0.6;
        let y = a.sin() * sp * age - 2.2 * age * age;
        if y > -0.004 {
            h.disc([x, y], (0.0035 + 0.002 * r.unit()) * k.sqrt(), card::FOAM);
        }
    }
}

/// The red flag on its stick at the best run yet, stuck in the water.
pub fn flag(h: &mut Hand, at: f64, k: f64) {
    if at < 0.2 {
        return;
    }
    // never smaller than a finger's width on the glass, however far the camera pulls back
    let k = k.max(((44.0 * h.v.ppp) / (0.16 * h.v.s)).powi(2));
    let tall = 0.16 * k.sqrt();
    h.piece([at, -0.03], [at, tall], 0.0025 * k.sqrt(), card::STICK);
    for j in 0..4 {
        let y = tall - 0.008 * k.sqrt() * j as f64;
        let len = 0.06 * k.sqrt() * (1.0 - j as f64 / 4.5);
        h.piece([at, y], [at + len, y - 0.004], 0.006 * k.sqrt(), card::FLAG);
    }
}

/// The creek's bed, seen through the glass: pebbles of card and a few weeds, so the run is seen to move.
fn bed(h: &mut Hand, left: f64, right: f64) {
    let floor = -0.34;
    let step = 0.06;
    let first = (left / step).floor() as i64;
    let last = ((right / step).ceil() as i64).min(first + 4000);
    for i in first..last {
        let hk = |k: f64| {
            ((i as f64 * 12.9898 + k * 78.233).sin() * 43758.5453)
                .fract()
                .abs()
        };
        let x = i as f64 * step + step * hk(1.0);
        if !(0.0..CREEK).contains(&x) {
            continue;
        }
        let r = 0.008 + 0.016 * hk(2.0);
        let tone = 0.75 + 0.3 * hk(3.0) as f32;
        let col = if hk(4.0) > 0.6 {
            card::EARTH2
        } else {
            [0.55, 0.56, 0.5]
        };
        h.disc([x, floor + r * 0.6], r, shade(col, tone));
        if hk(5.0) > 0.82 {
            // a weed leaning with the current
            let tall = 0.06 + 0.1 * hk(6.0);
            h.piece([x, floor], [x + 0.03, floor + tall], 0.0035, card::LEAF);
        }
    }
}
