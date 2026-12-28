//! Rounds, sides and scores, kept to one small seam so the toy can move onto the kit's shared pieces
//! (`toy_kit::seats` and `toy_kit::rounds`, being written for the duel toys) by a rename: the same names,
//! the same shapes.
//!
//! - `Seats`: one seat at each edge of the screen (the table's four sides), each with its own frame so a
//!   player's things are drawn the right way up for them; a finger belongs to the seat it came down in
//!   until it lifts.
//! - `Match`: rounds, a point each (the box the swarm chose), first to `first_to`. It is always playing (the
//!   swarm is choosing from the first second); a point pauses it while the swarm flies, then the next swarm
//!   is on the mount at once.

use toy_kit::{Phase as Touch, PointerEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Right,
    Top,
    Left,
}

#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub edge: Edge,
    /// the area of the screen nearest this edge (points: x, y, w, h); the screen is cut by its diagonals
    pub rect: [f64; 4],
    /// how far the seat's frame is turned from the screen's (radians): 0 at the bottom
    pub angle: f64,
}

impl Seat {
    /// The seat's "up" on the screen: from its edge toward the middle.
    pub fn up(&self) -> [f64; 2] {
        [self.angle.sin(), -self.angle.cos()]
    }
    /// The seat's "right" on the screen.
    pub fn right(&self) -> [f64; 2] {
        [self.angle.cos(), self.angle.sin()]
    }
}

pub struct Seats {
    pub seats: Vec<Seat>,
    size: [f64; 2],
    fingers: Vec<(u64, usize)>,
}

impl Seats {
    /// `n` seats round the screen; this toy has one at each edge (n is 4: bottom, right, top, left).
    pub fn facing(n: usize, size: [f64; 2]) -> Seats {
        let mut s = Seats {
            seats: Vec::new(),
            size,
            fingers: Vec::with_capacity(16),
        };
        s.lay(n.clamp(1, 4));
        s
    }

    fn lay(&mut self, n: usize) {
        let [w, h] = self.size;
        let all = [
            (Edge::Bottom, [0.0, h * 0.5, w, h * 0.5], 0.0),
            (
                Edge::Right,
                [w * 0.5, 0.0, w * 0.5, h],
                -std::f64::consts::FRAC_PI_2,
            ),
            (Edge::Top, [0.0, 0.0, w, h * 0.5], std::f64::consts::PI),
            (
                Edge::Left,
                [0.0, 0.0, w * 0.5, h],
                std::f64::consts::FRAC_PI_2,
            ),
        ];
        self.seats = all
            .iter()
            .take(n)
            .map(|&(edge, rect, angle)| Seat { edge, rect, angle })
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

    /// The seat whose side of the screen `p` is on (points): the screen cut along its diagonals.
    pub fn seat_at(&self, p: [f64; 2]) -> usize {
        let [w, h] = self.size;
        let dx = (p[0] - w * 0.5) / (w * 0.5).max(1.0);
        let dy = (p[1] - h * 0.5) / (h * 0.5).max(1.0);
        let i = if dy.abs() >= dx.abs() {
            if dy >= 0.0 {
                0
            } else {
                2
            }
        } else if dx >= 0.0 {
            1
        } else {
            3
        };
        i.min(self.seats.len().saturating_sub(1))
    }

    /// The seat a finger belongs to: where it came down, until it lifts.
    pub fn finger(&mut self, e: &PointerEvent) -> Option<usize> {
        match e.phase {
            Touch::Down => {
                let s = self.seat_at([e.x, e.y]);
                self.fingers.retain(|f| f.0 != e.id);
                if self.fingers.len() >= 32 {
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

    /// A point in seat `i`'s frame (x across from that player's left, y in from their edge, both in points
    /// from the middle of their edge) on the screen.
    pub fn to_screen(&self, i: usize, q: [f64; 2]) -> [f64; 2] {
        let s = &self.seats[i.min(self.seats.len() - 1)];
        let [w, h] = self.size;
        let base = match s.edge {
            Edge::Bottom => [w * 0.5, h],
            Edge::Right => [w, h * 0.5],
            Edge::Top => [w * 0.5, 0.0],
            Edge::Left => [0.0, h * 0.5],
        };
        let (r, u) = (s.right(), s.up());
        [
            base[0] + r[0] * q[0] + u[0] * q[1],
            base[1] + r[1] * q[0] + u[1] * q[1],
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Countdown,
    Playing,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    Go,
    Point(Option<usize>),
    Won(usize),
}

pub struct Match {
    pub rules: Rules,
    phase: Phase,
    since: f64,
    scores: Vec<u32>,
    events: Vec<Event>,
    winner: Option<usize>,
}

impl Match {
    pub fn new(rules: Rules) -> Match {
        Match {
            rules,
            phase: Phase::Ready,
            since: 0.0,
            scores: vec![0; rules.players],
            events: Vec::with_capacity(8),
            winner: None,
        }
    }

    /// A match already under way at `t` (the swarm is choosing from the first second).
    pub fn playing(rules: Rules, t: f64) -> Match {
        let mut m = Match::new(rules);
        m.phase = Phase::Playing;
        m.since = t;
        m
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn playing_now(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// One touch starts from Ready and restarts after a win.
    pub fn touch(&mut self, t: f64) -> bool {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Countdown;
                self.since = t;
                self.events.push(Event::Started);
                true
            }
            Phase::Won if t - self.since > 2.0 => {
                self.restart(t);
                true
            }
            _ => false,
        }
    }

    fn restart(&mut self, t: f64) {
        self.scores.iter_mut().for_each(|s| *s = 0);
        self.winner = None;
        self.phase = Phase::Playing;
        self.since = t;
        self.events.push(Event::Started);
        self.events.push(Event::Go);
    }

    pub fn update(&mut self, t: f64) {
        let age = t - self.since;
        match self.phase {
            Phase::Countdown if age > self.rules.countdown => {
                self.phase = Phase::Playing;
                self.since = t;
                self.events.push(Event::Go);
            }
            Phase::Point if age > self.rules.point_pause => {
                self.phase = Phase::Playing;
                self.since = t;
                self.events.push(Event::Go);
            }
            Phase::Won if age > self.rules.point_pause * 1.6 => self.restart(t),
            _ => {}
        }
    }

    /// A round's end: a point for `seat` (None: nobody's).
    pub fn point(&mut self, seat: Option<usize>, t: f64) {
        if self.phase != Phase::Playing {
            return;
        }
        self.since = t;
        self.events.push(Event::Point(seat));
        if let Some(s) = seat.filter(|&s| s < self.scores.len()) {
            self.scores[s] += 1;
            if self.scores[s] >= self.rules.first_to {
                self.phase = Phase::Won;
                self.winner = Some(s);
                self.events.push(Event::Won(s));
                return;
            }
        }
        self.phase = Phase::Point;
    }

    pub fn scores(&self) -> &[u32] {
        &self.scores
    }

    pub fn winner(&self) -> Option<usize> {
        self.winner
    }

    /// Seconds since the phase began.
    pub fn age(&self, t: f64) -> f64 {
        t - self.since
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Scores from a save (anything odd is ignored).
    pub fn set_scores(&mut self, s: &[u32]) {
        for (a, &b) in self.scores.iter_mut().zip(s) {
            *a = b.min(self.rules.first_to.saturating_sub(1));
        }
    }

    /// For the screen reader: "2 to 1 to 0 to 0".
    pub fn say(&self) -> String {
        self.scores
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(" to ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_keeps_its_seat() {
        let mut s = Seats::facing(4, [400.0, 800.0]);
        let down = PointerEvent {
            id: 1,
            phase: Touch::Down,
            x: 200.0,
            y: 790.0,
            t: 0.0,
        };
        assert_eq!(s.finger(&down), Some(0));
        let mv = PointerEvent {
            phase: Touch::Move,
            y: 10.0,
            ..down
        };
        assert_eq!(s.finger(&mv), Some(0));
        assert_eq!(s.seat_at([10.0, 400.0]), 3);
        assert_eq!(s.seat_at([390.0, 400.0]), 1);
        assert_eq!(s.seat_at([200.0, 5.0]), 2);
    }

    #[test]
    fn first_to_three() {
        let r = Rules {
            players: 4,
            first_to: 3,
            countdown: 0.0,
            point_pause: 5.0,
        };
        let mut m = Match::playing(r, 0.0);
        for k in 0..3 {
            m.point(Some(2), k as f64 * 10.0);
            m.update(k as f64 * 10.0 + 6.0);
        }
        assert_eq!(m.winner(), Some(2));
    }
}
