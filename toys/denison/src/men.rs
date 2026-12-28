//! Two of the expedition's men man-hauling a sledge up into the wind, cut from card and pinned at the
//! joints, one behind the other on their traces. Each leans into the wind as far as it holds him up
//! (`wind::lean_for`); they gain ground while it lets them and lose it when it blows too hard, are pushed back
//! by a gust they can't take, and when it stops dead each goes over on his face: there is nothing left to
//! lean on. A cartoonist moves a fall in two or three big steps, and the getting up in several.

use crate::cards::{Cards, Piece};
use crate::scene::FALL;
use crate::wind::lean_for;
use std::f64::consts::FRAC_PI_2;

/// The team's centre runs from `PATH[0]` (low, by the hut) up into the wind to `PATH[1]` (world units).
pub const PATH: [[f64; 2]; 2] = [[1.0, 1.3], [-0.5, 2.23]];
/// How far each man stands from the team's centre along the way, and where the sledge rides behind the
/// rear man (its front and back, from his feet).
const SPACE: f64 = 1.4;
const SLEDGE: [f64; 2] = [0.7, 2.1];
/// A man's height (world units).
const TALL: f64 = 2.1;
/// The most a man can change his lean in a second (rad/s): a step, a shift of weight.
const CATCH: f64 = 0.6;
/// Leaning further than the wind holds by this much, he goes over; caught this far short, he is blown back.
const OVER: f64 = 0.22;
const BLOWN: f64 = 0.4;
/// Lying flat on his face on the crest, which rises into the wind at about 32 degrees (rad from upright).
const FLAT: f64 = 1.02;
/// The fall in three steps of the camera's crank, the getting up in five.
const FALL_STEP: f64 = 0.07;
const RISE_STEP: f64 = 0.22;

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

/// What a man did, for the sound and the drift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// hit the snow, here (world units)
    Fell([f64; 2]),
    Blown,
}

#[derive(Clone, Copy, Debug)]
pub struct Man {
    /// where his feet are (world units)
    pub at: [f64; 2],
    /// his lean into the wind (rad, toward the top left)
    pub lean: f64,
    pub mode: Mode,
    clock: f64,
    /// his stride's phase
    step: f64,
    /// the wind he has been leaning on, the last second or so (m/s)
    felt: f64,
    /// how near (1) or far he stands
    size: f64,
}

impl Man {
    pub fn new(size: f64, step: f64) -> Man {
        Man {
            at: [0.0, 0.0],
            lean: lean_for(22.0),
            mode: Mode::Walk,
            clock: 0.0,
            step,
            felt: 22.0,
            size,
        }
    }

    pub fn feet(&self) -> [f64; 2] {
        self.at
    }

    pub fn run(&mut self, u: f64, dt: f64, out: &mut Vec<Event>) {
        let eq = lean_for(u).min(0.95);
        self.clock += dt;
        self.felt += (u - self.felt) * (dt / 1.2).min(1.0);
        match self.mode {
            Mode::Walk => self.walk(u, eq, dt, out),
            Mode::Fall(from) => {
                // over like a felled post, in three big steps
                let n = ((self.clock / FALL_STEP).floor() + 1.0).min(3.0);
                self.lean = from + (FLAT - from) * n / 3.0;
                if self.clock >= 3.0 * FALL_STEP {
                    self.lean = FLAT;
                    out.push(Event::Fell(self.place([0.05, 0.9])));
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
                let n = (self.clock / RISE_STEP).floor().min(5.0);
                self.lean = FLAT + (eq - FLAT) * n / 5.0;
                if n >= 5.0 {
                    self.set(Mode::Walk);
                }
            }
            Mode::Blown => {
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
    }

    /// The lean as drawn: a little past his true one while he hauls, as a cartoonist pushes a pose.
    fn shown(&self) -> f64 {
        if matches!(self.mode, Mode::Walk | Mode::Blown) {
            (self.lean * 1.3).min(1.1)
        } else {
            self.lean
        }
    }

    /// A point of his figure (built facing right, feet at the origin, a unit tall) on the board: turned to
    /// face up into the wind and leaned.
    fn place(&self, p: [f64; 2]) -> [f64; 2] {
        let h = TALL * self.size;
        let (c, s) = (self.shown().cos(), self.shown().sin());
        let (x, y) = (-p[0] * h, p[1] * h);
        [self.at[0] + x * c - y * s, self.at[1] + x * s + y * c]
    }

    /// Where his trace is made fast, at the back of his harness.
    fn trace(&self) -> [f64; 2] {
        self.place([-0.12, 0.56])
    }

    /// His card pieces and pins, in the world.
    pub fn draw(&self, cards: &mut Cards) {
        let walking = matches!(self.mode, Mode::Walk | Mode::Blown);
        let ph = self.step;
        let swing = if walking { 0.4 } else { 0.08 };
        let flail = if self.mode == Mode::Blown { 1.0 } else { 0.0 };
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
        let lift = |o: f64| 0.35 * (ph + 1.3 + o).sin().max(0.0) * swing / 0.4;
        let (k1, f1) = leg(a1, lift(0.0));
        let (k2, f2) = leg(-a1, lift(std::f64::consts::PI));
        let sh = [0.03, 0.8];
        // both hands at the harness's breast strap, hauling; thrown up when a gust takes him
        let fe = [0.15 + 0.1 * flail * ph.cos(), 0.63 + 0.2 * flail];
        let fh = [0.2 + 0.1 * flail, 0.75 + 0.3 * flail];
        let ne = [0.17, 0.62 - 0.1 * flail];
        let nh = [0.24 + 0.2 * flail, 0.74 + 0.25 * flail];
        let h = TALL * self.size;
        let p = |a: [f64; 2], b: [f64; 2], w: f64, tone: f64| {
            Piece::new(self.place(a), self.place(b), w * h).dark(tone)
        };
        // grey card: trousers and sleeves darker than the windproof smock, mitts and boots darkest
        let pieces = [
            p(hip, k2, 0.058, 0.5),
            p(k2, f2, 0.05, 0.5),
            p([f2[0] + 0.07, f2[1]], f2, 0.045, 0.28),
            p(sh, fe, 0.046, 0.55),
            p(fe, fh, 0.04, 0.55),
            p(fh, fh, 0.055, 0.24),
            // the smock, flaring to the knee
            p([0.0, 0.6], [-0.13, 0.33], 0.07, 0.8),
            p([0.0, 0.6], [0.14, 0.33], 0.07, 0.8),
            p([-0.13, 0.32], [0.14, 0.32], 0.06, 0.8),
            p([0.0, 0.5], sh, 0.12, 0.82),
            // the hood: drawn tight round the face to a point behind, the face a dark hole
            p([0.0, 0.93], [-0.08, 1.05], 0.06, 0.78),
            p([0.03, 0.93], [0.03, 0.93], 0.1, 0.8),
            p([0.08, 0.925], [0.085, 0.92], 0.048, 0.12),
            p(hip, k1, 0.06, 0.62),
            p(k1, f1, 0.052, 0.62),
            p([f1[0] + 0.08, f1[1]], f1, 0.048, 0.3),
            // the harness: its belt, and the strap over the shoulder
            p([-0.12, 0.56], [0.12, 0.57], 0.022, 0.3),
            p([-0.1, 0.57], [0.06, 0.78], 0.016, 0.3),
            p(sh, ne, 0.05, 0.68),
            p(ne, nh, 0.044, 0.68),
            p(nh, nh, 0.06, 0.24),
        ];
        let pins = [hip, k1, k2, sh].map(|q| self.place(q));
        cards.figure(&pieces, &pins, 1.0);
    }
}

/// The two men on their traces, the sledge, and what they did this step.
pub struct Men {
    pub m: [Man; 2],
    /// how far the team's centre is along `PATH` (0..1)
    pub c: f64,
    pub events: Vec<Event>,
}

impl Default for Men {
    fn default() -> Men {
        let mut men = Men {
            m: [Man::new(0.94, 1.7), Man::new(1.0, 0.0)],
            c: 0.35,
            events: Vec::new(),
        };
        men.place();
        men
    }
}

/// Up into the wind (a unit vector on the board).
const UP: [f64; 2] = [-FALL[0], -FALL[1]];

impl Men {
    fn centre(&self) -> [f64; 2] {
        let [a, b] = PATH;
        [a[0] + (b[0] - a[0]) * self.c, a[1] + (b[1] - a[1]) * self.c]
    }

    /// Stands the leader ahead of the centre and the other behind it, a fixed way apart: never on top of
    /// each other, whatever they are doing.
    fn place(&mut self) {
        let o = self.centre();
        for (m, k) in self.m.iter_mut().zip([SPACE, -SPACE]) {
            m.at = [o[0] + UP[0] * k, o[1] + UP[1] * k];
        }
    }

    /// Each man's wind is the wind where he stands; the team gains ground only while both haul.
    pub fn run(&mut self, wind_at: impl Fn([f64; 2]) -> f64, dt: f64) {
        let mut u = 0.0_f64;
        for m in self.m.iter_mut() {
            let here = wind_at(m.feet());
            u = u.max(here);
            m.run(here, dt, &mut self.events);
        }
        let hauling = self.m.iter().all(|m| m.mode == Mode::Walk);
        let blown = self.m.iter().any(|m| m.mode == Mode::Blown);
        // slower the harder it blows; past a strong gale it wins and they give ground
        let dc = if blown {
            -0.12
        } else if hauling {
            0.03 * (1.0 - u / 26.0).max(0.0) - ((u - 26.0) * 0.004).max(0.0)
        } else {
            0.0
        };
        self.c = (self.c + dc * dt).clamp(0.0, 1.0);
        if hauling {
            for m in self.m.iter_mut() {
                m.step += dt * (2.2 + 6.0 * dc.abs() / 0.03).min(6.0);
            }
        }
        self.place();
    }

    /// The sledge on its runners, behind the rear man, and both men's traces to it, then the men.
    pub fn draw(&self, cards: &mut Cards) {
        let rear = self.m[1].feet();
        // `k` back down the slope from the rear man's feet, `up` off the snow
        let at = |k: f64, up: f64| {
            [
                rear[0] + FALL[0] * k - FALL[1] * up,
                rear[1] + FALL[1] * k + FALL[0] * up,
            ]
        };
        let [f, b] = SLEDGE;
        let ppp = cards.board.ppp / cards.board.s;
        let p = |a: [f64; 2], c: [f64; 2], w: f64, tone: f64| Piece::new(a, c, w).dark(tone);
        let mid = (f + b) / 2.0;
        let sledge = [
            // the runner, its toe turned up toward the men
            p(at(f + 0.05, 0.0), at(b, 0.0), 0.035, 0.4),
            p(at(f + 0.05, 0.0), at(f - 0.08, 0.16), 0.03, 0.4),
            // stanchions and the deck
            p(at(f + 0.2, 0.0), at(f + 0.2, 0.13), 0.022, 0.45),
            p(at(mid, 0.0), at(mid, 0.13), 0.022, 0.45),
            p(at(b - 0.1, 0.0), at(b - 0.1, 0.13), 0.022, 0.45),
            p(at(f + 0.1, 0.14), at(b, 0.14), 0.03, 0.55),
            // the load: bags and a box, lashed
            p(at(f + 0.35, 0.33), at(mid + 0.05, 0.32), 0.17, 0.72),
            p(at(mid + 0.2, 0.3), at(b - 0.2, 0.3), 0.14, 0.62),
            p(at(f + 0.5, 0.12), at(f + 0.6, 0.52), 0.016, 0.3),
            p(at(b - 0.45, 0.12), at(b - 0.35, 0.46), 0.016, 0.3),
        ];
        cards.figure(&sledge, &[], 1.0);
        let toe = at(f - 0.05, 0.12);
        let traces = [
            p(self.m[0].trace(), toe, 1.1 * ppp, 0.35),
            p(self.m[1].trace(), toe, 1.1 * ppp, 0.35),
        ];
        cards.figure(&traces, &[], 1.0);
        for m in &self.m {
            m.draw(cards);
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
        let mut m = Man::new(1.0, 0.0);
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
        let mut m = Man::new(1.0, 0.0);
        let mut ev = Vec::new();
        for _ in 0..3000 {
            m.run(24.0, 0.01, &mut ev);
        }
        assert!(ev.is_empty(), "{ev:?}");
        assert!((m.lean - lean_for(24.0)).abs() < 0.02);
    }
}
