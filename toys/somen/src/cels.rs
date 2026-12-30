//! The cels: what moves, inked on the front and painted on the back in colours (as Masaoka's studio painted
//! the cels of a black-and-white film in colour, for the greys the film would make of them), laid over the
//! painted background and photographed (`camera.rs`). Here the flume, its water and noodles, the spout, the
//! server's hand and the tub; the guests and the trays are `people.rs`.

use crate::flume::{Flume, Where, DROP, LENGTH, STRANDS};
use crate::look::View;
use toy_kit::paint::Painter;

/// The inker's line (points) and ink.
pub const INK: f64 = 0.9;
pub const INK_C: [f32; 4] = [0.07, 0.06, 0.06, 1.0];
/// The paints (straight colours: what was brushed on the cels' backs).
pub const BAMBOO: [f32; 4] = [0.44, 0.54, 0.25, 1.0];
pub const BAMBOO_DARK: [f32; 4] = [0.28, 0.34, 0.15, 1.0];
pub const BAMBOO_LIGHT: [f32; 4] = [0.66, 0.74, 0.44, 1.0];
pub const WATER: [f32; 4] = [0.16, 0.31, 0.46, 1.0];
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
    /// A disc with its inked outline, painted as the studio's painters modelled a cel: a shadow tone, the
    /// body's tone laid soft over it toward the light (upper left), and a soft light on top, all inside the
    /// line, so the greys run smoothly as the film's did.
    pub fn blob(&mut self, c: [f64; 2], r: f64, col: [f32; 4]) {
        self.disc(c, r + INK, INK_C);
        self.disc(c, r, shade(col));
        if r > 1.5 {
            let k = self.k;
            let at = self.px([c[0] - r * 0.07, c[1] - r * 0.08]);
            self.p
                .disc(at, (r * 0.68 * k) as f32, (r * 0.14 * k) as f32, col);
            let hi = self.px([c[0] - r * 0.34, c[1] - r * 0.38]);
            self.p.disc(
                hi,
                (r * 0.24 * k) as f32,
                (r * 0.16 * k) as f32,
                lighter(col),
            );
        }
    }
    /// A stroke with its inked outline, modelled as `blob`: lit along its upper side.
    pub fn bar(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
        self.line(a, b, r + INK, INK_C);
        self.line(a, b, r, shade(col));
        if r > 1.5 {
            let k = self.k;
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let mut n = [dy / l, -dx / l];
            if n[1] > 0.0 {
                n = [-n[0], -n[1]];
            }
            let o = [n[0] * r * 0.1, n[1] * r * 0.1];
            let (pa, pb) = (
                self.px([a[0] + o[0], a[1] + o[1]]),
                self.px([b[0] + o[0], b[1] + o[1]]),
            );
            self.p
                .line(pa, pb, (r * 0.68 * k) as f32, (r * 0.14 * k) as f32, col);
            let o = [n[0] * r * 0.42, n[1] * r * 0.42];
            let (pa, pb) = (
                self.px([a[0] + o[0], a[1] + o[1]]),
                self.px([b[0] + o[0], b[1] + o[1]]),
            );
            self.p.line(
                pa,
                pb,
                (r * 0.18 * k) as f32,
                (r * 0.16 * k) as f32,
                lighter(col),
            );
        }
    }
    /// A soft wash of paint (no line): a brushed tone, its edge feathered `soft` points.
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64, col: [f32; 4]) {
        let (a, b) = (self.px(a), self.px(b));
        self.p
            .line(a, b, (r * self.k) as f32, (soft * self.k) as f32, col);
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
    [c[0] * 0.7, c[1] * 0.68, c[2] * 0.72, c[3]]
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

/// The trough's half width on the glass (points): a madake culm, split.
pub fn trough(v: &View) -> f64 {
    v.stage().1 * 0.06
}

/// The paints of split bamboo: the culm's skin, its shadow, the pale inside and the cut edge.
pub const INSIDE: [f32; 4] = [0.70, 0.64, 0.44, 1.0];
pub const CUT: [f32; 4] = [0.96, 0.93, 0.78, 1.0];

/// The flume's stands: bamboo poles crossed and lashed with rope, from the ground to the trough.
pub fn stands(b: &mut Brush, v: &View, f: &Flume) {
    let ground = v.h() * 0.76;
    let r = v.stage().1 * 0.008;
    for s in [0.07, 0.5, 0.93] {
        let top = v.at(s, f.shown());
        let spread = v.stage().1 * 0.06;
        let tie = [top[0], top[1] + trough(v) * 1.3];
        for e in [-1.0, 1.0] {
            let foot = [top[0] + e * spread, ground];
            let head = [top[0] - e * spread * 0.35, top[1] - trough(v) * 0.2];
            b.bar(foot, head, r, BAMBOO_DARK);
            // a node or two along the pole
            for k in [0.3, 0.62] {
                let p = [
                    foot[0] + (head[0] - foot[0]) * k,
                    foot[1] + (head[1] - foot[1]) * k,
                ];
                b.line([p[0] - r, p[1]], [p[0] + r, p[1]], r * 0.3, INK_C);
            }
        }
        // the rope's lashing where they cross
        for k in 0..3 {
            let y = tie[1] + (k as f64 - 1.0) * r * 0.9;
            b.line(
                [tie[0] - r * 1.6, y - r * 0.4],
                [tie[0] + r * 1.6, y + r * 0.4],
                r * 0.42,
                [0.78, 0.70, 0.52, 1.0],
            );
        }
    }
}

/// The inside of the split culm (its far wall, pale) and the water running in its hollow, thinner the
/// faster it runs, the light on it carried at its speed.
pub fn trough_back(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let sl = f.shown();
    let (a, z) = (v.at(-0.01, sl), v.at(1.0, sl));
    let (d, n) = View::along(sl);
    let w = trough(v);
    let len = v.stage().1 * 0.94;
    // the far wall's cut edge, then its inside, darker toward the hollow
    b.line(
        add(a, n, w * 0.78),
        add(z, n, w * 0.78),
        w * 0.2 + INK,
        INK_C,
    );
    b.line(add(a, n, w * 0.78), add(z, n, w * 0.78), w * 0.12, CUT);
    b.line(
        add(a, n, w * 0.2),
        add(z, n, w * 0.2),
        w * 0.56,
        shade(INSIDE),
    );
    b.wash(
        add(a, n, w * 0.42),
        add(z, n, w * 0.42),
        w * 0.28,
        w * 0.14,
        INSIDE,
    );
    // the water in the hollow: deep and slow, or thin and quick (the same water let in)
    let depth = (w * 0.42 * (1.25 / f.water.max(0.5)).sqrt()).clamp(w * 0.3, w * 0.48);
    let wc = [-0.22 * w, 0.0];
    b.line(add(a, n, wc[0]), add(z, n, wc[0]), depth, WATER);
    b.wash(
        add(a, n, wc[0] + depth * 0.35),
        add(z, n, wc[0] + depth * 0.35),
        depth * 0.4,
        depth * 0.3,
        [0.26, 0.44, 0.60, 0.7],
    );
    // the light on the water: long soft glints fixed to the water, so they run at its speed, and longer
    // the faster it runs
    let spacing = 0.045;
    let run = f.t * f.water / LENGTH;
    let streak = (f.water / LENGTH * 0.2).clamp(0.012, 0.06);
    let mut i = 0;
    let mut s = run.rem_euclid(spacing) - spacing;
    while s < 1.0 {
        let lane = [0.45, -0.2, 0.15, -0.45][i % 4] * depth + wc[0];
        let jitter = ((i as f64) * 2.39 + (run / spacing).floor() * 0.7).sin() * 0.012;
        let s0 = (s + jitter).clamp(0.0, 1.0);
        let s1 =
            (s + jitter + streak * (0.5 + 0.5 * ((i as f64) * 1.7).sin().abs())).clamp(0.0, 1.0);
        if s1 > s0 {
            let p = add(v.at(s0, sl), n, lane);
            let q = add(v.at(s1, sl), n, lane);
            b.wash(p, q, depth * 0.1, depth * 0.14, [0.84, 0.92, 0.98, 0.7]);
        }
        s += spacing;
        i += 1;
    }
    // ripples where the water crosses a joint between lengths of bamboo
    for j in JOINTS {
        let p = v.at(j, sl);
        let wob = ((m.drawing as f64) * 1.9 + j * 20.0).sin() * 0.25;
        for k in 0..3 {
            let o = add(p, d, (k as f64 * 0.012 + 0.006) * len);
            b.wash(
                add(o, n, -depth * (0.6 + wob * 0.3)),
                add(add(o, d, 0.006 * len), n, depth * (0.6 - wob * 0.3)),
                depth * 0.08,
                depth * 0.08,
                [0.88, 0.94, 0.98, 0.8],
            );
        }
    }
}

/// Where one length of bamboo lies into the next (fractions along the flume).
const JOINTS: [f64; 2] = [0.355, 0.68];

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

/// The trough's near wall: the culm's green skin, round, its cut edge on top, its nodes (whose walls inside
/// are knocked out so the water runs), and the joints between lengths.
pub fn trough_front(b: &mut Brush, v: &View, f: &Flume) {
    let sl = f.shown();
    let (a, z) = (v.at(-0.01, sl), v.at(1.0, sl));
    let (d, n) = View::along(sl);
    let w = trough(v);
    let len = v.stage().1 * 0.94;
    let lo = -w * 0.9;
    b.bar(add(a, n, lo), add(z, n, lo), w * 0.3, BAMBOO);
    // the cut edge, pale, along its top
    b.line(
        add(a, n, lo + w * 0.3),
        add(z, n, lo + w * 0.3),
        w * 0.08 + INK,
        INK_C,
    );
    b.line(
        add(a, n, lo + w * 0.3),
        add(z, n, lo + w * 0.3),
        w * 0.065,
        CUT,
    );
    // nodes: a ridge across the skin, a dark line under a light one
    let mut s = 0.03;
    while s < 1.0 {
        let p = v.at(s, sl);
        b.line(
            add(p, n, lo + w * 0.22),
            add(p, n, lo - w * 0.28),
            w * 0.05,
            BAMBOO_DARK,
        );
        let p2 = add(p, d, w * 0.1);
        b.line(
            add(p2, n, lo + w * 0.2),
            add(p2, n, lo - w * 0.26),
            w * 0.035,
            BAMBOO_LIGHT,
        );
        s += 0.105;
    }
    // where one length lies into the next: the upper one's end, a ring over the lower
    for j in JOINTS {
        let p = add(v.at(j, sl), d, -0.004 * len);
        b.line(
            add(p, n, lo + w * 0.38),
            add(p, n, lo - w * 0.36),
            w * 0.11 + INK,
            INK_C,
        );
        b.line(
            add(p, n, lo + w * 0.36),
            add(p, n, lo - w * 0.34),
            w * 0.1,
            BAMBOO,
        );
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
    b.line(
        [c[0] - half, c[1]],
        [c[0] + half, c[1]],
        half * 0.1,
        WOOD_DARK,
    );
}
