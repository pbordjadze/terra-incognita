//! Strangers in a world toy's room (`together::Together::world`), for the headless check: a plan's `"world": N`
//! (N of them, there to be filmed as a crowd) and chaos (a few to dozens, coming and going). Each is a line of
//! the kit's own on the in-memory relay (`together::relay`), as a phone of its own would be, and plays the
//! monkey's way: about once a second it says what the toy says a stranger might (`Toy::stranger`), or
//! replays something it heard from the phones that aren't strangers, as it was or mangled, or sends junk.
//! In process and seeded, so a plan films the same crowd every time.

use crate::together::{relay::Phone, relay::Relay, Ask, Line, State, Together};
use crate::Toy;
use std::collections::VecDeque;

/// What a stranger may send that no toy's words are: each must be dropped without a trace.
const JUNK: [&str; 8] = [
    "",
    "null",
    "][",
    "{}",
    r#"{"k":"zz","x":1e308}"#,
    r#"{"k":1,"s":-1,"x":"NaN"}"#,
    "\u{0}\u{1}\u{fffd}",
    r#"[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20]"#,
];
/// Texts heard from the phones kept to replay.
const HEARD: usize = 64;

/// splitmix64.
struct Roll(u64);

impl Roll {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

struct Stranger {
    line: Line,
    /// When it comes in (None: away, as with `churn` after it left).
    comes: Option<f64>,
    /// When it next says something.
    speaks: f64,
}

/// The strangers, phones `first..first + n` of the relay.
pub struct Strangers {
    them: Vec<Stranger>,
    first: Phone,
    roll: Roll,
    heard: VecDeque<String>,
    /// Strangers come and go by themselves (chaos); else they come in the first seconds and stay.
    churn: bool,
    /// What the strangers did, for a log (chaos): cleared by `take_said`.
    said: Vec<String>,
}

impl Strangers {
    pub fn new(n: usize, seed: u64, first: Phone, churn: bool) -> Strangers {
        let mut roll = Roll(seed ^ 0x005E_ED0F_57A4);
        let them = (0..n)
            .map(|i| {
                let mut line = Line::default();
                line.allow_world();
                // (a moment after the phone, so it is usually the keeper; with churn, any time in 20 s)
                let comes = if churn {
                    roll.f() * 20.0
                } else {
                    0.4 + i as f64 * 0.04
                };
                Stranger {
                    line,
                    comes: Some(comes),
                    speaks: comes + 0.5 + roll.f(),
                }
            })
            .collect();
        Strangers {
            them,
            first,
            roll,
            heard: VecDeque::new(),
            churn,
            said: Vec::new(),
        }
    }

    /// How many are in the room now.
    pub fn in_room(&self) -> usize {
        self.them
            .iter()
            .filter(|s| s.line.state() == State::Open)
            .count()
    }

    /// Whether relay phone `p` is one of these.
    pub fn holds(&self, p: Phone) -> bool {
        p >= self.first && p < self.first + self.them.len()
    }

    /// What the relay delivered to stranger phone `p`.
    pub fn deliver(&mut self, p: Phone, a: Ask, g: &Together) {
        let Some(s) = self.them.get_mut(p.wrapping_sub(self.first)) else {
            return;
        };
        s.line.ask(a, Some(g));
    }

    /// The strangers' frame at `t`: coming and going, what they heard, what they say, their ops to the relay.
    pub fn step<T: Toy>(&mut self, toy: &T, g: &Together, relay: &mut Relay, t: f64) {
        let ours: Vec<u8> = self.them.iter().filter_map(|s| s.line.me()).collect();
        // (everyone hears the same: one stranger's ears are enough)
        let ear = self.them.iter().position(|s| s.line.state() == State::Open);
        for i in 0..self.them.len() {
            let here = self.them[i].comes.is_some_and(|c| c <= t);
            self.them[i].line.tick(t, here.then_some(g));
            if self.churn && self.come_and_go(i, t) {
                relay.drop_phone(self.first + i, t);
            }
            for m in self.them[i].line.take() {
                if !ours.contains(&m.from) && Some(i) == ear {
                    if self.heard.len() >= HEARD {
                        self.heard.pop_front();
                    }
                    self.heard.push_back(m.text);
                }
            }
            let _ = self.them[i].line.take_news();
            if self.them[i].line.state() == State::Open && t >= self.them[i].speaks {
                self.them[i].speaks = t + 0.6 + self.roll.f() * 0.8;
                if let Some(text) = self.say(toy, i) {
                    self.them[i].line.send(text);
                }
            }
            for op in self.them[i].line.take_ops() {
                relay.op(self.first + i, op, t);
            }
        }
    }

    /// What the strangers did since the last call (chaos's log).
    pub fn take_said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.said)
    }

    /// Whether stranger `i`'s line drops now.
    fn come_and_go(&mut self, i: usize, t: f64) -> bool {
        let s = &mut self.them[i];
        match s.comes {
            Some(c) if c <= t && self.roll.f() < 0.002 => {
                s.comes = None;
                self.said
                    .push(format!("a stranger (phone {}) leaves", self.first + i));
            }
            None if self.roll.f() < 0.003 => {
                s.comes = Some(t);
                self.said
                    .push(format!("a stranger (phone {}) comes", self.first + i));
            }
            _ => {}
        }
        let drop = s.line.state() == State::Open && self.roll.f() < 0.0005;
        if drop {
            self.said.push(format!(
                "a stranger's line (phone {}) drops",
                self.first + i
            ));
        }
        drop
    }

    fn say<T: Toy>(&mut self, toy: &T, i: usize) -> Option<String> {
        let line = &self.them[i].line;
        let (seat, keeper) = (line.me()?, line.keeper());
        let r = self.roll.below(100);
        let heard =
            (!self.heard.is_empty()).then(|| self.heard[self.roll.below(self.heard.len())].clone());
        match (r, heard) {
            (0..=59, _) | (60..=94, None) => toy.stranger(seat, keeper, self.roll.next()),
            (60..=79, Some(h)) => Some(h),
            (80..=94, Some(h)) => Some(mangle(&h, &mut self.roll)),
            _ => Some(JUNK[self.roll.below(JUNK.len())].to_string()),
        }
        .filter(|s| !s.is_empty())
    }
}

/// A text heard, mangled the ways a stranger might on purpose: digits made huge, cut short, reversed, its
/// numbers made negative, doubled past the relay's length.
fn mangle(text: &str, roll: &mut Roll) -> String {
    match roll.below(6) {
        0 => text.replace(|c: char| c.is_ascii_digit(), "9"),
        1 => text.chars().take(text.chars().count() / 2).collect(),
        2 => text.chars().rev().collect(),
        3 => text.replace(':', ":-"),
        4 => text.replace(|c: char| c.is_ascii_digit(), "1e39"),
        _ => text.repeat(3),
    }
}
