//! The reader's hands on the stone, without the screen: the phone's heading eased into where the stone
//! faces, a finger's drag, how fast it turns and whether this round has been played. The toy and the
//! plans' navigators (examples/plans.rs) both go through it, so a plan worked out offline plays the same
//! in the check.

use crate::geo::wrap;
use crate::voyage::{Hands, Phase};

/// How quickly the compass's turns settle into the stone (s): a jump no hand makes is the compass settling.
const SETTLE: f64 = 0.08;
/// Degrees turned ashore that ask for the next crossing (the phone passed on, turned in new hands).
const NEXT_TURN: f64 = 25.0;
/// Degrees turned in a round before it counts as played.
const PLAYED: f64 = 10.0;

pub struct Helm {
    /// Where the stone faces, degrees.
    pub facing: f64,
    /// How fast it turns, degrees a second, smoothed.
    pub turning: f64,
    /// Degrees turned this round.
    pub turned: f64,
    /// A finger is on the glass: it wins over the compass.
    pub finger: bool,
    /// The next crossing is asked for.
    pub next: bool,
    heading: Option<f64>,
    wanted: f64,
    ashore_turn: Option<f64>,
}

impl Helm {
    pub fn new(facing: f64) -> Helm {
        Helm {
            facing,
            turning: 0.0,
            turned: 0.0,
            finger: false,
            next: false,
            heading: None,
            wanted: 0.0,
            ashore_turn: None,
        }
    }

    /// The phone's turn this frame from its heading `h`, eased, in degrees.
    fn phone(&mut self, h: Option<f64>, dt: f64) -> f64 {
        let Some(h) = h.filter(|h| h.is_finite()) else {
            self.heading = None;
            self.wanted = 0.0;
            return 0.0;
        };
        if let Some(last) = self.heading {
            let d = wrap(h - last);
            if d.abs() < 60.0 {
                self.wanted += d;
            }
        }
        self.heading = Some(h);
        let k = 1.0 - (-dt / SETTLE).exp();
        let step = self.wanted * k;
        self.wanted -= step;
        step
    }

    /// This frame's hands, from the phone's heading `h` (None: no compass) and the voyage's phase.
    pub fn hands(&mut self, h: Option<f64>, phase: Phase, dt: f64) -> Hands {
        let phone = self.phone(h, dt);
        // a finger always wins over the compass while it is down
        let turn = if self.finger { 0.0 } else { phone };
        self.facing = (self.facing + turn).rem_euclid(360.0);
        self.turned += turn.abs();
        let rate = if dt > 0.0 { turn.abs() / dt } else { 0.0 };
        self.turning += (rate - self.turning) * (1.0 - (-dt / 0.15).exp());
        if let Phase::Ashore(_) = phase {
            let at = *self.ashore_turn.get_or_insert(self.turned);
            if self.turned - at > NEXT_TURN {
                self.next = true;
            }
        } else {
            self.ashore_turn = None;
        }
        let hands = Hands {
            facing: Some(self.facing),
            turning: self.turning,
            played: self.turned > PLAYED,
            next: std::mem::take(&mut self.next),
        };
        // while a finger holds the scene still, its turning is the finger's
        if self.finger {
            self.turning *= (-dt / 0.1).exp();
        }
        hands
    }

    /// A finger's drag of `d` degrees (drag left and the eye turns right).
    pub fn drag(&mut self, d: f64) {
        self.facing = (self.facing + d).rem_euclid(360.0);
        self.turned += d.abs();
        self.turning = (d.abs() * 60.0).min(400.0);
    }

    /// The finger is lifted.
    pub fn lift(&mut self) {
        self.finger = false;
        self.turning = 0.0;
    }

    /// A new crossing: the next navigator faces the bow, however they hold the phone.
    pub fn began(&mut self, heading: f64) {
        self.facing = heading;
        self.turned = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_wins_and_turns_count() {
        let mut h = Helm::new(270.0);
        h.hands(Some(10.0), Phase::Sail, 0.0);
        for _ in 0..60 {
            h.hands(Some(30.0), Phase::Sail, 1.0 / 60.0);
        }
        assert!((h.facing - 290.0).abs() < 0.1, "{}", h.facing);
        let p = h.hands(Some(30.0), Phase::Sail, 1.0 / 60.0);
        assert!(p.played);
        h.finger = true;
        let before = h.facing;
        for _ in 0..60 {
            h.hands(Some(80.0), Phase::Sail, 1.0 / 60.0);
        }
        assert_eq!(h.facing, before);
        // across north, the short way
        h.finger = false;
        h.hands(Some(350.0), Phase::Sail, 1.0 / 60.0);
        h.hands(Some(10.0), Phase::Sail, 1.0 / 60.0);
        for _ in 0..60 {
            h.hands(Some(10.0), Phase::Sail, 1.0 / 60.0);
        }
        assert!((wrap(h.facing - (before + 20.0))).abs() < 0.1);
    }
}
