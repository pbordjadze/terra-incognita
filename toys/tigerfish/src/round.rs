//! The round's clock: before a touch the fish hunts alone (`Attract`), a touch starts a round (`Play`) that
//! lasts until the sun is on the hills, and the iris closes on the tally while its marks are counted, shuts
//! and opens on a new sheet (`Iris`). Its times are on the host's clock, which may have run a long while
//! before the toy's first frame (Terra's, since Terra opened) and jumps when the phone sleeps: when it moves
//! by more than `GAP` between frames (or before a touch) the round's times shift by the jump (`rebase`), so
//! it opens calmly and takes up where it was, neither ending nor scoring a round on the jump.

use crate::game::ROUND;

/// The iris: closing on the tally, held there while the marks are counted, closing, shut, opening
/// on a new sheet (s).
pub const IRIS: [f64; 5] = [0.7, 1.7, 0.3, 0.25, 0.8];
/// A move of the clock longer than this between frames (s) is a jump, not time played: the host's frames
/// come at most a tenth of a second apart.
pub const GAP: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// before a touch: the fish hunts by itself
    Attract,
    Play {
        start: f64,
    },
    Iris {
        start: f64,
    },
}

/// What the round's clock asks of the toy this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// the sun is on the hills: the round is over, the iris begins to close
    Cadence,
    /// a mark of the tally counted out under the iris (its number)
    Count(u32),
    /// the round beat the best, pencilled in
    Best,
    /// the iris is shut: a new sheet behind it
    Renew,
    /// the iris is open again on the new sheet: the fish hunts alone
    Open,
}

pub struct Round {
    pub mode: Mode,
    /// the clock now (s)
    pub t: f64,
    /// this round's catches (or the last round's, while the fish hunts alone), and the best ever
    pub score: u32,
    pub best: u32,
    /// marks counted out under the iris so far
    counted: u32,
    /// the iris has shut once and laid the new sheet behind it
    renewed: bool,
    pub cues: Vec<Cue>,
}

impl Round {
    pub fn new() -> Round {
        Round {
            mode: Mode::Attract,
            t: 0.0,
            score: 0,
            best: 0,
            counted: 0,
            renewed: false,
            cues: Vec::with_capacity(8),
        }
    }

    /// Moves the clock to `t`. A jump of more than `GAP` (the first frame on the host's clock, or back from
    /// the background) shifts the round's times with it, and is returned for the toy's own times; else 0.
    pub fn rebase(&mut self, t: f64) -> f64 {
        let gap = t - self.t;
        self.t = t;
        if gap.abs() <= GAP {
            return 0.0;
        }
        match &mut self.mode {
            Mode::Play { start } | Mode::Iris { start } => *start += gap,
            Mode::Attract => {}
        }
        gap
    }

    /// How far through the round the sun is (0..1), 0 outside one.
    pub fn progress(&self) -> f64 {
        match self.mode {
            Mode::Play { start } => ((self.t - start) / ROUND).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// A touch while the fish hunts alone starts a round; true if it did.
    pub fn begin(&mut self) -> bool {
        if self.mode != Mode::Attract {
            return false;
        }
        self.mode = Mode::Play { start: self.t };
        self.score = 0;
        true
    }

    /// Runs the round's clock at `t` (after `rebase`): `leaping`, whether the fish is in the air (a round
    /// waits for its last leap to come down), `holds`, how many marks the tally can show.
    pub fn run(&mut self, leaping: bool, holds: u32) {
        match self.mode {
            Mode::Play { start } => {
                if self.t - start >= ROUND && !leaping {
                    self.mode = Mode::Iris { start: self.t };
                    self.counted = 0;
                    self.renewed = false;
                    self.cues.push(Cue::Cadence);
                }
            }
            Mode::Iris { start } => self.run_iris(self.t - start, holds),
            Mode::Attract => {}
        }
    }

    /// The iris `k` seconds in: held on the tally, its marks counted out one by one, the best then
    /// pencilled in; shut, and open on a new sheet.
    fn run_iris(&mut self, k: f64, holds: u32) {
        let n = self.score.min(holds);
        let step = (1.2 / n.max(1) as f64).min(0.12);
        let due = if k < IRIS[0] + 0.15 {
            0
        } else {
            (((k - IRIS[0] - 0.15) / step) as u32 + 1).min(n)
        };
        while self.counted < due {
            self.cues.push(Cue::Count(self.counted));
            self.counted += 1;
        }
        if k > IRIS[0] + IRIS[1] - 0.2 && self.best < self.score {
            self.best = self.score;
            self.cues.push(Cue::Best);
        }
        if k > IRIS[0] + IRIS[1] + IRIS[2] && !self.renewed {
            self.renewed = true;
            self.cues.push(Cue::Renew);
        }
        if k > IRIS.iter().sum::<f64>() {
            self.mode = Mode::Attract;
            self.cues.push(Cue::Open);
        }
    }
}

impl Default for Round {
    fn default() -> Round {
        Round::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1.0 / 60.0;

    /// Runs `r` in frames from `t0` to `t1`, as the toy does, returning the cues.
    fn frames(r: &mut Round, t0: f64, t1: f64) -> Vec<Cue> {
        let mut t = t0;
        while t < t1 {
            r.rebase(t);
            r.run(false, 40);
            t += FRAME;
        }
        std::mem::take(&mut r.cues)
    }

    #[test]
    fn a_touch_before_the_first_frame_late_on_the_hosts_clock_starts_a_whole_round() {
        // Terra's clock has run five minutes before the toy's first touch, which comes before its first frame
        let mut r = Round::new();
        r.rebase(300.0);
        assert!(r.begin());
        assert_eq!(r.mode, Mode::Play { start: 300.0 });
        let cues = frames(&mut r, 300.0 + FRAME, 300.0 + ROUND - 1.0);
        assert!(cues.is_empty(), "{cues:?}");
        assert!(matches!(r.mode, Mode::Play { .. }));
        assert!(r.progress() < 1.0);
    }

    #[test]
    fn opening_late_on_the_hosts_clock_opens_as_from_nought() {
        let mut r = Round::new();
        let cues = frames(&mut r, 300.0, 302.0);
        assert!(cues.is_empty());
        assert_eq!(r.mode, Mode::Attract);
        r.begin();
        let cues = frames(&mut r, 302.0, 302.0 + ROUND - 1.0);
        assert!(cues.is_empty(), "{cues:?}");
    }

    #[test]
    fn a_jump_mid_round_neither_ends_nor_scores_it() {
        let mut r = Round::new();
        r.begin();
        frames(&mut r, 0.0, 10.0);
        r.score = 7;
        let before = r.progress();
        // the phone slept for a minute
        let cues = frames(&mut r, 70.0, 70.5);
        assert!(cues.is_empty(), "{cues:?}");
        assert!(matches!(r.mode, Mode::Play { .. }));
        assert!(
            (r.progress() - before).abs() < 0.6 / ROUND,
            "{before} to {}",
            r.progress()
        );
        assert_eq!((r.score, r.best), (7, 0));
    }

    #[test]
    fn a_jump_under_the_iris_counts_on_one_by_one() {
        let mut r = Round::new();
        r.begin();
        r.score = 20;
        let cues = frames(&mut r, 0.0, ROUND + 1.0);
        assert_eq!(cues.first(), Some(&Cue::Cadence));
        // a second into the iris: the count has begun, the best not yet pencilled in
        let Mode::Iris { start } = r.mode else {
            panic!("{:?}", r.mode)
        };
        let (k, t) = (r.t - start, r.t + 60.0);
        let cues = frames(&mut r, t, t + FRAME);
        let counts = cues.iter().filter(|c| matches!(c, Cue::Count(_))).count();
        assert!(
            counts <= 1,
            "{counts} counts in one frame after the jump: {cues:?}"
        );
        assert!(!cues.contains(&Cue::Best), "{cues:?}");
        assert!(matches!(r.mode, Mode::Iris { start: s } if (r.t - s - k).abs() < 0.1));
        // and it goes on to count every mark, pencil in the best and open on a new sheet
        let t = r.t;
        let cues = frames(&mut r, t + FRAME, t + 5.0);
        let counts = cues.iter().filter(|c| matches!(c, Cue::Count(_))).count();
        assert!(counts > 0);
        assert!(cues.contains(&Cue::Best) && cues.contains(&Cue::Open));
        assert_eq!((r.mode, r.best), (Mode::Attract, 20));
    }

    #[test]
    fn a_round_ends_on_time_when_the_clock_runs_evenly() {
        let mut r = Round::new();
        r.begin();
        let cues = frames(&mut r, 0.0, ROUND + 0.1);
        assert_eq!(cues, vec![Cue::Cadence]);
    }
}
