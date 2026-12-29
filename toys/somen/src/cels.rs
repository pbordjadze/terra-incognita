//! The cels: what moves, inked on the front and painted on the back in colours (as Masaoka's studio painted
//! the cels of a black-and-white film in colour, for the greys the film would make of them), laid over the
//! painted background and photographed (`camera.rs`). Here the flume, its water and noodles, the spout, the
//! server's hand and the tub; the guests and the trays are `people.rs`.

use crate::flume::{Flume, Where, DROP, LENGTH, STRANDS};
use crate::look::View;
use toy_kit::paint::Painter;

/// The inker's line (points) and ink.
pub const INK: f64 = 1.1;
pub const INK_C: [f32; 4] = [0.07, 0.06, 0.06, 1.0];
/// The paints (straight colours: what was brushed on the cels' backs).
pub const BAMBOO: [f32; 4] = [0.62, 0.70, 0.34, 1.0];
pub const BAMBOO_DARK: [f32; 4] = [0.36, 0.44, 0.20, 1.0];
pub const BAMBOO_LIGHT: [f32; 4] = [0.86, 0.88, 0.62, 1.0];
pub const WATER: [f32; 4] = [0.22, 0.42, 0.62, 1.0];
pub const FOAM: [f32; 4] = [0.62, 0.78, 0.9, 1.0];
pub const NOODLE: [f32; 4] = [0.99, 0.98, 0.93, 1.0];
pub const WOOD: [f32; 4] = [0.58, 0.40, 0.22, 1.0];
pub const WOOD_DARK: [f32; 4] = [0.30, 0.19, 0.10, 1.0];

/// A brush in points onto a painter in pixels.
pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub k: f64,
}

impl Brush<'_> {
    fn px(&self, a: [f64; 2]) -> [f32; 2] {
        [(a[0] * self.k) as f32, (a[1] * self.k) as f32]
    }
    pub fn disc(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        let (c, r) = (self.px(c), (r * self.k) as f32);
        self.p.disc(c, r, 0.7, col);
    }
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        let (a, b, r) = (self.px(a), self.px(b), (r * self.k) as f32);
        self.p.line(a, b, r, 0.7, col);
    }
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, col: [f32; 4]) {
        let (c, r, w) = (self.px(c), (r * self.k) as f32, (w * self.k) as f32);
        self.p.ring(c, r, w, 0.7, col);
    }
    /// A disc with its inked outline, and the painter's soft light on its upper left (the modelling the
    /// studio's painters gave a cel with a second, lighter tone).
    pub fn blob(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        self.disc(c, r + INK, INK_C);
        self.disc(c, r, col);
        if r > 2.0 {
            let k = self.k;
            let at = self.px([c[0] - r * 0.28, c[1] - r * 0.3]);
            self.p.disc(
                at,
                (r * 0.38 * k) as f32,
                (r * 0.35 * k) as f32,
                lighter(col),
            );
        }
    }
    /// A stroke with its inked outline, lit along its upper side.
    pub fn bar(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        self.line(a, b, r + INK, INK_C);
        self.line(a, b, r, col);
        if r > 2.0 {
            let k = self.k;
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let mut n = [dy / l, -dx / l];
            if n[1] > 0.0 {
                n = [-n[0], -n[1]];
            }
            let o = [n[0] * r * 0.38, n[1] * r * 0.38];
            let (pa, pb) = (
                self.px([a[0] + o[0], a[1] + o[1]]),
                self.px([b[0] + o[0], b[1] + o[1]]),
            );
            self.p.line(
                pa,
                pb,
                (r * 0.22 * k) as f32,
                (r * 0.3 * k) as f32,
                lighter(col),
            );
        }
    }
    /// A wavy strand through points, drawn as short strokes.
    pub fn strand(&mut self, pts: &[[f64; 2]], r: f64, col: [f32; 4]) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], r, col);
        }
    }
}

/// The second, lighter tone of a paint, half laid on.
fn lighter(c: [f32; 4]) -> [f32; 4] {
    [
        c[0] + (1.0 - c[0]) * 0.35,
        c[1] + (1.0 - c[1]) * 0.35,
        c[2] + (1.0 - c[2]) * 0.35,
        0.55,
    ]
}

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// What a drawing is made at: the time, the drawing's number (for the hand's small differences).
#[derive(Clone, Copy)]
pub struct Moment {
    pub t: f64,
    pub drawing: i64,
}

/// The trough's half width on the glass (points).
pub fn trough(v: &View) -> f64 {
    v.stage().1 * 0.032
}

/// The flume's stands: crossed poles from the ground to the trough, at three places.
pub fn stands(b: &mut Brush, v: &View, f: &Flume) {
    let ground = v.h() * 0.74;
    let r = v.stage().1 * 0.006;
    for s in [0.08, 0.5, 0.93] {
        let top = v.at(s, f.shown());
        let spread = v.stage().1 * 0.05;
        b.bar(
            [top[0] - spread, ground],
            [top[0] + spread * 0.3, top[1]],
            r,
            BAMBOO_DARK,
        );
        b.bar(
            [top[0] + spread, ground],
            [top[0] - spread * 0.3, top[1]],
            r,
            BAMBOO_DARK,
        );
    }
}

/// The trough's back wall and the water in it, the water's streaks running at its speed.
pub fn trough_back(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let (a, z) = (v.at(-0.01, f.shown()), v.at(1.0, f.shown()));
    let (d, n) = View::along(f.shown());
    let w = trough(v);
    b.bar(add(a, n, w * 0.35), add(z, n, w * 0.35), w, BAMBOO);
    // the inside: shadowed back, then the water, thinner the faster it runs (the same water let in)
    b.line(
        add(a, n, w * 0.2),
        add(z, n, w * 0.2),
        w * 0.72,
        BAMBOO_DARK,
    );
    let depth = (w * 0.62 * (1.25 / f.water.max(0.5)).sqrt()).clamp(w * 0.32, w * 0.8);
    b.line(add(a, n, -w * 0.1), add(z, n, -w * 0.1), depth, WATER);
    // streaks: short white dashes carried at the water's speed (fixed to the water, so they read its pace)
    let spacing = 0.035;
    let run = f.t * f.water / LENGTH;
    let phase = run.rem_euclid(spacing);
    let len = (f.water / LENGTH * 0.09).clamp(0.006, 0.03);
    let mut s = phase;
    let mut i = 0;
    while s < 1.0 {
        let lane = [-0.35, 0.15, -0.05][i % 3] * w;
        let p = add(v.at(s, f.shown()), n, lane);
        let q = add(p, d, len * 2.0 * v.stage().1 * 0.46);
        b.line(p, q, w * 0.09, FOAM);
        s += spacing;
        i += 1;
    }
    let _ = m;
}

/// The noodles in the water: each strand a curl of white, the bundle a tangle that strings out.
pub fn noodles(b: &mut Brush, v: &View, f: &Flume) {
    let (d, n) = View::along(f.shown());
    let w = trough(v);
    let long = v.stage().1 * 0.085;
    for s in f.strands.iter().flatten() {
        if s.at != Where::Flowing {
            continue;
        }
        let c = add(
            v.at(s.s, f.shown()),
            n,
            -w * 0.1 + (s.curl * 0.7).sin() * w * 0.3,
        );
        let mut pts = [[0.0; 2]; 9];
        for (j, p) in pts.iter_mut().enumerate() {
            let u = j as f64 / 8.0 - 0.5;
            let wig = (s.curl + u * 11.0).sin() * w * 0.4;
            *p = add(add(c, d, u * long), n, wig);
        }
        b.strand(&pts, w * 0.1 + 0.7, INK_C);
        b.strand(&pts, w * 0.1, NOODLE);
    }
}

/// The trough's front rim and its joints (the nodes of the bamboo).
pub fn trough_front(b: &mut Brush, v: &View, f: &Flume) {
    let (a, z) = (v.at(-0.01, f.shown()), v.at(1.0, f.shown()));
    let (_, n) = View::along(f.shown());
    let w = trough(v);
    b.bar(
        add(a, n, -w * 0.92),
        add(z, n, -w * 0.92),
        w * 0.2,
        BAMBOO_LIGHT,
    );
    let mut s = 0.06;
    while s < 1.0 {
        let p = v.at(s, f.shown());
        b.line(
            add(p, n, -w * 1.05),
            add(p, n, w * 1.2),
            w * 0.14,
            BAMBOO_DARK,
        );
        s += 0.115;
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
    b.line(end, [c[0] - half * 0.2 + wob, c[1] + 2.0], w * 0.38, WATER);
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
    // the heap of what reached it (a bundle's worth shows; it never overflows)
    let heap = ((f.missed as f64) / (STRANDS as f64 * 3.0)).min(1.0);
    if heap > 0.0 {
        let r = half * (0.25 + 0.55 * heap);
        b.disc([c[0], c[1] + half * 0.15], r, NOODLE);
        b.ring(
            [c[0], c[1] + half * 0.15],
            r * 0.55,
            0.7,
            [0.85, 0.84, 0.78, 1.0],
        );
    }
    b.line(
        [c[0] - half, c[1]],
        [c[0] + half, c[1]],
        half * 0.1,
        WOOD_DARK,
    );
}
