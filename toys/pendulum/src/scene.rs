//! The Panthéon's floor seen from the gallery, as the camera of a totalisation sees it: in the dark, only
//! what carries a light or is lit leaves anything on the frame. Each film frame is one long exposure
//! (`EXPOSURE`): the shutter stays open while the lit wire and the bob swing, so their path builds up a solid
//! of light, a sail brightest at its ends where the bob slows. Pegs are lit where they stand; one toppling
//! leaves its fall as a fan. The stylus's lines on the floor and the marks of the rounds are lit as well.
//!
//! The camera: a pinhole on the gallery, above and south of the ring, looking down into it (metres).

use crate::swing::{self, Swing, AMP, BOB, PEGS, PEG_H, PEG_R, RING, WIRE};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, TAU};
use toy_kit::paint::Painter;

/// How long the shutter stays open for each frame (s, swing time): more than half of a swing's half.
pub const EXPOSURE: f64 = 1.2;
/// The film's frames a second: the picture is exposed afresh this often.
pub const FPS: f64 = 24.0;
/// The lights a frame's exposure is built from (the wire's and the bob's places through the exposure).
const STEPS: usize = 60;

/// The players' gels, and the plain light of the Earth alone.
pub const GELS: [[f32; 3]; 4] = [
    [1.0, 0.66, 0.30],
    [0.40, 0.66, 1.0],
    [1.0, 0.42, 0.52],
    [0.50, 0.95, 0.55],
];
pub const PLAIN: [f32; 3] = [1.0, 0.88, 0.70];

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    eye: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    fwd: [f32; 3],
    f: f32,
    c: [f32; 2],
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Cam {
    /// The gallery's view for a screen of `size` pixels: the ring a little below the middle, as wide as fits.
    pub fn new(size: [f32; 2]) -> Cam {
        let eye = [0.0, -12.0, 16.5];
        let target = [0.0, 0.6, 0.0];
        let fwd = norm(sub(target, eye));
        let right = norm(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        let d = dot(sub([0.0, 0.0, 0.0], eye), fwd);
        let f = (0.46 * w * d / (AMP + 0.7)).min(0.36 * h * d / (AMP + 0.7));
        let mut cam = Cam {
            eye,
            right,
            up,
            fwd,
            f,
            c: [w * 0.5, 0.0],
        };
        // the ring's middle at 55% of the way down
        let o = cam.project([0.0, 0.0, 0.0]);
        cam.c[1] = h * 0.55 - o[1];
        cam
    }

    /// A point in the hall (m) on the screen (px); a point behind the eye goes far off.
    pub fn project(&self, p: [f32; 3]) -> [f32; 2] {
        let d = sub(p, self.eye);
        let z = dot(d, self.fwd).max(0.05);
        [
            self.c[0] + self.f * dot(d, self.right) / z,
            self.c[1] - self.f * dot(d, self.up) / z,
        ]
    }

    /// Where a point of the screen (px) lies on the floor (m), if it looks down to it.
    pub fn floor(&self, s: [f32; 2]) -> Option<[f32; 2]> {
        let x = (s[0] - self.c[0]) / self.f;
        let y = -(s[1] - self.c[1]) / self.f;
        let ray = [
            self.fwd[0] + self.right[0] * x + self.up[0] * y,
            self.fwd[1] + self.right[1] * x + self.up[1] * y,
            self.fwd[2] + self.right[2] * x + self.up[2] * y,
        ];
        if ray[2] >= -1e-4 {
            return None;
        }
        let k = -self.eye[2] / ray[2];
        Some([self.eye[0] + ray[0] * k, self.eye[1] + ray[1] * k])
    }

    /// How many pixels a metre is at a point of the hall.
    pub fn scale(&self, p: [f32; 3]) -> f32 {
        self.f / dot(sub(p, self.eye), self.fwd).max(0.05)
    }
}

/// The sand of Foucault's ridge round the ring, a grain at a time (floor frame, m) and how much each
/// catches the light.
pub fn sand(seed: u32) -> Vec<([f32; 2], f32)> {
    let mut s = seed;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s as f32 / u32::MAX as f32
    };
    (0..1100)
        .map(|_| {
            let a = rnd() * TAU;
            // a ridge: most grains near its crest, a few strewn
            let r = RING + 0.62 + (rnd() + rnd() + rnd() - 1.5) * 0.22;
            ([r * a.cos(), r * a.sin()], rnd().powi(3))
        })
        .collect()
}

/// The plane's angle (picture frame) over the last moments of swing time, to expose a frame that spans a
/// turn of the floor as a fan.
#[derive(Default)]
pub struct History(VecDeque<(f64, f32)>);

impl History {
    pub fn push(&mut self, t: f64, a: f32) {
        if self.0.back().is_some_and(|b| b.0 >= t) {
            self.0.clear();
        }
        self.0.push_back((t, a));
        while self.0.len() > 2 && self.0[1].0 < t - EXPOSURE - 0.2 {
            self.0.pop_front();
        }
        if self.0.len() > 400 {
            self.0.pop_front();
        }
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// The plane's angle at `t`, unwrapped about `now` (its angle now).
    fn at(&self, t: f64, now: f32) -> f32 {
        let mut best = now;
        let mut prev: Option<(f64, f32)> = None;
        for &(ti, ai) in self.0.iter().rev() {
            if ti <= t {
                best = match prev {
                    Some((tn, an)) if tn > ti => {
                        let k = ((t - ti) / (tn - ti)) as f32;
                        an + swing::wrap(ai - an) * (1.0 - k)
                    }
                    _ => ai,
                };
                return now + swing::wrap(best - now);
            }
            prev = Some((ti, ai));
        }
        if let Some(&(_, a)) = self.0.front() {
            best = a;
        }
        now + swing::wrap(best - now)
    }
}

fn gel(c: [f32; 3], k: f32) -> [f32; 4] {
    [c[0], c[1], c[2], k]
}

/// What the picture needs beside the swing.
pub struct Look<'a> {
    pub cam: &'a Cam,
    pub sand: &'a [([f32; 2], f32)],
    pub history: &'a History,
    /// The frame's time (swing time, on the film's 24 a second).
    pub t: f64,
    pub ppp: f32,
    pub size: [f32; 2],
}

/// A frame's whole exposure, as light painted onto the plate (`Painter`'s light shapes).
pub fn expose(p: &mut Painter, s: &Swing, l: &Look) {
    let rot = s.touch;
    let light = s.playing().map_or(PLAIN, |c| GELS[c]);
    floor(p, s, l, rot, light);
    pegs(p, s, l, rot);
    sail(p, s, l, light);
    marks(p, s, l);
}

fn turned(q: [f32; 2], rot: f32) -> [f32; 2] {
    let (sn, cs) = rot.sin_cos();
    [q[0] * cs - q[1] * sn, q[0] * sn + q[1] * cs]
}

fn floor(p: &mut Painter, s: &Swing, l: &Look, rot: f32, light: [f32; 3]) {
    let cam = l.cam;
    // the sand ridge, each grain a glint of the raking light
    for &(q, k) in l.sand {
        let w = turned(q, rot);
        let at = cam.project([w[0], w[1], 0.0]);
        let r = (0.025 * cam.scale([w[0], w[1], 0.0])).max(0.6 * l.ppp);
        p.glow(at, at, r, r, [0.85, 0.74, 0.58, 0.05 + 0.28 * k]);
    }
    // the stylus's line across the floor at every swing this round, fainter the longer ago
    let n = s.trace.len();
    for (i, &a) in s.trace.iter().enumerate() {
        let age = (n - i) as f32;
        let k = 0.10 * (0.45 + 0.55 * (-age / 30.0).exp());
        line_across(p, cam, a + rot, AMP, gel(light, k), 0.012, l.ppp);
    }
}

fn line_across(p: &mut Painter, cam: &Cam, a: f32, r: f32, c: [f32; 4], wide: f32, ppp: f32) {
    let (sn, cs) = a.sin_cos();
    let mut last = cam.project([-r * cs, -r * sn, 0.0]);
    for k in 1..=6 {
        let x = -r + 2.0 * r * k as f32 / 6.0;
        let q = [x * cs, x * sn, 0.0];
        let at = cam.project(q);
        let w = (wide * cam.scale(q)).max(0.5 * ppp);
        p.glow(last, at, w, w * 1.5, c);
        last = at;
    }
}

fn pegs(p: &mut Painter, s: &Swing, l: &Look, rot: f32) {
    let cam = l.cam;
    for peg in &s.pegs {
        let base = turned([RING * peg.psi.cos(), RING * peg.psi.sin()], rot);
        let dir = turned([peg.dir.cos(), peg.dir.sin()], rot);
        // a peg falling through the exposure leaves its fall as a fan: a few of its places
        let (lo, hi, n) = if peg.fall > 0.0 && peg.fall < FRAC_PI_2 {
            let back = (peg.spin.abs() * EXPOSURE as f32 * 0.5).min(peg.fall);
            (peg.fall - back, peg.fall, 7)
        } else {
            (peg.fall.abs(), peg.fall.abs(), 1)
        };
        // a rising peg is drawn by how far it has still to rise
        let lit = if peg.fall < 0.0 || !peg.hit {
            0.9
        } else {
            0.9 - 0.45 * (peg.fall / FRAC_PI_2)
        };
        for k in 0..n {
            let f = if n == 1 {
                hi
            } else {
                lo + (hi - lo) * k as f32 / (n - 1) as f32
            };
            let top = [
                base[0] + dir[0] * PEG_H * f.sin(),
                base[1] + dir[1] * PEG_H * f.sin(),
                PEG_H * f.cos() + PEG_R * f.sin(),
            ];
            let foot = [base[0], base[1], PEG_R * f.sin()];
            let (a, b) = (cam.project(foot), cam.project(top));
            let w = PEG_R * cam.scale(foot) * 0.8;
            let k_light = lit / n as f32 * if n > 1 { 2.2 } else { 1.0 };
            p.glow(a, b, w, w * 0.5, [1.0, 0.86, 0.66, 0.55 * k_light]);
            // the lamp's catch on its cap
            p.glow(b, b, w * 0.7, w, [1.0, 0.95, 0.85, 0.35 * k_light]);
        }
    }
}

fn sail(p: &mut Painter, s: &Swing, l: &Look, light: [f32; 3]) {
    let cam = l.cam;
    let now_a = s.alpha + s.touch;
    let w0 = 0.006 * cam.scale([0.0, 0.0, 6.0]);
    let mut last: Option<[f32; 2]> = None;
    let k = 1.0 / STEPS as f32;
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        let t = l.t - EXPOSURE * (1.0 - u as f64);
        // the lamp is brought up through the exposure on its dimmer, so the path fades in behind the bob
        let k = k * (0.15 + 1.7 * u * u);
        let a = l.history.at(t, now_a);
        let x = AMP * (swing::omega() * t).cos() as f32;
        let r = x.abs();
        // the bob rises a little toward the ends of its arc
        let z = BOB + 0.05 + WIRE - (WIRE * WIRE - r * r).max(0.0).sqrt();
        let b = [x * a.cos(), x * a.sin(), z];
        let at = cam.project(b);
        // the wire, lit along its length (through the exposure a translucent sheet), and lit again near
        // its foot by the gallery's lamps, to a height that wanders so the sheet has no seam
        let wide = w0.max(0.7 * l.ppp);
        let up = |h: f32| {
            let u = h / WIRE;
            cam.project([b[0] * (1.0 - u), b[1] * (1.0 - u), z + h])
        };
        p.glow(up(60.0), at, wide, 1.2 * l.ppp, gel(light, 1.4 * k));
        let foot = 1.5 + 3.0 * (((i * 7919) % 97) as f32 / 97.0);
        p.glow(up(foot), at, wide, 1.2 * l.ppp, gel(light, 1.6 * k));
        let br = BOB * cam.scale(b);
        // the bob's lamp: a band of light along its path, brightest where it lingers
        if let Some(prev) = last {
            p.glow(prev, at, br * 0.55, br * 0.6, gel(light, 3.2 * k));
            p.glow(prev, at, br * 0.18, br * 0.25, [1.0, 1.0, 1.0, 2.0 * k]);
        }
        last = Some(at);
        if i == STEPS {
            p.glow(at, at, br * 0.9, br * 1.6, gel(light, 0.22));
        }
    }
}

/// Where mark `i` of `n` hangs (px) and its radius: a row along the foot of the screen.
pub fn mark_at(i: usize, size: [f32; 2], ppp: f32) -> ([f32; 2], f32) {
    let r = 32.0 * ppp;
    let gap = r * 2.75;
    let row = swing::MARKS as f32;
    let x0 = size[0] * 0.5 - gap * (row - 1.0) * 0.5;
    ([x0 + gap * i as f32, size[1] - 92.0 * ppp], r)
}

fn marks(p: &mut Painter, s: &Swing, l: &Look) {
    for (i, m) in s.marks.iter().enumerate() {
        let (mut c, mut r) = mark_at(i, l.size, l.ppp);
        let mut k = 1.0;
        if let Some((j, at)) = s.lifted {
            // a mark just made lifts from the floor's ring into its place
            let u = ((s.t - at) / 1.4).clamp(0.0, 1.0) as f32;
            if j == i && u < 1.0 {
                let e = u * u * (3.0 - 2.0 * u);
                let o = l.cam.project([0.0, 0.0, 0.0]);
                let ring = (l.cam.project([AMP, 0.0, 0.0])[0] - o[0]).abs();
                c = [o[0] + (c[0] - o[0]) * e, o[1] + (c[1] - o[1]) * e];
                r = ring + (r - ring) * e;
                k = 0.5 + 0.5 * e;
            }
        }
        let gelc = GELS[m.colour % GELS.len()];
        // the plate's rim
        p.glow_ring(c, r, 0.9 * l.ppp, 1.0 * l.ppp, gel(gelc, 0.35 * k));
        // a line through it for every swing the round took: the fewer, the quicker
        for &a in &m.swings {
            let (sn, cs) = a.sin_cos();
            let d = [cs * r * 0.86, -sn * r * 0.86];
            p.glow(
                [c[0] - d[0], c[1] - d[1]],
                [c[0] + d[0], c[1] + d[1]],
                0.7 * l.ppp,
                0.8 * l.ppp,
                gel(gelc, 0.55 * k),
            );
        }
        // its pegs, lying round it
        for j in 0..PEGS {
            let a = j as f32 * TAU / PEGS as f32;
            let q = [c[0] + a.cos() * r * 1.12, c[1] - a.sin() * r * 1.12];
            p.glow(q, q, 0.9 * l.ppp, 0.7 * l.ppp, gel(gelc, 0.4 * k));
        }
    }
}
