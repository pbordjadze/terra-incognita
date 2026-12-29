//! The tiger, Dakshin Rai's, as a Gazir pat paints it: large, in profile, striped in soot over turmeric,
//! its tail curled up over its back. It lies in the forest above the creeks watching the boat; when a boat
//! sits on the mud it gets up and walks out over the mud toward it, slowly, and sits a little way off,
//! watching; when the water comes back and lifts the boat it turns and goes back into the trees.
//! (Tigers here do walk the mud at low water and swim the creeks; the crews keep watch for them.)

use crate::creeks::{Map, FOREST, GX};
use crate::figures::{figure, Place, CHALK, INK, TURMERIC, VERMILION};
use toy_kit::paint::Painter;

/// How fast it walks (cells a second), and how far off the boat it stops.
const WALK: f32 = 2.2;
const KEEP: f32 = 9.0;

#[derive(Clone, Copy, Debug)]
pub struct Tiger {
    pub p: [f32; 2],
    pub lair: [f32; 2],
    /// which way it faces (1 right, -1 left)
    pub face: f32,
    /// its gait (cycles), how much it is walking (0..1), how far it has sat down (0..1)
    pub gait: f32,
    pub walking: f32,
    pub sit: f32,
}

impl Tiger {
    pub fn at(p: [f32; 2]) -> Tiger {
        Tiger {
            p,
            lair: p,
            face: 1.0,
            gait: 0.0,
            walking: 0.0,
            sit: 1.0,
        }
    }

    /// In the forest near `near` (a comb's creek), where its whole body stands on the forest floor.
    pub fn new(map: &Map, near: [f32; 2]) -> Tiger {
        let mut best = ([GX as f32 * 0.5, 6.0], f32::MAX);
        let mut y = 8.0;
        while y < 92.0 {
            let mut x = 8.0;
            while x < GX as f32 - 8.0 {
                let ok = [-4.0, -2.0, 0.0, 2.0, 4.0]
                    .iter()
                    .all(|dx| map.at([x + dx, y]) > FOREST - 0.15)
                    && map.at([x, y - 2.5]) > FOREST - 0.15;
                if ok {
                    let d = (x - near[0]).hypot(y - near[1]);
                    let score = (d - 11.0).abs();
                    if score < best.1 {
                        best = ([x, y], score);
                    }
                }
                x += 2.0;
            }
            y += 2.0;
        }
        let mut t = Tiger::at(best.0);
        t.face = if best.0[0] < near[0] { 1.0 } else { -1.0 };
        t
    }

    /// One step: toward a boat on the mud (`boat`), or home to its lair.
    pub fn step(&mut self, dt: f32, boat: Option<[f32; 2]>) {
        let aim = match boat {
            Some(b) => {
                let d = [self.lair[0] - b[0], self.lair[1] - b[1]];
                let l = d[0].hypot(d[1]).max(1e-3);
                let k = KEEP.min(l);
                [b[0] + d[0] / l * k, b[1] + d[1] / l * k]
            }
            None => self.lair,
        };
        let d = [aim[0] - self.p[0], aim[1] - self.p[1]];
        let l = d[0].hypot(d[1]);
        let go = l > 0.4 && l.is_finite();
        // it stands before it walks, and walks before it sits
        if go {
            self.sit = (self.sit - dt * 1.5).max(0.0);
        }
        if go && self.sit <= 0.0 {
            let v = WALK.min(l / dt.max(1e-3));
            self.p = [self.p[0] + d[0] / l * v * dt, self.p[1] + d[1] / l * v * dt];
            if d[0].abs() > 0.2 {
                self.face = d[0].signum();
            }
            self.walking = (self.walking + dt * 3.0).min(1.0);
        } else {
            self.walking = (self.walking - dt * 3.0).max(0.0);
        }
        if !go {
            self.sit = (self.sit + dt * 0.8).min(1.0);
            // sat, it looks toward the boat
            if let Some(b) = boat {
                if (b[0] - self.p[0]).abs() > 0.5 {
                    self.face = (b[0] - self.p[0]).signum();
                }
            }
        }
        self.gait += dt * 1.1 * self.walking;
    }

    pub fn paint(&self, p: &mut Painter, pl: &Place, t: f32) {
        tiger(
            p,
            pl.px(self.p),
            pl.s * 1.6,
            self.face,
            self.gait,
            self.sit,
            t,
        );
    }
}

/// The pat's tiger in profile, its feet at `foot` (px), `s` its unit, facing `face`, sat down by `sit`.
pub fn tiger(p: &mut Painter, foot: [f32; 2], s: f32, face: f32, gait: f32, sit: f32, t: f32) {
    let q = |x: f32, y: f32| [foot[0] + x * s * face, foot[1] + y * s];
    let step = (gait * std::f32::consts::TAU).sin();
    let sway = (t * 1.3).sin() * 0.25;
    // sitting, the haunches drop and the back slopes up to the shoulders
    let hip = q(-1.4, -1.5 + 0.9 * sit);
    let sh = q(1.3, -1.7);
    let head = q(2.25, -2.35 + 0.15 * sit);
    figure(p, s, |p, b| {
        // the legs: the far ones a shade behind
        let hy = -1.5 + 0.9 * sit;
        for (x, ph, ty) in [
            (-1.3, 0.0, hy),
            (-0.8, 1.0, hy),
            (1.1, 1.0, -1.7),
            (1.5, 0.0, -1.7),
        ] {
            let sw = if ph > 0.5 { step } else { -step } * 0.45 * (1.0 - sit);
            // sat, the hind feet come forward under the haunches
            let fx = if x < 0.0 { x + sw + 0.7 * sit } else { x + sw };
            b.line(p, q(x, ty), q(fx, 0.0), s * 0.26, TURMERIC);
            b.disc(p, q(fx + 0.12, -0.05), s * 0.28, TURMERIC);
        }
        // the tail, curled up over its back as the pat's tigers carry it
        let mut prev = q(-1.75, -1.7 + 0.8 * sit);
        for k in 1..=7 {
            let u = k as f32 / 7.0;
            let a = 2.4 - 3.4 * u + sway * u;
            let nx = -1.75 - 1.1 * u.sqrt() + 0.9 * u * u;
            let nxt = q(nx + a.cos() * 0.3, -1.9 - 1.7 * u + 0.8 * sit * (1.0 - u));
            b.line(p, prev, nxt, s * (0.18 - 0.06 * u), TURMERIC);
            prev = nxt;
        }
        // the body, shoulders to haunches
        b.line(p, hip, sh, s * 0.78, TURMERIC);
        b.disc(p, hip, s * 0.8, TURMERIC);
        b.disc(p, sh, s * 0.85, TURMERIC);
        // the head, its ears and muzzle
        b.disc(p, head, s * 0.72, TURMERIC);
        b.disc(p, q(2.0, -3.0 + 0.15 * sit), s * 0.22, TURMERIC);
        b.disc(p, q(2.55, -2.95 + 0.15 * sit), s * 0.2, TURMERIC);
        b.disc(p, q(2.85, -2.12 + 0.15 * sit), s * 0.36, CHALK);
    });
    // the stripes, soot laid over the turmeric in long curved strokes
    for k in 0..7 {
        let u = k as f32 / 6.0;
        let x = -1.9 + 3.6 * u;
        let top = hip[1] + (sh[1] - hip[1]) * u;
        let a = [foot[0] + x * s * face, top - s * 0.75];
        let m = [foot[0] + (x + 0.22) * s * face, top - s * 0.1];
        let e = [foot[0] + (x + 0.05) * s * face, top + s * 0.5];
        p.line(a, m, s * 0.1, 0.6, INK);
        p.line(m, e, s * 0.07, 0.6, INK);
    }
    let hy = -2.35 + 0.15 * sit;
    for (x, y) in [(2.0, hy - 0.45), (2.35, hy - 0.5)] {
        p.line(q(x, y), q(x + 0.1, y + 0.3), s * 0.06, 0.6, INK);
    }
    // the big pat eye: a white almond and its black
    p.line(q(2.3, hy - 0.08), q(2.6, hy - 0.12), s * 0.12, 0.6, CHALK);
    p.disc(q(2.52, hy - 0.1), s * 0.08, 0.6, INK);
    p.disc(q(3.05, hy + 0.12), s * 0.1, 0.6, INK);
    p.line(
        q(2.6, hy + 0.45),
        q(2.9, hy + 0.4),
        s * 0.05,
        0.6,
        VERMILION,
    );
}
