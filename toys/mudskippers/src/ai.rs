//! A side with no one's finger on it plays itself: a male who answers his neighbour's coil with one of his
//! own and springs as the other springs, so they meet in the air, and between stand-offs displays alone now
//! and then. Left to themselves the two play each other, as they do on the flat.

use crate::flat::{Act, Flat, HIGHER, TIRE};

#[derive(Clone, Copy, Debug)]
pub struct Ai {
    rng: u64,
    /// seconds before he displays alone
    wait: f64,
    /// how long he means to coil this time (s), and how soon he answers a neighbour's coil
    hold: f64,
    react: f64,
}

impl Ai {
    pub fn new(seed: u64) -> Ai {
        let mut a = Ai {
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            wait: 0.0,
            hold: 0.5,
            react: 0.0,
        };
        a.wait = 0.6 + 1.6 * a.next();
        a
    }

    fn next(&mut self) -> f64 {
        // xorshift: a little randomness, the same every time from a seed
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// One step for fish `i` on the flat.
    pub fn step(&mut self, flat: &mut Flat, i: usize, dt: f64) {
        let me = flat.fish[i];
        let them = flat.fish[1 - i];
        let quick = !flat.on[HIGHER];
        match me.act {
            Act::Sit => {
                let answering = matches!(them.act, Act::Coil { .. });
                let tired = flat.on[TIRE] && me.breath < 0.4;
                if answering && !tired {
                    self.react -= dt;
                    if self.react <= 0.0 {
                        self.hold = if quick { 0.05 } else { 0.3 + 0.6 * self.next() };
                        flat.coil(i);
                    }
                } else {
                    self.react = 0.12 + 0.25 * self.next();
                    self.wait -= dt;
                    if self.wait <= 0.0 && !tired {
                        self.hold = if quick {
                            0.04
                        } else {
                            0.12 + 0.45 * self.next()
                        };
                        self.wait = if quick {
                            0.3 + 0.3 * self.next()
                        } else {
                            1.4 + 2.8 * self.next()
                        };
                        flat.coil(i);
                    }
                }
            }
            Act::Coil { for_s } => {
                // spring as the neighbour springs, so the two are up at once; or when the coil is as meant
                let theirs = matches!(them.act, Act::Air { t, .. } if t > 0.04 && t < 0.2);
                if for_s >= self.hold || (theirs && for_s > 0.25 * self.hold) {
                    flat.spring(i);
                }
            }
            _ => {}
        }
    }
}
