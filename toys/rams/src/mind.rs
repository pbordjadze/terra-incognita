//! A ram's own mind, for a side no one plays. Mostly it stands braced, head down, which a charge gains
//! little against. It goes when it sees the other open: up on its hind legs backing (which a blow knocks
//! a long way), standing unsettled after a stamp, blown, or reeling; it rears quickly and runs. Charged,
//! it meets the charge when it is up and stands to take it when it isn't. Now and then, when nothing
//! opens, it rears for a long run itself. Its `sharp`ness (0..1) is how quickly it sees and how seldom it
//! misses: sharp when the two rams play each other, slower against a person, so one person alone wins
//! with effort.

use crate::brush::Rng;
use crate::ledge::{Act, Ram, NEAREST};

/// How sharp the mind is against a person, and against the other ram's own mind.
pub const AGAINST_PERSON: f64 = 0.0;
pub const AGAINST_RAM: f64 = 0.8;

#[derive(Clone, Copy, Debug, Default)]
pub struct Mind {
    /// Standing before it rears of its own accord (s left).
    wait: f64,
    /// Whether it holds itself back now.
    holding: bool,
    /// How long it stays up before it goes (s in Back).
    patience: f64,
    /// Counting down to meet the other's charge (s; infinite: it missed it).
    meet: Option<f64>,
    /// How long the other has stood open (s), and how long this mind takes to see it.
    open_for: f64,
    see: f64,
}

impl Mind {
    /// A mind that opens already up and backing (the first second has something happening).
    pub fn rearing(hold: f64) -> Mind {
        Mind {
            holding: true,
            patience: hold,
            wait: 2.0,
            ..Default::default()
        }
    }

    /// A mind that waits `wait` s before it first rears.
    pub fn waiting(wait: f64) -> Mind {
        Mind {
            wait,
            ..Default::default()
        }
    }

    /// One step: whether it holds itself back.
    pub fn think(&mut self, me: &Ram, other: &Ram, dt: f64, sharp: f64, rng: &mut Rng) -> bool {
        let sharp = sharp.clamp(0.0, 1.0);
        if !me.free() || me.act == Act::Run {
            self.holding = false;
            self.meet = None;
            self.open_for = 0.0;
            return false;
        }
        if other.act == Act::Run {
            return self.answer(me, sharp, dt, rng);
        }
        self.meet = None;
        // on its own lip, it wants off it at once
        let seen = self.watch(other, dt, sharp, rng) || me.teetering();
        if self.holding {
            if me.spent {
                self.holding = false;
            } else if me.loaded()
                && (seen || me.since > self.patience || me.d <= NEAREST + me.lost + 0.05)
            {
                // go: at an opening, when its time's up, or backed as far as it will
                self.holding = false;
                self.open_for = 0.0;
                self.wait = rng.range(1.2, 3.0) + (1.0 - sharp) * rng.range(0.5, 2.0);
            }
            return self.holding;
        }
        if me.act != Act::Stand || me.spent {
            return false;
        }
        let blown = me.wind < 0.5 - 0.2 * sharp;
        if blown {
            return false;
        }
        if seen {
            // up at once, and away
            self.holding = true;
            self.patience = rng.range(0.32, 0.45);
            return true;
        }
        self.wait -= dt;
        if self.wait <= 0.0 {
            // nothing opens: rear for a long run of its own
            self.holding = true;
            self.patience = rng.range(0.55, 1.1);
        }
        self.holding
    }

    /// Watches the other for an opening: whether it has seen one (after the time it takes to see it).
    fn watch(&mut self, other: &Ram, dt: f64, sharp: f64, rng: &mut Rng) -> bool {
        let open = match other.act {
            Act::Back | Act::Reel => true,
            Act::Stand => !other.braced(),
            _ => false,
        };
        if open {
            if self.open_for == 0.0 {
                self.see = rng.range(0.1, 0.2) + (1.0 - sharp) * rng.range(0.15, 0.6);
                // now and then it doesn't see it at all
                if rng.unit() < 0.35 * (1.0 - sharp) {
                    self.see = f64::INFINITY;
                }
            }
            self.open_for += dt;
        } else {
            self.open_for = 0.0;
        }
        self.open_for > self.see
    }

    /// The other is charging: up already, meet it (after the time it takes to see it, unless it misses
    /// it); not up, stand to take it.
    fn answer(&mut self, me: &Ram, sharp: f64, dt: f64, rng: &mut Rng) -> bool {
        self.open_for = 0.0;
        if !me.loaded() {
            self.holding = false;
            return false;
        }
        let m = self.meet.get_or_insert_with(|| {
            if rng.unit() < 0.1 + 0.3 * (1.0 - sharp) {
                f64::INFINITY
            } else {
                rng.range(0.08, 0.18) + (1.0 - sharp) * rng.range(0.05, 0.25)
            }
        });
        *m -= dt;
        if *m <= 0.0 {
            self.holding = false;
        }
        self.holding
    }
}
