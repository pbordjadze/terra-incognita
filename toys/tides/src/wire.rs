//! What friends on their own phones tell each other (`ctx.together`), as small JSON:
//!
//! - `{"w":{"r":3,"t":0.41,"m":12.7,"s":1,"p":0,"l":12.2,"o":7}}` from the keeper, twice a second and as a
//!   friend comes: the tide's round, how far through its flood, the moon's age (days), the bay's seed (the
//!   channels), the round's part, the moon's age the round's bay was laid at (its quicksand), and the rules
//!   switched on (a bit each). A phone whose bay was laid otherwise lays it again; one behind floods to catch up.
//! - `{"p":{"g":[-150,2210],"k":[[-140,2150,0],...],"a":7,"n":3}}` from each, five times a second and at a
//!   touch: their guide and walkers (metres; a walker's state 0 walking, 1 stuck, 2 across, 3 turned back,
//!   4 gone), how many they have brought across in all, and how many times a finger has led (a new lead is
//!   heard).
//! - `{"moon":14.2}`: someone dragged the moon (the keeper takes it and tells the rest).
//! - `{"on":5}`: someone switched a rule (everyone takes it, so the sheet's rules are the room's).
//!
//! Everything received is checked: numbers finite and in range, lists no longer than a party, so a mangled,
//! repeated or hostile message changes nothing it shouldn't.

use crate::bay::{U0, U1, V0, V1};
use crate::party::{State, WALKERS};
use crate::tide::MONTH;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct World {
    pub r: u32,
    pub t: f32,
    pub m: f64,
    pub s: u32,
    pub p: u8,
    #[serde(default)]
    pub l: f64,
    #[serde(default = "all_on")]
    pub o: u8,
}

fn all_on() -> u8 {
    7
}

/// The rules as bits, and back.
pub fn bits(on: &[bool; 3]) -> u8 {
    on.iter()
        .enumerate()
        .fold(0, |b, (i, r)| b | (u8::from(*r) << i))
}
pub fn rules(b: u8) -> [bool; 3] {
    [b & 1 != 0, b & 2 != 0, b & 4 != 0]
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PartyMsg {
    pub g: [i32; 2],
    pub k: Vec<[i32; 3]>,
    pub a: u32,
    pub n: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Msg {
    #[serde(rename = "w")]
    World(World),
    #[serde(rename = "p")]
    Party(PartyMsg),
    Moon(f64),
    On(u8),
}

pub fn metres(p: [f32; 2]) -> [i32; 2] {
    [
        (p[0] * 1000.0).round() as i32,
        (p[1] * 1000.0).round() as i32,
    ]
}

/// A point in metres back to the bay (km), if it lies on it.
fn km(m: [i32; 2]) -> Option<[f32; 2]> {
    let p = [m[0] as f32 / 1000.0, m[1] as f32 / 1000.0];
    let ok = p[0] >= U0 - 1.0 && p[0] <= U1 + 1.0 && p[1] >= V0 - 1.0 && p[1] <= V1 + 1.0;
    ok.then_some(p)
}

pub fn code(s: State) -> i32 {
    match s {
        State::Walking => 0,
        State::Stuck(..) => 1,
        State::Across => 2,
        State::Back(_) => 3,
        State::Gone => 4,
    }
}

/// A message read and checked, or None.
pub fn read(text: &str) -> Option<Msg> {
    if text.len() > toy_kit::together::MOST_TEXT {
        return None;
    }
    match serde_json::from_str::<Msg>(text).ok()? {
        Msg::World(w) => {
            let ok = w.t.is_finite() && w.m.is_finite() && w.l.is_finite() && w.p < 3 && w.o < 8;
            ok.then(|| {
                Msg::World(World {
                    t: w.t.clamp(0.0, 1.0),
                    m: w.m.rem_euclid(MONTH),
                    l: w.l.rem_euclid(MONTH),
                    ..w
                })
            })
        }
        Msg::Party(p) => {
            km(p.g)?;
            if p.k.len() > WALKERS
                || p.k
                    .iter()
                    .any(|w| km([w[0], w[1]]).is_none() || !(0..=4).contains(&w[2]))
            {
                return None;
            }
            Some(Msg::Party(p))
        }
        Msg::Moon(m) => m.is_finite().then(|| Msg::Moon(m.rem_euclid(MONTH))),
        Msg::On(b) => (b < 8).then_some(Msg::On(b)),
    }
}

/// What a friend's message changed: a finger of theirs newly led; walkers of theirs newly stuck, pulled
/// out (where) or across.
#[derive(Default, Debug)]
pub struct Heard {
    pub led: bool,
    pub stuck: u32,
    pub freed: Option<[f32; 2]>,
    pub across: u32,
}

/// A friend's walker: where last heard, their state (as sent), where shown (eased toward it), and where they
/// were a moment ago (the smear behind them).
#[derive(Clone, Copy, Debug)]
pub struct FriendWalker {
    pub at: [f32; 2],
    pub state: i32,
    pub shown: [f32; 2],
    pub was: [f32; 2],
}

/// Where a moving figure was a moment ago, eased after it (`k` its share a second).
pub fn trail(was: &mut [f32; 2], now: [f32; 2], dt: f32) {
    let k = (dt * 3.0).min(1.0);
    was[0] += (now[0] - was[0]) * k;
    was[1] += (now[1] - was[1]) * k;
}

/// Seconds a friend's party takes to fade, walking home, once they have gone.
pub const GOING_S: f32 = 4.0;

/// A friend's party as last heard, eased toward on screen.
#[derive(Clone, Debug)]
pub struct Friend {
    pub seat: u8,
    pub guide: [f32; 2],
    pub shown: [f32; 2],
    pub walkers: Vec<FriendWalker>,
    pub across: u32,
    pub leads: u32,
    /// how present they are (0 to 1: fading in as they come, out as they go), and whether going
    pub here: f32,
    pub going: bool,
    pub stride: f32,
    /// where their guide was shown a moment ago
    pub was: [f32; 2],
}

impl Friend {
    pub fn new(seat: u8) -> Friend {
        Friend {
            seat,
            guide: [0.0, 0.0],
            shown: [0.0, 0.0],
            walkers: Vec::new(),
            across: 0,
            leads: 0,
            here: 0.0,
            going: false,
            stride: 0.0,
            was: [0.0, 0.0],
        }
    }

    /// Takes their message: what changed since the last.
    pub fn hear(&mut self, p: &PartyMsg) -> Heard {
        let mut h = Heard::default();
        let Some(g) = km(p.g) else { return h };
        if self.going {
            return h;
        }
        if self.walkers.is_empty() && self.here < 0.05 {
            self.shown = g;
            self.was = g;
        }
        self.guide = g;
        let old = std::mem::take(&mut self.walkers);
        // a new tide's party (all of them back out walking) changes nothing to tell
        let fresh = old.len() != p.k.len();
        for (i, w) in p.k.iter().enumerate() {
            if let Some(at) = km([w[0], w[1]]) {
                let (shown, smear, was) = old
                    .get(i)
                    .map(|o| (o.shown, o.was, o.state))
                    .unwrap_or((at, at, w[2]));
                if !fresh {
                    match (was, w[2]) {
                        (0, 1) => h.stuck += 1,
                        (1, 0) => h.freed = Some(at),
                        (0 | 1, 2) => h.across += 1,
                        _ => {}
                    }
                }
                self.walkers.push(FriendWalker {
                    at,
                    state: w[2],
                    shown,
                    was: smear,
                });
            }
        }
        self.across = self.across.max(p.a.min(10_000));
        h.led = p.n != self.leads && p.n > 0;
        self.leads = p.n;
        h
    }

    /// Eases what is shown toward what was heard (lag hides as walking).
    pub fn ease(&mut self, dt: f32) {
        let k = (dt * 6.0).min(1.0);
        let before = self.shown;
        self.shown[0] += (self.guide[0] - self.shown[0]) * k;
        self.shown[1] += (self.guide[1] - self.shown[1]) * k;
        self.stride += crate::party::dist(before, self.shown) / 0.0016;
        for w in &mut self.walkers {
            w.shown[0] += (w.at[0] - w.shown[0]) * k;
            w.shown[1] += (w.at[1] - w.shown[1]) * k;
            trail(&mut w.was, w.shown, dt);
        }
        trail(&mut self.was, self.shown, dt);
        if self.going {
            // gone from the room: the party turns and walks home to Genêts, fading as it goes
            self.here = (self.here - dt / GOING_S).max(0.0);
            let go = crate::party::pace() * 0.8 * dt;
            let home = |p: &mut [f32; 2]| {
                let to = [p[0], crate::bay::GENETS[1] - 0.4];
                let d = crate::party::dist(*p, to).max(1e-4);
                let s = go.min(d);
                p[1] += (to[1] - p[1]) / d * s;
            };
            home(&mut self.guide);
            for w in &mut self.walkers {
                if w.state < 2 {
                    w.state = 0;
                    home(&mut w.at);
                }
            }
        } else {
            self.here += (1.0 - self.here) * (dt * 1.5).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_is_refused() {
        for junk in [
            "",
            "{}",
            "{\"w\":{\"r\":1,\"t\":1e999,\"m\":1,\"s\":1,\"p\":0}}",
            "{\"p\":{\"g\":[99999999,0],\"k\":[],\"a\":0,\"n\":0}}",
            "{\"p\":{\"g\":[0,0],\"k\":[[0,0,9]],\"a\":0,\"n\":0}}",
            "{\"moon\":\"x\"}",
            "{\"w\":{\"r\":1,\"t\":0.5,\"m\":1,\"s\":1,\"p\":0,\"l\":1,\"o\":200}}",
        ] {
            assert!(read(junk).is_none(), "{junk}");
        }
        let w = Msg::World(World {
            r: 2,
            t: 0.5,
            m: 3.0,
            s: 1,
            p: 0,
            l: 2.5,
            o: 5,
        });
        assert_eq!(read(&serde_json::to_string(&w).unwrap()), Some(w));
        assert_eq!(read("{\"moon\":40.0}"), Some(Msg::Moon(40.0 - MONTH)));
        assert_eq!(read("{\"on\":9}"), None);
        assert_eq!(rules(bits(&[true, false, true])), [true, false, true]);
    }
}
