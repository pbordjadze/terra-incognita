//! Rounds, seats and scores: the party game's one narrow seam. Named as the shared pieces the duel toys are
//! adding to the kit (`toy_kit::seats`, `toy_kit::rounds`), so the move onto them is a rename: `Seats::facing`,
//! `Seat { edge, rect, angle }`, `to_local` / `to_screen`, `finger`; `Match`, `Rules`, the phases, `touch`,
//! `update`, `playing`, `point`, `scores`, `take_events`, `say`, `tally`.
//!
//! What this toy adds: a round runs for a time (the low tide), not to a score, and every seat plays whether
//! anyone sits there or not (the beach's own crabs fill an empty seat), so `human` says which seats a finger
//! has claimed this round.

use serde::{Deserialize, Serialize};
use toy_kit::{Phase as Touch, PointerEvent};

/// Which edge of the screen a seat is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edge {
    Bottom,
    Right,
    Top,
    Left,
}

/// One player's place: the edge they sit at, the band of the screen nearest them (left, top, width, height,
/// points), the turn of their frame (radians: 0 for the bottom edge, the player looking up the screen) and
/// the point on their edge in front of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub edge: Edge,
    pub rect: [f32; 4],
    pub angle: f32,
    pub home: [f32; 2],
}

/// The seats round the screen, and which seat each finger came down in.
pub struct Seats {
    pub seats: Vec<Seat>,
    n: usize,
    size: [f32; 2],
    fingers: Vec<(u64, usize)>,
}

/// Where n seats sit (1 to 6) on a screen taller than wide: each an edge and how far along it from the
/// player's own left. The long sides take two once there are six.
fn places(n: usize, tall: bool) -> &'static [(Edge, f32)] {
    use Edge::*;
    match (n.clamp(1, 6), tall) {
        (1, _) => &[(Bottom, 0.5)],
        (2, _) => &[(Bottom, 0.5), (Top, 0.5)],
        (3, true) => &[(Bottom, 0.5), (Right, 0.55), (Left, 0.55)],
        (3, false) => &[(Bottom, 0.5), (Top, 0.3), (Top, 0.7)],
        (4, _) => &[(Bottom, 0.5), (Right, 0.5), (Top, 0.5), (Left, 0.5)],
        (5, true) => &[
            (Bottom, 0.5),
            (Right, 0.3),
            (Right, 0.72),
            (Top, 0.5),
            (Left, 0.5),
        ],
        (5, false) => &[
            (Bottom, 0.3),
            (Bottom, 0.7),
            (Right, 0.5),
            (Top, 0.5),
            (Left, 0.5),
        ],
        (_, true) => &[
            (Bottom, 0.5),
            (Right, 0.28),
            (Right, 0.72),
            (Top, 0.5),
            (Left, 0.28),
            (Left, 0.72),
        ],
        (_, false) => &[
            (Bottom, 0.28),
            (Bottom, 0.72),
            (Right, 0.5),
            (Top, 0.28),
            (Top, 0.72),
            (Left, 0.5),
        ],
    }
}

impl Seats {
    /// n seats (1 to 6) round a screen of `size` points.
    pub fn facing(n: usize, size: [f32; 2]) -> Seats {
        let mut s = Seats {
            seats: Vec::new(),
            n: n.clamp(1, 6),
            size,
            fingers: Vec::new(),
        };
        s.resize(size);
        s
    }

    pub fn resize(&mut self, size: [f32; 2]) {
        let [w, h] = [size[0].max(1.0), size[1].max(1.0)];
        self.size = [w, h];
        let band = 0.34 * w.min(h);
        self.seats = places(self.n, h >= w)
            .iter()
            .map(|&(edge, f)| {
                let (home, angle, rect) = match edge {
                    Edge::Bottom => ([f * w, h], 0.0, [0.0, h - band, w, band]),
                    Edge::Top => ([w - f * w, 0.0], std::f32::consts::PI, [0.0, 0.0, w, band]),
                    Edge::Right => (
                        [w, h - f * h],
                        -std::f32::consts::FRAC_PI_2,
                        [w - band, 0.0, band, h],
                    ),
                    Edge::Left => (
                        [0.0, f * h],
                        std::f32::consts::FRAC_PI_2,
                        [0.0, 0.0, band, h],
                    ),
                };
                Seat {
                    edge,
                    rect,
                    angle,
                    home,
                }
            })
            .collect();
        self.fingers.clear();
    }

    pub fn len(&self) -> usize {
        self.seats.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }

    /// The seat's player's "up" on the screen: from their edge toward the middle.
    pub fn inward(&self, i: usize) -> [f32; 2] {
        let a = self.seats[i].angle;
        [a.sin(), -a.cos()]
    }

    /// The player's "right" on the screen.
    pub fn across(&self, i: usize) -> [f32; 2] {
        let a = self.seats[i].angle;
        [a.cos(), a.sin()]
    }

    /// A point on the screen in seat i's frame: x across from the player's left, y outward from their edge
    /// (points).
    pub fn to_local(&self, i: usize, p: [f32; 2]) -> [f32; 2] {
        let s = &self.seats[i];
        let (r, u) = (self.across(i), self.inward(i));
        let d = [p[0] - s.home[0], p[1] - s.home[1]];
        [d[0] * r[0] + d[1] * r[1], d[0] * u[0] + d[1] * u[1]]
    }

    /// A point in seat i's frame (as `to_local` gives) on the screen.
    pub fn to_screen(&self, i: usize, q: [f32; 2]) -> [f32; 2] {
        let s = &self.seats[i];
        let (r, u) = (self.across(i), self.inward(i));
        [
            s.home[0] + r[0] * q[0] + u[0] * q[1],
            s.home[1] + r[1] * q[0] + u[1] * q[1],
        ]
    }

    /// The seat a finger belongs to: the one it came down nearest (`near`, a point a seat owns, its crab),
    /// kept until it lifts.
    pub fn finger(&mut self, e: &PointerEvent, near: &dyn Fn(usize) -> [f32; 2]) -> Option<usize> {
        match e.phase {
            Touch::Down => {
                let p = [e.x as f32, e.y as f32];
                let d = |i: usize| {
                    let q = near(i);
                    (q[0] - p[0]).hypot(q[1] - p[1])
                };
                let i = (0..self.len()).min_by(|&a, &b| d(a).total_cmp(&d(b)))?;
                self.fingers.retain(|f| f.0 != e.id);
                if self.fingers.len() < 20 {
                    self.fingers.push((e.id, i));
                }
                Some(i)
            }
            Touch::Move => self.fingers.iter().find(|f| f.0 == e.id).map(|f| f.1),
            Touch::Up | Touch::Cancel => {
                let i = self.fingers.iter().position(|f| f.0 == e.id)?;
                Some(self.fingers.swap_remove(i).1)
            }
        }
    }

    /// Forgets every finger (the app went away with fingers down).
    pub fn lift_all(&mut self) {
        self.fingers.clear();
    }
}

/// Where a seat's score is kept: `score` marks along its edge, spaced for at most `most` (points, in the
/// seat's frame as `to_local` gives: across, outward).
pub fn tally(score: u32, most: u32, width: f32, inset: f32) -> impl Iterator<Item = [f32; 2]> {
    let most = most.max(1) as f32;
    let gap = (width / most).min(inset * 0.9);
    (0..score.min(most as u32)).map(move |k| {
        let k = k as f32;
        // from the middle outward, one each side in turn
        let side = if (k as u32).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let step = ((k + 1.0) / 2.0).floor();
        [side * step * gap, inset]
    })
}

/// After a round is won, touches start the next only after this long (seconds).
pub const WATCH_S: f64 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// The beach plays itself until a touch starts a round.
    Ready,
    Countdown,
    Playing,
    /// The round is over (the tide is in) until a touch starts the next.
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    pub players: usize,
    /// How long a round plays (seconds).
    pub seconds: f64,
    pub countdown: f64,
    /// After a round, how long until the beach goes back to playing itself (seconds).
    pub point_pause: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Started,
    Go,
    Point(usize),
    Won(Option<usize>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Match {
    pub rules: Rules,
    pub phase: Phase,
    /// When the phase began (the toy's clock).
    pub since: f64,
    scores: Vec<u32>,
    /// When each seat last scored (the earlier to a tied score wins).
    last: Vec<f64>,
    /// Which seats a finger has claimed this round.
    pub human: Vec<bool>,
    pub winner: Option<usize>,
    #[serde(skip)]
    events: Vec<Event>,
}

impl Match {
    pub fn new(rules: Rules) -> Match {
        let n = rules.players.clamp(1, 6);
        Match {
            rules: Rules {
                players: n,
                ..rules
            },
            phase: Phase::Ready,
            since: 0.0,
            scores: vec![0; n],
            last: vec![0.0; n],
            human: vec![false; n],
            winner: None,
            events: Vec::with_capacity(16),
        }
    }

    /// A touch in `seat` at `t`: starts a round from Ready, or the next after one is won (true then: the touch
    /// did that and nothing else). In a round it claims the seat for a finger.
    pub fn touch(&mut self, seat: usize, t: f64) -> bool {
        // the end of a round is a moment to watch: fingers still tapping as it ends don't cut it short
        if self.phase == Phase::Won && t - self.since < WATCH_S {
            return false;
        }
        let started = matches!(self.phase, Phase::Ready | Phase::Won);
        if started {
            self.phase = if self.rules.countdown > 0.0 {
                Phase::Countdown
            } else {
                Phase::Playing
            };
            self.since = t;
            self.scores.iter_mut().for_each(|s| *s = 0);
            self.last.iter_mut().for_each(|s| *s = t);
            self.human.iter_mut().for_each(|h| *h = false);
            self.winner = None;
            self.push(Event::Started);
        }
        if let Some(h) = self.human.get_mut(seat) {
            *h = true;
        }
        started && self.phase != Phase::Ready
    }

    pub fn update(&mut self, t: f64) {
        let e = t - self.since;
        match self.phase {
            Phase::Countdown if e >= self.rules.countdown => {
                self.phase = Phase::Playing;
                self.since = t;
                self.push(Event::Go);
            }
            Phase::Playing if e >= self.rules.seconds => {
                self.winner = self.leader();
                self.phase = Phase::Won;
                self.since = t;
                self.push(Event::Won(self.winner));
            }
            Phase::Won if e >= self.rules.point_pause => {
                self.phase = Phase::Ready;
                self.since = t;
                self.human.iter_mut().for_each(|h| *h = false);
            }
            _ => {}
        }
        // a clock stepped back
        if t < self.since {
            self.since = t;
        }
    }

    /// The seat ahead: the most, and of those the first to get there; none while nobody has scored.
    pub fn leader(&self) -> Option<usize> {
        let best = *self.scores.iter().max()?;
        if best == 0 {
            return None;
        }
        (0..self.scores.len())
            .filter(|&i| self.scores[i] == best)
            .min_by(|&a, &b| self.last[a].total_cmp(&self.last[b]))
    }

    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// Seconds into the phase.
    pub fn elapsed(&self, t: f64) -> f64 {
        (t - self.since).max(0.0)
    }

    pub fn point(&mut self, seat: Option<usize>, t: f64) {
        if !self.playing() {
            return;
        }
        if let Some(s) = seat.filter(|&s| s < self.scores.len()) {
            self.scores[s] = self.scores[s].saturating_add(1).min(99);
            self.last[s] = t;
            self.push(Event::Point(s));
        }
    }

    pub fn scores(&self) -> &[u32] {
        &self.scores
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn push(&mut self, e: Event) {
        if self.events.len() < 64 {
            self.events.push(e);
        }
    }

    /// The score for the screen reader: "2, 0, 1".
    pub fn say(&self) -> String {
        let s: Vec<String> = self.scores.iter().map(|s| s.to_string()).collect();
        s.join(", ")
    }

    /// A saved match made sound: its lists the seats' length, its times finite.
    pub fn mend(&mut self, players: usize, t: f64) {
        let n = players.clamp(1, 6);
        self.rules.players = n;
        self.scores.resize(n, 0);
        self.last.resize(n, t);
        self.human.resize(n, false);
        self.winner = self.winner.filter(|&w| w < n);
        if !self.since.is_finite() || self.since > t {
            self.since = t;
        }
        for l in &mut self.last {
            if !l.is_finite() {
                *l = t;
            }
        }
        if !(self.rules.seconds.is_finite() && self.rules.seconds > 1.0) {
            self.rules.seconds = 60.0;
        }
        if !(self.rules.point_pause.is_finite() && self.rules.point_pause > 1.0) {
            self.rules.point_pause = 14.0;
        }
        if !self.rules.countdown.is_finite() {
            self.rules.countdown = 0.0;
        }
        self.rules.countdown = self.rules.countdown.clamp(0.0, 5.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_starts_plays_and_ends() {
        let mut m = Match::new(Rules {
            players: 3,
            seconds: 60.0,
            countdown: 0.0,
            point_pause: 10.0,
        });
        assert!(m.touch(1, 2.0));
        assert!(m.playing());
        m.point(Some(2), 10.0);
        m.point(Some(0), 11.0);
        m.point(Some(0), 12.0);
        m.update(63.0);
        assert_eq!(m.phase, Phase::Won);
        assert_eq!(m.winner, Some(0));
        assert!(
            !m.touch(2, 64.0),
            "a touch as the round ends is not the next round"
        );
        assert!(m.touch(2, 71.0), "a touch after the round starts the next");
        assert_eq!(m.scores(), &[0, 0, 0]);
    }

    #[test]
    fn seats_round_trip() {
        for n in 1..=6 {
            for size in [[390.0, 844.0], [1376.0, 1032.0]] {
                let s = Seats::facing(n, size);
                assert_eq!(s.len(), n);
                for i in 0..n {
                    let p = [123.0, 456.0];
                    let q = s.to_screen(i, s.to_local(i, p));
                    assert!((q[0] - p[0]).abs() < 1e-3 && (q[1] - p[1]).abs() < 1e-3);
                    let mid = s.to_screen(i, [0.0, 100.0]);
                    assert!(mid[0] > 0.0 && mid[0] < size[0] && mid[1] > 0.0 && mid[1] < size[1]);
                }
            }
        }
    }
}
