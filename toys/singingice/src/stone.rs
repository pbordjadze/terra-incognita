//! A stone thrown low and hard over the black ice: it flies, skips a few times (each touch a knock that the
//! ice carries away as a bending wave), then slides on, far, on ice this smooth, scraping as it goes. Painted
//! white, as Marey painted what he wanted the plate to see.

use crate::lake::View;
use crate::shot::Shot;
use crate::sound::{Hit, Kind};

const G: f32 = 9.81;
/// Its radius (m).
pub const R: f32 = 0.07;
/// What a skip keeps of the fall's speed, and of the run's.
const BOUNCE: f32 = 0.42;
const KEEP: f32 = 0.9;
/// Sliding friction of stone on clear lake ice (a guess; low: stones go hundreds of metres).
const MU: f32 = 0.04;
/// How far out a skimmed stone first touches the ice (m).
const FIRST_TOUCH: f32 = 4.0;

pub struct Stone {
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub sliding: bool,
    pub done: bool,
    /// time to the next scrape's knock while sliding (s)
    scrape: f32,
    pub age: f32,
}

impl Stone {
    /// Skimmed by you, from where you stand at `from` (x, z) toward `to` (x, z), low and hard the way a
    /// skimming stone is thrown: its first touch is a few metres out, and it skips and slides on that
    /// way, past `to` if it carries.
    pub fn skimmed(from: [f32; 2], to: [f32; 2]) -> Stone {
        let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
        let d = (dx * dx + dz * dz).sqrt();
        let (ux, uz) = if d > 1.0 {
            (dx / d, dz / d)
        } else {
            (0.0, 1.0)
        };
        let first = d.clamp(1.0, FIRST_TOUCH);
        let mut s = Stone::from_to(
            [from[0], 1.0, from[1]],
            [from[0] + ux * first, from[1] + uz * first],
        );
        // as hard as it needs to carry out to `to` (sliding, it goes v^2 / 2 mu g)
        let vh = (2.0 * MU * G * d.max(20.0)).sqrt().clamp(9.0, 24.0);
        let k = vh / (s.v[0] * s.v[0] + s.v[2] * s.v[2]).sqrt().max(1e-3);
        let tf = first / vh;
        s.v[0] *= k;
        s.v[2] *= k;
        s.v[1] = (0.5 * G * tf * tf - 1.0) / tf;
        s
    }

    /// Thrown from `from` (x, y, z) to touch first at `to` (x, z), and on the same way after.
    pub fn from_to(from: [f32; 3], to: [f32; 2]) -> Stone {
        let (dx, dz) = (to[0] - from[0], to[1] - from[2]);
        let d = (dx * dx + dz * dz).sqrt().max(1.0);
        // a low skimming throw: some 15 m/s across, a little more for far ones
        let vh = 14.0 + 0.04 * to[1].min(150.0);
        let tf = d / vh;
        let vy = (0.5 * G * tf * tf - from[1]) / tf;
        Stone {
            p: from,
            v: [vh * dx / d, vy, vh * dz / d],
            sliding: false,
            done: false,
            scrape: 0.0,
            age: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32, hits: &mut Vec<Hit>) {
        if self.done {
            return;
        }
        self.age += dt;
        if self.sliding {
            let sp = (self.v[0] * self.v[0] + self.v[2] * self.v[2]).sqrt();
            let nsp = (sp - MU * G * dt).max(0.0);
            let k = if sp > 1e-4 { nsp / sp } else { 0.0 };
            self.v[0] *= k;
            self.v[2] *= k;
            self.p[0] += self.v[0] * dt;
            self.p[2] += self.v[2] * dt;
            self.scrape -= dt;
            if self.scrape <= 0.0 && nsp > 0.3 && self.p[2] < 150.0 {
                // the stone chatters over the ice's grain: knocks, faster and harder the faster it goes
                self.scrape = 0.3 + 1.2 / (nsp + 1.0);
                hits.push(Hit::at(self.p, 0.003 + 0.001 * nsp, Kind::Scrape));
            }
            if nsp < 0.2 || self.p[2] > 900.0 || self.p[0].abs() > 400.0 {
                self.done = true;
            }
            return;
        }
        self.v[1] -= G * dt;
        for i in 0..3 {
            self.p[i] += self.v[i] * dt;
        }
        if self.p[1] <= R && self.v[1] < 0.0 {
            self.p[1] = R;
            let fall = -self.v[1];
            hits.push(Hit::at(self.p, (0.25 + 0.09 * fall).min(1.0), Kind::Knock));
            self.v[1] = fall * BOUNCE;
            self.v[0] *= KEEP;
            self.v[2] *= KEEP;
            if self.v[1] < 1.1 {
                self.v[1] = 0.0;
                self.sliding = true;
            }
        }
    }

    /// This exposure's image: the white stone, and its reflection in the black ice when it is up.
    pub fn expose(&self, s: &mut Shot, v: &View) {
        if self.done {
            return;
        }
        let Some((c, z)) = v.project(self.p) else {
            return;
        };
        let r = v.px(R, z).max(2.2 * v.ppp);
        // in the far distance the light it sends is smaller than the plate's grain: it fades out
        let lum = (1.0 - z / 500.0).clamp(0.0, 1.0);
        s.disc(c, r, 0.7 * v.ppp, 2.5 * lum);
        s.halo(c, r * 4.0, 1.5 * lum);
        if self.p[1] > R * 1.5 {
            if let Some((m, _)) = v.project([self.p[0], -self.p[1], self.p[2]]) {
                s.disc(m, r * 0.9, 1.2 * v.ppp, 0.16 * lum);
            }
        }
    }
}
