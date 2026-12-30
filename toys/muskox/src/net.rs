//! What the phones say to each other (`ctx.together`), as short JSON of whole numbers (centimetres,
//! milliradians, hundredths of a second), so the whole herd fits in one message.
//!
//! - `w` (the keeper, eight times a second): the world: the round, its phase and the pack's nerve, every ox's
//!   horns, charge (how far out, how far it means to go) and step, every wolf, every calf (where it is, where
//!   it is going, its fright), the events of the last second and a half (each played
//!   once by its number, on every phone), who holds which place, and the rules' switches.
//! - `a` (a player): turn my horns toward this bearing (null: let go).
//! - `c` (a player): charge at this point on the snow.
//! - `s` (a player): a rule switched (the keeper's world is everyone's, so the keeper turns it).
//! - `t` (a player, every two seconds): my clock (cs); the keeper answers `e` with it at once, to everyone,
//!   naming the seat, so that player knows how old the keeper's world is when it comes, and runs it on that far.
//!
//! Everything received is checked: lengths, ranges, finite numbers; anything else is dropped whole.

use crate::herd::{
    slot_angle, Calf, CalfState, Charge, Event, Kind, Phase, World, CALVES, KEPT, N,
};
use crate::wolves::{State, PACK};
use serde::{Deserialize, Serialize};

/// Seats that can play (`SEAT_SLOTS`).
pub const SEATS: usize = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "m")]
pub enum Msg {
    #[serde(rename = "w")]
    World(Snap),
    #[serde(rename = "a")]
    Aim { h: Option<i32> },
    #[serde(rename = "c")]
    Charge { x: i32, z: i32 },
    #[serde(rename = "s")]
    Switch { i: u8, on: bool },
    #[serde(rename = "t")]
    Clock { q: i32 },
    #[serde(rename = "e")]
    Echo { q: i32, s: u8 },
}

/// A clock sent for its echo wraps at this many hundredths of a second.
pub const CLOCK_WRAP: i32 = 1_000_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snap {
    /// The keeper's world clock (s).
    pub k: f64,
    pub r: u32,
    pub p: u8,
    /// Seconds into the phase (cs), the nerve (tenths).
    pub pt: i32,
    pub v: i32,
    pub o: Vec<[i32; 10]>,
    pub w: Vec<[i32; 10]>,
    pub c: Vec<[i32; 7]>,
    pub e: Vec<[i32; 5]>,
    /// Each seat: whether it is here, and how long since it came or went (cs).
    pub s: Vec<[i32; 2]>,
    /// The rules, a bit each.
    pub on: u8,
    /// The next event's number.
    pub n: u32,
}

const CM: f64 = 100.0;
const MR: f64 = 1000.0;
/// The largest distance (cm), angle (mrad) and time (cs) anyone believes.
const MOST_CM: i32 = 6000;
const MOST_MR: i32 = 7000;
const MOST_CS: i32 = 100_000;

fn cm(x: f64) -> i32 {
    (x * CM).round().clamp(-MOST_CM as f64, MOST_CM as f64) as i32
}
fn mr(x: f64) -> i32 {
    (x * MR).round().clamp(-MOST_MR as f64, MOST_MR as f64) as i32
}
fn pc(x: f64) -> i32 {
    (x * 100.0).round().clamp(-100.0, 100.0) as i32
}
fn cs(x: f64) -> i32 {
    (x * 100.0).round().clamp(-MOST_CS as f64, MOST_CS as f64) as i32
}

impl Msg {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A message from its text, if it is whole and in range.
    pub fn read(text: &str) -> Option<Msg> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        let m: Msg = serde_json::from_str(text).ok()?;
        let ok = match &m {
            Msg::World(s) => s.valid(),
            Msg::Aim { h } => h.is_none_or(|h| h.abs() <= MOST_MR),
            Msg::Charge { x, z } => x.abs() <= MOST_CM && z.abs() <= MOST_CM,
            Msg::Switch { i, .. } => (*i as usize) < 3,
            Msg::Clock { q } => (0..CLOCK_WRAP).contains(q),
            Msg::Echo { q, s } => (0..CLOCK_WRAP).contains(q) && (*s as usize) < SEATS,
        };
        ok.then_some(m)
    }
}

/// Who holds a place: here or not, and the world's time it came or went.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seat {
    pub here: bool,
    pub at: f64,
}

impl Snap {
    pub fn of(w: &World, seats: &[Seat; SEATS]) -> Snap {
        let o = (0..N)
            .map(|k| {
                let x = &w.oxen[k];
                let a = slot_angle(k);
                [
                    mr(crate::herd::turn(a, x.face)),
                    cm(x.out),
                    mr(crate::herd::turn(a, x.dir)),
                    x.charge.code() as i32,
                    pc(x.cover),
                    pc(x.hook),
                    pc(x.graze),
                    cm(x.stray[0]),
                    cm(x.stray[1]),
                    cm(x.reach),
                ]
            })
            .collect();
        let wv = w
            .pack
            .w
            .iter()
            .map(|f| {
                [
                    cm(f.at[0]),
                    cm(f.at[1]),
                    mr(f.head.rem_euclid(std::f64::consts::TAU)),
                    cm(f.speed),
                    f.state.code() as i32,
                    cs(f.t),
                    f.target as i32,
                    if f.dir > 0.0 { 1 } else { -1 },
                    cm(f.orbit),
                    pc(f.tumble),
                ]
            })
            .collect();
        let c = w
            .calves
            .iter()
            .map(|c| {
                let st = match c.state {
                    CalfState::Inside => 0,
                    CalfState::Bolting => 1,
                    CalfState::Gone => 2,
                };
                [
                    cm(c.at[0]),
                    cm(c.at[1]),
                    mr(c.face.rem_euclid(std::f64::consts::TAU)),
                    st,
                    cm(c.to[0]),
                    cm(c.to[1]),
                    pc(c.fright),
                ]
            })
            .collect();
        let newest = w.next_id;
        let e = w
            .events
            .iter()
            .filter(|e| newest.wrapping_sub(e.id) <= KEPT as u32)
            .map(|e| {
                [
                    e.id as i32,
                    e.kind.code() as i32,
                    cm(e.at[0]),
                    cm(e.at[1]),
                    e.slot as i32,
                ]
            })
            .collect();
        let s = seats
            .iter()
            .map(|s| [s.here as i32, cs((w.t - s.at).max(0.0))])
            .collect();
        let on =
            w.on.iter()
                .enumerate()
                .fold(0u8, |b, (i, on)| b | ((*on as u8) << i));
        Snap {
            k: w.t,
            r: w.round,
            p: w.phase.code(),
            pt: cs(w.pt),
            v: (w.nerve * 10.0).round().clamp(0.0, 1000.0) as i32,
            o,
            w: wv,
            c,
            e,
            s,
            on,
            n: w.next_id,
        }
    }

    fn valid(&self) -> bool {
        self.k.is_finite()
            && self.k.abs() < 1.0e7
            && self.p <= 3
            && (0..=MOST_CS).contains(&self.pt)
            && (0..=1000).contains(&self.v)
            && self.o.len() == N
            && self.w.len() == PACK
            && self.c.len() == CALVES
            && self.e.len() <= KEPT
            && self.s.len() == SEATS
            && self.n < 1 << 30
            && self.o.iter().all(ox_ok)
            && self.w.iter().all(wolf_ok)
            && self.c.iter().all(calf_ok)
            && self.e.iter().all(event_ok)
            && self
                .s
                .iter()
                .all(|s| (0..=1).contains(&s[0]) && (0..=MOST_CS).contains(&s[1]))
    }

    /// The keeper's world laid onto this phone's (the rng and the touches stay this phone's own).
    pub fn apply(&self, w: &mut World, seats: &mut [Seat; SEATS]) {
        w.t = self.k;
        w.round = self.r;
        w.phase = Phase::from_code(self.p);
        w.pt = self.pt as f64 / 100.0;
        w.nerve = self.v as f64 / 10.0;
        for (k, o) in self.o.iter().enumerate() {
            let a = slot_angle(k);
            let x = &mut w.oxen[k];
            x.face = a + o[0] as f64 / MR;
            x.aim = x.face;
            x.out = o[1] as f64 / CM;
            x.dir = a + o[2] as f64 / MR;
            x.charge = Charge::from_code(o[3] as u8);
            x.cover = o[4] as f64 / 100.0;
            x.hook = o[5] as f64 / 100.0;
            x.graze = o[6] as f64 / 100.0;
            x.stray = [o[7] as f64 / CM, o[8] as f64 / CM];
            x.reach = o[9] as f64 / CM;
        }
        for (f, v) in w.pack.w.iter_mut().zip(&self.w) {
            f.at = [v[0] as f64 / CM, v[1] as f64 / CM];
            f.head = v[2] as f64 / MR;
            f.speed = v[3] as f64 / CM;
            f.state = State::from_code(v[4] as u8);
            f.t = v[5] as f64 / 100.0;
            f.target = v[6] as u8;
            f.dir = v[7] as f64;
            f.orbit = v[8] as f64 / CM;
            f.tumble = v[9] as f64 / 100.0;
        }
        for (c, v) in w.calves.iter_mut().zip(&self.c) {
            apply_calf(c, v);
        }
        w.events.clear();
        for e in &self.e {
            if let Some(kind) = Kind::from_code(e[1] as u8) {
                w.events.push(Event {
                    id: e[0] as u32,
                    kind,
                    at: [e[2] as f64 / CM, e[3] as f64 / CM],
                    slot: e[4] as u8,
                });
            }
        }
        w.next_id = self.n.max(1);
        for (s, v) in seats.iter_mut().zip(&self.s) {
            s.here = v[0] == 1;
            s.at = self.k - v[1] as f64 / 100.0;
        }
        for (i, on) in w.on.iter_mut().enumerate() {
            *on = self.on & (1 << i) != 0;
        }
    }
}

fn ox_ok(o: &[i32; 10]) -> bool {
    o[0].abs() <= 3200
        && (0..=500).contains(&o[1])
        && o[2].abs() <= 3200
        && (0..=3).contains(&o[3])
        && o[4..7].iter().all(|v| v.abs() <= 100)
        && o[7].abs() <= 400
        && o[8].abs() <= 400
        && (0..=500).contains(&o[9])
}

fn wolf_ok(w: &[i32; 10]) -> bool {
    w[0].abs() <= MOST_CM
        && w[1].abs() <= MOST_CM
        && (0..=MOST_MR).contains(&w[2])
        && (0..=2000).contains(&w[3])
        && (State::from_code(w[4] as u8).code() as i32 == w[4])
        && w[5].abs() <= MOST_CS
        && (0..N as i32).contains(&w[6])
        && w[7].abs() == 1
        && (300..=1200).contains(&w[8])
        && (0..=100).contains(&w[9])
}

fn calf_ok(c: &[i32; 7]) -> bool {
    c[0].abs() <= MOST_CM
        && c[1].abs() <= MOST_CM
        && (0..=MOST_MR).contains(&c[2])
        && (0..=2).contains(&c[3])
        && c[4].abs() <= MOST_CM
        && c[5].abs() <= MOST_CM
        && (0..=100).contains(&c[6])
}

fn event_ok(e: &[i32; 5]) -> bool {
    e[0] > 0
        && (0..=8).contains(&e[1])
        && Kind::from_code(e[1] as u8).is_some()
        && e[2].abs() <= MOST_CM
        && e[3].abs() <= MOST_CM
        && (0..=N as i32).contains(&e[4])
}

fn apply_calf(c: &mut Calf, v: &[i32; 7]) {
    c.at = [v[0] as f64 / CM, v[1] as f64 / CM];
    c.to = [v[4] as f64 / CM, v[5] as f64 / CM];
    c.fright = v[6] as f64 / 100.0;
    c.face = v[2] as f64 / MR;
    c.state = match v[3] {
        1 => CalfState::Bolting,
        2 => CalfState::Gone,
        _ => CalfState::Inside,
    };
}

pub fn to_cm(p: [f64; 2]) -> (i32, i32) {
    (cm(p[0]), cm(p[1]))
}
pub fn from_cm(x: i32, z: i32) -> [f64; 2] {
    [x as f64 / CM, z as f64 / CM]
}
pub fn to_mr(a: f64) -> i32 {
    mr(crate::herd::turn(0.0, a))
}
pub fn from_mr(a: i32) -> f64 {
    a as f64 / MR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_fits_and_comes_back_the_same() {
        let mut w = World::new(5);
        for _ in 0..1200 {
            w.step(1.0 / 60.0);
        }
        let seats = [Seat {
            here: true,
            at: 0.0,
        }; SEATS];
        let m = Msg::World(Snap::of(&w, &seats));
        let text = m.text();
        assert!(text.len() < 1000, "{} bytes", text.len());
        let back = Msg::read(&text).expect("read");
        let Msg::World(s) = back else { panic!() };
        let mut v = World::new(9);
        let mut st = [Seat::default(); SEATS];
        s.apply(&mut v, &mut st);
        assert_eq!(Snap::of(&v, &st), s);
    }

    #[test]
    fn junk_is_dropped() {
        for junk in [
            "",
            "{}",
            "{\"m\":\"a\",\"h\":99999999}",
            "{\"m\":\"c\",\"x\":1e400,\"z\":0}",
            "{\"m\":\"s\",\"i\":7,\"on\":true}",
            "{\"m\":\"t\",\"q\":-4}",
            "{\"m\":\"e\",\"q\":4,\"s\":9}",
            "{\"m\":\"w\",\"k\":0}",
            "[1,2]",
        ] {
            assert_eq!(Msg::read(junk), None, "{junk}");
        }
    }
}
