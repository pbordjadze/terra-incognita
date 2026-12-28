//! Rounds, sides and scores, kept small so the shared party pieces can take them over by a rename: the
//! names follow the duel thread's `toy_kit::seats` and `toy_kit::rounds` (Dec 28 shape). The kecak is
//! cooperative, so a round has no winner side: the whole circle reaches the top of the fire or it doesn't.
//!
//! - `Seats`: the circle's six parts, each an arc of it, and which arc a finger came down in (a finger
//!   belongs to the seat it came down in until it lifts).
//! - `Match`: one passage of the chant, a minute long. Phases: `Playing` (the chant), `Won` (its end: the
//!   whole circle's arms up and the cut-off, `top` when the fire reached the top), then `Ready` (the men lie
//!   back; a touch starts the next at once, or it starts by itself). `touch` starts one from `Ready` and
//!   restarts a passage nobody has joined yet; `scores` is each seat's true calls this passage.

use std::f64::consts::TAU;
use toy_kit::{Phase as Touch, PointerEvent};

/// How many parts the circle is cut into: up to six people round a table, an arc each.
pub const SEATS: usize = 6;
/// The longest a passage runs (s) before the leader stops it.
pub const PASSAGE: f64 = 60.0;
/// The end: the whole circle's arms up, then the cut-off (s).
pub const END: f64 = 3.2;
/// The men lying back after it (s), before the next passage starts by itself.
pub const REST: f64 = 4.0;
/// How long the men lie still before a touch can start the next passage (s).
pub const HOLD: f64 = 1.2;

/// The circle on the screen: its centre and radius (px), and the fingers down in it.
#[derive(Clone, Debug)]
pub struct Seats {
    pub centre: [f64; 2],
    pub radius: f64,
    /// (finger id, the seat it came down in), the fingers now down (at most ten kept)
    fingers: Vec<(u64, usize)>,
}

impl Seats {
    /// Six arcs round the screen's circle (`n` is always the circle's six: who sits where is free).
    pub fn facing(size: [f64; 2]) -> Seats {
        let mut s = Seats {
            centre: [0.0, 0.0],
            radius: 1.0,
            fingers: Vec::with_capacity(16),
        };
        s.resize(size);
        s
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        self.centre = [w * 0.5, h * 0.5];
        // on a tall phone the disc is as wide as the screen with its card margin just off the sides, so
        // the circle itself is as large as it can be
        self.radius = if h > w * 1.6 {
            0.5 * w / 0.935
        } else {
            0.5 * w.min(h) * 0.97
        };
    }

    /// The angle of a seat's middle (radians from the screen's right, clockwise as y runs down): seat 0
    /// faces the bottom edge, and they go round clockwise from there.
    pub fn angle(i: usize) -> f64 {
        TAU * 0.25 + TAU * i as f64 / SEATS as f64
    }

    /// The seat a point is in: the arc whose middle is nearest its angle about the centre.
    pub fn at(&self, p: [f64; 2]) -> usize {
        let a = (p[1] - self.centre[1]).atan2(p[0] - self.centre[0]);
        let k = ((a - TAU * 0.25) / TAU * SEATS as f64).round();
        (k as i64).rem_euclid(SEATS as i64) as usize
    }

    /// A seat's place on the screen at `r` (a fraction of the radius) along its middle (px).
    pub fn spot(&self, i: usize, r: f64) -> [f64; 2] {
        let a = Seats::angle(i);
        [
            self.centre[0] + a.cos() * r * self.radius,
            self.centre[1] + a.sin() * r * self.radius,
        ]
    }

    /// The seat a finger belongs to: where it came down, until it lifts. A down returns its seat.
    pub fn finger(&mut self, e: &PointerEvent, p: [f64; 2]) -> Option<usize> {
        match e.phase {
            Touch::Down => {
                let s = self.at(p);
                self.fingers.retain(|f| f.0 != e.id);
                if self.fingers.len() >= 10 {
                    self.fingers.remove(0);
                }
                self.fingers.push((e.id, s));
                Some(s)
            }
            Touch::Move => self.fingers.iter().find(|f| f.0 == e.id).map(|f| f.1),
            Touch::Up | Touch::Cancel => {
                let s = self.fingers.iter().find(|f| f.0 == e.id).map(|f| f.1);
                self.fingers.retain(|f| f.0 != e.id);
                s
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Lying back after a passage: a touch starts the next.
    Ready,
    Playing,
    /// The end of a passage: `top` when the fire reached the top.
    Won {
        top: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Started,
    Won { top: bool },
}

#[derive(Clone, Debug)]
pub struct Match {
    pub phase: Phase,
    /// when this phase began (s)
    pub since: f64,
    /// when this passage began (s)
    pub began: f64,
    /// whether anyone has joined this passage
    pub joined: bool,
    scores: [u32; SEATS],
    events: Vec<Event>,
}

impl Match {
    /// A passage already going (it opens mid-chant), `into` seconds in.
    pub fn new(t: f64, into: f64) -> Match {
        Match {
            phase: Phase::Playing,
            since: t - into,
            began: t - into,
            joined: false,
            scores: [0; SEATS],
            events: Vec::with_capacity(8),
        }
    }

    fn start(&mut self, t: f64) {
        self.phase = Phase::Playing;
        self.since = t;
        self.began = t;
        self.joined = false;
        self.scores = [0; SEATS];
        self.push(Event::Started);
    }

    fn push(&mut self, e: Event) {
        if self.events.len() < 8 {
            self.events.push(e);
        }
    }

    /// A touch: from `Ready` it starts a passage; in a passage nobody has joined, it starts it over so
    /// the people who just sat down get the whole minute. True if it started one.
    pub fn touch(&mut self, t: f64) -> bool {
        let fresh = match self.phase {
            // (lying back, the circle takes a breath before a touch can start it again)
            Phase::Ready => t - self.since > HOLD,
            Phase::Playing => !self.joined,
            Phase::Won { .. } => false,
        };
        if fresh {
            self.start(t);
        }
        if self.phase == Phase::Playing {
            self.joined = true;
        }
        fresh
    }

    /// Seconds into the passage.
    pub fn elapsed(&self, t: f64) -> f64 {
        (t - self.began).max(0.0)
    }

    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// Ends the passage now (the fire reached the top, or the minute ran out).
    pub fn won(&mut self, t: f64, top: bool) {
        if self.playing() {
            self.phase = Phase::Won { top };
            self.since = t;
            self.push(Event::Won { top });
        }
    }

    pub fn update(&mut self, t: f64) {
        match self.phase {
            Phase::Playing if t - self.began > PASSAGE => self.won(t, false),
            Phase::Won { .. } if t - self.since > END => {
                self.phase = Phase::Ready;
                self.since = t;
            }
            Phase::Ready if t - self.since > REST => self.start(t),
            _ => {}
        }
    }

    pub fn point(&mut self, seat: usize) {
        if let Some(s) = self.scores.get_mut(seat) {
            *s = s.saturating_add(1);
        }
    }

    pub fn scores(&self) -> [u32; SEATS] {
        self.scores
    }

    pub fn take_events(&mut self) -> impl Iterator<Item = Event> + '_ {
        self.events.drain(..)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_go_round_from_the_bottom() {
        let s = Seats::facing([1000.0, 1000.0]);
        assert_eq!(s.at([500.0, 990.0]), 0);
        assert_eq!(s.at([500.0, 10.0]), 3);
        for i in 0..SEATS {
            assert_eq!(s.at(s.spot(i, 0.6)), i);
        }
    }

    #[test]
    fn a_touch_starts_a_fresh_passage_once() {
        let mut m = Match::new(10.0, 20.0);
        assert!(m.touch(10.0));
        assert!(!m.touch(11.0));
        m.update(10.0 + PASSAGE + 0.1);
        assert!(matches!(m.phase, Phase::Won { top: false }));
        m.update(10.0 + PASSAGE + END + 0.2);
        assert_eq!(m.phase, Phase::Ready);
        assert!(!m.touch(10.0 + PASSAGE + END + 0.3));
        assert!(m.touch(10.0 + PASSAGE + END + 0.3 + HOLD));
        assert!(m.playing());
    }
}
