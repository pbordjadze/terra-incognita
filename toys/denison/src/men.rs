//! Two of the expedition's men out in the wind between the hut and the slope, cut from card and pinned at
//! the joints. Each leans into the wind as far as it holds him up (`wind::lean_for`), walks up into it while
//! it lets him and back down with it, is pushed back when it is too strong, and when it stops dead goes over
//! on his face: there is nothing left to lean on.

use crate::cards::{Cards, Piece};
use crate::wind::lean_for;
use std::f64::consts::FRAC_PI_2;

/// The path the men walk: from by the hut (0) up toward the slope (1), world units.
pub const PATH: [[f64; 2]; 2] = [[-1.5, -1.3], [-3.7, 0.15]];
/// A man's height (world units).
const TALL: f64 = 1.6;
/// The most a man can change his lean in a second (rad/s): a step, a shift of weight.
const CATCH: f64 = 0.6;
/// Leaning further than the wind holds by this much, he goes over; caught this far short, he is blown back.
const OVER: f64 = 0.22;
const BLOWN: f64 = 0.4;
/// Lying flat on the snow (rad from upright).
const FLAT: f64 = 1.42;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Walk,
    /// going over, from this lean
    Fall(f64),
    Down,
    /// getting up, from flat
    Rise,
    /// blown back a step or two
    Blown,
}

/// What a man did, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// hit the snow (how far along the path, for the pan)
    Fell(f64),
    Blown,
}

#[derive(Clone, Copy, Debug)]
pub struct Man {
    /// along the path (0..1) and which way he faces (+1 up into the wind)
    pub w: f64,
    pub dir: f64,
    /// his lean into the wind (rad, toward the top left)
    pub lean: f64,
    pub mode: Mode,
    clock: f64,
    /// his stride's phase
    step: f64,
    /// the wind he has been leaning on, the last second or so (m/s)
    felt: f64,
    /// how near (1) or far he stands (smaller, a little up the board)
    pub size: f64,
    pub lift: f64,
}

impl Man {
    pub fn new(w: f64, size: f64, lift: f64, step: f64) -> Man {
        Man {
            w,
            dir: 1.0,
            lean: lean_for(22.0),
            mode: Mode::Walk,
            clock: 0.0,
            step,
            felt: 22.0,
            size,
            lift,
        }
    }

    /// Where his feet are.
    pub fn feet(&self) -> [f64; 2] {
        let [a, b] = PATH;
        [
            a[0] + (b[0] - a[0]) * self.w,
            a[1] + (b[1] - a[1]) * self.w + self.lift,
        ]
    }

    pub fn run(&mut self, u: f64, dt: f64, out: &mut Vec<Event>) {
        let eq = lean_for(u).min(0.95);
        self.clock += dt;
        self.felt += (u - self.felt) * (dt / 1.2).min(1.0);
        match self.mode {
            Mode::Walk => self.walk(u, eq, dt, out),
            Mode::Fall(from) => {
                // he goes over like a felled post, faster as he goes
                let k = (self.clock / 0.42).min(1.0);
                self.lean = from + (FLAT - from) * k * k;
                if k >= 1.0 {
                    out.push(Event::Fell(self.w));
                    self.set(Mode::Down);
                }
            }
            Mode::Down => {
                self.lean = FLAT;
                if self.clock > 1.4 {
                    self.set(Mode::Rise);
                }
            }
            Mode::Rise => {
                let k = (self.clock / 0.9).min(1.0);
                self.lean = FLAT + (eq - FLAT) * (k * (2.0 - k));
                if k >= 1.0 {
                    self.set(Mode::Walk);
                }
            }
            Mode::Blown => {
                self.w = (self.w - 0.5 * dt).max(0.0);
                self.lean += (eq - self.lean) * (dt * 6.0).min(1.0);
                self.step += dt * 9.0;
                if self.clock > 0.6 {
                    self.set(Mode::Walk);
                }
            }
        }
    }

    fn set(&mut self, m: Mode) {
        self.mode = m;
        self.clock = 0.0;
    }

    fn walk(&mut self, u: f64, eq: f64, dt: f64, out: &mut Vec<Event>) {
        // leaning on a wind that drops away under him, he pitches forward onto his face
        let gone = self.felt > 12.0 && u < 0.4 * self.felt;
        if gone || self.lean - eq > OVER {
            self.set(Mode::Fall(self.lean));
            return;
        }
        if eq - self.lean > BLOWN {
            out.push(Event::Blown);
            self.set(Mode::Blown);
            return;
        }
        let d = (eq - self.lean).clamp(-CATCH * dt, CATCH * dt);
        self.lean += d;
        // up into the wind slowly, the harder it blows the slower; down with it at a walk
        let v = if self.dir > 0.0 {
            0.075 * (1.0 - u / 40.0).max(0.0)
        } else {
            0.085
        };
        let pushed = ((u - 40.0) * 0.004).max(0.0);
        let dw = self.dir * v * dt - pushed * dt;
        self.w = (self.w + dw).clamp(0.0, 1.0);
        self.step += (v * dt * 40.0).max(pushed * dt * 30.0);
        if self.w >= 1.0 && self.dir > 0.0 {
            self.dir = -1.0;
        } else if self.w <= 0.0 && self.dir < 0.0 {
            self.dir = 1.0;
        }
    }

    /// His card pieces and pins, in the world.
    pub fn draw(&self, cards: &mut Cards) {
        let h = TALL * self.size;
        let walking = matches!(self.mode, Mode::Walk | Mode::Blown);
        let ph = self.step;
        let swing = if walking { 0.4 } else { 0.08 };
        let flail = if self.mode == Mode::Blown { 1.0 } else { 0.0 };
        // built facing right with the feet at the origin, then turned to face his way and leaned
        let face = if self.dir > 0.0 { -1.0 } else { 1.0 };
        let feet = self.feet();
        // drawn a little past his true lean, as a cartoonist pushes a pose
        let shown = if matches!(self.mode, Mode::Walk | Mode::Blown) {
            (self.lean * 1.3).min(1.1)
        } else {
            self.lean
        };
        let (c, s) = (shown.cos(), shown.sin());
        let at = |p: [f64; 2]| {
            let (x, y) = (p[0] * face * h, p[1] * h);
            [feet[0] + x * c - y * s, feet[1] + x * s + y * c]
        };
        let hip = [0.0, 0.48];
        let leg = |a: f64, bend: f64| {
            let knee = [hip[0] + 0.25 * a.sin(), hip[1] - 0.25 * a.cos()];
            let foot = [
                knee[0] + 0.25 * (a - bend).sin(),
                knee[1] - 0.25 * (a - bend).cos(),
            ];
            (knee, foot)
        };
        let a1 = swing * ph.sin();
        let (k1, f1) = leg(a1, 0.35 * (ph + 1.3).sin().max(0.0) * swing / 0.4);
        let (k2, f2) = leg(
            -a1,
            0.35 * (ph + 1.3 + std::f64::consts::PI).sin().max(0.0) * swing / 0.4,
        );
        let sh = [0.03, 0.8];
        // the far arm holds the ice axe planted ahead; the near one is up at his face against the drift
        let fe = [0.17 + 0.1 * flail * ph.cos(), 0.62 + 0.2 * flail];
        let fh = [0.32, 0.5 + 0.3 * flail];
        let axe = [0.44, 0.02 + 0.35 * flail];
        let ne = [0.18, 0.66 - 0.15 * flail];
        let nh = [0.21 + 0.2 * flail, 0.84 + 0.15 * flail];
        let r = |x: f64| x * h;
        let p =
            |a: [f64; 2], b: [f64; 2], w: f64, tone: f64| Piece::new(at(a), at(b), r(w)).dark(tone);
        // grey card: trousers and sleeves darker than the windproof smock, mitts and boots darkest
        let pieces = [
            p(hip, k2, 0.058, 0.5),
            p(k2, f2, 0.05, 0.5),
            p([f2[0] + 0.07, f2[1]], f2, 0.045, 0.28),
            p(fh, axe, 0.014, 0.35),
            p(
                [fh[0] - 0.03, fh[1] + 0.03],
                [fh[0] + 0.11, fh[1] + 0.06],
                0.017,
                0.35,
            ),
            p(sh, fe, 0.046, 0.55),
            p(fe, fh, 0.04, 0.55),
            p(fh, fh, 0.058, 0.24),
            // the smock, flaring to the knee
            p([0.0, 0.6], [-0.13, 0.33], 0.07, 0.8),
            p([0.0, 0.6], [0.14, 0.33], 0.07, 0.8),
            p([-0.13, 0.32], [0.14, 0.32], 0.06, 0.8),
            p([0.0, 0.5], sh, 0.12, 0.82),
            // the hood: drawn tight round the face to a point behind, the face a dark hole
            p([0.0, 0.93], [-0.07, 1.04], 0.06, 0.78),
            p([0.03, 0.93], [0.03, 0.93], 0.1, 0.8),
            p([0.08, 0.925], [0.085, 0.92], 0.048, 0.12),
            p(hip, k1, 0.06, 0.62),
            p(k1, f1, 0.052, 0.62),
            p([f1[0] + 0.08, f1[1]], f1, 0.048, 0.3),
            // the harness's belt
            p([-0.11, 0.56], [0.12, 0.57], 0.02, 0.3),
            p(sh, ne, 0.05, 0.68),
            p(ne, nh, 0.044, 0.68),
            p(nh, nh, 0.06, 0.24),
        ];
        let pins = [at(hip), at(k1), at(k2), at(sh), at(ne), at(fe)];
        cards.figure(&pieces, &pins, 1.0);
    }
}

/// The two men, and what they did this step.
pub struct Men {
    pub m: [Man; 2],
    pub events: Vec<Event>,
}

impl Default for Men {
    fn default() -> Men {
        Men {
            m: [
                Man::new(0.62, 0.86, 0.45, 1.7),
                Man::new(0.3, 1.0, 0.0, 0.0),
            ],
            events: Vec::new(),
        }
    }
}

impl Men {
    /// Each man's wind is the wind where he stands.
    pub fn run(&mut self, wind_at: impl Fn([f64; 2]) -> f64, dt: f64) {
        for m in self.m.iter_mut() {
            let u = wind_at(m.feet());
            m.run(u, dt, &mut self.events);
        }
    }

    /// Whether either is lying in the snow or getting up.
    pub fn down(&self) -> bool {
        self.m
            .iter()
            .any(|m| !matches!(m.mode, Mode::Walk | Mode::Blown))
    }
}

/// How far a man flat on his face lies from upright (for the tests and the picture).
pub fn flat() -> f64 {
    FLAT.min(FRAC_PI_2)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When the wind stops dead a man leaning hard into it goes over.
    #[test]
    fn calm_fells_him() {
        let mut m = Man::new(0.5, 1.0, 0.0, 0.0);
        let mut ev = Vec::new();
        for _ in 0..200 {
            m.run(32.0, 0.01, &mut ev);
        }
        for _ in 0..80 {
            m.run(0.0, 0.01, &mut ev);
        }
        assert!(
            ev.iter().any(|e| matches!(e, Event::Fell(_))),
            "{:?}",
            m.mode
        );
        // and gets up again
        for _ in 0..400 {
            m.run(0.0, 0.01, &mut ev);
        }
        assert_eq!(m.mode, Mode::Walk);
        assert!(m.lean.abs() < 0.05);
    }

    /// A steady wind he leans into and walks in, never falls.
    #[test]
    fn steady_he_walks() {
        let mut m = Man::new(0.5, 1.0, 0.0, 0.0);
        let mut ev = Vec::new();
        for _ in 0..3000 {
            m.run(24.0, 0.01, &mut ev);
        }
        assert!(ev.is_empty(), "{ev:?}");
        assert!((m.lean - lean_for(24.0)).abs() < 0.02);
    }
}
