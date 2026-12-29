//! A side with no one's finger on it plays itself: a male who answers his neighbour's coil with one of his
//! own and springs as the other springs, so they meet in the air, and between stand-offs displays alone now
//! and then. Left to themselves (before a match, and on Terra's card) the two play each other as they do on
//! the flat ([`Level::Show`]). In a match, a seat no finger has played is a weaker neighbour
//! ([`Level::Weak`]): slower to answer, sometimes not at all, and careless of his own wetness, so one person
//! alone can beat him, with some care.

use crate::flat::{Act, Flat, COIL_FULL, HIGHER, TIRE};

/// How well a side plays itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    /// The two sides at it by themselves, before anyone plays.
    Show,
    /// The toy's side in a match: beatable.
    Weak,
}

#[derive(Clone, Copy, Debug)]
pub struct Ai {
    rng: u64,
    /// seconds before he displays alone
    wait: f64,
    /// how long he means to coil this time (s), and how soon he answers a neighbour's coil
    hold: f64,
    react: f64,
    /// whether he means to answer the coil he is watching (decided once a coil)
    answer: Option<bool>,
    /// how long since the neighbour sprang (s, while he coils to answer)
    seen: f64,
}

impl Ai {
    pub fn new(seed: u64) -> Ai {
        let mut a = Ai {
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            wait: 0.0,
            hold: 0.5,
            react: 0.0,
            answer: None,
            seen: 0.0,
        };
        a.wait = 0.2 + 0.8 * a.next();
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
    pub fn step(&mut self, flat: &mut Flat, i: usize, dt: f64, level: Level) {
        let me = flat.fish[i];
        let them = flat.fish[1 - i];
        match me.act {
            Act::Sit => self.sit(flat, i, dt, level),
            Act::Coil { for_s } => {
                // spring as the neighbour springs, so the two are up at once; or when the coil is as meant
                let theirs = matches!(them.act, Act::Air { met: false, .. });
                if theirs {
                    self.seen += dt;
                } else {
                    self.seen = 0.0;
                }
                let (quick, least) = match level {
                    Level::Show => (0.04, 0.25 * self.hold),
                    Level::Weak => (self.react, 0.15),
                };
                if for_s >= self.hold.min(COIL_FULL + 0.3) || (self.seen > quick && for_s > least) {
                    flat.spring(i);
                }
            }
            _ => {
                self.answer = None;
            }
        }
    }

    /// Whether he answers the coil he is watching (decided once for each).
    fn answers(&mut self, level: Level) -> bool {
        match self.answer {
            Some(a) => a,
            None => {
                let a = level == Level::Show || self.next() < 0.6;
                self.answer = Some(a);
                a
            }
        }
    }

    fn sit(&mut self, flat: &mut Flat, i: usize, dt: f64, level: Level) {
        let me = flat.fish[i];
        let them = flat.fish[1 - i];
        let quick = !flat.on[HIGHER];
        let coiling = matches!(them.act, Act::Coil { .. });
        let tired = flat.on[TIRE]
            && match level {
                Level::Show => me.breath < 0.4,
                Level::Weak => me.breath < 0.25,
            };
        if !coiling {
            self.answer = None;
        }
        if coiling && !tired && self.answers(level) {
            {
                self.react -= dt;
                if self.react <= 0.0 {
                    self.hold = match level {
                        _ if quick => 0.05,
                        Level::Show => 0.3 + 0.6 * self.next(),
                        Level::Weak => 0.25 + 0.5 * self.next(),
                    };
                    self.react = 0.12 + 0.2 * self.next();
                    self.seen = 0.0;
                    flat.coil(i);
                }
                return;
            }
        }
        self.react = match level {
            Level::Show => 0.12 + 0.25 * self.next(),
            Level::Weak => 0.3 + 0.4 * self.next(),
        };
        self.wait -= dt;
        if self.wait <= 0.0 && !tired {
            self.hold = match level {
                _ if quick => 0.04,
                Level::Show => 0.12 + 0.45 * self.next(),
                Level::Weak => 0.35 + 0.5 * self.next(),
            };
            self.wait = match level {
                _ if quick => 0.3 + 0.3 * self.next(),
                Level::Show => 1.4 + 2.8 * self.next(),
                Level::Weak => 1.6 + 2.6 * self.next(),
            };
            self.seen = 0.0;
            flat.coil(i);
        }
    }
}
