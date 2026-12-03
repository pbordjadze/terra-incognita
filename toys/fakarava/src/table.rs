//! The table: every exposure, what lies on the raw film. Man Ray made the rayograph passages of *Le Retour
//! à la raison* (Paris, 1923) with no camera: in the darkroom he cut the film into strips, sprinkled salt
//! and pepper on some, threw pins and thumbtacks on others, turned on the white light for a second or two,
//! shook off the debris and developed it. Whatever lay on the film kept the light off it, so in the print it
//! stands out white on black; what lay raised off the film let the lamp's light creep in under its edge, so
//! its edge is soft, and it throws its shadow larger, as the lamp is nearer it.
//!
//! So here, a frame at a time: the eggs and milt are salt thrown afresh each exposure, the water's
//! drifting specks are pepper, the tide is pins lying along the current, and the fish are cut card laid on
//! the strip a little differently each time; a fish nearer the viewer lies higher toward the lamp, so it is
//! larger and softer. The groupers' marbling is punched through the card. The reef is a heap of
//! things on the strip's lower edge. Everything is painted as how much light it keeps off the film (the red
//! channel); `develop.wgsl` exposes the film and projects it.

use crate::pass::{Act, Cloud, Grouper, Pass, Rng, Shark, HALF, MOON, SURFACE};
use toy_kit::paint::Painter;

/// Where the pass lies on the strip for this screen.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    /// pixels a metre on the film
    pub s: f64,
    /// the reef's top, middle of the pass, in pixels
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub ppp: f64,
    /// the lamp's foot on the table (px)
    pub lamp: [f64; 2],
}

impl Strip {
    pub fn new(size: [f64; 2], ppp: f64) -> Strip {
        let (w, h) = (size[0], size[1]);
        let s = (h / 27.5).min(w / 9.0);
        let origin = [w * 0.5, h - 2.6 * s];
        Strip {
            s,
            origin,
            size,
            ppp,
            lamp: [w * 0.5, h * 0.46],
        }
    }
    /// A place in the pass (m) on the film, as it lies flat on it.
    pub fn flat(&self, w: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + w[0] * self.s,
            self.origin[1] - w[1] * self.s,
        ]
    }
    /// And back.
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.s,
            (self.origin[1] - px[1]) / self.s,
        ]
    }
    /// How much larger a thing raised to `z` (0..1) throws its shadow: the lamp is above the table at
    /// about twice the highest thing's height.
    pub fn grow(z: f64) -> f64 {
        1.0 / (1.0 - 0.42 * z.clamp(0.0, 1.0))
    }
    /// Where a thing at `w`, raised to `z`, throws its shadow (px), and how large.
    pub fn cast(&self, w: [f64; 2], z: f64) -> ([f64; 2], f64) {
        let p = self.flat(w);
        let k = Strip::grow(z);
        (
            [
                self.lamp[0] + (p[0] - self.lamp[0]) * k,
                self.lamp[1] + (p[1] - self.lamp[1]) * k,
            ],
            k,
        )
    }
    /// The soft edge of a thing raised to `z` (px): the lamp's light creeping in under it.
    pub fn soft(&self, z: f64) -> f32 {
        let h = 0.42 * z.clamp(0.0, 1.0);
        (self.ppp * 0.4 + self.s * 0.13 * h / (1.0 - h)) as f32
    }
    /// The x (m) of the screen's left and right edges at the film.
    pub fn span(&self) -> (f64, f64) {
        (
            -self.origin[0] / self.s,
            (self.size[0] - self.origin[0]) / self.s,
        )
    }
}

/// Light kept off: `a` of it (1 opaque card, less for a thing light passes through).
fn keep(a: f64) -> [f32; 4] {
    let a = a.clamp(0.0, 1.0) as f32;
    [a, 0.0, 0.0, 1.0]
}

/// The copies of a thing at `x` (m) that fall on the screen, the water wrapping round.
fn copies(x: f64, strip: &Strip, margin: f64) -> impl Iterator<Item = f64> {
    let (l, r) = strip.span();
    [-2.0, 0.0, 2.0]
        .into_iter()
        .map(move |k| x + k * HALF)
        .filter(move |x| *x > l - margin && *x < r + margin)
}

/// Everything on the strip for exposure `e`.
pub fn lay(p: &mut Painter, pass: &Pass, strip: &Strip, e: u64, still: bool) {
    let mut r = Rng((0xA5A5_1923 ^ e.wrapping_mul(0x9E37_79B9)) | 1);
    // (with Reduce Motion the strip is laid the same way each time: nothing jumps)
    let jit = if still { 0.0 } else { 1.0 };
    moon(p, strip, pass.on[MOON]);
    surface(p, strip, pass.t);
    pepper(p, strip, &mut r, jit);
    pins(p, strip, pass.u, &mut r);
    for c in &pass.clouds {
        salt(p, strip, c, e, jit);
    }
    // far things first: nearer lie on top of them
    let mut order: [(f64, u16, bool); 300] = [(0.0, 0, false); 300];
    let mut n = 0;
    for (i, g) in pass.g.iter().enumerate() {
        if n < order.len() {
            order[n] = (g.z, i as u16, false);
            n += 1;
        }
    }
    for (i, s) in pass.s.iter().enumerate() {
        if n < order.len() {
            order[n] = (s.z, i as u16, true);
            n += 1;
        }
    }
    order[..n].sort_by(|a, b| a.0.total_cmp(&b.0));
    for &(_, i, shark) in &order[..n] {
        let w = jit * 0.5 * strip.ppp;
        let off = [r.signed() * w, r.signed() * w];
        if shark {
            shark_card(p, strip, &pass.s[i as usize], off);
        } else {
            grouper_card(p, strip, &pass.g[i as usize], off);
        }
    }
    reef(p, strip);
}

/// The moon above the water: a round thing laid high at the strip's top corner (full, or not).
fn moon(p: &mut Painter, strip: &Strip, full: bool) {
    let w = [strip.span().0 + 2.0, SURFACE + 1.3];
    let (c, k) = strip.cast(w, 0.1);
    let rad = (0.95 * strip.s * k) as f32;
    let soft = strip.soft(0.5);
    let c = [c[0] as f32, c[1] as f32];
    p.disc(c, rad, soft, keep(1.0));
    if !full {
        // a lens of black card laid over most of it: a thin crescent left
        p.disc(
            [c[0] + rad * 0.55, c[1] - rad * 0.12],
            rad * 1.02,
            soft,
            keep(0.0),
        );
    }
}

/// The surface seen from under it: a sheet of rippled glass, its ridges gathering the light.
fn surface(p: &mut Painter, strip: &Strip, t: f64) {
    let (l, r) = strip.span();
    let y = SURFACE;
    let n = 70;
    for band in 0..3 {
        let mut prev: Option<[f32; 2]> = None;
        for i in 0..=n {
            let x = l - 1.0 + (r - l + 2.0) * i as f64 / n as f64;
            let h = y - band as f64 * 0.35
                + 0.18 * (x * 1.7 + t * 0.9 + band as f64).sin()
                + 0.1 * (x * 4.3 - t * 1.4).sin();
            let q = strip.flat([x, h]);
            let q = [q[0] as f32, q[1] as f32];
            if let Some(a) = prev {
                let th = (0.9 - 0.25 * band as f64) * strip.ppp;
                p.line(
                    a,
                    q,
                    th as f32,
                    1.2 * strip.ppp as f32,
                    keep(0.55 - 0.15 * band as f64),
                );
            }
            prev = Some(q);
        }
    }
}

/// Pepper: specks in the water, thrown anew every exposure.
fn pepper(p: &mut Painter, strip: &Strip, r: &mut Rng, jit: f64) {
    let n = 45;
    for _ in 0..n {
        let x = r.uniform() * strip.size[0];
        let y = r.uniform() * strip.size[1] * 0.93;
        let rad = (0.5 + 1.3 * r.uniform() * r.uniform()) * strip.ppp;
        let c = [x as f32, y as f32];
        p.disc(c, rad as f32, 0.4, keep(1.0));
        if jit > 0.0 && r.uniform() < 0.5 {
            let o = rad * 0.8;
            p.disc(
                [
                    c[0] + (r.signed() * o) as f32,
                    c[1] + (r.signed() * o) as f32,
                ],
                (rad * 0.7) as f32,
                0.4,
                keep(1.0),
            );
        }
    }
}

/// Pins thrown on the strip: lying along the current where it runs, every way in slack water.
fn pins(p: &mut Painter, strip: &Strip, u: f64, r: &mut Rng) {
    let speed = (u.abs() / 0.5).min(2.5);
    let n = (5.0 + 9.0 * speed) as usize;
    for _ in 0..n {
        let c = [
            r.uniform() * strip.size[0],
            r.range(0.12, 0.8) * strip.size[1],
        ];
        let calm = (1.0 - speed).max(0.0);
        let ang = r.signed() * (0.12 + 3.0 * calm);
        let dir = if u < 0.0 { -1.0 } else { 1.0 };
        let len = r.range(9.0, 15.0) * strip.ppp;
        let d = [ang.cos() * dir * len, ang.sin() * len];
        let a = [(c[0] - d[0] * 0.5) as f32, (c[1] - d[1] * 0.5) as f32];
        let b = [(c[0] + d[0] * 0.5) as f32, (c[1] + d[1] * 0.5) as f32];
        p.line(a, b, (0.35 * strip.ppp) as f32, 0.5, keep(0.9));
        // the head, upstream
        p.disc(a, (0.95 * strip.ppp) as f32, 0.5, keep(0.95));
    }
}

/// Salt: a cloud of eggs and milt, its crystals thrown anew every exposure where the cloud hangs, a milky
/// haze of finer salt round them.
fn salt(p: &mut Painter, strip: &Strip, c: &Cloud, e: u64, jit: f64) {
    let fresh = (-c.age / 9.0).exp();
    let mut r = Rng((((c.seed as u64) << 20) ^ (e as f64 * jit) as u64) | 1);
    for x in copies(c.p[0], strip, c.r + 2.0) {
        let mid = strip.flat([x, c.p[1]]);
        let rad = c.r * strip.s;
        // the haze: fine salt too small to tell apart
        for k in 0..4 {
            let o = [r.signed() * rad * 0.3, r.signed() * rad * 0.3];
            let hz = rad * (0.75 + 0.2 * k as f64);
            p.disc(
                [(mid[0] + o[0]) as f32, (mid[1] + o[1]) as f32],
                hz as f32,
                (rad * 0.45) as f32,
                keep((0.12 + 0.35 * fresh) * c.mass.min(1.2)),
            );
        }
        // at the moment of release the spawn is the brightest thing in the water: a dense core of salt
        let flash = (1.0 - c.age / 1.8).max(0.0);
        if flash > 0.0 {
            p.disc(
                [mid[0] as f32, mid[1] as f32],
                (rad * (0.7 + 0.5 * (1.0 - flash))) as f32,
                (rad * 0.35) as f32,
                keep(0.98 * flash.sqrt()),
            );
        }
        let n = ((60.0 + 220.0 * fresh) * c.mass.min(1.4)) as usize;
        for _ in 0..n {
            // a gaussian-ish scatter: the sum of three throws
            let gx = (r.signed() + r.signed() + r.signed()) / 3.0;
            let gy = (r.signed() + r.signed() + r.signed()) / 3.0;
            let q = [mid[0] + gx * rad * 1.6, mid[1] + gy * rad * 1.3];
            let g = (0.45 + 1.0 * r.uniform() * r.uniform()) * strip.ppp * (1.0 + 0.8 * fresh);
            p.disc([q[0] as f32, q[1] as f32], g as f32, 0.35, keep(1.0));
        }
    }
}

/// A grey reef shark cut from card: long snout, the tall first dorsal, sickle pectorals, the tail's long
/// upper lobe; the tail lobe foreshortens as it beats across.
fn shark_card(p: &mut Painter, strip: &Strip, s: &Shark, off: [f64; 2]) {
    let shake = if s.shake > 0.0 {
        0.12 * (s.shake * 40.0).sin()
    } else {
        0.0
    };
    for x in copies(s.p[0], strip, 3.0) {
        let (c, k) = strip.cast([x, s.p[1]], s.z);
        let len = s.len * strip.s * k;
        let f = s.face.clamp(-1.0, 1.0);
        let fs = if f.abs() < 0.15 { 0.15 * f.signum() } else { f };
        let tilt = (s.v[1] / (s.v[0].abs() + 0.6)).clamp(-0.5, 0.5) * 0.6 + shake;
        let soft = strip.soft(s.z);
        let pt = |u: f64, v: f64| -> [f32; 2] {
            // u along the body from the snout (0) to the tail's tip (1), v up (in lengths)
            let bx = (0.45 - u) * fs;
            let by = v + (u - 0.45) * tilt * fs.signum() * fs.abs();
            [
                (c[0] + bx * len + off[0]) as f32,
                (c[1] - by * len + off[1]) as f32,
            ]
        };
        let swing = s.beat.sin();
        let lenf = len as f32;
        // the body: thickest a third back, tapering to the tail's root
        let body: [(f64, f64, f64); 8] = [
            (0.0, 0.004, 0.012),
            (0.06, 0.008, 0.032),
            (0.16, 0.01, 0.055),
            (0.3, 0.008, 0.066),
            (0.44, 0.0, 0.056),
            (0.58, -0.004, 0.038),
            (0.7, -0.002 + 0.006 * swing, 0.022),
            (0.78, 0.0 + 0.012 * swing, 0.014),
        ];
        for w in body.windows(2) {
            let (a, b) = (w[0], w[1]);
            p.line(
                pt(a.0, a.1),
                pt(b.0, b.1),
                (a.2.max(b.2) * len) as f32,
                soft,
                keep(1.0),
            );
        }
        // the first dorsal fin, a tall swept triangle
        fin(
            p,
            &pt,
            [(0.27, 0.05), (0.36, 0.05)],
            (0.37, 0.16),
            lenf,
            soft,
        );
        // a pectoral, swept down and back
        fin(
            p,
            &pt,
            [(0.2, -0.03), (0.27, -0.04)],
            (0.36, -0.14),
            lenf,
            soft,
        );
        // the small second dorsal and anal fins
        fin(
            p,
            &pt,
            [(0.64, 0.025), (0.68, 0.02)],
            (0.7, 0.055),
            lenf,
            soft,
        );
        fin(
            p,
            &pt,
            [(0.62, -0.025), (0.66, -0.02)],
            (0.68, -0.05),
            lenf,
            soft,
        );
        // the tail: a long upper lobe, a short lower, foreshortened as it beats across
        let across = 0.55 + 0.45 * swing.abs();
        fin(
            p,
            &pt,
            [(0.7, 0.02), (0.8, 0.0)],
            (1.0, 0.035 + 0.13 * across),
            lenf,
            soft,
        );
        fin(
            p,
            &pt,
            [(0.73, -0.015), (0.81, 0.0)],
            (0.9, -0.03 - 0.07 * across),
            lenf,
            soft,
        );
    }
}

/// A fin: a triangle of card from a base to a tip, filled with strokes.
fn fin(
    p: &mut Painter,
    pt: &dyn Fn(f64, f64) -> [f32; 2],
    base: [(f64, f64); 2],
    tip: (f64, f64),
    len: f32,
    soft: f32,
) {
    let t = pt(tip.0, tip.1);
    for k in 0..7 {
        let a = k as f64 / 6.0;
        let b = (
            base[0].0 + (base[1].0 - base[0].0) * a,
            base[0].1 + (base[1].1 - base[0].1) * a,
        );
        p.line(pt(b.0, b.1), t, len * 0.011 + 0.6, soft, keep(1.0));
    }
}

/// A camouflage grouper cut from card: a deep body, a rounded tail, the spiny dorsal stuck with pins, its
/// marbling punched through the card so it prints as dark blotches.
fn grouper_card(p: &mut Painter, strip: &Strip, g: &Grouper, off: [f64; 2]) {
    let hidden = g.act == Act::Flee && g.p[1] < 0.9;
    for x in copies(g.p[0], strip, 1.5) {
        let (c, k) = strip.cast([x, g.p[1]], g.z);
        let len = g.len * strip.s * k;
        let f = g.face.clamp(-1.0, 1.0);
        let fs = if f.abs() < 0.2 { 0.2 * f.signum() } else { f };
        let climb = (g.v[1] / (g.v[0].abs() + 0.8)).clamp(-1.0, 1.2);
        let (sn, cs) = (climb * 0.55).sin_cos();
        let soft = strip.soft(g.z);
        let pt = |u: f64, v: f64| -> [f32; 2] {
            let bx = (0.45 - u) * fs;
            // turned up as it climbs
            let rx = bx * cs - v * sn * fs.signum();
            let ry = v * cs + bx * sn * fs.signum();
            [
                (c[0] + rx * len + off[0]) as f32,
                (c[1] - ry * len + off[1]) as f32,
            ]
        };
        let deep = if g.female { 0.15 } else { 0.13 };
        let a = if hidden { 0.6 } else { 1.0 };
        // the body: a deep oval from the jaw to the tail's root
        p.line(
            pt(0.12, 0.0),
            pt(0.62, 0.0),
            (deep * len) as f32,
            soft,
            keep(a),
        );
        p.disc(pt(0.06, -0.01), (0.09 * len) as f32, soft, keep(a));
        p.line(
            pt(0.6, 0.0),
            pt(0.8, 0.0),
            (0.07 * len) as f32,
            soft,
            keep(a),
        );
        // the tail, rounded, beating
        let beat = 0.03 * g.tail.sin();
        for k in 0..4 {
            let v = (k as f64 - 1.5) * 0.04 + beat;
            p.line(
                pt(0.78, beat * 0.3),
                pt(0.93, v * 1.4),
                (0.035 * len) as f32,
                soft,
                keep(a),
            );
        }
        // the dorsal: pins along the back, the soft fin behind them
        for i in 0..8 {
            let u = 0.2 + 0.05 * i as f64;
            let rise = deep + 0.07 + 0.015 * (i as f64 - 3.0).abs().min(2.0);
            p.line(
                pt(u, deep * 0.8),
                pt(u + 0.025, rise),
                (0.006 * len + 0.3) as f32,
                soft,
                keep(a),
            );
        }
        p.line(
            pt(0.58, deep),
            pt(0.7, 0.06),
            (0.04 * len) as f32,
            soft,
            keep(a),
        );
        p.line(
            pt(0.55, -deep),
            pt(0.68, -0.06),
            (0.035 * len) as f32,
            soft,
            keep(a),
        );
        // the marbling punched through
        let mut r = Rng((g.seed as u64 * 2_654_435_761) | 1);
        for _ in 0..5 {
            let u = r.range(0.14, 0.66);
            let v = r.signed() * deep * 0.6;
            let rad = r.range(0.012, 0.024) * len;
            p.disc(pt(u, v), rad as f32, soft + 0.3, keep(0.5));
        }
        // the eye
        p.disc(pt(0.08, 0.04), (0.012 * len + 0.4) as f32, 0.5, keep(0.1));
    }
}

/// The reef along the strip's lower edge: coral heads and rubble piled on the film, a little light coming
/// through where the heap is thin, dark crevices between.
fn reef(p: &mut Painter, strip: &Strip) {
    let (l, r) = strip.span();
    let x0 = (l - 1.0).floor();
    let mut x = x0;
    while x < r + 1.0 {
        let mut rng = Rng(((x * 7.0).round() as i64 as u64).wrapping_mul(0x2545_F491) | 1);
        let h = 0.35 + 0.6 * rng.uniform() + 0.5 * (x * 0.6).sin().max(0.0);
        let rad = rng.range(0.5, 1.1);
        let q = strip.flat([x + rng.signed() * 0.2, h - rad]);
        p.disc(
            [q[0] as f32, q[1] as f32],
            (rad * strip.s) as f32,
            (1.5 * strip.ppp) as f32,
            keep(rng.range(0.9, 1.0)),
        );
        // a branch of coral standing up from it
        if rng.uniform() < 0.45 {
            let top = strip.flat([x + rng.signed() * 0.5, h + rng.range(0.3, 0.9)]);
            p.line(
                [q[0] as f32, (q[1] - rad * strip.s * 0.6) as f32],
                [top[0] as f32, top[1] as f32],
                (0.07 * strip.s) as f32,
                strip.ppp as f32,
                keep(0.9),
            );
        }
        // a crevice
        if rng.uniform() < 0.3 {
            let cq = strip.flat([x + 0.3, h * 0.4]);
            p.disc(
                [cq[0] as f32, cq[1] as f32],
                (0.18 * strip.s) as f32,
                (2.0 * strip.ppp) as f32,
                keep(0.15),
            );
        }
        x += 0.42;
    }
    // the rubble below, down past the strip's edge
    let a = strip.flat([l - 1.0, -2.0]);
    let b = strip.flat([r + 1.0, -2.0]);
    p.line(
        [a[0] as f32, a[1] as f32],
        [b[0] as f32, b[1] as f32],
        (1.8 * strip.s) as f32,
        (2.0 * strip.ppp) as f32,
        keep(0.97),
    );
}
