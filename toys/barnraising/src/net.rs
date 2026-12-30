//! What the phones say to each other (`toy_kit::together`), as small JSON texts:
//!
//! - `{"k":"h","c":<call>,"d":<seconds from it>,"q":<seq>}`: my crew heaved, on that call. Everyone sends
//!   their own; the keeper gives the lift, the others show and sound it.
//! - `{"k":"p","y":<day>,"b":<bent>,"i":<peg>,"q":<seq>}`: I drove that peg.
//! - `{"k":"s", ...}`: the keeper's word on the whole frame (`State`), five times a second and at each new
//!   stage; the others take it on (`Game::adopt`). `a` holds, for each seat, the last of its heaves the keeper
//!   has given, so a phone stops showing its own heave ahead of the keeper once it is in.
//!
//! Anything that isn't one of these, or has a number out of its range, is dropped (`parse`).

use crate::game::{BENTS, NEIGHBOURS, NONE, PEGS, SEATS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub day: u32,
    pub clock: f64,
    pub stage: u8,
    pub since: f64,
    pub bent: u8,
    pub th: [f32; 2],
    pub push: [f32; 2],
    pub pegs: [u8; PEGS],
    pub slips: u32,
    /// the clock this day's frame was done (-1 not yet), the best day's (-1 none)
    pub done: f64,
    pub best: f64,
    /// each seat's last heave given
    pub a: [u32; SEATS],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "h")]
    Heave { c: i64, d: f32, q: u32 },
    #[serde(rename = "p")]
    Peg { y: u32, b: u8, i: u8, q: u32 },
    #[serde(rename = "s")]
    State(State),
}

fn fine(x: f64, lo: f64, hi: f64) -> bool {
    x.is_finite() && x >= lo && x <= hi
}

impl State {
    /// Whether every number in it is one the game can hold.
    pub fn ok(&self) -> bool {
        fine(self.clock, 0.0, 1.0e6)
            && fine(self.since, 0.0, 1.0e6)
            && self.stage <= 6
            && usize::from(self.bent) <= BENTS
            && self.th.iter().all(|&a| fine(f64::from(a), 0.0, 90.0))
            && self.push.iter().all(|&a| fine(f64::from(a), -1.0, 200.0))
            && self
                .pegs
                .iter()
                .all(|&p| p == NONE || p == NEIGHBOURS || usize::from(p) < SEATS)
            && (self.done == -1.0 || fine(self.done, 0.0, 1.0e6))
            && (self.best == -1.0 || fine(self.best, 0.0, 1.0e6))
    }
}

/// A text from a friend, if it is a message whose numbers are all in range.
pub fn parse(text: &str) -> Option<Msg> {
    if text.len() > toy_kit::together::MOST_TEXT {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match &m {
        Msg::Heave { c, d, .. } => c.unsigned_abs() < 1 << 40 && fine(f64::from(*d), -1.0, 1.0),
        Msg::Peg { b, i, .. } => usize::from(*b) < BENTS && usize::from(*i) < PEGS,
        Msg::State(s) => s.ok(),
    };
    ok.then_some(m)
}

pub fn text(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_and_out_of_range_are_dropped() {
        assert!(parse("").is_none());
        assert!(parse("{\"k\":\"h\",\"c\":1,\"d\":5.0,\"q\":1}").is_none());
        assert!(parse("{\"k\":\"p\",\"y\":0,\"b\":9,\"i\":0,\"q\":1}").is_none());
        assert!(parse("{\"k\":\"h\",\"c\":1,\"d\":0.1,\"q\":1}").is_some());
        let s = State {
            day: 0,
            clock: 3.0,
            stage: 2,
            since: 1.0,
            bent: 1,
            th: [10.0, 12.0],
            push: [0.0, 0.0],
            pegs: [NONE; PEGS],
            slips: 0,
            done: -1.0,
            best: -1.0,
            a: [0; SEATS],
        };
        let t = text(&Msg::State(s.clone()));
        assert_eq!(parse(&t), Some(Msg::State(s.clone())));
        let mut bad = s;
        bad.th[0] = 400.0;
        assert!(parse(&text(&Msg::State(bad))).is_none());
    }
}
