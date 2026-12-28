//! What a check sees of a toy's matches (`check playtest`, check_playtest.rs): every change of a match's
//! stage, scores or seats, with the toy's clock. Off unless a check turns it on, and on its own thread only, so
//! a toy on a phone pays one flag read for it. A toy needs nothing for it: playing on [`Match`] is enough.
//!
//! A game whose play isn't a [`Match`] (a run that ends at one hit, a puzzle solved) says what happened with
//! [`note`]: `watch::note("hit", distance)`, `watch::note("near", 1.0)`, `watch::note("solved", moves)`. The
//! playtest counts and times them (a run's length is the time between its `"start"` and its `"hit"` or `"end"`).

use super::{Match, Outcome, Play, Stage};
use std::cell::{Cell, RefCell};

/// A match as it was at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// The toy's clock then.
    pub t: f64,
    pub players: usize,
    pub play: Play,
    pub first_to: u32,
    pub stage: Kind,
    pub scores: Vec<u32>,
    pub out: Vec<bool>,
    pub round: u32,
    /// Together: held in a row now, and the most.
    pub held: (u32, u32),
}

/// A stage without its clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Ready,
    Countdown,
    Playing,
    Point(Outcome),
    Won(Outcome),
}

impl Kind {
    fn of(s: Stage) -> Kind {
        match s {
            Stage::Ready => Kind::Ready,
            Stage::Countdown { .. } => Kind::Countdown,
            Stage::Playing { .. } => Kind::Playing,
            Stage::Point { outcome, .. } => Kind::Point(outcome),
            Stage::Won { outcome, .. } => Kind::Won(outcome),
        }
    }
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static LOG: RefCell<Vec<Seen>> = const { RefCell::new(Vec::new()) };
    static NOTES: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
}

/// Something a game did that a check may count (nothing happens unless one is watching): a short word for
/// what, and a number for how much. Timed by the check, as it arrives.
pub fn note(what: &'static str, value: f64) {
    if ON.get() {
        NOTES.with_borrow_mut(|n| n.push((what, value)));
    }
}

/// The notes since the last call.
pub fn take_notes() -> Vec<(&'static str, f64)> {
    NOTES.with_borrow_mut(std::mem::take)
}

/// Start watching (the log emptied).
pub fn start() {
    ON.set(true);
    LOG.with_borrow_mut(|l| l.clear());
    NOTES.with_borrow_mut(|n| n.clear());
}

/// What was seen since the last call (watching goes on).
pub fn take() -> Vec<Seen> {
    LOG.with_borrow_mut(std::mem::take)
}

/// Stop watching; what was seen and not yet taken.
pub fn stop() -> Vec<Seen> {
    ON.set(false);
    take()
}

/// The match now, kept if it changed (its clock alone moving is no change).
pub(super) fn saw(m: &Match) {
    if !ON.get() {
        return;
    }
    let s = Seen {
        t: m.now.unwrap_or(f64::NAN),
        players: m.rules.players,
        play: m.rules.play,
        first_to: m.rules.first_to,
        stage: Kind::of(m.stage),
        scores: m.scores.clone(),
        out: m.out.clone(),
        round: m.round,
        held: (m.held, m.best),
    };
    LOG.with_borrow_mut(|l| {
        let same = l.last().is_some_and(|p| {
            p.stage == s.stage
                && p.scores == s.scores
                && p.out == s.out
                && p.round == s.round
                && p.held == s.held
        });
        if !same {
            l.push(s);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::{Match, Outcome, Rules};
    use super::*;

    #[test]
    fn a_watched_duel_is_seen_change_by_change() {
        start();
        let mut m = Match::new(Rules::duel());
        m.update(0.0);
        assert!(m.touch(0.1));
        m.update(4.0);
        m.point(Outcome::Seat(1));
        m.update(4.1);
        let seen = stop();
        let kinds: Vec<Kind> = seen.iter().map(|s| s.stage).collect();
        assert_eq!(
            kinds,
            [
                Kind::Ready,
                Kind::Countdown,
                Kind::Playing,
                Kind::Point(Outcome::Seat(1))
            ]
        );
        assert_eq!(seen.last().map(|s| s.scores.clone()), Some(vec![0, 1]));
        // and nothing once it stops
        m.update(9.0);
        note("hit", 3.0);
        assert!(take().is_empty());
        assert!(take_notes().is_empty());
    }
}
