//! What the phones say to each other (`ctx.together`), as JSON of our own:
//!
//! - `{"k":"w","n":7}`: my frog began call number 7 (a finger came down); everyone hears its whine at once.
//! - `{"k":"e","n":7,"c":2}`: call 7 is finished, with two chucks (the finger let go).
//! - `{"k":"x"}`: my frog, in amplexus, kicked the foam.
//! - `{"k":"r","i":2,"v":false}`: a rule was switched off here (the room's world follows it).
//! - from the keeper only: `{"k":"a","s":3,"c":2}`, a frog no one plays called with two chucks; and a
//!   few times a second `{"k":"s",...}`, the world (`Snap`): the night's clock, each frog's mode, its
//!   age and nests, the females (whom each swims to, how far, from where on the bank) and the bat.
//!
//! A person's frog is the slot of their seat. Everything received is checked: unknown shapes, numbers
//! that aren't finite and out-of-range slots are dropped or clamped, and a snapshot's lists are cut to
//! what the pond holds, so nothing a friend sends can grow memory or panic.

use crate::pond::{Bat, Female, Mode, Phase, Pond, CLASP, NIGHT, RAIN, SLOTS};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Wire {
    #[serde(rename = "w")]
    Whine { n: u32 },
    #[serde(rename = "e")]
    End { n: u32, c: u8 },
    #[serde(rename = "x")]
    Kick,
    /// a rule switched on or off on one phone: the room's world follows it
    #[serde(rename = "r")]
    Rule { i: u8, v: bool },
    #[serde(rename = "a")]
    Ai { s: u8, c: u8 },
    #[serde(rename = "s")]
    Snap(Snap),
}

/// The keeper's world, small: `f` a frog a row (mode, age, nests), `q` a female a row (to, p, o), `b` the
/// bat (phase, age, to, caught) or empty.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Snap {
    pub n: u32,
    pub t: f64,
    pub f: Vec<[f64; 3]>,
    pub q: Vec<[f64; 3]>,
    pub b: Vec<f64>,
    pub h: f64,
    pub on: Vec<u8>,
}

impl Wire {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn read(text: &str) -> Option<Wire> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        serde_json::from_str(text).ok()
    }
}

fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// The keeper's world now, to send.
pub fn snap(p: &Pond, now: f64) -> Snap {
    Snap {
        n: p.night,
        t: r2(p.clock),
        f: p.frogs
            .iter()
            .map(|f| {
                [
                    f.mode.code() as f64,
                    r2((now - f.since).clamp(0.0, 99.0)),
                    f.nests as f64,
                ]
            })
            .collect(),
        q: p.females
            .iter()
            .map(|q| {
                let to = if q.to < SLOTS { q.to as f64 } else { -1.0 };
                [to, r2(q.p), r2(q.o)]
            })
            .collect(),
        b: p.bat
            .map(|b| {
                let ph = match b.phase {
                    Phase::Circle => 0.0,
                    Phase::Stalk => 1.0,
                    Phase::Leave => 2.0,
                };
                vec![ph, r2(b.age), b.to as f64, f64::from(u8::from(b.caught))]
            })
            .unwrap_or_default(),
        h: r2(p.hunger),
        on: p.on.iter().map(|o| u8::from(*o)).collect(),
    }
}

fn fin(x: f64, lo: f64, hi: f64) -> Option<f64> {
    x.is_finite().then(|| x.clamp(lo, hi))
}

/// A snapshot from the keeper laid over this phone's world (its own calls and ripples kept).
pub fn apply(p: &mut Pond, s: &Snap, now: f64) {
    let Some(t) = fin(s.t, 0.0, NIGHT + RAIN) else {
        return;
    };
    p.clock = t;
    p.night = s.n;
    if let Some(h) = fin(s.h, 0.0, 1000.0) {
        p.hunger = h;
    }
    for (f, row) in p.frogs.iter_mut().zip(s.f.iter().take(SLOTS)) {
        let (Some(m), Some(age), Some(n)) = (
            fin(row[0], 0.0, 3.0),
            fin(row[1], 0.0, 99.0),
            fin(row[2], 0.0, 9.0),
        ) else {
            continue;
        };
        let mode = Mode::from_code(m as u8);
        if mode != f.mode {
            f.mode = mode;
            if mode != Mode::Calling {
                f.call = None;
            }
        }
        // (a mode's age moves only if it's off by more than lag: so the foam's growth doesn't stutter)
        if ((now - f.since) - age).abs() > 0.5 || mode == Mode::Clasped && age < CLASP * 0.1 {
            f.since = now - age;
        }
        f.nests = n as u8;
    }
    p.females.clear();
    for row in s.q.iter().take(3) {
        let (Some(to), Some(pp), Some(o)) = (
            fin(row[0], -1.0, SLOTS as f64 - 1.0),
            fin(row[1], 0.0, 1.0),
            fin(row[2], 0.0, 1.0),
        ) else {
            continue;
        };
        p.females.push(Female {
            to: if to < 0.0 { usize::MAX } else { to as usize },
            p: pp,
            o,
            think: now + 1.0,
        });
    }
    p.bat = bat(&s.b);
    for (o, v) in p.on.iter_mut().zip(s.on.iter()) {
        *o = *v != 0;
    }
}

fn bat(b: &[f64]) -> Option<Bat> {
    if b.len() < 4 {
        return None;
    }
    let ph = fin(b[0], 0.0, 2.0)?;
    let age = fin(b[1], 0.0, 30.0)?;
    let to = fin(b[2], 0.0, SLOTS as f64 - 1.0)? as usize;
    let caught = fin(b[3], 0.0, 1.0)? > 0.5;
    let phase = match ph as u8 {
        0 => Phase::Circle,
        1 => Phase::Stalk,
        _ => Phase::Leave,
    };
    Some(Bat {
        phase,
        age,
        to,
        caught,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_and_round_trips() {
        for j in [
            "",
            "{",
            "{\"k\":\"s\",\"t\":NaN}",
            "{\"k\":\"q\"}",
            "{\"k\":\"a\",\"s\":300,\"c\":2}",
            "[1,2,3]",
            "{\"k\":\"e\",\"n\":-1,\"c\":2}",
        ] {
            let _ = Wire::read(j);
        }
        let mut p = Pond::new(1);
        p.females.push(Female {
            to: 2,
            p: 0.4,
            o: 0.3,
            think: 0.0,
        });
        let w = Wire::Snap(snap(&p, 3.0));
        let text = w.text();
        assert!(text.len() < 600, "{}", text.len());
        let Some(Wire::Snap(s)) = Wire::read(&text) else {
            panic!("{text}")
        };
        let mut q = Pond::new(2);
        apply(&mut q, &s, 3.0);
        assert_eq!(q.females.len(), 1);
        assert_eq!(q.females[0].to, 2);
        // a mangled snapshot: rows past the pond, wild numbers
        let bad = Snap {
            t: f64::INFINITY,
            ..Default::default()
        };
        apply(&mut q, &bad, 4.0);
        let worse = Snap {
            t: 3.0,
            f: vec![[9.0, -5.0, 1e9]; 40],
            q: vec![[77.0, 2.0, -3.0]; 40],
            b: vec![5.0, 1e12, 40.0, 3.0],
            ..Default::default()
        };
        apply(&mut q, &worse, 5.0);
        assert!(q.females.len() <= 3);
        assert!(q.bat.is_some_and(|b| b.to < SLOTS) || q.bat.is_none());
    }
}
