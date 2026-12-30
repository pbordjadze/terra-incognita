//! What the phones say to each other (`toy_kit::together`), as small JSON texts:
//!
//! - `{"k":"h","c":<call>,"d":<seconds from it>,"a":<step>,"q":<seq>}`: my crew heaved, on that call, its
//!   lift to begin at that step of the keeper's clock (far enough on that the word gets there first). The
//!   keeper gives the lift; its list of what happened (`State::e`) brings it to everyone else.
//! - `{"k":"p","y":<day>,"b":<bent>,"i":<peg>,"q":<seq>}`: I drove that peg.
//! - `{"k":"r","r":<rules>}`: I switched a rule (the keeper's rules are everyone's).
//! - `{"k":"t","s":<my seconds>}` and the keeper's answer `{"k":"o","to":<seat>,"s":<their seconds>,
//!   "n":<the keeper's step now>}`: how far the keeper's clock is from mine, a trip there and back halved,
//!   so a phone runs the frame to the keeper's step now, not to where it was when its word set out.
//! - `{"k":"s", ...}`: the keeper's word on the whole frame (`State`), ten times a second and at once when
//!   something happens: everything the game's steps need, at the keeper's step `total`, so the others run
//!   on from it by the same steps; the keeper's crews (`w`); and the last things that happened (`e`, each
//!   numbered), which every phone shows and sounds as the keeper's. `a` holds, for each seat, the last of
//!   its heaves the keeper has heard (and given or not), so a phone stops adding its own heave on top once it is in.
//!
//! Anything that isn't one of these, or has a number out of its range, is dropped (`parse`).

use crate::game::{Ev, Rules, Stage, BENTS, NEIGHBOURS, NONE, PEGS, QUEUE, SEATS};
use serde::{Deserialize, Serialize};

/// The most happenings a word carries.
pub const MOST_EVENTS: usize = 12;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub day: u32,
    pub total: u64,
    pub n: u64,
    pub sn: u32,
    pub stage: u8,
    pub bent: u8,
    pub th: [f32; 2],
    pub push: [f32; 2],
    /// lifts given, not yet begun: step, side, lift
    pub q: Vec<(u64, u8, f32)>,
    pub pegs: [u8; PEGS],
    /// the neighbours' last heave each side, the last call, the neighbours' next peg, the brace nailed
    pub nb: [i64; 2],
    pub lc: i64,
    pub np: f64,
    pub br: bool,
    /// the stage step of the last peg, and the one the lift begins (0 not yet)
    pub pg: u32,
    pub go: u32,
    pub slips: u32,
    /// the clock this day's frame was done (-1 not yet), the best day's (-1 none)
    pub done: f64,
    pub best: f64,
    /// each seat's last heave given
    pub a: [u32; SEATS],
    /// the rules (`rules_code`)
    pub r: u8,
    /// the seats playing, lowest first
    pub w: Vec<u8>,
    /// the last happenings: number, kind, and two numbers (`code`)
    pub e: Vec<[u32; 4]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "h")]
    Heave { c: i64, d: f32, a: u64, q: u32 },
    #[serde(rename = "p")]
    Peg { y: u32, b: u8, i: u8, q: u32 },
    #[serde(rename = "r")]
    Rules { r: u8 },
    #[serde(rename = "t")]
    Ping { s: f64 },
    #[serde(rename = "o")]
    Pong { to: u8, s: f64, n: f64 },
    #[serde(rename = "s")]
    State(State),
}

fn fine(x: f64, lo: f64, hi: f64) -> bool {
    x.is_finite() && x >= lo && x <= hi
}

fn call_fine(c: i64) -> bool {
    c == i64::MIN || c.unsigned_abs() < 1 << 40
}

fn seat_fine(s: u8) -> bool {
    s == NONE || s == NEIGHBOURS || usize::from(s) < SEATS
}

pub fn rules_code(r: Rules) -> u8 {
    u8::from(r.call) | u8::from(r.braces) << 1 | u8::from(r.pegs) << 2
}

pub fn rules_of(c: u8) -> Rules {
    Rules {
        call: c & 1 != 0,
        braces: c & 2 != 0,
        pegs: c & 4 != 0,
    }
}

/// A happening as the word carries it: kind and two numbers (a call is each phone's own, never sent).
pub fn code(e: &Ev) -> Option<[u32; 3]> {
    Some(match *e {
        Ev::Call(_) => return None,
        Ev::Heave { by, side, good, .. } => [1, by.into(), u32::from(side) * 2 + u32::from(good)],
        Ev::Peg { i, by } => [2, i.into(), by.into()],
        Ev::Bind { side } => [3, side.into(), 0],
        Ev::Slip => [4, 0, 0],
        Ev::Stood => [5, 0, 0],
        Ev::Brace => [6, 0, 0],
        Ev::Stage(s) => [7, s.code().into(), 0],
        Ev::Bell => [8, 0, 0],
        Ev::Day => [9, 0, 0],
    })
}

/// A happening from its word, if it is one.
pub fn decode(k: [u32; 3]) -> Option<Ev> {
    let seat = |x: u32| u8::try_from(x).ok().filter(|&s| seat_fine(s) && s != NONE);
    Some(match k {
        [1, by, sg] if sg < 4 => Ev::Heave {
            by: seat(by)?,
            side: (sg / 2) as u8,
            good: sg % 2 == 1,
            lift: 0.0,
        },
        [2, i, by] if (i as usize) < PEGS => Ev::Peg {
            i: i as u8,
            by: seat(by)?,
        },
        [3, side, _] if side < 2 => Ev::Bind { side: side as u8 },
        [4, ..] => Ev::Slip,
        [5, ..] => Ev::Stood,
        [6, ..] => Ev::Brace,
        [7, s, _] => Ev::Stage(Stage::from_code(u8::try_from(s).ok()?)?),
        [8, ..] => Ev::Bell,
        [9, ..] => Ev::Day,
        _ => return None,
    })
}

impl State {
    /// Whether every number in it is one the game can hold.
    pub fn ok(&self) -> bool {
        let steps = 1u64 << 40;
        self.total < steps
            && self.n < steps
            && self.sn < 1 << 30
            && self.pg < 1 << 30
            && self.go < 1 << 30
            && self.stage <= 6
            && usize::from(self.bent) <= BENTS
            && self.lifts_ok()
            && self.pegs.iter().all(|&p| seat_fine(p))
            && self.nb.iter().all(|&c| call_fine(c))
            && call_fine(self.lc)
            && fine(self.np, 0.0, 1.0e6)
            && (self.done == -1.0 || fine(self.done, 0.0, 1.0e6))
            && (self.best == -1.0 || fine(self.best, 0.0, 1.0e6))
            && self.r < 8
            && self.room_ok()
    }

    fn lifts_ok(&self) -> bool {
        self.th.iter().all(|&a| fine(f64::from(a), 0.0, 90.0))
            && self.push.iter().all(|&a| fine(f64::from(a), -1.0, 200.0))
            && self.q.len() <= QUEUE
            && self
                .q
                .iter()
                .all(|q| q.0 < 1 << 40 && q.1 < 2 && fine(f64::from(q.2), 0.0, 20.0))
    }

    fn room_ok(&self) -> bool {
        !self.w.is_empty()
            && self.w.len() <= SEATS
            && self.w.iter().all(|&s| usize::from(s) < SEATS)
            && self.e.len() <= MOST_EVENTS
            && self.e.iter().all(|e| decode([e[1], e[2], e[3]]).is_some())
    }
}

/// A text from a friend, if it is a message whose numbers are all in range.
pub fn parse(text: &str) -> Option<Msg> {
    if text.len() > toy_kit::together::MOST_TEXT {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match &m {
        Msg::Heave { c, d, a, .. } => {
            c.unsigned_abs() < 1 << 40 && fine(f64::from(*d), -1.0, 1.0) && *a < 1 << 40
        }
        Msg::Peg { b, i, .. } => usize::from(*b) < BENTS && usize::from(*i) < PEGS,
        Msg::Rules { r } => *r < 8,
        Msg::Ping { s } => fine(*s, -1.0e12, 1.0e12),
        Msg::Pong { to, s, n } => {
            usize::from(*to) < SEATS && fine(*s, -1.0e12, 1.0e12) && fine(*n, 0.0, 1.0e12)
        }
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
    use crate::game::Game;

    #[test]
    fn junk_and_out_of_range_are_dropped() {
        assert!(parse("").is_none());
        assert!(parse("{\"k\":\"h\",\"c\":1,\"d\":5.0,\"a\":9,\"q\":1}").is_none());
        assert!(parse("{\"k\":\"p\",\"y\":0,\"b\":9,\"i\":0,\"q\":1}").is_none());
        assert!(parse("{\"k\":\"h\",\"c\":1,\"d\":0.1,\"a\":9,\"q\":1}").is_some());
        assert!(parse("{\"k\":\"o\",\"to\":9,\"s\":1.0,\"n\":9.0}").is_none());
        assert!(parse("{\"k\":\"o\",\"to\":1,\"s\":1.0,\"n\":-9.0}").is_none());
        assert!(parse("{\"k\":\"t\",\"s\":1e300}").is_none());
        let p = Msg::Pong {
            to: 1,
            s: 3.5,
            n: 1200.25,
        };
        assert_eq!(parse(&text(&p)), Some(p));
        let mut s = Game::new().state();
        s.e = vec![[3, 1, 0, 3], [4, 2, 3, 1]];
        s.w = vec![0, 1];
        let t = text(&Msg::State(s.clone()));
        assert!(t.len() < 600, "{}", t.len());
        assert_eq!(parse(&t), Some(Msg::State(s.clone())));
        let mut bad = s.clone();
        bad.th[0] = 400.0;
        assert!(parse(&text(&Msg::State(bad))).is_none());
        let mut bad = s;
        bad.e.push([5, 1, 200, 0]);
        assert!(parse(&text(&Msg::State(bad))).is_none());
    }

    #[test]
    fn happenings_survive_the_word() {
        for e in [
            Ev::Heave {
                by: 1,
                side: 1,
                good: true,
                lift: 0.0,
            },
            Ev::Peg {
                i: 5,
                by: NEIGHBOURS,
            },
            Ev::Bind { side: 0 },
            Ev::Slip,
            Ev::Stage(Stage::Photo),
            Ev::Day,
        ] {
            assert_eq!(decode(code(&e).unwrap()), Some(e));
        }
    }
}
