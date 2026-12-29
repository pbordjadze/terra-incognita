//! A card found: before anything else of the log is written, the card comes up out of the barrel (or off
//! the ship that took it) toward the one who finds it, already stamped, as a card taken from the barrel
//! is; it is held up a moment to be looked at, then laid in the log at the row of the day it reached,
//! and only then does the keeper press the log's days around it. A card of the barrel's own, taken out to
//! look at, comes the same way.

use crate::sound::Hit;
use crate::Barrel;

/// Rising from where it was, held up, laid down (s); the log waits for all three.
pub const RISE: f64 = 1.05;
pub const HOLD: f64 = 1.35;
pub const SETTLE: f64 = 0.75;
pub const ALL: f64 = RISE + HOLD + SETTLE;
/// How long before the card starts up (the bay is pressed first).
pub const WAIT: f64 = 0.3;

#[derive(Clone, Copy, Debug)]
pub struct Find {
    pub t0: f64,
    /// where it comes from, on the page
    pub from: [f32; 2],
    /// the sound of its landing has been made
    pub landed: bool,
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Barrel {
    /// A card starts to be found, from the barrel or the ship it is on.
    pub(crate) fn begin_find(&mut self) {
        let ship = self.carried();
        // a card carried the last of its way comes up from below, handed over; one at sea, off its ship
        let handed = self
            .gift
            .as_ref()
            .is_some_and(|g| matches!(g.journey.at(self.now), crate::log::Where::Home { .. }));
        let from = if handed {
            [self.layout.size[0] * 0.62, self.layout.size[1] + 40.0]
        } else if ship {
            self.layout.offing
        } else {
            self.layout.barrel
        };
        self.find = Some(Find {
            t0: self.t,
            from,
            landed: false,
        });
        self.keeper.wait_until(self.t + WAIT + ALL);
        self.sound.hit(Hit::Find {
            ship: ship && !handed,
            handed,
        });
    }

    /// The find moves on; true while it lasts.
    pub(crate) fn tick_find(&mut self) {
        let Some(f) = self.find.as_mut() else {
            return;
        };
        let dt = self.t - f.t0 - WAIT;
        if dt > RISE + HOLD + SETTLE * 0.8 && !f.landed {
            f.landed = true;
            let pan = (self.layout.card[0] / self.layout.size[0].max(1.0) * 2.0 - 1.0) * 0.7;
            self.sound.hit(Hit::Land { pan });
        }
        if dt > ALL {
            self.find = None;
        }
    }

    /// The card's place while it is found: centre, half size, turn, shown, lift.
    pub(crate) fn found_pose(&self, f: &Find) -> ([f32; 2], [f32; 2], f32, f32, f32) {
        let l = &self.layout;
        let dt = (self.t - f.t0 - WAIT) as f32;
        let held = [l.size[0] * 0.5, l.size[1] * 0.47];
        let big = (l.size[0] * 0.9 / (2.0 * l.card_half[0])).clamp(1.0, 1.3);
        let half = |s: f32| [l.card_half[0] * s, l.card_half[1] * s];
        // (a card handed over comes from below at its size; one from the barrel or a ship, from far off)
        let handed = f.from[1] > l.size[1];
        let s0 = if handed { big * 0.95 } else { 0.05 };
        if dt < 0.0 {
            return (f.from, half(s0), 0.0, 0.0, 0.0);
        }
        let (rise, hold) = (RISE as f32, HOLD as f32);
        if dt < rise {
            let e = ease(dt / rise);
            // up out of the barrel first, then toward the eye
            let up = if handed {
                0.0
            } else {
                (1.0 - e) * (1.0 - e) * 30.0 * l.fit
            };
            let c = [
                f.from[0] + (held[0] - f.from[0]) * e,
                f.from[1] + (held[1] - f.from[1]) * e - up * e * 4.0,
            ];
            let s = s0 + (big - s0) * e;
            let turn = if handed { -0.12 } else { 0.55 } * (1.0 - e) + 0.015 * e;
            return (c, half(s), turn, (dt / 0.12).min(1.0), e);
        }
        if dt < rise + hold {
            let k = dt - rise;
            let c = [held[0], held[1] + (k * 1.7).sin() * 1.5];
            let turn = 0.015 + 0.01 * (k * 1.3).sin();
            return (c, half(big), turn, 1.0, 1.0);
        }
        let e = ease((dt - rise - hold) / SETTLE as f32);
        let c = [
            held[0] + (l.card[0] - held[0]) * e,
            held[1] + (l.card[1] - held[1]) * e,
        ];
        let s = big + (1.0 - big) * e;
        let turn = 0.015 + (l.card_turn - 0.015) * e;
        (c, half(s), turn, 1.0, 1.0 - e)
    }
}
