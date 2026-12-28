//! What friends on their own phones tell each other (`ctx.together`), as small JSON:
//!
//! - `{"w":{"r":3,"t":0.41,"m":12.7,"s":1,"p":0}}` from the keeper, twice a second: the tide's round, how far
//!   through its flood, the moon's age (days), the bay's seed (the channels), the round's part.
//! - `{"p":{"g":[-150,2210],"k":[[-140,2150,0],...],"a":7,"n":3}}` from each, five times a second and at a
//!   touch: their guide and walkers (metres; a walker's state 0 walking, 1 stuck, 2 across, 3 turned back,
//!   4 gone), how many they have brought across in all, and how many times a finger has led (a new lead is
//!   heard).
//! - `{"moon":14.2}`: someone dragged the moon (the keeper takes it and tells the rest).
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
            let ok = w.t.is_finite() && w.m.is_finite() && w.p < 3;
            ok.then(|| {
                Msg::World(World {
                    t: w.t.clamp(0.0, 1.0),
                    m: w.m.rem_euclid(MONTH),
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
    }
}

/// A friend's party as last heard, eased toward on screen.
#[derive(Clone, Debug)]
pub struct Friend {
    pub seat: u8,
    pub guide: [f32; 2],
    pub shown: [f32; 2],
    pub walkers: Vec<([f32; 2], i32, [f32; 2])>,
    pub across: u32,
    pub leads: u32,
    /// how present they are (0 to 1: fading in as they come, out as they go), and whether going
    pub here: f32,
    pub going: bool,
    pub stride: f32,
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
        }
    }

    /// Takes their message; says whether a finger of theirs has newly led.
    pub fn hear(&mut self, p: &PartyMsg) -> bool {
        let Some(g) = km(p.g) else { return false };
        if self.walkers.is_empty() && self.here < 0.05 {
            self.shown = g;
        }
        self.guide = g;
        let old = std::mem::take(&mut self.walkers);
        for (i, w) in p.k.iter().enumerate() {
            if let Some(at) = km([w[0], w[1]]) {
                let shown = old.get(i).map(|o| o.2).unwrap_or(at);
                self.walkers.push((at, w[2], shown));
            }
        }
        self.across = self.across.max(p.a.min(10_000));
        let led = p.n != self.leads && p.n > 0;
        self.leads = p.n;
        led
    }

    /// Eases what is shown toward what was heard (lag hides as walking).
    pub fn ease(&mut self, dt: f32) {
        let k = (dt * 6.0).min(1.0);
        let before = self.shown;
        self.shown[0] += (self.guide[0] - self.shown[0]) * k;
        self.shown[1] += (self.guide[1] - self.shown[1]) * k;
        self.stride += crate::party::dist(before, self.shown) / 0.0016;
        for w in &mut self.walkers {
            w.2[0] += (w.0[0] - w.2[0]) * k;
            w.2[1] += (w.0[1] - w.2[1]) * k;
        }
        let want = if self.going { 0.0 } else { 1.0 };
        self.here += (want - self.here) * (dt * 1.5).min(1.0);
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
        ] {
            assert!(read(junk).is_none(), "{junk}");
        }
        let w = Msg::World(World {
            r: 2,
            t: 0.5,
            m: 3.0,
            s: 1,
            p: 0,
        });
        assert_eq!(read(&serde_json::to_string(&w).unwrap()), Some(w));
        assert_eq!(read("{\"moon\":40.0}"), Some(Msg::Moon(40.0 - MONTH)));
    }
}
