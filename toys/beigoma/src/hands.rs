//! A player's hand at their edge of the table: the top in it, the cord wound round it by a finger circling,
//! and the flick that throws it. The toy's own hands do the same with a planner (`ai`) instead of a finger.
//!
//! Every place here is in points on the screen; a seat's frame is the kit's (`toy_kit::seats`).

use crate::ai::{Planner, LEVELS};
use crate::game::{Throw, MOST_WIND};
use crate::physics::Kind;
use toy_kit::seats::Seat;

/// A flick faster than this (points a second) throws.
const FLICK: f64 = 380.0;
/// A finger's last positions kept, to read its speed at the lift.
const SAMPLES: usize = 8;

/// The geometry of one seat round the bucket: its edge, the way in, the player's right, where the hand
/// holds the top.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub up: [f64; 2],
    pub right: [f64; 2],
    /// The hand's top, between the player's edge and the canvas's rim.
    pub hand: [f64; 2],
    /// Where the arm comes in from: the middle of the player's edge.
    pub shoulder: [f64; 2],
    /// The angle that turns a thing upright for this player.
    pub angle: f64,
    /// The straw mat the player kneels on at their edge, its four corners (lit while they are to throw).
    pub mat: [[f64; 2]; 4],
}

impl Place {
    /// The place of `seat`, the canvas's middle at `c` and its rim `rim` points out.
    pub fn of(seat: &Seat, c: [f64; 2], rim: f64) -> Place {
        let up = seat.edge.up();
        let right = [-up[1], up[0]];
        let across = seat.size()[0];
        let e = seat.to_screen([across * 0.5, 0.0]);
        let reach = (c[0] - e[0]) * up[0] + (c[1] - e[1]) * up[1];
        let gap = (reach - rim).max(30.0);
        let side = (across * 0.2).min(80.0);
        let hand = [
            e[0] + up[0] * gap * 0.45 + right[0] * side,
            e[1] + up[1] * gap * 0.45 + right[1] * side,
        ];
        // from just past the edge to most of the way to the tub, across most of the seat
        let half = (across * 0.3).min(120.0);
        let mid = [e[0] + right[0] * side * 0.5, e[1] + right[1] * side * 0.5];
        let corner = |x: f64, y: f64| {
            [
                mid[0] + right[0] * x + up[0] * y,
                mid[1] + right[1] * x + up[1] * y,
            ]
        };
        let deep = gap * 0.72;
        Place {
            up,
            right,
            hand,
            shoulder: [e[0] + right[0] * side * 1.4, e[1] + right[1] * side * 1.4],
            angle: seat.angle(),
            mat: [
                corner(-half, -12.0),
                corner(half, -12.0),
                corner(half * 0.97, deep),
                corner(-half * 0.98, deep),
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finger {
    pub id: u64,
    samples: [(f64, [f64; 2]); SAMPLES],
    n: usize,
    last: [f64; 2],
    dir: Option<[f64; 2]>,
    /// How far round the finger has turned (rad, signed: clockwise on the screen is +).
    pub turning: f64,
    pub at: [f64; 2],
}

impl Finger {
    pub fn new(id: u64, t: f64, p: [f64; 2]) -> Finger {
        Finger {
            id,
            samples: [(t, p); SAMPLES],
            n: 1,
            last: p,
            dir: None,
            turning: 0.0,
            at: p,
        }
    }

    /// When the finger last moved (or came down).
    pub fn last_t(&self) -> f64 {
        self.samples[(self.n + SAMPLES - 1) % SAMPLES].0
    }

    pub fn moved(&mut self, t: f64, p: [f64; 2]) {
        self.samples[self.n % SAMPLES] = (t, p);
        self.n += 1;
        self.at = p;
        let d = [p[0] - self.last[0], p[1] - self.last[1]];
        let l = d[0].hypot(d[1]);
        if l < 3.0 {
            return;
        }
        let d = [d[0] / l, d[1] / l];
        if let Some(o) = self.dir {
            let cross = o[0] * d[1] - o[1] * d[0];
            let dot = o[0] * d[0] + o[1] * d[1];
            self.turning += cross.atan2(dot);
        }
        self.dir = Some(d);
        self.last = p;
    }

    /// The finger's velocity over its last tenth of a second (points a second).
    pub fn velocity(&self, now: f64) -> [f64; 2] {
        let k = self.n.min(SAMPLES);
        let newest = self.samples[(self.n + SAMPLES - 1) % SAMPLES];
        let mut oldest = newest;
        for j in 1..k {
            let s = self.samples[(self.n + SAMPLES - 1 - j) % SAMPLES];
            if now - s.0 > 0.1 {
                break;
            }
            oldest = s;
        }
        let dt = (newest.0 - oldest.0).max(1.0 / 120.0);
        [
            (newest.1[0] - oldest.1[0]) / dt,
            (newest.1[1] - oldest.1[1]) / dt,
        ]
    }
}

/// One seat's hand.
#[derive(Clone, Debug)]
pub struct Hand {
    /// A person plays this seat (else the toy does).
    pub human: bool,
    /// The toy's strength here (`ai::LEVELS`).
    pub level: usize,
    /// Wraps of cord on the top (signed: the way it was wound).
    pub wraps: f64,
    pub finger: Option<Finger>,
    /// Thrown before the call: let go on it.
    pub queued: Option<Throw>,
    /// When it let go (the toy's clock), for the arm's swing and the cord's whip.
    pub thrown: Option<f64>,
    pub planner: Option<Planner>,
    /// Seconds a person's seat has waited without a throw.
    pub idle: f64,
    /// Where the cord's loose end is (screen points; None hangs from the hand).
    pub cord: Option<[f64; 2]>,
    /// The toy's own winding: its phase round the circle (turns).
    pub circling: f64,
}

impl Hand {
    pub fn new(level: usize) -> Hand {
        Hand {
            human: false,
            level: level.min(LEVELS.len() - 1),
            wraps: 0.0,
            finger: None,
            queued: None,
            thrown: None,
            planner: None,
            idle: 0.0,
            cord: None,
            circling: 0.0,
        }
    }

    /// The top this hand throws: a person's the middling chudaka, the toy's the one its strength takes.
    pub fn kind(&self) -> Kind {
        if self.human {
            Kind::Chudaka
        } else {
            LEVELS[self.level].kind
        }
    }

    /// A fresh top in the hand for the next round.
    pub fn reset(&mut self) {
        self.wraps = 0.0;
        self.queued = None;
        self.thrown = None;
        self.planner = None;
        self.idle = 0.0;
        self.cord = None;
        self.circling = 0.0;
        if let Some(f) = &mut self.finger {
            f.turning = 0.0;
        }
    }

    /// Whether the top is still in the hand.
    pub fn holding(&self) -> bool {
        self.thrown.is_none() && self.queued.is_none()
    }

    /// A finger came down in this seat at `p`.
    /// A finger down in the seat: it holds the cord, unless one already does (a second finger resting
    /// on the phone leaves the winding one alone; one still for two seconds is let go of).
    pub fn down(&mut self, id: u64, t: f64, p: [f64; 2]) {
        if self
            .finger
            .as_ref()
            .is_some_and(|f| f.id != id && t - f.last_t() < 2.0)
        {
            return;
        }
        self.finger = Some(Finger::new(id, t, p));
        self.cord = Some(p);
        self.idle = 0.0;
    }

    /// The finger moved: circling it winds the cord. The wraps wound by it (signed), if it crossed a whole
    /// wrap.
    pub fn moved(&mut self, id: u64, t: f64, p: [f64; 2]) -> Option<f64> {
        let holding = self.holding();
        let f = self.finger.as_mut().filter(|f| f.id == id)?;
        let before = f.turning;
        f.moved(t, p);
        let gained = (f.turning - before) / std::f64::consts::TAU;
        self.cord = Some(p);
        self.idle = 0.0;
        if !holding {
            return None;
        }
        let before_w = self.wraps;
        self.wraps = (self.wraps + gained).clamp(-MOST_WIND, MOST_WIND);
        (self.wraps.trunc() != before_w.trunc()).then_some(self.wraps)
    }

    /// The finger lifted: a flick inward throws (the throw, for `seat`, at the round's time `at`).
    pub fn up(&mut self, id: u64, t: f64, place: &Place, seat: usize, at: f64) -> Option<Throw> {
        if self.finger.as_ref().is_none_or(|f| f.id != id) {
            return None;
        }
        let f = self.finger.take()?;
        self.cord = None;
        if !self.holding() {
            return None;
        }
        let v = f.velocity(t);
        throw_of(v, place, seat, self.wraps, self.kind(), at)
    }
}

/// The throw a finger's velocity `v` (points a second) makes from `place`, or None for no flick.
pub fn throw_of(
    v: [f64; 2],
    place: &Place,
    seat: usize,
    wraps: f64,
    kind: Kind,
    at: f64,
) -> Option<Throw> {
    let inward = v[0] * place.up[0] + v[1] * place.up[1];
    let side = v[0] * place.right[0] + v[1] * place.right[1];
    let speed = v[0].hypot(v[1]);
    if speed < FLICK || inward < 0.5 * speed {
        return None;
    }
    let wind = if wraps.abs() < 1.0 {
        if wraps < 0.0 {
            -1.0
        } else {
            1.0
        }
    } else {
        wraps
    };
    Some(Throw {
        seat,
        kind,
        wind,
        aim: (side / inward / 0.8).clamp(-1.0, 1.0),
        strength: ((speed - 300.0) / 2400.0).clamp(0.0, 1.0),
        at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use toy_kit::seats::Seats;

    #[test]
    fn circling_winds_and_the_way_round_is_the_spin() {
        let mut h = Hand::new(1);
        h.down(1, 0.0, [240.0, 700.0]);
        for k in 1..=72 * 3 {
            let a = k as f64 / 72.0 * std::f64::consts::TAU;
            h.moved(
                1,
                k as f64 * 0.01,
                [200.0 + 40.0 * a.cos(), 700.0 + 40.0 * a.sin()],
            );
        }
        assert!((h.wraps - 3.0).abs() < 0.2, "{}", h.wraps);
        let mut back = Hand::new(1);
        back.down(1, 0.0, [240.0, 700.0]);
        for k in 1..=72 * 2 {
            let a = -(k as f64) / 72.0 * std::f64::consts::TAU;
            back.moved(
                1,
                k as f64 * 0.01,
                [200.0 + 40.0 * a.cos(), 700.0 + 40.0 * a.sin()],
            );
        }
        assert!((back.wraps + 2.0).abs() < 0.2, "{}", back.wraps);
    }

    #[test]
    fn a_flick_inward_throws_and_a_drag_back_does_not() {
        let seats = Seats::facing(2, [390.0, 844.0]);
        let place = Place::of(seats.seat(0), [195.0, 422.0], 170.0);
        let t = throw_of([0.0, -1400.0], &place, 0, 3.0, Kind::Chudaka, 0.0).unwrap();
        assert!(t.aim.abs() < 1e-9 && (t.strength - 0.458).abs() < 0.01);
        assert!(throw_of([0.0, 1400.0], &place, 0, 3.0, Kind::Chudaka, 0.0).is_none());
        assert!(throw_of([0.0, -100.0], &place, 0, 3.0, Kind::Chudaka, 0.0).is_none());
        // the player at the top flicks down the screen, and to their right is the screen's left
        let top = Place::of(seats.seat(1), [195.0, 422.0], 170.0);
        let t = throw_of([-300.0, 1400.0], &top, 1, 3.0, Kind::Chudaka, 0.0).unwrap();
        assert!(t.aim > 0.2);
    }
}
