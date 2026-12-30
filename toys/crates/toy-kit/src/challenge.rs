//! An optional challenge for a toy that isn't a game: the toy opens and plays as it always does, and one quiet
//! thing in its scene (the toy draws it, in its own style) starts a go with a score when the reader wants
//! one. The score is always something real in the toy (bats taken before dark, seconds a boat stays out of
//! the whirlpool), and the best is kept between visits ([`Challenge::kept`], `Toy::kept`).
//!
//! A [`Challenge`] is a one-seat [`Match`] of one round: [`Challenge::start`] counts in, the go is played
//! (for a set time, or until the toy calls [`Challenge::end`]), the score stands a few seconds beside the
//! best, and the toy is back to its free self. No words on the screen: the toy draws the count-in, the score
//! and the best as marks in its own style; [`Challenge::say`] is the score for the screen reader.

use crate::rounds::{Event, Match, Outcome, Play, Rules, Stage};

/// How long the result stands before the toy is free again (seconds).
pub const SHOWN: f64 = 6.0;
/// The count-in (seconds): three beats.
pub const COUNT_IN: f64 = 3.0;

/// Where a challenge is, as the toy draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Now {
    /// None under way: the toy is free; only its mark shows.
    Off,
    /// Counting in, `left` seconds to go.
    Counting { left: f64 },
    /// A go under way, `for_s` seconds in, with `left` seconds still to play when it has a set length.
    On { for_s: f64, left: Option<f64> },
    /// The go is over, `for_s` seconds ago: its score, and whether it beat the best kept before it.
    Over {
        score: f64,
        new_best: bool,
        for_s: f64,
    },
}

#[derive(Clone, Debug)]
pub struct Challenge {
    m: Match,
    /// How long a go lasts (seconds); None: until the toy ends it.
    length: Option<f64>,
    score: f64,
    best: f64,
    /// The best before this go, so the result can say whether it was beaten.
    was: f64,
    events: Vec<Event>,
}

impl Challenge {
    /// A challenge whose goes last `length` seconds (None: until the toy calls [`Challenge::end`]).
    pub fn new(length: Option<f64>) -> Challenge {
        Challenge {
            m: Match::new(Rules {
                players: 1,
                play: Play::Together,
                first_to: 1,
                countdown: COUNT_IN,
                point_pause: 0.0,
                won_pause: SHOWN,
            }),
            length,
            score: 0.0,
            best: 0.0,
            was: 0.0,
            events: Vec::new(),
        }
    }

    /// The reader asked for a go at `t` (its mark touched): it counts in. Touched again while one is under
    /// way, the go is called off and the toy is free (nothing kept from it).
    pub fn toggle(&mut self, t: f64) {
        self.m.update(t);
        match self.m.stage() {
            Stage::Ready | Stage::Won { .. } => {
                self.m.restart();
                self.m.touch(t);
                self.score = 0.0;
                self.was = self.best;
            }
            _ => {
                self.m.restart();
                self.score = 0.0;
            }
        }
    }

    /// The clock moves on to `t`: a go with a set length ends when it runs out, a standing result clears.
    pub fn update(&mut self, t: f64) {
        self.m.update(t);
        if let Some(len) = self.length {
            if self.m.playing() && self.m.round_time() >= len {
                self.end();
            }
        }
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s >= SHOWN {
                self.m.restart();
            }
        }
        self.events.extend(self.m.take_events());
    }

    /// The go is over now (the boat taken, the shoal eaten): the score stands, the best kept.
    pub fn end(&mut self) {
        if self.m.playing() {
            self.best = self.best.max(self.score);
            self.m.point(Outcome::Table { held: true });
        }
    }

    /// Whether a go is being played: the score counts only now.
    pub fn playing(&self) -> bool {
        self.m.playing()
    }

    /// Whether one is under way or its result stands (the toy draws it); false: the toy is free.
    pub fn on(&self) -> bool {
        self.m.stage() != Stage::Ready
    }

    pub fn now(&self) -> Now {
        match self.m.stage() {
            Stage::Ready => Now::Off,
            Stage::Countdown { left } => Now::Counting { left },
            Stage::Playing { for_s } => Now::On {
                for_s,
                left: self.length.map(|l| (l - for_s).max(0.0)),
            },
            Stage::Point { .. } => Now::On {
                for_s: self.m.round_time(),
                left: None,
            },
            Stage::Won { for_s, .. } => Now::Over {
                score: self.score,
                new_best: self.score > self.was,
                for_s,
            },
        }
    }

    /// Adds to the score (a bat taken), while a go is played.
    pub fn add(&mut self, n: f64) {
        if self.playing() && n.is_finite() {
            self.score += n;
        }
    }

    /// Sets the score (seconds kept), while a go is played.
    pub fn set(&mut self, v: f64) {
        if self.playing() && v.is_finite() {
            self.score = v.max(0.0);
        }
    }

    pub fn score(&self) -> f64 {
        self.score
    }

    pub fn best(&self) -> f64 {
        self.best
    }

    /// What happened since the last call (the count-in's beats, the go, the end), for sound and haptics.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The best, to keep between visits (`Toy::kept`).
    pub fn kept(&self) -> Option<String> {
        (self.best > 0.0).then(|| format!("{}", self.best))
    }

    /// The best given back (`Toy::take_kept`); anything else leaves it as it is.
    pub fn take_kept(&mut self, kept: &str) {
        if let Ok(b) = kept.trim().parse::<f64>() {
            if b.is_finite() && b >= 0.0 {
                self.best = self.best.max(b.min(1e6));
            }
        }
    }

    /// The score for the screen reader, `unit` after each number: "4 bats, best 9"; "best 9" when free.
    pub fn say(&self, unit: &str) -> String {
        let n = |v: f64| format!("{} {unit}", v.floor());
        match self.now() {
            Now::Off => format!("best {}", n(self.best)),
            Now::Counting { .. } => "ready".into(),
            Now::On { .. } | Now::Over { .. } => {
                format!("{}, best {}", n(self.score), n(self.best))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Challenge, from: f64, to: f64) -> f64 {
        let mut t = from;
        while t < to {
            t += 0.05;
            c.update(t);
        }
        t
    }

    #[test]
    fn a_go_counts_in_plays_its_length_and_stands_then_frees_the_toy() {
        let mut c = Challenge::new(Some(10.0));
        c.update(0.0);
        assert_eq!(c.now(), Now::Off);
        c.add(5.0);
        assert_eq!(c.score(), 0.0, "nothing counts before a go");
        c.toggle(1.0);
        assert!(matches!(c.now(), Now::Counting { .. }));
        let t = run(&mut c, 1.0, 4.1);
        assert!(c.playing());
        c.add(3.0);
        let t = run(&mut c, t, t + 10.1);
        assert!(matches!(c.now(), Now::Over { score, new_best: true, .. } if score == 3.0));
        c.add(1.0);
        assert_eq!(c.score(), 3.0, "nothing counts after it");
        run(&mut c, t, t + SHOWN + 0.2);
        assert_eq!(c.now(), Now::Off);
        assert_eq!(c.best(), 3.0);
        assert_eq!(c.say("bats"), "best 3 bats");
    }

    #[test]
    fn touched_again_calls_it_off_and_keeps_nothing_from_it() {
        let mut c = Challenge::new(None);
        c.toggle(0.0);
        let t = run(&mut c, 0.0, 3.2);
        c.set(40.0);
        c.toggle(t);
        assert_eq!(c.now(), Now::Off);
        assert_eq!(c.best(), 0.0);
        c.toggle(t);
        let t = run(&mut c, t, t + 3.2);
        c.set(12.5);
        c.end();
        run(&mut c, t, t + 0.1);
        assert_eq!(c.best(), 12.5);
        assert_eq!(c.kept().as_deref(), Some("12.5"));
    }

    #[test]
    fn the_best_comes_back_and_junk_is_ignored() {
        let mut c = Challenge::new(None);
        for junk in ["", "nan", "-3", "inf", "seven"] {
            c.take_kept(junk);
        }
        assert_eq!(c.best(), 0.0);
        assert_eq!(c.kept(), None);
        c.take_kept("9");
        assert_eq!(c.best(), 9.0);
        // a go that doesn't beat it isn't a new best
        c.toggle(0.0);
        let t = run(&mut c, 0.0, 3.2);
        c.set(4.0);
        c.end();
        run(&mut c, t, t + 0.1);
        assert!(matches!(
            c.now(),
            Now::Over {
                new_best: false,
                ..
            }
        ));
        assert_eq!(c.best(), 9.0);
    }
}
