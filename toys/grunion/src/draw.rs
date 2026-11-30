//! What the hand draws over the scene at each exposure (sheet.rs): the grunion in charcoal, each a dark
//! stroke with its silver flank rubbed back out; a female upright and sinking into the sand as she drills,
//! the males curved round her; the hollow she leaves; hatchlings and washed-out eggs; and the two gold
//! sparkles where a spawning finished (Paint by Moonlight's fill moment). Colours are the sheet's
//! channels: charcoal, blue pastel, gold pastel.

use crate::beach::Beach;
use crate::fish::{Fish, School, State, LEN};
use crate::view::{View, SEA_D};
use toy_kit::paint::Painter;

/// Draws in the sheet's pixels: `k` sheet pixels a point.
pub struct Hand<'a> {
    pub p: &'a mut Painter,
    pub v: &'a View,
    pub k: f32,
}

const SILVER: [f32; 4] = [0.08, 0.0, 0.0, 1.0];

impl Hand<'_> {
    fn at(&self, x: f32, up: f32, lift: f32) -> Option<[f32; 2]> {
        self.v
            .beach(x, up, lift)
            .map(|q| [q[0] * self.k, q[1] * self.k])
    }
    /// sheet pixels a metre at `up`
    fn px_m(&self, up: f32) -> f32 {
        self.v.scale_at(SEA_D - up) * self.k
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        self.p.line(a, b, r.max(0.6), 0.9, c);
    }

    /// A fish lying on the sand (or under the swash's thin water), bent by its wriggle: a slim dark
    /// body, tapered to the head and forked at the tail, its silver flank rubbed out along it.
    fn lying(&mut self, f: &Fish, wet: bool) {
        let bend = match f.state {
            State::Flipping => f.phase.sin() * 0.5,
            State::Riding => f.phase.sin() * 0.25,
            _ => 0.0,
        };
        let (s, c) = f.heading.sin_cos();
        // a flip lifts it off the sand
        let lift = if f.state == State::Flipping {
            (f.phase * 0.5).sin().max(0.0).powi(6) * 0.05
        } else {
            0.0
        };
        let mut spine = [[0.0f32; 2]; 7];
        for (k, q) in spine.iter_mut().enumerate() {
            let t = k as f32 / 6.0;
            let along = (t - 0.5) * LEN;
            let side = (std::f32::consts::PI * t).sin() * bend * LEN * 0.3 - bend * LEN * 0.12;
            let Some(p) = self.at(
                f.x + s * along + c * side,
                f.up - c * along + s * side,
                lift,
            ) else {
                return;
            };
            *q = p;
        }
        let w = self.px_m(f.up) * LEN * 0.06;
        let body = [if wet { 0.88 } else { 0.95 }, 0.0, 0.0, 1.0];
        self.body(&spine, w, body);
    }

    /// A fish's body along its spine, tail (0) to snout (6): tapered to the head, forked at the tail, its
    /// silver flank rubbed out along it.
    fn body(&mut self, spine: &[[f32; 2]; 7], w: f32, body: [f32; 4]) {
        // the body's half-width from tail (0) to snout (6)
        const PROFILE: [f32; 7] = [0.3, 0.55, 0.85, 1.0, 1.0, 0.85, 0.5];
        for k in 0..6 {
            let r = w * (PROFILE[k] + PROFILE[k + 1]) * 0.5;
            self.line(spine[k], spine[k + 1], r, body);
        }
        // the tail's fork
        let (t0, t1) = (spine[0], spine[1]);
        let d = [t0[0] - t1[0], t0[1] - t1[1]];
        let n = [-d[1] * 0.4, d[0] * 0.4];
        let fork = |sg: f32| {
            [
                t0[0] + d[0] * 0.4 + n[0] * sg,
                t0[1] + d[1] * 0.4 + n[1] * sg,
            ]
        };
        self.line(t0, fork(1.0), w * 0.4, body);
        self.line(t0, fork(-1.0), w * 0.4, body);
        // the silver flank, rubbed out along the body
        for k in 2..5 {
            self.line(spine[k], spine[k + 1], w * 0.22, SILVER);
        }
    }

    /// A female drilled in tail first, her head and shoulders out of the sand, leaning a little, sinking to
    /// her pectoral fins as she lays: a fish's head, pointed, with its eye and mouth.
    fn upright(&mut self, f: &Fish) {
        let sink = match f.state {
            State::Drilling => (f.t / 2.6).min(1.0) * 0.56,
            _ => 0.58,
        };
        let shown = LEN * (1.0 - sink);
        let drilling = f.state == State::Drilling;
        let sway =
            (f.phase * if drilling { 2.0 } else { 0.4 }).sin() * if drilling { 0.12 } else { 0.03 };
        let (Some(base), Some(top)) = (self.at(f.x, f.up, 0.0), self.at(f.x, f.up, shown)) else {
            return;
        };
        // she leans, each her own way
        let lean = f.heading.sin() * 0.35 + sway;
        let (ls, lc) = lean.sin_cos();
        let v = [top[0] - base[0], top[1] - base[1]];
        let dir = [v[0] * lc - v[1] * ls, v[0] * ls + v[1] * lc];
        let at = |t: f32| [base[0] + dir[0] * t, base[1] + dir[1] * t];
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-3);
        let side = [-dir[1] / len, dir[0] / len];
        let w = self.px_m(f.up) * LEN * 0.095;
        let ink = [0.95, 0.0, 0.0, 1.0];
        // the sand she has churned round her, low and flat
        let cs = self.px_m(f.up) * 0.05;
        self.line(
            [base[0] - cs, base[1]],
            [base[0] + cs, base[1]],
            w * 0.3,
            [0.6, 0.0, 0.0, 0.7],
        );
        // her pectoral fins, spread on the sand
        for sg in [-1.0f32, 1.0] {
            let root = [
                base[0] + side[0] * w * 0.6 * sg,
                base[1] + side[1] * w * 0.6 * sg,
            ];
            let tip = [
                root[0] + side[0] * w * 0.8 * sg - dir[0] * 0.05,
                root[1] + side[1] * w * 0.8 * sg - dir[1] * 0.05,
            ];
            self.line(root, tip, w * 0.35, ink);
        }
        // her body: broad at the fins, narrowing over the gill to a pointed snout
        const PROFILE: [(f32, f32); 5] = [
            (0.0, 1.1),
            (0.35, 1.0),
            (0.62, 0.8),
            (0.85, 0.5),
            (1.0, 0.18),
        ];
        for k in 0..4 {
            let (t0, r0) = PROFILE[k];
            let (t1, r1) = PROFILE[k + 1];
            self.line(at(t0), at(t1), w * (r0 + r1) * 0.5, ink);
        }
        // the gill's curve and the silver flank down from it
        let g0 = at(0.6);
        self.line(
            [g0[0] + side[0] * w * 0.7, g0[1] + side[1] * w * 0.7],
            [
                g0[0] - side[0] * w * 0.2 + dir[0] * 0.08,
                g0[1] - side[1] * w * 0.2 + dir[1] * 0.08,
            ],
            w * 0.14,
            SILVER,
        );
        self.line(at(0.12), at(0.45), w * 0.18, SILVER);
        // the eye: a rubbed-out ring with its dark pupil, high on the head
        let e = at(0.78);
        let eye = [e[0] + side[0] * w * 0.15, e[1] + side[1] * w * 0.15];
        self.p.disc(eye, (w * 0.32).max(0.9), 0.6, SILVER);
        self.p
            .disc(eye, (w * 0.14).max(0.5), 0.5, [1.0, 0.0, 0.0, 1.0]);
        // the mouth: a small notch at the snout
        let m = at(0.93);
        self.line(
            m,
            [m[0] - side[0] * w * 0.45, m[1] - side[1] * w * 0.45],
            w * 0.1,
            SILVER,
        );
    }

    /// A male lying on the sand against her, his snout at her side, his body curving away round her to
    /// the tail: a whole fish, bent.
    fn curled(&mut self, f: &Fish) {
        let (cx, cu) = (f.round[0], f.round[1]);
        let a0 = ((f.up - cu) / 0.8).atan2(f.x - cx);
        let wr = (f.phase * 0.8).sin() * 0.06;
        // which way he curls, his own
        let turn = if f.heading.cos() > 0.0 { 1.0 } else { -1.0 };
        let mut spine = [[0.0f32; 2]; 7];
        for (k, q) in spine.iter_mut().enumerate() {
            // tail (k = 0) out on the sand to snout (6) against her
            let t = 1.0 - k as f32 / 6.0;
            let rr = 0.022 + LEN * 0.85 * t;
            let a = a0 + turn * (0.25 + 1.1 * t + wr) * t;
            let Some(p) = self.at(cx + a.cos() * rr, cu + a.sin() * rr * 0.8, 0.0) else {
                return;
            };
            *q = p;
        }
        let w = self.px_m(f.up) * LEN * 0.055;
        self.body(&spine, w, [0.9, 0.0, 0.0, 1.0]);
    }

    pub fn school(&mut self, s: &School, beach: &Beach) {
        for n in &s.nests {
            // the hollow she drilled, smoothed away by the sand in a while
            let fade = (1.0 - n.age / 14.0).max(0.0);
            if fade <= 0.0 {
                continue;
            }
            if let Some(b) = self.at(n.x, n.up, 0.0) {
                let w = self.px_m(n.up) * 0.035;
                self.line(
                    [b[0] - w, b[1] + w * 0.2],
                    [b[0] + w, b[1] + w * 0.2],
                    w * 0.3,
                    [0.85, 0.0, 0.0, fade],
                );
            }
        }
        for f in &s.fish {
            match f.state {
                State::Drilling | State::Laying => self.upright(f),
                State::Curled => self.curled(f),
                State::Gone => {}
                _ => self.lying(f, beach.covered(f.x, f.up)),
            }
        }
        for sp in &s.specks {
            let Some(b) = self.at(sp.x, sp.up, 0.0) else {
                continue;
            };
            let m = self.px_m(sp.up);
            if sp.hatchling {
                let l = m * 0.02;
                let a = (sp.life * 7.0 + sp.x * 40.0).sin();
                self.line(
                    b,
                    [b[0] + l * a, b[1] - l * 0.5],
                    m * 0.003,
                    [0.88, 0.0, 0.0, 1.0],
                );
            } else {
                self.p
                    .disc(b, (m * 0.004).max(0.7), 0.5, [0.1, 0.0, 0.3, 1.0]);
            }
        }
        for sp in &s.sparkles {
            let age = sp[2];
            if age < 0.0 {
                continue;
            }
            let Some(b) = self.at(sp[0], sp[1], 0.03) else {
                continue;
            };
            let grow = (age / 0.15).min(1.0);
            let fade = (1.0 - (age - 0.3).max(0.0) / 0.6).max(0.0);
            let m = self.px_m(sp[1]) * 0.03 * grow;
            let c = [0.02, 0.0, 0.95, fade];
            // Paint by Moonlight's sparkle: a four-pointed star, its rays tapering
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.3), (0.0, -1.3)] {
                let tip = [b[0] + dx * m, b[1] + dy * m];
                let half = [b[0] + dx * m * 0.45, b[1] + dy * m * 0.45];
                self.line(b, half, m * 0.16, c);
                self.line(half, tip, m * 0.07, c);
            }
            self.p.disc(b, m * 0.3, 0.8, c);
        }
    }
}
