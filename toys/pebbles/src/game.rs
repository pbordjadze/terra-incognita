//! Seats, rounds and scores: the one small seam a party toy keeps (the names mirror the duel thread's
//! `toy_kit::seats` and `toy_kit::rounds`, so moving onto them is a rename).
//!
//! `Seats::facing(n, size)` lays n seats round the screen's edges, one an edge from the bottom going
//! round (bottom, right, top, left; a fifth and sixth share the long edges). A finger belongs to the seat
//! it came down in until it lifts. `Match` is the rounds: Ready (the colony plays itself), Countdown (the
//! stones go back to the beach), Playing, Point (the melt has come; who stayed dry), Won.

use serde::{Deserialize, Serialize};
use toy_kit::{Phase, PointerEvent};

/// The screen's edge a seat sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edge {
    Bottom,
    Right,
    Top,
    Left,
}

/// One player's place: the edge, the middle of their stretch of it (pt), and the turn (radians) that
/// puts their "up" (away from them, into the table) on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub edge: Edge,
    /// where along the edge (pt, on the screen)
    pub at: [f64; 2],
    pub angle: f64,
}

impl Seat {
    /// The way into the table from this seat, on the screen (unit).
    pub fn inward(&self) -> [f64; 2] {
        [self.angle.sin(), -self.angle.cos()]
    }
    /// The player's right, on the screen (unit).
    pub fn across(&self) -> [f64; 2] {
        [self.angle.cos(), self.angle.sin()]
    }
    /// A point on the screen in this seat's frame: x to the player's right, y away from them (pt).
    pub fn to_local(&self, p: [f64; 2]) -> [f64; 2] {
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let (a, i) = (self.across(), self.inward());
        [d[0] * a[0] + d[1] * a[1], d[0] * i[0] + d[1] * i[1]]
    }
    pub fn to_screen(&self, q: [f64; 2]) -> [f64; 2] {
        let (a, i) = (self.across(), self.inward());
        [
            self.at[0] + q[0] * a[0] + q[1] * i[0],
            self.at[1] + q[0] * a[1] + q[1] * i[1],
        ]
    }
}

/// The most fingers followed at once (a storm of them can't grow the list).
const MAX_FINGERS: usize = 20;

pub struct Seats {
    pub seats: Vec<Seat>,
    size: [f64; 2],
    /// each finger down: its id and its seat
    fingers: Vec<(u64, usize)>,
}

impl Seats {
    pub fn facing(n: usize, size: [f64; 2]) -> Seats {
        let mut s = Seats {
            seats: Vec::new(),
            size,
            fingers: Vec::new(),
        };
        s.lay(n.clamp(1, 6));
        s
    }

    fn lay(&mut self, n: usize) {
        let [w, h] = self.size;
        let edges = [Edge::Bottom, Edge::Right, Edge::Top, Edge::Left];
        self.seats = (0..n)
            .map(|i| {
                let edge = edges[i % 4];
                let (at, angle) = match edge {
                    Edge::Bottom => ([w * 0.5, h], 0.0),
                    Edge::Right => ([w, h * 0.5], -std::f64::consts::FRAC_PI_2),
                    Edge::Top => ([w * 0.5, 0.0], std::f64::consts::PI),
                    Edge::Left => ([0.0, h * 0.5], std::f64::consts::FRAC_PI_2),
                };
                Seat { edge, at, angle }
            })
            .collect();
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        self.size = size;
        let n = self.seats.len();
        self.lay(n);
    }

    pub fn len(&self) -> usize {
        self.seats.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }

    /// The seat whose stretch of the screen holds `p`: the nearest edge, measured as a share of the
    /// screen's half across that edge, so a tall phone's long sides are not all left and right.
    pub fn at(&self, p: [f64; 2]) -> usize {
        let [w, h] = self.size;
        let mut best = (0, f64::INFINITY);
        for (i, s) in self.seats.iter().enumerate() {
            let d = match s.edge {
                Edge::Bottom => (h - p[1]) / h,
                Edge::Top => p[1] / h,
                Edge::Left => p[0] / w,
                Edge::Right => (w - p[0]) / w,
            };
            if d < best.1 {
                best = (i, d);
            }
        }
        best.0
    }

    /// The seat a finger belongs to: the one it came down in, until it lifts.
    pub fn finger(&mut self, e: &PointerEvent) -> Option<usize> {
        let held = self.fingers.iter().position(|f| f.0 == e.id);
        match e.phase {
            Phase::Down => {
                let seat = self.at([e.x, e.y]);
                match held {
                    Some(k) => self.fingers[k].1 = seat,
                    None if self.fingers.len() < MAX_FINGERS => self.fingers.push((e.id, seat)),
                    None => return None,
                }
                Some(seat)
            }
            Phase::Move => held.map(|k| self.fingers[k].1),
            Phase::Up | Phase::Cancel => held.map(|k| self.fingers.swap_remove(k).1),
        }
    }

    /// Every finger forgotten (the app went to the background).
    pub fn clear(&mut self) {
        self.fingers.clear();
    }
}

/// The match's phase.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MatchPhase {
    /// nobody playing: the colony plays its own rounds
    Ready,
    Countdown,
    Playing,
    /// a round is over (the melt), the result on show
    Point,
    Won,
}

#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub players: usize,
    pub first_to: u32,
    pub countdown: f64,
    pub point_pause: f64,
}

/// What happened, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MatchEvent {
    Started,
    Go,
    Point(Option<usize>),
    Won(usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Match {
    pub phase: MatchPhase,
    /// when the phase began (s, the toy's clock)
    pub since: f64,
    scores: Vec<u32>,
    players: usize,
    first_to: u32,
    countdown: f64,
    point_pause: f64,
    #[serde(skip)]
    events: Vec<MatchEvent>,
}

impl Match {
    pub fn new(r: Rules) -> Match {
        Match {
            phase: MatchPhase::Ready,
            since: 0.0,
            scores: vec![0; r.players],
            players: r.players,
            first_to: r.first_to.max(1),
            countdown: r.countdown,
            point_pause: r.point_pause,
            events: Vec::new(),
        }
    }

    fn enter(&mut self, phase: MatchPhase, t: f64) {
        self.phase = phase;
        self.since = t;
    }

    /// One touch starts a match from Ready and restarts one that is won. True when it did.
    pub fn touch(&mut self, t: f64) -> bool {
        match self.phase {
            MatchPhase::Ready | MatchPhase::Won => {
                self.scores = vec![0; self.players];
                self.enter(MatchPhase::Countdown, t);
                self.events.push(MatchEvent::Started);
                true
            }
            _ => false,
        }
    }

    pub fn update(&mut self, t: f64) {
        let age = t - self.since;
        match self.phase {
            MatchPhase::Countdown if age >= self.countdown => {
                self.enter(MatchPhase::Playing, t);
                self.events.push(MatchEvent::Go);
            }
            MatchPhase::Point if age >= self.point_pause => {
                self.enter(MatchPhase::Countdown, t);
                self.events.push(MatchEvent::Started);
            }
            _ => {}
        }
    }

    pub fn playing(&self) -> bool {
        self.phase == MatchPhase::Playing
    }

    /// A round is over: a point to `seat` (None: nobody, or a tie).
    pub fn point(&mut self, seat: Option<usize>, t: f64) {
        if !self.playing() {
            return;
        }
        if let Some(s) = seat.filter(|&s| s < self.scores.len()) {
            self.scores[s] += 1;
            if self.scores[s] >= self.first_to {
                self.enter(MatchPhase::Won, t);
                self.events.push(MatchEvent::Point(seat));
                self.events.push(MatchEvent::Won(s));
                return;
            }
        }
        self.enter(MatchPhase::Point, t);
        self.events.push(MatchEvent::Point(seat));
    }

    /// Back to the colony playing alone (nobody has touched for a while).
    pub fn idle(&mut self, t: f64) {
        self.scores = vec![0; self.players];
        self.enter(MatchPhase::Ready, t);
    }

    pub fn scores(&self) -> &[u32] {
        &self.scores
    }

    pub fn first_to(&self) -> u32 {
        self.first_to
    }

    pub fn take_events(&mut self) -> Vec<MatchEvent> {
        std::mem::take(&mut self.events)
    }

    /// Scores kept from before, held to the match's shape.
    pub fn restore_scores(&mut self, v: &[u32]) {
        for (s, k) in self.scores.iter_mut().zip(v) {
            *s = (*k).min(self.first_to.saturating_sub(1));
        }
    }

    /// A restored match, held to its shape.
    pub fn mend(&mut self, r: Rules) {
        self.players = r.players;
        self.first_to = r.first_to.max(1);
        self.countdown = r.countdown;
        self.point_pause = r.point_pause;
        self.scores.resize(r.players, 0);
        for s in &mut self.scores {
            *s = (*s).min(self.first_to);
        }
        if !self.since.is_finite() {
            self.since = 0.0;
        }
    }

    /// For the screen reader: the scores as "2, 1, 0 and 0".
    pub fn say(&self) -> String {
        let s: Vec<String> = self.scores.iter().map(|s| s.to_string()).collect();
        match s.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {}", rest.join(", "), last),
            Some((last, _)) => last.clone(),
            None => String::new(),
        }
    }
}

/// Where a seat's tally of rounds won lies, in the seat's frame (x across, y in from the edge, pt for a
/// stone of radius `u`): a short row beside the nest, one place a round up to `first_to`.
pub fn tally(score: u32, first_to: u32, u: f64, nest_y: f64) -> Vec<[f64; 2]> {
    (0..score.min(first_to))
        .map(|k| [5.6 * u + k as f64 * 1.9 * u, nest_y - 1.6 * u])
        .collect()
}
