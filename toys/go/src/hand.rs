//! The computer's arm, a jointed cut-out as Murata's figures were (a sleeve, a forearm, a hand, each its
//! own piece pinned at the elbow and the wrist): it reaches from beyond its player's edge into the bowl,
//! takes a stone between the index and middle fingers, carries it over the board and sets it down, then
//! draws back. Two bones solved for the hand's place (the elbow bending the natural way); the motion eased
//! between a few held poses, as a stand animator moves a figure a little each exposure.

/// What the arm is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Resting out of sight.
    Away,
    /// Going to the bowl (and waiting over it, holding a stone, while the engine thinks).
    ToBowl { t: f64 },
    /// Carrying the stone to `to`, set down at the end.
    Carry {
        t: f64,
        from: [f64; 2],
        to: [f64; 2],
    },
    /// Setting it down: the click comes at the start.
    Set { t: f64, at: [f64; 2] },
    /// Drawing back from `from`.
    Back { t: f64, from: [f64; 2] },
}

#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub act: Act,
    /// The hand's place now, and the elbow's (screen points).
    pub hand: [f64; 2],
    pub elbow: [f64; 2],
    /// Whether a stone is between its fingers.
    pub holding: bool,
    /// How high the hand is over the board (0 on it), for its shadow.
    pub lift: f64,
}

pub const TO_BOWL: f64 = 0.45;
pub const CARRY: f64 = 0.5;
pub const SET: f64 = 0.18;
pub const BACK: f64 = 0.55;

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn mix(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

impl Arm {
    pub fn new(shoulder: [f64; 2]) -> Arm {
        Arm {
            act: Act::Away,
            hand: shoulder,
            elbow: shoulder,
            holding: false,
            lift: 20.0,
        }
    }

    pub fn away(&self) -> bool {
        self.act == Act::Away
    }

    /// Whether it is waiting over the bowl with a stone (ready to be told where).
    pub fn waiting(&self) -> bool {
        matches!(self.act, Act::ToBowl { t } if t >= TO_BOWL)
    }

    /// Reach for the bowl (a new turn).
    pub fn reach(&mut self) {
        if matches!(self.act, Act::Away | Act::Back { .. }) {
            self.act = Act::ToBowl { t: 0.0 };
        }
    }

    /// Carry the stone to `to` (screen points).
    pub fn carry(&mut self, to: [f64; 2]) {
        self.act = Act::Carry {
            t: 0.0,
            from: self.hand,
            to,
        };
    }

    /// Withdraw at once (the turn was taken from it).
    pub fn withdraw(&mut self) {
        if !self.away() {
            self.holding = false;
            self.act = Act::Back {
                t: 0.0,
                from: self.hand,
            };
        }
    }

    /// Moves on by `dt`; true at the moment the stone touches the board.
    pub fn step(&mut self, dt: f64, shoulder: [f64; 2], bowl: [f64; 2], reach: f64) -> bool {
        let mut set_now = false;
        let mut next = None;
        let rest = mix(shoulder, bowl, 0.15);
        let (hand, lift) = match &mut self.act {
            Act::Away => (rest, 30.0),
            Act::ToBowl { t } => {
                *t += dt;
                let k = ease(*t / TO_BOWL);
                // dip into the bowl at the end, then hover just over it
                let dip = if *t > TO_BOWL * 0.7 { 2.0 } else { 18.0 };
                let take = *t >= TO_BOWL * 0.75;
                let wait = (*t - TO_BOWL).max(0.0);
                let sway = [(wait * 1.7).sin() * 2.0, (wait * 1.1).cos() * 1.5];
                let p = mix(rest, bowl, k);
                if take {
                    next = Some(self_holding());
                }
                ([p[0] + sway[0], p[1] + sway[1]], dip)
            }
            Act::Carry { t, from, to } => {
                *t += dt;
                let k = ease(*t / CARRY);
                let arc = (std::f64::consts::PI * k).sin() * 14.0;
                let p = mix(*from, *to, k);
                if *t >= CARRY {
                    let at = *to;
                    next = Some(Act::Set { t: 0.0, at });
                    set_now = true;
                    (at, 0.0)
                } else {
                    (p, 4.0 + arc)
                }
            }
            Act::Set { t, at } => {
                *t += dt;
                let at = *at;
                if *t >= SET {
                    next = Some(Act::Back { t: 0.0, from: at });
                }
                (at, 1.0 + 6.0 * (*t / SET))
            }
            Act::Back { t, from } => {
                *t += dt;
                let k = ease(*t / BACK);
                let p = mix(*from, rest, k);
                if *t >= BACK {
                    next = Some(Act::Away);
                }
                (p, 7.0 + 20.0 * k)
            }
        };
        match next {
            Some(Act::Away) if self.act != Act::Away => self.act = Act::Away,
            Some(a @ (Act::Set { .. } | Act::Back { .. })) => self.act = a,
            _ => {}
        }
        if matches!(next, Some(Act::ToBowl { .. })) {
            self.holding = true;
        }
        if matches!(self.act, Act::Set { .. } | Act::Back { .. } | Act::Away) {
            self.holding = false;
        }
        self.hand = hand;
        self.lift = lift;
        self.elbow = elbow(shoulder, hand, reach);
        set_now
    }
}

/// A marker that the hand has taken its stone (the act itself goes on).
fn self_holding() -> Act {
    Act::ToBowl { t: 0.0 }
}

/// The elbow for a hand at `hand` from `shoulder`, with two bones each `reach / 2` long: bent to the
/// arm's outer side (away from the body's middle line), as a right arm bends when it reaches forward.
pub fn elbow(shoulder: [f64; 2], hand: [f64; 2], reach: f64) -> [f64; 2] {
    let l = reach * 0.5;
    let (dx, dy) = (hand[0] - shoulder[0], hand[1] - shoulder[1]);
    let d = dx.hypot(dy).clamp(1e-6, 2.0 * l * 0.999);
    let along = d * 0.5;
    let out = (l * l - along * along).max(0.0).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    // the side: to the right of the reach, as seen along it
    [
        shoulder[0] + ux * along - uy * out,
        shoulder[1] + uy * along + ux * out,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bones_keep_their_length() {
        let s = [100.0, 900.0];
        for h in [[120.0, 500.0], [300.0, 300.0], [50.0, 850.0]] {
            let e = elbow(s, h, 800.0);
            let a = (e[0] - s[0]).hypot(e[1] - s[1]);
            let b = (h[0] - e[0]).hypot(h[1] - e[1]);
            assert!((a - 400.0).abs() < 1e-6 && (b - 400.0).abs() < 1e-6);
        }
    }

    #[test]
    fn the_arm_sets_its_stone_once() {
        let mut a = Arm::new([0.0, 0.0]);
        a.reach();
        let mut sets = 0;
        for i in 0..200 {
            if a.waiting() {
                a.carry([50.0, 50.0]);
            }
            if a.step(1.0 / 60.0, [0.0, 0.0], [10.0, 10.0], 300.0) {
                sets += 1;
            }
            let _ = i;
        }
        assert_eq!(sets, 1);
        assert!(a.away());
    }
}
