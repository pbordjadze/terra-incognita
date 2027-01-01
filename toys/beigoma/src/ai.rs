//! The toy's own thrower: how the computer chooses its throw, at three strengths. Beigoma is a game of
//! skill under physics, not of moves on a board, so the planner is the one computer billiards players use
//! (Archibald, Altman and Shoham, "Analysis of a Winning Computational Billiards Player", IJCAI 2009):
//! sample throws, play each forward on the same deterministic simulation the game is played on, keep the
//! one whose outcome scores best, and then throw it with the hand's own error. Strength is how many throws
//! it tries, how far ahead it plays them and how steady its hand is; the strongest also takes the filed,
//! low pecha, the weakest the tall takao.
//!
//! It thinks in slices: `think` does at most `budget` simulation steps and returns, so a frame never waits
//! on it, and its state (the candidates, the one being played, the best so far) carries over to the next
//! frame.

use crate::game::{unit, Round, Throw};
use crate::physics::{Kind, State, R};

/// The strengths: the top it takes, the throws it tries, how many seconds ahead it plays each, and its
/// hand's error (in aim and strength).
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub kind: Kind,
    pub tries: usize,
    pub ahead: f64,
    pub shake: f64,
    /// Wraps of cord it winds.
    pub wraps: f64,
}

pub const LEVELS: [Level; 3] = [
    Level {
        kind: Kind::Takao,
        tries: 4,
        ahead: 0.6,
        shake: 0.22,
        wraps: 3.0,
    },
    Level {
        kind: Kind::Chudaka,
        tries: 16,
        ahead: 1.4,
        shake: 0.08,
        wraps: 4.5,
    },
    Level {
        kind: Kind::Pecha,
        tries: 40,
        ahead: 2.4,
        shake: 0.02,
        wraps: 6.0,
    },
];

/// One throw being chosen.
#[derive(Clone, Debug)]
pub struct Planner {
    pub seat: usize,
    pub level: usize,
    seed: u64,
    /// The round as it stood when it began to think, with a guessed throw for each seat yet to throw.
    base: Round,
    /// The try being played forward, its index, and how far it has run.
    trying: Option<(usize, Round)>,
    best: Option<(f64, Throw)>,
    next: usize,
    /// Simulation steps spent (for the check's measure).
    pub spent: u64,
}

impl Planner {
    /// Starts choosing a throw for `seat` onto `round` as it stands, to be thrown at `at`.
    pub fn new(round: &Round, seat: usize, level: usize, seed: u64, at: f64) -> Planner {
        let level = level.min(LEVELS.len() - 1);
        let mut base = round.clone();
        base.canvas.events.clear();
        // whoever hasn't thrown is guessed to throw a fair one now
        for s in 0..base.players {
            if s != seat && base.may_throw(s) {
                let guess = Throw {
                    seat: s,
                    kind: Kind::Chudaka,
                    wind: 4.0,
                    aim: 0.0,
                    strength: 0.45,
                    at: at.max(base.t()),
                };
                base.throw(guess);
            }
        }
        Planner {
            seat,
            level,
            seed,
            base,
            trying: None,
            best: None,
            next: 0,
            spent: 0,
        }
    }

    fn candidate(&self, k: usize, at: f64) -> Throw {
        let lv = LEVELS[self.level];
        let u = |j: u64| unit(self.seed, (k as u64) * 8 + j);
        // the first try is the plain one at the middle; the rest spread round it
        let (aim, strength) = if k == 0 {
            (0.0, 0.45)
        } else {
            (u(1) * 1.2 - 0.6, 0.3 + 0.32 * u(2))
        };
        Throw {
            seat: self.seat,
            kind: lv.kind,
            wind: lv.wraps * if u(3) < 0.5 { 1.0 } else { -1.0 },
            aim,
            strength,
            at,
        }
    }

    /// Thinks for at most `budget` simulation steps. The chosen throw once it is done, its time `at`.
    pub fn think(&mut self, budget: u64, at: f64) -> Option<Throw> {
        let lv = LEVELS[self.level];
        let mut left = budget;
        while left > 0 {
            let Some((k, mut r)) = self.trying.take() else {
                if self.next >= lv.tries {
                    return Some(self.throw(at));
                }
                let k = self.next;
                self.next += 1;
                let mut r = self.base.clone();
                let c = self.candidate(k, r.t().max(at));
                if !r.throw(c) {
                    continue;
                }
                self.trying = Some((k, r));
                continue;
            };
            let end = r.t() + lv.ahead;
            let mut steps = 0;
            while steps < left && r.outcome.is_none() && r.t() < end {
                r.step();
                r.canvas.events.clear();
                steps += 1;
            }
            left -= steps;
            self.spent += steps;
            if r.outcome.is_none() && r.t() < end {
                self.trying = Some((k, r));
                return None;
            }
            let score = self.score(&r);
            let c = r.throws.iter().find(|t| t.seat == self.seat).copied();
            if let Some(c) = c {
                if self.best.is_none_or(|(b, _)| score > b) {
                    self.best = Some((score, c));
                }
            }
        }
        None
    }

    /// How good the round looks for the seat after a try: its top on, spinning hard and near the middle,
    /// the others' off or down.
    fn score(&self, r: &Round) -> f64 {
        use crate::game::Outcome;
        match r.outcome {
            Some(Outcome::Won(s)) if s == self.seat => return 10.0,
            Some(Outcome::Won(_)) => return -10.0,
            Some(Outcome::Drawn) => return 0.0,
            None => {}
        }
        let mut score = 0.0;
        for s in 0..r.players {
            let Some(i) = r.top[s] else { continue };
            let t = &r.canvas.tops[i];
            let alive = matches!(t.state, State::Spinning | State::Flying { .. });
            let mid = (t.pos[0] * t.pos[0] + t.pos[1] * t.pos[1]).sqrt() / R;
            let lean = (t.tilt[0] * t.tilt[0] + t.tilt[1] * t.tilt[1]).sqrt() + t.nut;
            let good = if alive {
                2.0 + t.spin.abs() / 300.0 - mid - 2.0 * lean
            } else {
                -3.0
            };
            score += if s == self.seat { good } else { -0.5 * good };
        }
        score
    }

    /// The best try, thrown with the hand's error.
    fn throw(&self, at: f64) -> Throw {
        let lv = LEVELS[self.level];
        let best = self
            .best
            .map(|(_, t)| t)
            .unwrap_or_else(|| self.candidate(0, at));
        let u = |j: u64| unit(self.seed ^ 0xA5A5, j) - 0.5;
        Throw {
            aim: (best.aim + 2.0 * lv.shake * u(1)).clamp(-1.0, 1.0),
            strength: (best.strength + lv.shake * u(2)).clamp(0.0, 1.0),
            at,
            ..best
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Physics;

    fn plan(level: usize, seed: u64) -> (Throw, u64) {
        let r = Round::new(2, seed, Physics::default());
        let mut p = Planner::new(&r, 1, level, seed, 0.0);
        let mut frames = 0;
        loop {
            frames += 1;
            if let Some(t) = p.think(200, 0.0) {
                return (t, frames);
            }
            assert!(frames < 10_000);
        }
    }

    #[test]
    fn it_thinks_in_slices_and_chooses_a_legal_throw() {
        for level in 0..3 {
            let (t, frames) = plan(level, 9);
            assert!(frames > 1, "level {level} took one slice");
            let line = t.to_line();
            assert_eq!(Throw::from_line(&line, 2).map(|t| t.seat), Some(1));
        }
    }

    #[test]
    fn the_strong_thrower_beats_the_weak_more_often_than_not() {
        let mut strong_wins = 0;
        let games = 12;
        for g in 0..games {
            let mut r = Round::new(2, 1000 + g, Physics::default());
            let weak = {
                let mut p = Planner::new(&r, 0, 0, 50 + g, 0.0);
                loop {
                    if let Some(t) = p.think(100_000, 0.0) {
                        break t;
                    }
                }
            };
            let strong = {
                let mut p = Planner::new(&r, 1, 2, 70 + g, 0.0);
                loop {
                    if let Some(t) = p.think(100_000, 0.0) {
                        break t;
                    }
                }
            };
            r.throw(weak);
            r.throw(strong);
            r.run(60.0);
            if r.outcome == Some(crate::game::Outcome::Won(1)) {
                strong_wins += 1;
            }
        }
        assert!(
            strong_wins * 2 > games,
            "strong won {strong_wins} of {games}"
        );
    }
}
