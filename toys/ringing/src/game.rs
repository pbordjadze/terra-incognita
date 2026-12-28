//! Rounds, sides and scores: the narrow seam the shared party pieces (`toy_kit::rounds`, still on the duel
//! thread's branch) will replace, named as they are so the move is a rename. Ringing is played by the whole
//! table together, so it has one side, the band, and its score is the rounds it has struck well: the petals
//! gilded on the ceiling's rose.
//!
//! A round is a touch of ringing as a tower rings one: "Look to" (the countdown), the bells rung from rounds
//! into the changes and back (playing), "Stand" and the bells set (the point, its pause the rose being
//! gilded), and when all eight petals are gold the rose is done (won) and starts again on the next touch.

/// What a match is played to.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// Sides (here one: the whole table rings together).
    pub players: usize,
    /// Points that win (petals on the rose).
    pub first_to: u32,
    /// Seconds of countdown before play ("Look to").
    pub countdown: f64,
    /// Seconds a point is shown before the next round starts.
    pub point_pause: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Countdown,
    Playing,
    Point,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A countdown began.
    Started,
    /// Play began.
    Go,
    /// A round ended: `Some(side)` if that side scored.
    Point(Option<usize>),
    /// A side reached `first_to`.
    Won(usize),
}

#[derive(Clone, Debug)]
pub struct Match {
    pub rules: Rules,
    phase: Phase,
    since: f64,
    scores: Vec<u32>,
    events: Vec<Event>,
}

impl Match {
    pub fn new(rules: Rules) -> Match {
        Match {
            scores: vec![0; rules.players.max(1)],
            rules,
            phase: Phase::Ready,
            since: 0.0,
            events: Vec::with_capacity(8),
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Seconds since the phase began.
    pub fn age(&self, t: f64) -> f64 {
        (t - self.since).max(0.0)
    }

    fn enter(&mut self, p: Phase, t: f64) {
        self.phase = p;
        self.since = t;
    }

    /// Starts the countdown now (from any phase).
    pub fn start(&mut self, t: f64) {
        if self.phase == Phase::Won {
            self.scores.iter_mut().for_each(|s| *s = 0);
        }
        self.enter(Phase::Countdown, t);
        self.events.push(Event::Started);
    }

    /// A touch: starts from Ready, restarts after Won, and cuts a point's pause short. True if it did.
    pub fn touch(&mut self, t: f64) -> bool {
        match self.phase {
            Phase::Ready | Phase::Won | Phase::Point => {
                self.start(t);
                true
            }
            _ => false,
        }
    }

    pub fn update(&mut self, t: f64) {
        match self.phase {
            Phase::Countdown if self.age(t) >= self.rules.countdown => {
                self.enter(Phase::Playing, t);
                self.events.push(Event::Go);
            }
            Phase::Point if self.age(t) >= self.rules.point_pause => self.start(t),
            _ => {}
        }
    }

    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// The round is over: `side` scored, or no one did.
    pub fn point(&mut self, side: Option<usize>, t: f64) {
        if let Some(s) = side.and_then(|s| self.scores.get_mut(s)) {
            *s += 1;
        }
        self.events.push(Event::Point(side));
        let won = side.filter(|&s| self.scores[s] >= self.rules.first_to);
        match won {
            Some(s) => {
                self.events.push(Event::Won(s));
                self.enter(Phase::Won, t);
            }
            None => self.enter(Phase::Point, t),
        }
    }

    pub fn scores(&self) -> &[u32] {
        &self.scores
    }

    /// Sets a side's score (a restore), within the rules.
    pub fn set_score(&mut self, side: usize, v: u32) {
        let top = self.rules.first_to.saturating_sub(1);
        if let Some(s) = self.scores.get_mut(side) {
            *s = v.min(top);
        }
    }

    /// The oldest event not yet taken.
    pub fn next_event(&mut self) -> Option<Event> {
        (!self.events.is_empty()).then(|| self.events.remove(0))
    }

    pub fn take_events(&mut self) -> std::vec::Drain<'_, Event> {
        self.events.drain(..)
    }

    /// The screen reader's account of the score: "3 of 8".
    pub fn say(&self) -> String {
        format!("{} of {}", self.scores[0], self.rules.first_to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            players: 1,
            first_to: 2,
            countdown: 1.0,
            point_pause: 2.0,
        }
    }

    #[test]
    fn a_match_runs_round_to_round_and_is_won() {
        let mut m = Match::new(rules());
        assert!(m.touch(0.0));
        m.update(1.1);
        assert!(m.playing());
        m.point(Some(0), 5.0);
        assert_eq!(m.phase(), Phase::Point);
        m.update(7.1);
        assert_eq!(m.phase(), Phase::Countdown);
        m.update(8.2);
        m.point(Some(0), 9.0);
        assert_eq!(m.phase(), Phase::Won);
        assert!(m.touch(10.0));
        assert_eq!(m.scores()[0], 0);
        let ev: Vec<Event> = m.take_events().collect();
        assert!(ev.contains(&Event::Won(0)));
    }
}
