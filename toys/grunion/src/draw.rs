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
        let body = if wet {
            [0.86, 0.22, 0.0, 1.0]
        } else {
            [0.95, 0.0, 0.0, 1.0]
        };
        // the body's half-width from tail (0) to snout (6)
        const PROFILE: [f32; 7] = [0.3, 0.55, 0.85, 1.0, 1.0, 0.85, 0.5];
        for k in 0..6 {
            let r = w * (PROFILE[k] + PROFILE[k + 1]) * 0.5;
            self.line(spine[k], spine[k + 1], r, body);
        }
        // the tail's fork
        let (t0, t1) = (spine[0], spine[1]);
        let d = [t0[0] - t1[0], t0[1] - t1[1]];
        let n = [-d[1] * 0.6, d[0] * 0.6];
        let fork = |sg: f32| {
            [
                t0[0] + d[0] * 0.7 + n[0] * sg,
                t0[1] + d[1] * 0.7 + n[1] * sg,
            ]
        };
        self.line(t0, fork(1.0), w * 0.3, body);
        self.line(t0, fork(-1.0), w * 0.3, body);
        // the silver flank, rubbed out along the body
        for k in 2..5 {
            self.line(spine[k], spine[k + 1], w * 0.3, SILVER);
        }
    }

    /// A female drilling in tail first, upright, sinking to her pectoral fins as she lays.
    fn upright(&mut self, f: &Fish) {
        let sink = match f.state {
            State::Drilling => (f.t / 2.6).min(1.0) * 0.55,
            _ => 0.58,
        };
        let shown = LEN * (1.0 - sink);
        let sway = (f.phase * if f.state == State::Drilling { 2.0 } else { 0.4 }).sin()
            * if f.state == State::Drilling {
                0.025
            } else {
                0.008
            };
        let (Some(base), Some(mid), Some(top)) = (
            self.at(f.x, f.up, 0.0),
            self.at(f.x + sway * 0.5, f.up, shown * 0.5),
            self.at(f.x + sway, f.up, shown),
        ) else {
            return;
        };
        let w = self.px_m(f.up) * LEN * 0.06;
        // the sand she has churned round her
        let cs = self.px_m(f.up) * 0.045;
        self.line(
            [base[0] - cs, base[1]],
            [base[0] + cs, base[1]],
            w * 0.5,
            [0.8, 0.0, 0.0, 1.0],
        );
        let fl =
            |p: [f32; 2], q: [f32; 2], t: f32| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        // her body from the sand up to the snout, widest at the fins, the head tapered
        self.line(base, mid, w, [0.95, 0.0, 0.0, 1.0]);
        self.line(mid, fl(mid, top, 0.7), w * 0.85, [0.95, 0.0, 0.0, 1.0]);
        self.line(fl(mid, top, 0.6), top, w * 0.5, [0.95, 0.0, 0.0, 1.0]);
        self.line(fl(base, mid, 0.3), fl(mid, top, 0.4), w * 0.28, SILVER);
    }

    /// A male curved round her on the sand.
    fn curled(&mut self, f: &Fish) {
        let r = 0.038;
        let a0 = (f.up - f.round[1]).atan2(f.x - f.round[0]);
        let mut pts = [[0.0f32; 2]; 5];
        for (k, q) in pts.iter_mut().enumerate() {
            let a = a0 - 0.8 + 0.4 * k as f32 + (f.phase * 0.8).sin() * 0.08;
            let Some(p) = self.at(
                f.round[0] + a.cos() * r,
                f.round[1] + a.sin() * r * 0.8,
                0.0,
            ) else {
                return;
            };
            *q = p;
        }
        let w = self.px_m(f.up) * LEN * 0.055;
        for k in 0..4 {
            self.line(pts[k], pts[k + 1], w, [0.9, 0.0, 0.0, 1.0]);
        }
        self.line(pts[1], pts[3], w * 0.3, SILVER);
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
