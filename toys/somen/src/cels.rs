//! The cels: what moves, inked on the front and painted on the back in colours (as Masaoka's studio painted
//! the cels of a black-and-white film in colour, for the greys the film would make of them), laid over the
//! painted background and photographed (`camera.wgsl`). Here the brush, the noodles, the spout, the
//! server's hand and the tub; the flume is `bamboo.rs`, the guests `people.rs`, the trays `trays.rs`.

use crate::bamboo::{BAMBOO, WATER};
use crate::flume::{Flume, Where, DROP, STRANDS};
use crate::look::View;
use toy_kit::paint::Painter;

/// The inker's line (points) and ink.
pub const INK: f64 = 0.65;
pub const INK_C: [f32; 4] = [0.17, 0.13, 0.11, 1.0];
/// The paints (straight colours: what was brushed on the cels' backs).
pub const FOAM: [f32; 4] = [0.62, 0.78, 0.9, 1.0];
pub const NOODLE: [f32; 4] = [0.99, 0.98, 0.93, 1.0];
pub const WOOD: [f32; 4] = [0.58, 0.40, 0.22, 1.0];
pub const WOOD_DARK: [f32; 4] = [0.30, 0.19, 0.10, 1.0];

/// Which of a cel's two sides a figure is being laid on: the ink on the front (every part's outline, so a
/// figure's parts join under one line, as an inker traced it), the paint on the back, or both at once (a
/// shape inked and painted by itself).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pass {
    Both,
    Ink,
    Paint,
}

/// A brush in points onto a painter in pixels.
pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub k: f64,
    pub pass: Pass,
}

impl Brush<'_> {
    fn px(&self, a: [f64; 2]) -> [f32; 2] {
        [(a[0] * self.k) as f32, (a[1] * self.k) as f32]
    }
    fn paints(&self) -> bool {
        self.pass != Pass::Ink
    }
    fn inks(&self) -> bool {
        self.pass != Pass::Paint
    }
    /// Lays a figure the inker's way: every part's outline first, then every part's paint, so the parts
    /// are one shape under one line.
    pub fn figure(&mut self, mut draw: impl FnMut(&mut Self)) {
        self.pass = Pass::Ink;
        draw(self);
        self.pass = Pass::Paint;
        draw(self);
        self.pass = Pass::Both;
    }
    pub fn disc(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        if self.paints() {
            let (c, r) = (self.px(c), (r * self.k) as f32);
            self.p.disc(c, r, 0.7, col);
        }
    }
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        if self.paints() {
            let (a, b, r) = (self.px(a), self.px(b), (r * self.k) as f32);
            self.p.line(a, b, r, 0.7, col);
        }
    }
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, col: [f32; 4]) {
        if self.paints() {
            let (c, r, w) = (self.px(c), (r * self.k) as f32, (w * self.k) as f32);
            self.p.ring(c, r, w, 0.7, col);
        }
    }
    /// A soft wash of paint (no line): a brushed tone, its edge feathered `soft` points.
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64, col: [f32; 4]) {
        if self.paints() {
            let (a, b) = (self.px(a), self.px(b));
            self.p
                .line(a, b, (r * self.k) as f32, (soft * self.k) as f32, col);
        }
    }
    /// A part of a figure: a stroke tapering from `ra` at `a` to `rb` at `b` (a disc where they meet),
    /// inked round on the front and painted flat on the back.
    pub fn part(&mut self, a: [f64; 2], b: [f64; 2], ra: f64, rb: f64, col: [f32; 4]) {
        let n = if (ra - rb).abs() < 0.05 * ra.max(rb) {
            1
        } else {
            5
        };
        for pass in [true, false] {
            if (pass && !self.inks()) || (!pass && !self.paints()) {
                continue;
            }
            let (grow, c) = if pass { (INK, INK_C) } else { (0.0, col) };
            for i in 0..n {
                let (k0, k1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                let p0 = [a[0] + (b[0] - a[0]) * k0, a[1] + (b[1] - a[1]) * k0];
                let p1 = [a[0] + (b[0] - a[0]) * k1, a[1] + (b[1] - a[1]) * k1];
                let r = ra + (rb - ra) * (k0 + k1) * 0.5;
                let (q0, q1, rr) = (self.px(p0), self.px(p1), ((r + grow) * self.k) as f32);
                self.p.line(q0, q1, rr, 0.7, c);
            }
        }
    }
    /// A round part of a figure, inked and painted flat.
    pub fn flat(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        self.part(c, c, r, r, col);
    }
    /// The painter's second tone on a part: a shadow washed soft inside its far side from the light (the
    /// light is on the upper left), `r` the part's own size, so it stays inside the line.
    pub fn tone(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        let o = [r * 0.24, r * 0.28];
        let s = shade(col);
        self.wash(
            [a[0] + o[0], a[1] + o[1]],
            [b[0] + o[0], b[1] + o[1]],
            r * 0.4,
            r * 0.3,
            [s[0], s[1], s[2], 0.5],
        );
    }
    /// A disc with its inked outline, painted with its shadow tone (a shape inked and painted by itself).
    pub fn blob(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        self.flat(c, r, col);
        if r > 1.5 {
            self.tone(c, c, r, col);
        }
    }
    /// A stroke with its inked outline, painted with its shadow tone along its lower side.
    pub fn bar(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        self.part(a, b, r, r, col);
        if r > 1.5 {
            self.tone(a, b, r, col);
        }
    }
    /// A wavy strand through points, drawn as short strokes.
    pub fn strand(&mut self, pts: &[[f64; 2]], r: f64, col: [f32; 4]) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], r, col);
        }
    }
}

/// The lighter tone of a paint, half laid on.
pub fn lighter(c: [f32; 4]) -> [f32; 4] {
    [
        c[0] + (1.0 - c[0]) * 0.4,
        c[1] + (1.0 - c[1]) * 0.4,
        c[2] + (1.0 - c[2]) * 0.4,
        0.6,
    ]
}

/// The shadow tone of a paint.
pub fn shade(c: [f32; 4]) -> [f32; 4] {
    [c[0] * 0.6, c[1] * 0.58, c[2] * 0.64, c[3]]
}

pub fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// What a drawing is made at: the time, the drawing's number (for the hand's small differences).
#[derive(Clone, Copy)]
pub struct Moment {
    pub t: f64,
    pub drawing: i64,
}

/// The trough's half width on the glass (points): a madake culm, split.
pub fn trough(v: &View) -> f64 {
    v.stage().1 * 0.06
}

/// The noodles in the water: each bundle a skein of long white strands, combed out longer the faster the
/// water runs, the strands working loose as the bundle strings out.
pub fn noodles(b: &mut Brush, v: &View, f: &Flume) {
    let sl = f.shown();
    let (d, n) = View::along(sl);
    let w = trough(v);
    let sw = v.stage().1;
    for pass in 0..2 {
        for s in f.strands.iter().flatten() {
            if s.at != Where::Flowing {
                continue;
            }
            let long = sw * (0.1 + 0.07 * (s.v / 2.4).clamp(0.0, 1.6));
            let c = add(
                v.at(s.s, sl),
                n,
                -w * 0.2 + (s.curl * 0.37).sin() * w * 0.12,
            );
            let mut pts = [[0.0; 2]; 11];
            for (j, p) in pts.iter_mut().enumerate() {
                let u = j as f64 / 10.0;
                // the strand trails behind its head, waving less the faster it is drawn out
                let wave = w * (0.22 - 0.08 * (s.v / 3.0).min(1.0));
                let wig = (s.curl * 0.6 + u * 7.0 + s.k * 40.0).sin() * wave * (0.3 + u);
                *p = add(add(c, d, -u * long), n, wig);
            }
            if pass == 0 {
                b.strand(&pts, w * 0.12 + INK * 0.7, [0.20, 0.22, 0.24, 1.0]);
            } else {
                b.strand(&pts, w * 0.12, NOODLE);
            }
        }
    }
}

/// The spring water's spout at the top, and the server's hand dropping each bundle in.
pub fn spout_and_server(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let (x0, sw) = v.stage();
    let top = v.at(0.0, f.shown());
    let w = trough(v);
    // the pipe from the hill, a stream falling from its mouth into the trough's head
    let mouth = [top[0] - sw * 0.005, top[1] - sw * 0.1];
    b.bar(
        [x0 - sw * 0.05, mouth[1] - sw * 0.05],
        mouth,
        w * 0.7,
        BAMBOO,
    );
    let wob = ((m.drawing as f64) * 1.7).sin() * 0.6;
    b.line(mouth, [top[0] + wob, top[1] - w * 0.2], w * 0.32, WATER);
    b.line(
        [mouth[0] + 0.6, mouth[1] + 4.0],
        [top[0] + wob + 0.6, top[1] - w * 0.6],
        w * 0.08,
        FOAM,
    );
    // the server: a white sleeve from the left edge, the hand over the drop, a zaru of coiled sōmen
    let at = v.at(DROP, f.shown());
    let since = f.t - f.dropped_at;
    let tip = if since < 0.5 {
        (since / 0.5 * std::f64::consts::PI).sin()
    } else {
        0.0
    };
    let hand = [at[0] - sw * 0.03, at[1] - sw * 0.24 + tip * sw * 0.05];
    let shoulder = [x0 - sw * 0.06, hand[1] - sw * 0.06];
    b.bar(shoulder, hand, sw * 0.026, [0.93, 0.92, 0.88, 1.0]);
    b.blob(hand, sw * 0.018, [0.93, 0.80, 0.68, 1.0]);
    let zaru = [hand[0] + sw * 0.03, hand[1] + sw * 0.005 + tip * sw * 0.02];
    b.blob(zaru, sw * 0.034, [0.72, 0.62, 0.36, 1.0]);
    b.ring(zaru, sw * 0.024, sw * 0.004, [0.45, 0.36, 0.18, 1.0]);
    b.disc(zaru, sw * 0.02, NOODLE);
    b.ring(zaru, sw * 0.011, sw * 0.003, [0.82, 0.80, 0.74, 1.0]);
    // a bundle falling from it just after the drop
    if since < 0.35 {
        let k = since / 0.35;
        let p = [
            zaru[0] + (at[0] - zaru[0]) * k,
            zaru[1] + (at[1] - zaru[1]) * k * k,
        ];
        let len = sw * 0.03;
        for i in 0..4 {
            let o = i as f64 * 1.6 - 2.4;
            b.line(
                [p[0] + o, p[1] - len],
                [p[0] - o * 0.5, p[1] + len],
                0.9,
                NOODLE,
            );
        }
    }
    if since < 0.8 {
        // the splash where it lands
        let k = (since / 0.8).min(1.0);
        for i in 0..5 {
            let a = -0.4 - i as f64 * 0.55;
            let r = sw * (0.02 + 0.05 * k);
            let q = [at[0] + a.cos() * r, at[1] - w + a.sin() * r * 0.7];
            b.disc(q, sw * 0.006 * (1.0 - k), FOAM);
        }
    }
}

/// The tub at the foot: the water pouring in and the noodles nobody caught, heaped.
pub fn tub(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let (c, half) = v.tub();
    let end = v.at(1.0, f.shown());
    let w = trough(v);
    let wob = ((m.drawing as f64) * 2.3).sin() * 0.7;
    // the water pouring off the open end: clear, its streaks catching the light
    let fall = [c[0] - half * 0.2 + wob, c[1] + 2.0];
    b.wash(end, fall, w * 0.28, w * 0.08, [0.50, 0.66, 0.80, 0.55]);
    for k in [-0.5, 0.1, 0.6] {
        let o = [k * w * 0.3, 0.0];
        b.wash(
            add(end, o, 1.0),
            add(fall, o, 0.6),
            w * 0.03,
            w * 0.04,
            [0.92, 0.96, 1.0, 0.75],
        );
    }
    let depth = half * 1.5;
    // staves and hoops
    b.bar(
        [c[0] - half, c[1]],
        [c[0] - half * 0.85, c[1] + depth],
        half * 0.14,
        WOOD,
    );
    b.bar(
        [c[0] + half, c[1]],
        [c[0] + half * 0.85, c[1] + depth],
        half * 0.14,
        WOOD,
    );
    for k in 0..5 {
        let x = c[0] - half * 0.8 + k as f64 * half * 0.4;
        b.line(
            [x, c[1]],
            [x * 0.98 + c[0] * 0.02, c[1] + depth],
            half * 0.2,
            WOOD,
        );
    }
    for y in [0.25, 0.8] {
        let yy = c[1] + depth * y;
        b.line(
            [c[0] - half * 0.95, yy],
            [c[0] + half * 0.95, yy],
            half * 0.07,
            WOOD_DARK,
        );
    }
    heap(b, f, c, half, depth);
    b.line(
        [c[0] - half, c[1]],
        [c[0] + half, c[1]],
        half * 0.1,
        WOOD_DARK,
    );
}

/// The heap of what reached the tub this round, a tangle of strands mounding up over its rim (`c` and
/// `half`), down its staves (`depth` deep) and onto the boards.
fn heap(b: &mut Brush, f: &Flume, c: [f64; 2], half: f64, depth: f64) {
    // the heap of what reached it this round, a tangle of strands mounding up over the rim: a whole
    // round let through heaps it high and spills it down the staves onto the boards
    let heap = ((f.missed as f64) / (STRANDS as f64 * 4.0)).min(1.0);
    if heap > 0.0 {
        let hr = half * (0.3 + 1.0 * heap);
        let base = [c[0], c[1] + half * 0.2];
        let loops = 4 + (heap * 10.0) as usize;
        for i in 0..loops {
            let a = i as f64 * 2.4;
            let rr = hr * (0.35 + 0.6 * ((i * 7 % 5) as f64 / 4.0));
            let mut pts = [[0.0; 2]; 7];
            for (j, p) in pts.iter_mut().enumerate() {
                let u = j as f64 / 6.0;
                let th = std::f64::consts::PI * (1.0 - u);
                let o = (a + u * 4.0).sin() * hr * 0.12;
                *p = [
                    base[0] + th.cos() * rr + o,
                    base[1] - th.sin() * rr * 0.75 * (0.6 + 0.4 * heap),
                ];
            }
            b.strand(&pts, half * 0.05 + INK * 0.7, [0.30, 0.31, 0.30, 1.0]);
            b.strand(&pts, half * 0.05, NOODLE);
        }
        // past half a round, strands hang over the rim; past most of one they lie on the boards
        let spill = ((heap - 0.45) / 0.55).clamp(0.0, 1.0);
        let hangs = (spill * 7.0).ceil() as usize;
        for i in 0..hangs {
            let e = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = c[0] + e * half * (0.55 + 0.1 * (i % 3) as f64);
            let len = depth * (0.35 + 0.5 * spill) * (0.7 + 0.3 * ((i * 5 % 4) as f64 / 3.0));
            let mut pts = [[0.0; 2]; 6];
            for (j, p) in pts.iter_mut().enumerate() {
                let u = j as f64 / 5.0;
                *p = [
                    x + e * half * (0.35 * u.sqrt()) + (u * 9.0 + i as f64).sin() * half * 0.05,
                    c[1] - half * 0.05 + len * u,
                ];
            }
            b.strand(&pts, half * 0.05 + INK * 0.7, [0.30, 0.31, 0.30, 1.0]);
            b.strand(&pts, half * 0.05, NOODLE);
        }
        if spill > 0.6 {
            let floor = c[1] + depth + half * 0.08;
            for i in 0..4 {
                let x = c[0] - half * (1.1 + 0.25 * i as f64);
                let mut pts = [[0.0; 2]; 6];
                for (j, p) in pts.iter_mut().enumerate() {
                    let u = j as f64 / 5.0;
                    *p = [
                        x + u * half * 0.7,
                        floor + (u * 7.0 + i as f64 * 2.0).sin() * half * 0.06,
                    ];
                }
                b.strand(&pts, half * 0.05 + INK * 0.7, [0.30, 0.31, 0.30, 1.0]);
                b.strand(&pts, half * 0.05, NOODLE);
            }
        }
    }
}
