//! The pool as it is drawn: where the four women stand, what each stroke leaves on the water (its pocket of
//! air, its crown of spray, its rings, the drops falling back and their own small rings), a hand ploughing
//! a wake, and the women's hands rising and falling to their strokes. Everything here is in points, the
//! seats' frame (`toy_kit::seats`): each woman stands at her seat's edge and strikes the water in front of
//! her, toward the middle, so every player sees her own woman the right way up.

use crate::song::Kind;
use toy_kit::seats::{Seat, Seats};

/// How far in from her edge a woman stands, and her hands strike in front of her (points).
pub const STAND: f64 = 58.0;
pub const REACH: f64 = 72.0;
/// Where along her edge each woman stands (a share of it, from her own left): not a mirror's four, each
/// where she chose to stand.
const ALONG: [f64; 4] = [0.5, 0.42, 0.56, 0.36];
/// Ripples on the water run this fast (points a second; drawn, not measured).
pub const RING_SPEED: f64 = 70.0;

/// What a stroke left on the water.
#[derive(Clone, Copy, Debug)]
pub struct Splash {
    pub seat: usize,
    pub at: [f64; 2],
    /// toward the middle, from her (unit)
    pub up: [f64; 2],
    pub kind: Kind,
    pub t0: f64,
    pub big: bool,
    /// whether the hand held air: the pocket, the crown (a dead stroke makes little of either)
    pub air: bool,
    pub vel: f64,
}

impl Splash {
    pub fn age(&self, t: f64) -> f64 {
        t - self.t0
    }
    /// How long it shows (s).
    pub fn life(&self) -> f64 {
        if self.big {
            3.2
        } else {
            2.2
        }
    }
}

/// A point of a hand drawn through the water.
#[derive(Clone, Copy, Debug)]
pub struct Wake {
    pub at: [f64; 2],
    pub t: f64,
}

/// One woman's hands: when she last struck, and the stroke.
#[derive(Clone, Copy, Debug)]
pub struct Hands {
    pub last: f64,
    pub kind: Kind,
}

pub struct Pool {
    pub seats: Seats,
    pub size: [f64; 2],
    pub splashes: Vec<Splash>,
    pub wake: Vec<Wake>,
    pub hands: [Hands; 4],
}

const MOST_SPLASHES: usize = 48;
const MOST_WAKE: usize = 96;

impl Pool {
    pub fn new(size: [f64; 2]) -> Pool {
        Pool {
            seats: Seats::facing(4, size),
            size,
            splashes: Vec::with_capacity(MOST_SPLASHES),
            wake: Vec::with_capacity(MOST_WAKE),
            hands: std::array::from_fn(|s| Hands {
                last: -10.0,
                kind: crate::song::PART[s],
            }),
        }
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        self.size = size;
        self.seats.resize(size);
        self.splashes.clear();
        self.wake.clear();
    }

    pub fn seat(&self, s: usize) -> &Seat {
        self.seats.seat(s)
    }

    /// Where seat `s`'s woman stands, and her "toward the middle".
    pub fn woman(&self, s: usize) -> ([f64; 2], [f64; 2]) {
        let seat = self.seat(s);
        let across = seat.size()[0];
        let deep = seat.size()[1];
        let at = seat.to_screen([across * ALONG[s.min(3)], STAND.min(deep * 0.3)]);
        (at, seat.edge.up())
    }

    /// Where her hands meet the water.
    pub fn spot(&self, s: usize) -> [f64; 2] {
        let (at, up) = self.woman(s);
        let deep = self.seat(s).size()[1];
        let r = REACH.min(deep * 0.35);
        [at[0] + up[0] * r, at[1] + up[1] * r]
    }

    /// A stroke lands.
    pub fn strike(&mut self, s: usize, kind: Kind, t: f64, air: bool, big: bool, vel: f64) {
        let s = s.min(3);
        let (_, up) = self.woman(s);
        if self.splashes.len() >= MOST_SPLASHES {
            self.splashes.remove(0);
        }
        self.splashes.push(Splash {
            seat: s,
            at: self.spot(s),
            up,
            kind,
            t0: t,
            big,
            air,
            vel,
        });
        self.hands[s] = Hands { last: t, kind };
    }

    /// A hand drawn through the water at `at`.
    pub fn plough(&mut self, at: [f64; 2], t: f64) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        if self.wake.len() >= MOST_WAKE {
            self.wake.remove(0);
        }
        self.wake.push(Wake { at, t });
    }

    pub fn update(&mut self, t: f64) {
        self.splashes
            .retain(|s| s.age(t) < s.life() && s.age(t) > -1.0);
        self.wake.retain(|w| t - w.t < 1.6 && t - w.t > -1.0);
    }

    /// How high seat `s`'s hands are now (1 high, 0 on the water, below 0 under it) and how far forward a
    /// scoop has carried them (0 to 1), given when she strikes next.
    pub fn lift(&self, s: usize, t: f64, next: Option<f64>) -> (f64, f64) {
        let h = self.hands[s.min(3)];
        let since = t - h.last;
        // just struck: the hands stay in the water a moment (a plunge drives them under)
        let down = match h.kind {
            Kind::Plunge => 0.14,
            Kind::Scoop => 0.06,
            _ => 0.05,
        };
        if since >= 0.0 && since < down {
            let z = if h.kind == Kind::Plunge { -0.6 } else { 0.0 };
            return (z, 0.0);
        }
        let throw = if h.kind == Kind::Scoop && (0.0..0.4).contains(&since) {
            (1.0 - since / 0.4).max(0.0)
        } else {
            0.0
        };
        match next {
            Some(n) if n > t => {
                let span = (n - h.last.max(n - 1.2)).max(0.05);
                let u = ((t - (n - span)) / span).clamp(0.0, 1.0);
                // up and back down onto the next stroke, quickest at the bottom
                ((std::f64::consts::PI * u).sin().powf(0.8), throw)
            }
            _ => (0.3, throw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_woman_strikes_inside_her_own_seat() {
        for size in [
            [390.0, 844.0],
            [844.0, 390.0],
            [1024.0, 1366.0],
            [320.0, 568.0],
        ] {
            let p = Pool::new(size);
            for s in 0..4 {
                let spot = p.spot(s);
                assert_eq!(p.seats.at(spot), Some(s), "{size:?} seat {s} at {spot:?}");
            }
        }
    }
}
