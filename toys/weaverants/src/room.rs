//! The room round one big screen (toy-kit `together_screen.rs`): the screen keeps the nest, and every phone
//! is one ant in it. What goes over the line, all of it checked on the way in:
//!
//! - a pad to the screen, as its finger moves (at most eight a second, and once a second while held, so a
//!   lost message is soon made good): `{"e":0.62}`, how hard its ant pulls, 0 let go .. 1;
//! - the screen to every pad, five times a second: the seam (`g` closed 0..1, `st` stage, `m` moving, `t`
//!   pull against spring, `k` silk, `r` rain, `n` nests built, `h` the chord the music is on) and each
//!   pad's own part by seat in `s`: its ant's number `a`, its place `i` in its chain, how many must grip to
//!   reach `q`, and the chain's grips front first `c` ("1" gripping, "0" not).
//!
//! A pad not heard from for four seconds lets go. A phone that comes gets an ant at once, the lowest free
//! number; one that goes, its ant walks off up the leaf with its number and the colony closes up behind it.

use crate::sim::{Nest, Stage, Who};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toy_kit::together::{Line, MOST_TEXT};

/// Sends a second, the screen's and a pad's at most.
const WORLD_HZ: f64 = 5.0;
const PAD_HZ: f64 = 8.0;
/// A pad unheard this long lets go.
const DEAF: f64 = 4.0;

/// A pad's word to the screen.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Pull {
    #[serde(default)]
    pub e: f32,
}

/// One pad's own part.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    #[serde(default)]
    pub a: u8,
    #[serde(default)]
    pub i: u8,
    #[serde(default)]
    pub q: u8,
    #[serde(default)]
    pub c: String,
}

/// The screen's word to the pads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct World {
    #[serde(default)]
    pub g: f32,
    #[serde(default)]
    pub st: u8,
    #[serde(default)]
    pub m: i8,
    #[serde(default)]
    pub t: f32,
    #[serde(default)]
    pub k: f32,
    #[serde(default)]
    pub r: f32,
    #[serde(default)]
    pub n: u32,
    #[serde(default)]
    pub h: u8,
    #[serde(default)]
    pub s: BTreeMap<String, Mine>,
}

impl World {
    /// A world read off the line: anything out of range made safe (None: not ours at all).
    pub fn read(text: &str) -> Option<World> {
        if text.len() > MOST_TEXT {
            return None;
        }
        let mut w: World = serde_json::from_str(text).ok()?;
        let unit = |x: f32| {
            if x.is_finite() {
                x.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        w.g = unit(w.g);
        w.k = unit(w.k);
        w.r = unit(w.r);
        w.t = if w.t.is_finite() {
            w.t.clamp(0.0, 4.0)
        } else {
            0.0
        };
        w.m = w.m.clamp(-1, 1);
        w.st = w.st.min(4);
        w.h %= 8;
        w.s.retain(|k, _| k.len() <= 3);
        for m in w.s.values_mut() {
            m.a = m.a.min(99);
            m.q = m.q.clamp(1, 7);
            // (only the digits kept first, so the string is ASCII before it is cut)
            m.c.retain(|ch| ch == '0' || ch == '1');
            m.c.truncate(7);
            m.i = m.i.min(6);
        }
        Some(w)
    }
}

/// The screen's side.
#[derive(Default)]
pub struct Screen {
    /// Each pad's ant number, by seat, and when it was last heard.
    pub ants: BTreeMap<u8, u8>,
    /// The numbers of ants whose phones went lately (seat, number, when), while they walk off.
    pub gone: Vec<(u8, u8, f64)>,
    heard: BTreeMap<u8, f64>,
    sent: f64,
}

impl Screen {
    /// Who came and went, what the pads said, and the world sent back now and then.
    pub fn tick(&mut self, line: &mut Line, nest: &mut Nest, chord: u8, now: f64) {
        let _ = line.take_news();
        // (who is here is read from the line itself each time, so a missed word can't leave a ghost)
        let pads: Vec<u8> = line.pads().take(16).collect();
        let gone: Vec<u8> = self
            .ants
            .keys()
            .copied()
            .filter(|s| !pads.contains(s))
            .collect();
        self.gone
            .retain(|g| now - g.2 < f64::from(crate::sim::GO_FOR) && now >= g.2);
        for s in gone {
            if let Some(n) = self.ants.get(&s).copied() {
                if self.gone.len() >= 16 {
                    self.gone.remove(0);
                }
                self.gone.push((s, n, now));
            }
            self.ants.remove(&s);
            self.heard.remove(&s);
            nest.leave(Who::Pad(s));
        }
        for &s in &pads {
            if !self.ants.contains_key(&s) {
                let n = (1..=99u8)
                    .find(|n| {
                        !self.ants.values().any(|a| a == n) && !self.gone.iter().any(|g| g.1 == *n)
                    })
                    .unwrap_or(99);
                self.ants.insert(s, n);
                self.heard.insert(s, now);
                nest.join(Who::Pad(s));
            }
        }
        for m in line.take() {
            if !self.ants.contains_key(&m.from) || m.text.len() > 64 {
                continue;
            }
            if let Ok(p) = serde_json::from_str::<Pull>(&m.text) {
                nest.want(Who::Pad(m.from), p.e);
                self.heard.insert(m.from, now);
            }
        }
        for (&s, &t) in &self.heard {
            if now - t > DEAF || now < t - 1.0 {
                nest.want(Who::Pad(s), 0.0);
            }
        }
        if now - self.sent >= 1.0 / WORLD_HZ || now < self.sent {
            self.sent = now;
            let w = self.world(nest, chord);
            if let Ok(text) = serde_json::to_string(&w) {
                line.send(text);
            }
        }
    }

    /// The world as the pads are told it.
    pub fn world(&self, nest: &Nest, chord: u8) -> World {
        let mut s = BTreeMap::new();
        for (&seat, &a) in &self.ants {
            let Some((ci, k)) = nest.find(Who::Pad(seat)) else {
                continue;
            };
            let c = &nest.chains[ci];
            let grips: String = c
                .ants
                .iter()
                .take(7)
                .map(|a| if a.grips() { '1' } else { '0' })
                .collect();
            s.insert(
                seat.to_string(),
                Mine {
                    a,
                    i: k.min(6) as u8,
                    q: nest.need().clamp(1, 7) as u8,
                    c: grips,
                },
            );
        }
        let r2 = |x: f32| (x * 100.0).round() / 100.0;
        World {
            g: r2(nest.progress()),
            st: nest.stage.code(),
            m: nest.moving(),
            t: r2(nest.tension.clamp(0.0, 4.0)),
            k: r2(nest.silk),
            r: r2(nest.rain()),
            n: nest.built,
            h: chord % 8,
            s,
        }
    }
}

/// A pad's side: what it last heard, and what it last said.
#[derive(Default)]
pub struct Pad {
    pub world: Option<World>,
    /// When the screen was last heard (seconds).
    pub heard: f64,
    said: f32,
    said_at: f64,
    /// Our own part as last heard (kept when the room has gone, so the phone still shows its own ant).
    pub kept: Option<Mine>,
}

impl Pad {
    /// What came from the screen, and our ant's pull said when it changed (or now and then while held).
    pub fn tick(&mut self, line: &mut Line, effort: f32, now: f64) {
        let _ = line.take_news();
        let screen = line.screen();
        for m in line.take() {
            if screen != Some(m.from) {
                continue;
            }
            if let Some(w) = World::read(&m.text) {
                if let Some(mine) = line.me().and_then(|me| w.s.get(&me.to_string())) {
                    self.kept = Some(mine.clone());
                }
                self.world = Some(w);
                self.heard = now;
            }
        }
        let e = if effort.is_finite() {
            effort.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let since = now - self.said_at;
        let changed = (e - self.said).abs() > 0.04 || (e == 0.0) != (self.said == 0.0);
        let due = (changed && since >= 1.0 / PAD_HZ) || (e > 0.0 && since >= 1.0) || since < 0.0;
        if due && screen.is_some() {
            let e2 = (e * 100.0).round() / 100.0;
            line.send(format!("{{\"e\":{e2}}}"));
            self.said = e;
            self.said_at = now;
        }
    }

    /// Whether the screen has been quiet a while.
    pub fn away(&self, line: &Line, now: f64) -> bool {
        line.screen().is_none() || now - self.heard > 2.5
    }

    /// Our own part, if the screen has given us one.
    pub fn mine(&self, line: &Line) -> Option<&Mine> {
        let me = line.me()?;
        self.world.as_ref()?.s.get(&me.to_string())
    }
}

/// The stage a world names.
pub fn stage_of(code: u8) -> Stage {
    match code {
        1 => Stage::Weave,
        2 => Stage::Shift(0.0),
        3 => Stage::Done(0.0),
        4 => Stage::Rain(0.0),
        _ => Stage::Pull,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_from_the_line_is_made_safe() {
        assert!(World::read("not json").is_none());
        let w = World::read(
            r#"{"g":7,"t":-3,"st":99,"h":250,"s":{"3":{"a":200,"c":"11x0123456789","q":0}}}"#,
        )
        .expect("read");
        assert_eq!(w.g, 1.0);
        assert_eq!(w.t, 0.0);
        assert_eq!(w.st, 4);
        let m = &w.s["3"];
        assert_eq!(m.c, "1101");
        assert_eq!(m.q, 1);
    }

    #[test]
    fn a_full_room_fits_one_message() {
        let mut nest = Nest::new(9, 1);
        let mut sc = Screen::default();
        for s in 1..16u8 {
            sc.ants.insert(s, s);
            nest.join(Who::Pad(s));
        }
        let text = serde_json::to_string(&sc.world(&nest, 3)).expect("json");
        assert!(text.len() <= MOST_TEXT, "{} bytes", text.len());
    }

    #[test]
    fn a_phone_that_goes_walks_off_and_is_soon_gone() {
        let mut n = crate::sim::Nest::new(7, 5);
        n.join(Who::Pad(3));
        n.leave(Who::Pad(3));
        assert!(n.find(Who::Pad(3)).is_none(), "out of the chains at once");
        assert_eq!(n.going.len(), 1, "but still seen walking off");
        assert!(!n.going[0].ant.grips());
        for _ in 0..(3 * 30) {
            n.step(1.0 / 30.0);
        }
        assert!(n.going.is_empty());
        // a crowd coming and going never grows it without bound
        for s in 0..200u8 {
            n.join(Who::Pad(s % 15));
            n.leave(Who::Pad(s % 15));
        }
        assert!(n.going.len() <= 16);
    }
}
