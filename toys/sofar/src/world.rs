//! The whales, their calls crossing the sea, and what each whale hears.
//!
//! The clock: each second here is two minutes of the real sea, so sound crosses 180 km of the chart a
//! second, as 1.5 km a second would in two minutes. The whales swim far faster than fin whales can (about
//! 9 km a second here, 270 km an hour), so a winter's search fits in two and a half minutes.
//!
//! A whale that hears a call answers it after `PAUSE` (an invented courtesy: real fin whales' answers are
//! not this regular). The wait between your call and its answer is the way there and back, so half of it,
//! less the pause, times the speed of sound, is how far away the answerer is: a ring round where you
//! called. Two rings from two places cross where it is (the SOFAR stations found a raft's charge so).

use crate::channel::{Field, Water};
use crate::sea;

/// Whales in a sea: the most who can play, one each.
pub const WHALES: usize = 4;
/// Sound's speed on the chart (km a second of the toy's clock).
pub const SOUND_KM_S: f64 = 1.5 * 120.0;
/// A whale's top speed (km a second of the clock).
pub const SWIM_KM_S: f64 = 9.0;
/// How long a whale waits before it answers (s).
pub const PAUSE: f64 = 1.5;
/// Close enough to meet; to see each other (km).
pub const MEET_KM: f64 = 35.0;
pub const SEE_KM: f64 = 160.0;
/// How long a ring stays (s), and how many are kept.
pub const RING_S: f64 = 50.0;
const RINGS: usize = 12;
/// A call is forgotten once its front is this far out (km).
const CALL_KM: f64 = 3200.0;
/// The noise a call must rise over (dB), with today's ships and without them, and how much a ship
/// within `SHIP_NEAR_KM` adds.
pub const NOISE_SHIPS: f64 = 86.0;
pub const NOISE_QUIET: f64 = 78.0;
pub const SHIP_NOISE: f64 = 8.0;
pub const SHIP_NEAR_KM: f64 = 120.0;

/// Who swims a whale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Empty,
    /// This phone's reader.
    Me,
    /// A friend on their own phone.
    Friend,
    /// The sea's own whale (the keeper's phone swims it).
    Ai,
}

#[derive(Clone, Copy, Debug)]
pub struct Whale {
    pub who: Who,
    pub pos: [f64; 2],
    /// Radians clockwise from north.
    pub heading: f64,
    pub speed: f64,
    /// A friend's last pose from the line, eased toward.
    pub target: [f64; 2],
    pub target_heading: f64,
    /// The sea whale's: where it last heard someone, and when it calls next.
    pub goal: Option<[f64; 2]>,
    pub next_call: f64,
    /// The tail's beat (radians).
    pub beat: f64,
}

impl Whale {
    pub const EMPTY: Whale = Whale {
        who: Who::Empty,
        pos: [0.0; 2],
        heading: 0.0,
        speed: 0.0,
        target: [0.0; 2],
        target_heading: 0.0,
        goal: None,
        next_call: 0.0,
        beat: 0.0,
    };

    pub fn at(who: Who, pos: [f64; 2], heading: f64) -> Whale {
        Whale {
            who,
            pos,
            heading,
            target: pos,
            target_heading: heading,
            ..Whale::EMPTY
        }
    }

    pub fn here(&self) -> bool {
        self.who != Who::Empty
    }
}

/// A call or an answer on its way out.
#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub id: u32,
    pub from: usize,
    pub at: [f64; 2],
    pub t0: f64,
    /// An answer's caller and the call it answers.
    pub answer: Option<(usize, u32)>,
    /// The whales whose hearing of it is done (bits).
    pub heard: u8,
}

impl Call {
    /// How far its front is out at `now` (km).
    pub fn front(&self, now: f64) -> f64 {
        ((now - self.t0) * SOUND_KM_S).max(0.0)
    }
}

/// A measured distance: a ring round where a call was made.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub at: [f64; 2],
    pub r: f64,
    pub born: f64,
    pub who: usize,
}

/// What happened in a step, for the sound, the picture and the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// This phone's whale called (or answered).
    Called { answer: bool },
    /// This phone's whale heard a call: whose, how far it came, how loud (dB), from which side (radians
    /// from the whale's heading), whether it was an answer.
    Heard {
        from: usize,
        km: f64,
        db: f64,
        side: f64,
        answer: bool,
        at: [f64; 2],
        t0: f64,
    },
    /// A ring was drawn.
    Ring { who: usize },
    /// A call went out from a whale this phone keeps (to send).
    Sent { call: usize },
}

/// The sea's shared state that each phone keeps a copy of.
pub struct World {
    pub whales: [Whale; WHALES],
    pub me: usize,
    pub calls: Vec<Call>,
    pub rings: Vec<Ring>,
    /// (when, who answers, the caller, the call)
    pending: Vec<(f64, usize, usize, u32)>,
    /// Calls seen lately, by (from, id), so a duplicate from the line is dropped.
    seen: Vec<(usize, u32)>,
    pub next_id: u32,
    /// The id's high bits: this phone's seat, so two phones' sea whales never share an id.
    pub id_base: u32,
    pub now: f64,
    pub water: Water,
    pub ships_on: bool,
    reach: [Vec<f32>; 4],
    pub fields: Vec<Field>,
    pub evs: Vec<Ev>,
}

/// A bearing (radians clockwise from north) from `a` to `b`.
pub fn bearing(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).atan2(b[1] - a[1])
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// An angle brought to -π..π.
pub fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

impl World {
    pub fn new(fields: Vec<Field>) -> World {
        let reach =
            [0, 1, 2, 3].map(|i| fields.get(i).map(|f| f.level.clone()).unwrap_or_default());
        World {
            whales: [Whale::EMPTY; WHALES],
            me: 0,
            calls: Vec::new(),
            rings: Vec::new(),
            pending: Vec::new(),
            seen: Vec::new(),
            next_id: 1,
            id_base: 0,
            now: 0.0,
            water: Water::ALL,
            ships_on: true,
            reach,
            fields,
            evs: Vec::new(),
        }
    }

    /// A water's rays, traced later than the rest (`Toy::warm`).
    pub fn put_field(&mut self, i: usize, f: Field) {
        if i < 4 {
            self.reach[i] = f.level.clone();
            while self.fields.len() <= i {
                self.fields.push(Field {
                    cells: Vec::new(),
                    level: Vec::new(),
                });
            }
            self.fields[i] = f;
        }
    }

    pub fn mine(&self) -> &Whale {
        &self.whales[self.me]
    }

    /// The noise at a listener (dB): the sea's, more by a passing ship.
    pub fn noise_at(&self, p: [f64; 2]) -> f64 {
        if !self.ships_on {
            return NOISE_QUIET;
        }
        let near = crate::ships::near(self.now, p) < SHIP_NEAR_KM;
        NOISE_SHIPS + if near { SHIP_NOISE } else { 0.0 }
    }

    /// The level (dB) of a call heard `km` away, in this water.
    pub fn level(&self, km: f64) -> f64 {
        let l = &self.reach[self.water.index()];
        if l.is_empty() || !km.is_finite() {
            return 0.0;
        }
        let i = ((km.max(0.0) / crate::channel::RANGE_KM) * l.len() as f64) as usize;
        l.get(i).copied().unwrap_or(0.0) as f64
    }

    /// Makes a call from whale `w` now (an answer to `answer`'s call if given), noting it to be sent.
    pub fn call(&mut self, w: usize, answer: Option<(usize, u32)>) {
        if w >= WHALES || !self.whales[w].here() {
            return;
        }
        let id = self.id_base | (self.next_id & 0x00FF_FFFF);
        self.next_id = self.next_id.wrapping_add(1);
        let c = Call {
            id,
            from: w,
            at: self.whales[w].pos,
            t0: self.now,
            answer,
            heard: 1 << w,
        };
        self.remember(w, id);
        self.calls.push(c);
        if self.calls.len() > 48 {
            self.calls.remove(0);
        }
        if w == self.me {
            self.evs.push(Ev::Called {
                answer: answer.is_some(),
            });
        }
        self.evs.push(Ev::Sent {
            call: self.calls.len() - 1,
        });
    }

    fn remember(&mut self, from: usize, id: u32) {
        self.seen.push((from, id));
        if self.seen.len() > 96 {
            self.seen.remove(0);
        }
    }

    /// A call from the line: dropped if seen, from this phone's own whales, or out of reason.
    pub fn take_call(&mut self, c: Call, keeps: &dyn Fn(usize) -> bool) {
        let fine = c.from < WHALES
            && c.at.iter().all(|v| v.is_finite() && v.abs() < 4000.0)
            && c.t0.is_finite()
            && c.t0 > self.now - 25.0
            && c.t0 < self.now + 5.0
            && c.answer.is_none_or(|(to, _)| to < WHALES);
        if !fine || keeps(c.from) || self.seen.contains(&(c.from, c.id)) {
            return;
        }
        self.remember(c.from, c.id);
        self.calls.push(Call {
            heard: 1 << c.from,
            ..c
        });
        if self.calls.len() > 48 {
            self.calls.remove(0);
        }
    }

    /// The hearing of every call by the whales this phone keeps (`keeps`), the answers they owe, and the
    /// rings this phone's whale measures.
    pub fn hear(&mut self, keeps: &dyn Fn(usize) -> bool) {
        let now = self.now;
        // answers due
        let mut due = Vec::new();
        self.pending.retain(|p| {
            if p.0 <= now {
                due.push(*p);
                false
            } else {
                true
            }
        });
        for (_, w, to, of) in due {
            if self.whales[w].here() && keeps(w) {
                self.call(w, Some((to, of)));
            }
        }
        for ci in 0..self.calls.len() {
            for w in 0..WHALES {
                let c = self.calls[ci];
                if c.heard & (1 << w) != 0 || !self.whales[w].here() {
                    continue;
                }
                let km = dist(c.at, self.whales[w].pos);
                if c.front(now) < km {
                    continue;
                }
                // (passed, whoever swims the whale: one taken over later doesn't hear it again)
                self.calls[ci].heard |= 1 << w;
                if !keeps(w) {
                    continue;
                }
                let db = self.level(km);
                if db < self.noise_at(self.whales[w].pos) {
                    continue;
                }
                self.heard(w, c, km, db);
            }
        }
        self.calls.retain(|c| c.front(now) < CALL_KM);
        self.rings.retain(|r| now - r.born < RING_S);
    }

    fn heard(&mut self, w: usize, c: Call, km: f64, db: f64) {
        let now = self.now;
        if w == self.me {
            let side = wrap(bearing(self.whales[w].pos, c.at) - self.whales[w].heading);
            self.evs.push(Ev::Heard {
                from: c.from,
                km,
                db,
                side,
                answer: c.answer.is_some(),
                at: c.at,
                t0: c.t0,
            });
        }
        match c.answer {
            None => {
                // answer it, once
                if !self
                    .pending
                    .iter()
                    .any(|p| p.1 == w && p.2 == c.from && p.3 == c.id)
                {
                    self.pending.push((now + PAUSE, w, c.from, c.id));
                }
                if self.whales[w].who == Who::Ai {
                    self.whales[w].goal = Some(c.at);
                }
            }
            Some((to, of)) if to == w && w == self.me => self.ring(c, of),
            Some(_) => {
                if self.whales[w].who == Who::Ai {
                    self.whales[w].goal = Some(c.at);
                }
            }
        }
    }

    /// The answer `c` to this whale's call `of`: the wait, less the pause, halved, as a distance.
    fn ring(&mut self, c: Call, of: u32) {
        let me = self.me;
        let Some(mine) = self
            .calls
            .iter()
            .find(|k| k.from == me && k.id == of && k.answer.is_none())
            .copied()
        else {
            return;
        };
        let r = ((self.now - mine.t0 - PAUSE) * 0.5 * SOUND_KM_S).max(1.0);
        self.rings
            .retain(|k| !(k.who == c.from && dist(k.at, mine.at) < 1.0));
        if self.rings.len() >= RINGS {
            self.rings.remove(0);
        }
        self.rings.push(Ring {
            at: mine.at,
            r,
            born: self.now,
            who: c.from,
        });
        self.evs.push(Ev::Ring { who: c.from });
    }

    /// Forgets the sea's calls and rings (a new winter, or a new room).
    pub fn quiet(&mut self) {
        self.calls.clear();
        self.rings.clear();
        self.pending.clear();
    }
}

/// Swims a whale `dt` on: forward at its speed, stopping at the shallows (a sea whale turns away).
pub fn swim(w: &mut Whale, dt: f64) {
    let f = [w.heading.sin(), w.heading.cos()];
    let next = [
        w.pos[0] + f[0] * w.speed * dt,
        w.pos[1] + f[1] * w.speed * dt,
    ];
    if sea::open(next) {
        w.pos = next;
    } else {
        // slide along the shore: try each way a little off the heading
        for turn in [0.5f64, -0.5, 1.1, -1.1] {
            let h = w.heading + turn;
            let p = [
                w.pos[0] + h.sin() * w.speed * dt * 0.6,
                w.pos[1] + h.cos() * w.speed * dt * 0.6,
            ];
            if sea::open(p) {
                w.pos = p;
                if w.who == Who::Ai {
                    w.heading = h;
                }
                break;
            }
        }
    }
    w.beat += dt * (2.0 + 5.0 * w.speed / SWIM_KM_S);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channel::Field;

    fn world() -> World {
        let fields = (0..4).map(|i| Field::trace(Water::of(i))).collect();
        let mut w = World::new(fields);
        w.ships_on = false;
        w.whales[0] = Whale::at(Who::Me, [0.0, -300.0], 0.0);
        w.whales[1] = Whale::at(Who::Ai, [500.0, -300.0], 0.0);
        w
    }

    #[test]
    fn the_wait_measures_the_distance() {
        let mut w = world();
        w.call(0, None);
        let keeps = |_| true;
        for _ in 0..(12.0 / 0.02) as usize {
            w.now += 0.02;
            w.hear(&keeps);
        }
        let r = w.rings.first().expect("a ring");
        assert!((r.r - 500.0).abs() < 10.0, "ring {}", r.r);
    }

    #[test]
    fn junk_from_the_line_is_dropped() {
        let mut w = world();
        let junk = Call {
            id: 7,
            from: 9,
            at: [f64::NAN, 0.0],
            t0: 0.0,
            answer: None,
            heard: 0,
        };
        w.take_call(junk, &|_| false);
        w.take_call(
            Call {
                from: 1,
                at: [1e9, 0.0],
                ..junk
            },
            &|_| false,
        );
        assert!(w.calls.is_empty());
    }
}
