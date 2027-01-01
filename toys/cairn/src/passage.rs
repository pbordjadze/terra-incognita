//! The days between a link's sending and its opening, shown as they pass: the print comes up on the cairn
//! as the friend left it, then the days run on to today in a few seconds, the snow coming and going with
//! them, each storm's gust and each frost worked on the stones as it comes.

use crate::heap::Heap;
use crate::weather::{self, Event, Lying};

/// How long the print takes to come up (s), and the longest the days take to pass.
pub const DEVELOP: f64 = 2.2;
/// When the friend's stone is let down onto its bed (s after the link opens: the print nearly up), how far
/// over its bed it is let go (m), and the pause after, while it settles, before the days run on (s).
pub const SET_AT: f64 = 1.6;
const SET_DROP: f64 = 0.12;
const SETTLE: f64 = 1.6;
/// How high the friend's stone bounces off its bed when it first comes down on it (m).
const SET_HOP: f64 = 0.018;
const LONGEST: f64 = 7.0;
/// The most gales and frosts the days work on the cairn.
const MOST_EVENTS: usize = 24;

pub struct Passage {
    /// the sending and today, in days since 1950
    pub from: f64,
    pub to: f64,
    events: Vec<Event>,
    next: usize,
    /// seconds since the link opened
    pub clock: f64,
    dur: f64,
    /// a gale working on the stones now: its speed and the seconds it has left
    pub gale: Option<(f64, f64)>,
    /// what lies, for the day shown (cached by day)
    lying: (i64, Lying),
}

impl Passage {
    pub fn new(from: f64, to: f64) -> Passage {
        let to = to.max(from);
        let days = to - from;
        let start = from.floor() as i64;
        Passage {
            from,
            to,
            events: weather::events(start, to.floor() as i64, MOST_EVENTS),
            next: 0,
            clock: 0.0,
            // a day a third of a second, a long time faster, never more than LONGEST
            dur: (days * 0.33).clamp(if days > 0.5 { 1.5 } else { 0.0 }, LONGEST),
            gale: None,
            lying: (start, weather::lying(start)),
        }
    }

    /// The day the print shows now.
    pub fn shown(&self) -> f64 {
        let k = ((self.clock - DEVELOP - SETTLE) / self.dur.max(1e-6)).clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        self.from + (self.to - self.from) * e
    }

    /// Whether the days have all passed.
    pub fn done(&self) -> bool {
        self.clock > DEVELOP + SETTLE + self.dur + 0.5 && self.gale.is_none()
    }

    /// The friend's stone being set down: how far it is still over its bed (m) and how it is turned off its
    /// rest (rad), or None while it is not yet set (not drawn). It is let go a few centimetres over its bed,
    /// falls, knocks, and rocks once or twice on its bed before it lies still.
    pub fn set(&self, seed: u16, r: f64) -> Option<(f64, f64)> {
        let s = self.clock - SET_AT;
        if s < 0.0 {
            return None;
        }
        let fall = set_fall();
        if s < fall {
            let k = s / fall;
            return Some((SET_DROP * (1.0 - k * k), 0.0));
        }
        let u = s - fall;
        // it comes down on one corner, kicks up off it a little, and comes down again rocking: over and back
        // on its bed, each swing smaller, until it lies still (big enough to be seen at a phone's size)
        let hop_v = (2.0 * SET_HOP * crate::physics::G).sqrt();
        let hop = 2.0 * hop_v / crate::physics::G;
        let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
        if u < hop {
            let up = hop_v * u - 0.5 * crate::physics::G * u * u;
            return Some((up, side * 0.12 * u / hop));
        }
        let u = u - hop;
        let turn = side * 0.12 * (-u / 0.4).exp() * (std::f64::consts::TAU * 1.8 * u).cos();
        // (rocking on an edge of its bed lifts its middle)
        Some((0.4 * r * turn.abs(), turn))
    }

    /// How much of the wind is heard (0..1): hushed while the print comes up and the friend's stone is set
    /// down, so its knock is heard, then rising as the days run on.
    pub fn hush(&self) -> f64 {
        let k = ((self.clock - DEVELOP - SETTLE) / 1.2).clamp(0.0, 1.0);
        0.15 + 0.85 * k * k * (3.0 - 2.0 * k)
    }

    /// Seconds since the friend's stone knocked down onto its bed (None before).
    pub fn landed(&self) -> Option<f64> {
        let s = self.clock - SET_AT - set_fall();
        (s >= 0.0).then_some(s)
    }
}

/// How long the friend's stone falls onto its bed (s).
fn set_fall() -> f64 {
    (2.0 * SET_DROP / crate::physics::G).sqrt()
}

impl Passage {
    /// What lies on the day shown.
    pub fn lying(&mut self) -> Lying {
        let d = self.shown().floor() as i64;
        if d != self.lying.0 {
            self.lying = (d, weather::lying(d));
        }
        self.lying.1
    }

    /// Time moves on by `dt`; the days' events reached are worked on the cairn.
    pub fn run(&mut self, dt: f64, cairn: &mut Heap) {
        self.clock += dt;
        if let Some((s, left)) = self.gale {
            self.gale = (left > dt).then_some((s, left - dt));
        }
        let now = self.shown();
        while let Some(&e) = self.events.get(self.next) {
            let day = match e {
                Event::Gale { day, .. } | Event::Frost { day, .. } => day as f64,
            };
            if day > now {
                break;
            }
            self.next += 1;
            match e {
                Event::Gale { gust, .. } => self.gale = Some((gust, 0.8)),
                Event::Frost { pick, .. } => cairn.frost(pick),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_friends_stone_is_set_down_and_settles_before_the_days_run() {
        let mut p = Passage::new(27_000.0, 27_030.0);
        let mut cairn = Heap::bare();
        assert!(p.set(7, 0.1).is_none() && p.landed().is_none());
        let mut lands = 0;
        let mut was = p.landed();
        while p.clock < SET_AT + SETTLE {
            p.run(1.0 / 60.0, &mut cairn);
            if was.is_none() && p.landed().is_some() {
                lands += 1;
            }
            was = p.landed();
            // (the days wait for it)
            if p.clock < DEVELOP + SETTLE {
                assert_eq!(p.shown(), p.from);
            }
        }
        assert_eq!(lands, 1);
        let (up, turn) = p.set(7, 0.1).unwrap();
        assert!(up.abs() < 0.002 && turn.abs() < 0.01, "{up} {turn}");
    }
}
