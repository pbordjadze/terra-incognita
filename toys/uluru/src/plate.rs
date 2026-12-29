//! The drawing on the plate, made anew for each exposure as Bruce Petty drew straight ahead under his
//! Bolex: the pen line on the transparency over the lit glass (`Ink`, strokes the painter lays), and the
//! washes painted on the transparency's back (`plate.wgsl`, from the columns in `texels`). The lamp shines
//! up through both; where the paint is wiped off (the falls, the rock's wet shine, the claypans' water) the
//! lamp itself shows. The pen redraws everything each drawing, so the line boils a little, as a hand's does.

use crate::rock::{self, Rock, GULLIES, NX, PANS, X0, X1};

/// Where things are on the screen, in pixels: the rock's foot `base`, its greatest height `tall`, the
/// sky's depth, pixels a point.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub base: f32,
    pub tall: f32,
    pub k: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        View {
            w,
            h,
            base: h * 0.6,
            tall: (w * 0.21).min(h * 0.2),
            k: ppp.max(0.5),
        }
    }
    /// A point of the rock's top at `x` (0..1 of the width).
    pub fn top(&self, x: f32) -> [f32; 2] {
        [x * self.w, self.base - self.tall * rock::profile(x)]
    }
    /// The ground below the foot: `d` 0 at the foot .. 1 at the screen's bottom.
    pub fn ground(&self, d: f32) -> f32 {
        self.base + d * (self.h - self.base)
    }
    /// A claypan's centre and half-axes, at its water `level` (0..1): fuller, wider.
    pub fn pan(&self, i: usize, level: f32) -> ([f32; 2], [f32; 2]) {
        let (x, d, wide) = PANS[i];
        let near = 0.45 + 0.75 * d;
        let a = wide * self.w * 0.5 * (0.35 + 0.65 * level.clamp(0.0, 1.0).sqrt());
        ([x * self.w, self.ground(d)], [a, a * 0.2 * near])
    }
    /// Screen pixels to the sky's (x, y) fractions.
    pub fn sky(&self, p: [f32; 2]) -> (f32, f32) {
        (p[0] / self.w, p[1] / self.h)
    }
}

/// One pen or brush stroke: from, to, half-width px, colour (straight RGBA).
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub c: [f32; 4],
}

/// The pen's ink, and the lamp showing where paint is wiped off.
pub const INK: [f32; 4] = [0.09, 0.06, 0.08, 1.0];
pub const LIGHT: [f32; 4] = [1.0, 0.99, 0.95, 0.96];
const CLOUD_WASH: [f32; 4] = [0.46, 0.45, 0.56, 0.42];
const FROG: [f32; 4] = [0.56, 0.52, 0.30, 1.0];

/// The pen: a seeded hand that wobbles, so the same drawing done again is a little different.
pub struct Ink<'a> {
    pub v: View,
    seed: u32,
    pub out: &'a mut Vec<Stroke>,
}

impl<'a> Ink<'a> {
    pub fn new(v: View, drawing: i64, out: &'a mut Vec<Stroke>) -> Ink<'a> {
        out.clear();
        let seed = (drawing as u32).wrapping_mul(2_654_435_761) | 1;
        Ink { v, seed, out }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn wob(&mut self, by: f32) -> [f32; 2] {
        [(self.rand() - 0.5) * by, (self.rand() - 0.5) * by]
    }

    fn seg(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        self.out.push(Stroke { a, b, r, c });
    }

    /// A line through `pts`, each point moved by the hand's wobble (`boil` points: a jitter and a slower
    /// sway along the line, both new each drawing), the pen pressing harder and lighter along it so its
    /// weight swells and thins, and now and then lifting (`lift`, the chance a segment is skipped).
    fn line(&mut self, pts: &[[f32; 2]], r: f32, boil: f32, lift: f32, c: [f32; 4]) {
        let k = self.v.k;
        let ph = [self.rand() * 6.3, self.rand() * 6.3, self.rand() * 6.3];
        let mut prev: Option<[f32; 2]> = None;
        for (i, p) in pts.iter().enumerate() {
            let t = i as f32;
            let w = self.wob(boil * k);
            let sway = [
                (t * 0.23 + ph[0]).sin() * boil * 0.6 * k,
                (t * 0.19 + ph[1]).sin() * boil * 0.6 * k,
            ];
            let q = [p[0] + w[0] + sway[0], p[1] + w[1] + sway[1]];
            if let Some(a) = prev {
                // the nib catches: a lift now and then even on a firm line
                if self.rand() >= lift + 0.04 {
                    let press = 0.25 + 1.35 * (0.5 + 0.5 * (t * 0.31 + ph[2]).sin()).powi(2);
                    // a spidery hand: each stretch kinks once on its way
                    let kink = self.wob(boil * 1.1 * k);
                    let m = [(a[0] + q[0]) * 0.5 + kink[0], (a[1] + q[1]) * 0.5 + kink[1]];
                    let j0 = 0.7 + 0.6 * self.rand();
                    let j1 = 0.7 + 0.6 * self.rand();
                    self.seg(a, m, r * press * j0, c);
                    if self.rand() >= lift * 0.5 {
                        self.seg(m, q, r * press * j1, c);
                    }
                }
            }
            prev = Some(q);
        }
    }

    /// Hatching: `n` short parallel strokes, each from a point `at` gives (0..1 → a point) leaning by
    /// `lean` (a direction, px), as a pen shades with quick scratches.
    fn hatch(
        &mut self,
        n: usize,
        lean: [f32; 2],
        r: f32,
        c: [f32; 4],
        at: impl Fn(f32, f32) -> Option<[f32; 2]>,
    ) {
        for i in 0..n {
            let u = (i as f32 + self.rand()) / n as f32;
            let Some(a) = at(u, self.rand()) else {
                continue;
            };
            let s = 0.6 + 0.8 * self.rand();
            let b = [a[0] + lean[0] * s, a[1] + lean[1] * s];
            let bend = self.wob(1.2 * self.v.k);
            self.line(
                &[
                    a,
                    [(a[0] + b[0]) * 0.5 + bend[0], (a[1] + b[1]) * 0.5 + bend[1]],
                    b,
                ],
                r,
                0.9,
                0.0,
                c,
            );
        }
    }

    /// The rock: its outline in one pen line from end to end, and the ribs of its upturned beds running
    /// up the face.
    pub fn rock(&mut self) {
        let v = self.v;
        let k = v.k;
        let mut pts = Vec::with_capacity(96);
        pts.push([X0 * v.w - 4.0 * k, v.base]);
        for i in 0..=90 {
            let x = X0 + (X1 - X0) * i as f32 / 90.0;
            pts.push(v.top(x));
        }
        pts.push([X1 * v.w + 4.0 * k, v.base + 0.5 * k]);
        self.line(&pts, 0.8 * k, 2.0, 0.03, INK);
        self.line(&pts, 0.35 * k, 3.2, 0.4, [INK[0], INK[1], INK[2], 0.7]);
        // shade: scratches along the foot, thicker toward the shaded east end, crossed there
        let shade = [INK[0], INK[1], INK[2], 0.5];
        let foot = |u: f32, r: f32| {
            let x = X0 + 0.02 + (X1 - X0 - 0.04) * u;
            let top = v.top(x);
            let h = v.base - top[1];
            let deep = 0.12 + 0.35 * (u - 0.55).max(0.0) / 0.45;
            (h > 6.0 * k && r < 0.35 + u * 0.6).then_some([top[0], v.base - h * deep * r.sqrt()])
        };
        self.hatch(90, [5.0 * k, 9.0 * k], 0.32 * k, shade, foot);
        let east = |u: f32, r: f32| {
            let x = X1 - 0.16 * u;
            let top = v.top(x);
            let h = v.base - top[1];
            (h > 4.0 * k).then_some([top[0] - 2.0 * k, top[1] + h * (0.15 + 0.75 * r)])
        };
        self.hatch(34, [-7.0 * k, 6.0 * k], 0.3 * k, shade, east);
        // and crossed: a second set the other way over the foot's eastern half
        let cross = |u: f32, r: f32| {
            let x = X0 + (X1 - X0) * (0.5 + 0.46 * u);
            let top = v.top(x);
            let h = v.base - top[1];
            (h > 6.0 * k && r < 0.3 + u * 0.7)
                .then_some([top[0], v.base - h * (0.1 + 0.3 * u) * r.sqrt()])
        };
        self.hatch(50, [-6.0 * k, 9.0 * k], 0.3 * k, shade, cross);
        // the ribs: fixed where they stand (their own seed), redrawn with the hand's boil
        let mut s = 0x51DE_u32;
        let mut fixed = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s >> 8) as f32 / (1u32 << 24) as f32
        };
        let mut ribs = [[0.0f32; 3]; 26];
        for r in ribs.iter_mut() {
            *r = [X0 + (X1 - X0) * (0.03 + 0.94 * fixed()), fixed(), fixed()];
        }
        for [x, len, lean] in ribs {
            let top = v.top(x);
            let h = v.base - top[1];
            if h < 6.0 * k {
                continue;
            }
            let y0 = top[1] + h * 0.06;
            let y1 = top[1] + h * (0.35 + 0.55 * len);
            let dx = (lean - 0.5) * 6.0 * k;
            let pts = [
                [top[0], y0],
                [top[0] + dx * 0.4, (y0 * 2.0 + y1) / 3.0],
                [top[0] + dx, y1],
            ];
            self.line(&pts, 0.34 * k, 1.2, 0.3, [INK[0], INK[1], INK[2], 0.45]);
        }
    }

    /// The plain: the rock's foot line, the far dunes, spinifex hummocks and desert oaks.
    pub fn plain(&mut self) {
        let v = self.v;
        let k = v.k;
        // the foot: the plain's line, broken and lumpy where the rock's scree and fallen blocks lie along it
        let foot: Vec<[f32; 2]> = (0..=80)
            .map(|i| {
                let x = i as f32 / 80.0;
                let under = if rock::profile(x) > 0.02 {
                    foot(x)
                } else {
                    0.6
                };
                [v.w * x, v.base + under * k + 0.5 * k]
            })
            .collect();
        self.line(&foot, 0.6 * k, 1.0, 0.22, INK);
        let mut s = 0x0A_u32 ^ 0x5EED;
        let mut fixed = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s >> 8) as f32 / (1u32 << 24) as f32
        };
        let mut tufts = [[0.0f32; 2]; 34];
        for t in tufts.iter_mut() {
            *t = [fixed(), fixed()];
        }
        for [x, d] in tufts {
            let d = 0.04 + 0.96 * d * d;
            if near_pan(x, d) {
                continue;
            }
            self.tuft([x * v.w, v.ground(d)], (0.5 + 1.6 * d) * k);
        }
        // the sand's ripples: quick level dashes, closer together far off
        let mut ripples = [[0.0f32; 3]; 46];
        for r in ripples.iter_mut() {
            *r = [fixed(), fixed(), fixed()];
        }
        for [x, d, len] in ripples {
            let d = 0.03 + 0.97 * d * d;
            if near_pan(x, d) {
                continue;
            }
            let y = v.ground(d);
            let half = (4.0 + 10.0 * len) * (0.4 + 1.6 * d) * k;
            let c = [0.50, 0.20, 0.10, 0.55];
            let mid = [x * v.w, y - 1.2 * k * (0.4 + d)];
            self.line(
                &[[x * v.w - half, y], mid, [x * v.w + half, y]],
                0.35 * k,
                0.5,
                0.0,
                c,
            );
        }
        for (x, d) in [(0.06, 0.55), (0.47, 0.14), (0.95, 0.42), (0.36, 0.9)] {
            self.oak([x * v.w, v.ground(d)], (0.7 + 2.2 * d) * k);
        }
    }

    /// A spinifex hummock: a fan of quick strokes from a low mound.
    fn tuft(&mut self, at: [f32; 2], s: f32) {
        for j in 0..7 {
            let a =
                -std::f32::consts::FRAC_PI_2 + (j as f32 - 3.0) * 0.32 + (self.rand() - 0.5) * 0.2;
            let len = s * (7.0 + self.rand() * 4.0);
            let b = [at[0] + a.cos() * len, at[1] + a.sin() * len * 0.8];
            let c = [0.24, 0.22, 0.10, 0.85];
            self.seg(at, b, 0.36 * s, c);
        }
    }

    /// A desert oak: a thin dark trunk and a drooping crown, scribbled in a few loops.
    fn oak(&mut self, at: [f32; 2], s: f32) {
        let top = [at[0] + (self.rand() - 0.5) * s, at[1] - 30.0 * s];
        self.line(
            &[at, [at[0] + 1.5 * s, at[1] - 14.0 * s], top],
            0.8 * s,
            1.0,
            0.1,
            INK,
        );
        let o = [top[0], top[1] + 4.0 * s];
        let phase = at[0] * 0.1;
        let pts: Vec<[f32; 2]> = (0..=40)
            .map(|i| {
                let t = i as f32 / 40.0 * std::f32::consts::TAU * 1.5;
                let rx = 9.0 * s;
                [
                    o[0] + t.cos() * rx + 2.5 * s * (5.0 * t + phase).cos(),
                    o[1] + t.sin().abs() * 5.0 * s + 2.5 * s * (5.0 * t + phase).sin(),
                ]
            })
            .collect();
        self.out.push(Stroke {
            a: [o[0] - 5.0 * s, o[1] + 2.0 * s],
            b: [o[0] + 5.0 * s, o[1] + 2.0 * s],
            r: 6.5 * s,
            c: [0.26, 0.30, 0.18, 0.8],
        });
        self.line(&pts, 0.4 * s, 1.1, 0.12, [0.12, 0.13, 0.09, 0.9]);
        for j in 0..9 {
            let x = o[0] + (j as f32 - 4.0) * 2.2 * s;
            let y = o[1] + 4.0 * s;
            let len = (5.0 + 4.0 * self.rand()) * s;
            self.line(
                &[[x, y], [x + 0.2 * s, y + len * 0.5], [x + 0.6 * s, y + len]],
                0.3 * s,
                0.5,
                0.2,
                [0.12, 0.13, 0.09, 0.8],
            );
        }
    }

    /// A storm cloud: a grey wash under a pen line that loops round it in coils, built up in towers, the
    /// loops tumbling as it moves.
    pub fn cloud(&mut self, c: &rock::Cloud) {
        let v = self.v;
        let k = v.k;
        let swell = (c.age / 1.2).clamp(0.45, 1.0) * (0.45 + 0.55 * (c.water / 0.8).min(1.0));
        let rx = c.r * v.w * 0.5 * swell;
        let o = [c.x * v.w, c.y * v.h];
        let phase = c.seed as f32 * 0.37 + c.x * 30.0;
        // the towers: lumps stacked over a flat dark base
        let lumps = [
            (-0.55, 0.0, 0.42),
            (0.0, -0.18, 0.55),
            (0.5, -0.05, 0.45),
            (0.12, -0.55, 0.38),
        ];
        for (j, (dx, dy, r)) in lumps.iter().enumerate() {
            let p = [o[0] + dx * rx, o[1] + dy * rx];
            let rr = rx * r * (1.0 + 0.05 * (phase + j as f32).sin());
            self.out.push(Stroke {
                a: p,
                b: p,
                r: rr,
                c: CLOUD_WASH,
            });
        }
        let centres: Vec<([f32; 2], f32)> = lumps
            .iter()
            .map(|(dx, dy, r)| ([o[0] + dx * rx, o[1] + dy * rx], rx * r))
            .collect();
        for (j, &(p, rr)) in centres.iter().enumerate() {
            let n = 70;
            let loops = 9.0 + j as f32 * 1.7;
            let l = rr * 0.105;
            let ph = phase * (1.0 + j as f32 * 0.3);
            let mut run: Vec<[f32; 2]> = Vec::with_capacity(n + 1);
            for i in 0..=n {
                // the upper part of each lump, and only where no other lump covers it: one outline
                let s = std::f32::consts::PI * (0.9 + 1.2 * i as f32 / n as f32);
                let q = [p[0] + s.cos() * rr, p[1] + s.sin() * rr];
                let hidden = centres
                    .iter()
                    .enumerate()
                    .any(|(m, &(c, r))| m != j && (q[0] - c[0]).hypot(q[1] - c[1]) < r * 0.97);
                if hidden {
                    if run.len() > 1 {
                        self.sketch(&run);
                    }
                    run.clear();
                    continue;
                }
                let lv = 0.7 + 0.3 * ((s * 3.1 + ph).sin() + 0.6 * (s * 7.3 + j as f32).sin());
                let spin = loops * s + ph + 0.9 * (s * 5.0 + ph * 0.5).sin();
                run.push([
                    // coils of uneven size and pace, as a hand scribbles them
                    q[0] + l * lv * (spin).cos(),
                    q[1] + l * lv * (spin).sin(),
                ]);
            }
            if run.len() > 1 {
                self.sketch(&run);
            }
        }
        let base: Vec<[f32; 2]> = (0..=24)
            .map(|i| {
                let f = i as f32 / 24.0;
                let ripple = (f * 19.0 + phase).sin() * rx * 0.025;
                [o[0] + (f * 2.0 - 1.0) * rx * 0.8, o[1] + rx * 0.34 + ripple]
            })
            .collect();
        self.line(&base, 0.7 * k, 1.8, 0.12, INK);
        // its heavy underside, hatched
        let shade = [INK[0], INK[1], INK[2], 0.45];
        let under = |u: f32, r: f32| {
            let x = o[0] + (u * 2.0 - 1.0) * rx * 0.75;
            Some([x, o[1] + rx * (0.06 + 0.2 * r)])
        };
        self.hatch(30, [-4.0 * k, 7.0 * k], 0.3 * k, shade, under);
        let across = |u: f32, r: f32| {
            let x = o[0] + (u * 1.4 - 0.3) * rx * 0.75;
            Some([x, o[1] + rx * (0.1 + 0.18 * r)])
        };
        self.hatch(20, [5.0 * k, 6.0 * k], 0.28 * k, shade, across);
    }

    /// A stroke of lightning: the lamp scraped clear in a jagged line down to the ground, an ink edge
    /// beside it, forking once.
    pub fn bolt(&mut self, b: &rock::Bolt) {
        let v = self.v;
        let k = v.k;
        let mut s = b.seed;
        let mut r = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s >> 8) as f32 / (1u32 << 24) as f32
        };
        let top = [b.x * v.w, b.y * v.h];
        let bottom = v.ground(0.02 + 0.1 * r());
        let n = 12;
        let mut pts = Vec::with_capacity(n + 1);
        let mut x = top[0];
        for i in 0..=n {
            let f = i as f32 / n as f32;
            pts.push([x, top[1] + f * (bottom - top[1])]);
            x += (r() - 0.5) * 34.0 * k;
        }
        // one bold stroke of the pen, pressed hard, gone after a few drawings
        let fade = (1.0 - b.age / rock::BOLT_LIFE).clamp(0.0, 1.0);
        let ink = [INK[0], INK[1], INK[2], fade];
        self.line(&pts, 2.3 * k, 0.6, 0.0, ink);
        let edge: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] + 1.6 * k, p[1]]).collect();
        self.line(&edge, 0.9 * k, 1.0, 0.1, ink);
        let from = n / 3 + (r() * 3.0) as usize;
        let mut q = pts[from.min(n)];
        let side = if r() < 0.5 { -1.0 } else { 1.0 };
        let mut fork = vec![q];
        for _ in 0..4 {
            q = [
                q[0] + side * (8.0 + r() * 18.0) * k,
                q[1] + (20.0 + r() * 25.0) * k,
            ];
            fork.push(q);
        }
        self.line(&fork, 1.1 * k, 0.6, 0.0, ink);
    }

    /// A quick pen going round a shape twice, as a fast hand does: a firm line, then a looser one over it
    /// that wanders off and lifts.
    fn sketch(&mut self, pts: &[[f32; 2]]) {
        let k = self.v.k;
        self.line(pts, 0.75 * k, 1.4, 0.01, INK);
        let drift = [(self.rand() - 0.5) * 3.0 * k, (self.rand() - 0.5) * 3.0 * k];
        let loose: Vec<[f32; 2]> = pts
            .iter()
            .map(|p| [p[0] + drift[0], p[1] + drift[1]])
            .collect();
        self.line(&loose, 0.4 * k, 3.0, 0.3, [INK[0], INK[1], INK[2], 0.7]);
    }

    /// Rain under a cloud: quick slanting dashes, new ones each drawing.
    pub fn rain(&mut self, c: &rock::Cloud) {
        let v = self.v;
        let k = v.k;
        let n = (c.rain * 70.0) as usize;
        let rx = c.r * v.w * 0.42;
        let top = c.y * v.h + rx * 0.15;
        let bottom = v.ground(0.12);
        for _ in 0..n {
            let g = (self.rand() + self.rand() + self.rand() - 1.5) * 1.3;
            let y = top + self.rand() * (bottom - top);
            let x = c.x * v.w + g * rx + (y - top) * 0.06;
            let len = (11.0 + self.rand() * 7.0) * k;
            let bend = (self.rand() - 0.5) * 1.4 * k;
            self.line(
                &[
                    [x, y],
                    [x + len * 0.09 + bend, y + len * 0.5],
                    [x + len * 0.18, y + len],
                ],
                0.4 * k,
                0.5,
                0.15,
                [INK[0], INK[1], INK[2], 0.55],
            );
        }
    }

    /// The falls: the wash scraped away down each running gully so the lamp shines through, an ink edge
    /// on its shaded side, a splash at the foot; and, while it rains, a few silver runnels on the face.
    pub fn falls(&mut self, r: &Rock) {
        let v = self.v;
        let k = v.k;
        for g in r.gullies.iter().take(GULLIES) {
            if g.flow < 0.004 {
                continue;
            }
            self.fall(g);
        }
        let silver = [0.86, 0.86, 0.92, 0.45];
        for i in 0..NX {
            let s = r.sheen[i];
            if s < 0.5 || self.rand() > s * 0.12 {
                continue;
            }
            let x = (i as f32 + self.rand()) / NX as f32;
            let top = v.top(x);
            let h = v.base - top[1];
            if h < 4.0 * k {
                continue;
            }
            let y0 = top[1] + h * (0.1 + self.rand() * 0.5);
            let y1 = y0 + h * (0.08 + 0.2 * self.rand());
            self.seg(
                [top[0], y0],
                [top[0] + 0.4 * k, y1.min(v.base)],
                0.3 * k,
                silver,
            );
        }
    }

    /// One fall: water showing from the top's lip (a gorge) or a ledge partway down (a runnel), narrow
    /// where it leaves and widening as it drops, holding together to its reach and then only spray; a
    /// gorge's fall braids into two strands. An ink edge on its shaded side, a splash at the foot.
    fn fall(&mut self, g: &rock::Gully) {
        let v = self.v;
        let k = v.k;
        let top = v.top(g.x);
        let h = v.base - top[1] - 1.5 * k;
        let deep = g.size.min(1.0);
        let wide = (0.2 + 2.6 * g.flow.sqrt()).min(3.8) * (0.3 + 0.7 * deep) * k;
        let strands = if g.size > 0.6 { 2 } else { 1 };
        let n = 16;
        let mut edge = Vec::with_capacity(n + 1);
        let mut last = top;
        for s in 0..strands {
            let w0 = if s == 0 { wide } else { wide * 0.45 };
            let off = s as f32 * (wide * 1.3 + 1.0 * k);
            let mut prev: Option<[f32; 2]> = None;
            for j in 0..=n {
                let f = j as f32 / n as f32;
                if f < g.ledge {
                    continue;
                }
                let sway = (f * 8.0 + g.x * 50.0 + s as f32).sin() * 1.3 * k
                    + (self.rand() - 0.5) * 0.9 * k;
                let p = [
                    top[0] + off + sway + f * f * 2.0 * k,
                    top[1] + 1.5 * k + f * h,
                ];
                let w = w0 * (0.45 + 0.7 * (f - g.ledge) / (1.0 - g.ledge).max(0.1));
                let whole = f <= g.reach && (f < 0.75 || self.rand() > 0.25);
                if let (Some(a), true) = (prev, whole) {
                    self.seg(a, p, w, LIGHT);
                }
                if f > g.reach.min(0.7) && self.rand() < 0.6 {
                    // spray thrown off the thread
                    let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
                    let a = [p[0] + side * (w + 1.5 * k), p[1]];
                    let b = [a[0] + side * 2.5 * k, a[1] + 3.0 * k];
                    self.seg(a, b, 0.35 * k, LIGHT);
                }
                if s == 0 && f < g.reach.min(0.75) {
                    edge.push([p[0] - w - 0.6 * k, p[1]]);
                }
                prev = Some(p);
                last = p;
            }
        }
        self.line(&edge, 0.45 * k, 1.0, 0.2, INK);
        if g.reach < 0.99 {
            return;
        }
        let foot = [last[0], v.base - 1.0 * k];
        let spread = wide * 3.0 + 2.0 * k;
        for _ in 0..(2 + (g.flow * 20.0) as usize).min(6) {
            let a = [
                foot[0] + (self.rand() - 0.5) * spread * 2.0,
                foot[1] - self.rand() * 3.0 * k,
            ];
            let r = (0.6 + self.rand() * 1.1) * k;
            self.seg(a, a, r, LIGHT);
        }
    }

    /// The claypans: an ink waterline round each, rings where the rain lands on it.
    pub fn pans(&mut self, r: &Rock) {
        let k = self.v.k;
        for (i, &level) in r.pans.iter().enumerate() {
            if level < 0.02 {
                continue;
            }
            let (o, ax) = self.v.pan(i, level);
            let pts: Vec<[f32; 2]> = (0..=40)
                .map(|j| {
                    let a = j as f32 / 40.0 * std::f32::consts::TAU;
                    [o[0] + a.cos() * ax[0], o[1] + a.sin() * ax[1]]
                })
                .collect();
            self.line(&pts, 0.6 * k, 1.0, 0.12, INK);
            self.line(
                &pts[22..],
                0.35 * k,
                1.8,
                0.3,
                [INK[0], INK[1], INK[2], 0.6],
            );
            // the wind's level lines across the water
            for _ in 0..4 {
                let y = o[1] + (self.rand() - 0.3) * ax[1] * 1.2;
                let f = 1.0 - ((y - o[1]) / ax[1]).powi(2);
                if f <= 0.05 {
                    continue;
                }
                let half = ax[0] * f.sqrt() * (0.3 + 0.5 * self.rand());
                let x = o[0] + (self.rand() - 0.5) * (ax[0] * f.sqrt() - half);
                self.line(
                    &[[x - half, y], [x, y + 0.4 * k], [x + half, y]],
                    0.3 * k,
                    0.6,
                    0.2,
                    [INK[0], INK[1], INK[2], 0.45],
                );
            }
            let col = ((PANS[i].0 * NX as f32) as usize).min(NX - 1);
            let rings = (r.rain[col] * 11.0) as usize;
            for _ in 0..rings {
                let a = self.rand() * std::f32::consts::TAU;
                let d = self.rand().sqrt() * 0.8;
                let p = [o[0] + a.cos() * ax[0] * d, o[1] + a.sin() * ax[1] * d];
                let rr = (1.0 + self.rand() * 3.0) * k;
                let ring: Vec<[f32; 2]> = (0..=8)
                    .map(|j| {
                        let b = j as f32 / 8.0 * std::f32::consts::TAU;
                        [p[0] + b.cos() * rr, p[1] + b.sin() * rr * 0.35]
                    })
                    .collect();
                self.line(&ring, 0.32 * k, 0.6, 0.2, [INK[0], INK[1], INK[2], 0.6]);
            }
        }
    }

    /// The frogs out of the sand at the claypans' edges, each throat swelling as it calls.
    pub fn frogs(&mut self, r: &Rock) {
        let k = self.v.k;
        for f in &r.frogs {
            if f.out < 0.05 {
                continue;
            }
            let level = r.pans[f.pan].max(0.25);
            let (o, ax) = self.v.pan(f.pan, level);
            // round the front half of the pan's edge, a little outside the water
            let a = std::f32::consts::TAU * f.at + f.pan as f32;
            let near = 0.6 + 0.9 * PANS[f.pan].1;
            let s = near * k * f.out;
            let reach = 1.0 + 0.25 * ((f.at * 37.0).fract());
            let p = [
                o[0] + a.cos() * ax[0] * reach,
                o[1] + a.sin() * ax[1] * reach - 2.0 * s,
            ];
            let body = 3.6 * s;
            // hopping out: a last arc up out of the sand as it comes up
            let hop = (f.out * std::f32::consts::PI).sin() * (1.0 - f.out) * 14.0 * s;
            let p = [p[0], p[1] - hop];
            // a squat wash of a body inside a quick ink outline, splayed legs, two eyes
            self.seg(
                [p[0] - body * 0.3, p[1]],
                [p[0] + body * 0.3, p[1]],
                body * 0.75,
                FROG,
            );
            let outline: Vec<[f32; 2]> = (0..=10)
                .map(|j| {
                    let a = std::f32::consts::PI * (1.05 + 0.9 * j as f32 / 10.0);
                    [p[0] + a.cos() * body * 1.05, p[1] + a.sin() * body * 0.85]
                })
                .collect();
            self.line(&outline, 0.32 * k, 0.5, 0.15, INK);
            for side in [-1.0f32, 1.0] {
                let hip = [p[0] + side * body * 0.8, p[1] + body * 0.3];
                let knee = [p[0] + side * body * 1.6, p[1] - body * 0.1];
                let foot = [p[0] + side * body * 1.3, p[1] + body * 0.8];
                self.line(&[hip, knee, foot], 0.32 * k, 0.5, 0.0, INK);
            }
            self.line(
                &[
                    [p[0] - body * 1.1, p[1] + body * 0.55],
                    [p[0], p[1] + body * 0.7],
                    [p[0] + body * 1.1, p[1] + body * 0.55],
                ],
                0.32 * k,
                0.5,
                0.1,
                INK,
            );
            for side in [-1.0f32, 1.0] {
                let e = [p[0] + side * body * 0.45, p[1] - body * 0.8];
                self.seg(e, e, 0.6 * s, INK);
            }
            if f.calling > 0.0 {
                // the throat swells as it calls; the call itself is in the sound
                let t = f.calling;
                let throat = [p[0], p[1] + body * 0.5];
                let pale = [0.80, 0.76, 0.56, 1.0];
                self.seg(throat, throat, body * (0.3 + 0.12 * (t * 30.0).sin()), pale);
            }
        }
    }
}

/// The rock's broken foot below the plain's line at x, in points (plate.wgsl `foot`, the same).
fn foot(x: f32) -> f32 {
    1.6 + (x * 53.0 + 1.3).sin() * 1.2 + (x * 131.0 + 0.4).sin() * 0.8 + (x * 277.0).sin() * 0.5
}

/// Whether a tuft at (x, d) would sit in a claypan.
fn near_pan(x: f32, d: f32) -> bool {
    PANS.iter()
        .any(|p| (x - p.0).abs() < p.2 * 0.6 && (d - p.1).abs() < 0.12)
}

/// The columns the washes are painted from: the rock's wetness and sheen, the rain, and the cloud over it.
pub fn texels(r: &Rock, out: &mut [[f32; 4]]) {
    for (i, t) in out.iter_mut().enumerate().take(NX) {
        let x = (i as f32 + 0.5) / NX as f32;
        let over = r
            .clouds
            .iter()
            .map(|c| {
                let d = (x - c.x) / (c.r * 0.6);
                (-d * d).exp() * (c.water / 0.8).min(1.0)
            })
            .fold(0.0f32, f32::max);
        let wet = if r.on[1] { r.wet[i] } else { 0.0 };
        let sheen = if r.on[1] { r.sheen[i] } else { 0.0 };
        *t = [wet, sheen, r.rain[i].min(1.0), over];
    }
}
