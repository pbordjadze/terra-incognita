//! What the phones say to each other, as short JSON texts: each phone its own figure (a hunter or the bird)
//! a few times a second and the moment it acts; the keeper the shared hunt (`W`) a few times a second and
//! whenever it turns. A switch turned on a friend's sheet goes to the keeper (`S`). Calls, cuts and chatter
//! travel as running counts, so a lost or doubled message loses or doubles nothing.
//!
//! Everything received is checked before it is used: numbers finite and in range, counts small steps,
//! a phase one of four. Anything else is dropped whole.

use crate::hunt::{Bird, Hunter, Phase, World, CHOPS, FAR, GAP};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BirdW {
    pub tr: i64,
    pub f: [f64; 2],
    pub t: [f64; 2],
    pub t0: f64,
    pub d: f64,
    pub c: u32,
    pub cl: bool,
    pub h: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum Wire {
    /// A hunter: where, walking to, calls made and one held, smoke held, cuts made.
    #[serde(rename = "h")]
    H {
        x: f64,
        to: f64,
        c: u32,
        cl: bool,
        sm: bool,
        ch: u32,
    },
    /// A friend's bird.
    #[serde(rename = "b")]
    B { b: BirdW },
    /// The keeper's hunt: trail, clock, phase and its start, nest, smoke, cuts, bees' anger, combs today
    /// and best, the rules, the reserve's bird and its patience, and where the hunters lead.
    #[serde(rename = "w")]
    W {
        s: u32,
        c: f64,
        ph: u8,
        si: f64,
        n: i64,
        sm: f64,
        cu: u8,
        an: f64,
        co: u8,
        be: u8,
        on: [bool; 3],
        pa: f64,
        b: BirdW,
        ld: f64,
    },
    /// A rule switched on a friend's sheet.
    #[serde(rename = "s")]
    S { i: u8, on: bool },
}

/// The longest a day's clock may run in a room (a week of days): past it, junk.
const LONG: f64 = 1.0e7;

fn place(x: f64) -> bool {
    x.is_finite() && x.abs() <= FAR
}

fn spot(p: [f64; 2]) -> bool {
    place(p[0]) && p[1].is_finite() && (-5.0..=60.0).contains(&p[1])
}

fn moment(t: f64) -> bool {
    t.is_finite() && (-1.0e3..=LONG).contains(&t)
}

impl BirdW {
    pub fn of(b: &Bird) -> BirdW {
        BirdW {
            tr: b.tree,
            f: b.from,
            t: b.to,
            t0: b.t0,
            d: b.dur,
            c: b.chats,
            cl: b.chatting,
            h: b.here,
        }
    }

    pub fn ok(&self) -> bool {
        spot(self.f)
            && spot(self.t)
            && moment(self.t0)
            && self.d.is_finite()
            && (0.05..=6.0).contains(&self.d)
            && (self.tr as f64).abs() <= FAR / GAP + 2.0
    }

    pub fn bird(&self) -> Bird {
        Bird {
            tree: self.tr,
            from: self.f,
            to: self.t,
            t0: self.t0,
            dur: self.d,
            chats: self.c,
            chatting: self.cl,
            here: self.h,
        }
    }
}

impl Wire {
    pub fn hunter(h: &Hunter) -> Wire {
        Wire::H {
            x: h.x,
            to: h.to,
            c: h.calls,
            cl: h.calling,
            sm: h.smoking,
            ch: h.chops,
        }
    }

    pub fn world(w: &World, lead: f64) -> Wire {
        Wire::W {
            s: w.seed,
            c: w.clock,
            ph: w.phase.code(),
            si: w.since,
            n: w.nest,
            sm: w.smoke,
            cu: w.chops,
            an: w.angry,
            co: w.combs,
            be: w.best,
            on: w.on,
            pa: w.patience,
            b: BirdW::of(&w.bird),
            ld: if place(lead) { lead } else { 0.0 },
        }
    }

    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A received text, if it is one of ours and every number in it is sane.
    pub fn read(text: &str) -> Option<Wire> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        let w: Wire = serde_json::from_str(text).ok()?;
        w.ok().then_some(w)
    }

    fn ok(&self) -> bool {
        match self {
            Wire::H { x, to, .. } => place(*x) && place(*to),
            Wire::B { b } => b.ok(),
            Wire::W {
                c,
                ph,
                si,
                n,
                sm,
                cu,
                an,
                co,
                be,
                pa,
                b,
                ld,
                ..
            } => {
                moment(*c)
                    && *ph <= 3
                    && moment(*si)
                    && (*n as f64).abs() <= FAR / GAP + 2.0
                    && sm.is_finite()
                    && (0.0..=1.0).contains(sm)
                    && *cu <= CHOPS
                    && (an.is_finite() && *an >= -1.0e3 && *an <= LONG)
                    && *co <= 99
                    && *be <= 99
                    && pa.is_finite()
                    && (0.0..=1.0).contains(pa)
                    && b.ok()
                    && place(*ld)
            }
            Wire::S { i, .. } => (*i as usize) < crate::hunt::RULES.len(),
        }
    }

    /// The keeper's hunt laid over `w` (the clock is the caller's to ease).
    pub fn adopt(&self, w: &mut World) -> bool {
        let Wire::W {
            s,
            ph,
            si,
            n,
            sm,
            cu,
            an,
            co,
            be,
            on,
            pa,
            b,
            ..
        } = *self
        else {
            return false;
        };
        w.seed = s;
        w.phase = Phase::from_code(ph);
        w.since = si;
        w.nest = n;
        w.smoke = sm;
        w.chops = cu;
        w.angry = an;
        w.combs = co;
        w.best = be;
        w.on = on;
        w.patience = pa;
        w.bird = b.bird();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_junk() {
        let w = World::new(7);
        let t = Wire::world(&w, 3.0).text();
        assert!(t.len() < 600, "{}", t.len());
        assert!(Wire::read(&t).is_some());
        let h = Wire::hunter(&Hunter::at(2.0)).text();
        assert!(Wire::read(&h).is_some());
        for junk in [
            "",
            "{}",
            "ping",
            r#"{"k":"h","x":1e999,"to":0,"c":0,"cl":false,"sm":false,"ch":0}"#,
            r#"{"k":"h","x":1e9,"to":0,"c":0,"cl":false,"sm":false,"ch":0}"#,
            r#"{"k":"s","i":9,"on":true}"#,
            r#"{"k":"b","b":{"tr":0,"f":[0,0],"t":[0,99],"t0":0,"d":1,"c":0,"cl":false,"h":true}}"#,
        ] {
            assert!(Wire::read(junk).is_none(), "{junk}");
        }
        let bad = t.replace("\"ph\":0", "\"ph\":7");
        assert!(Wire::read(&bad).is_none());
    }
}
