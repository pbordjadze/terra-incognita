//! The roost everyone shares: what passes between the people who have the toy open, and how.
//!
//! Everyone with the toy open stands in the one roost, each as one crane. Nothing else of a person is sent
//! or shown: no name, no words, no drawing; a crane's call, a dance move, a lift-off at dawn, and now and
//! then that they are still here. The keeper (the lowest seat, or the reader alone) holds the night for
//! everyone: once a second, its clock, which night it is, the roost's excitement and how many waves have
//! gone, in under a hundred bytes. Everyone else follows it, easing their
//! clock toward the keeper's rather than jumping (a jump only for a newcomer's first word, or a night
//! missed). Nothing is kept: when the last person leaves the night ends with them, and the next to open
//! the toy starts from the roost's own night.
//!
//! The line itself is a `Net` (the seam the kit's line plugs into); `Alone` is no one else. Everything
//! received is checked before it is used: its length, its kind, every number's range, the sender's place in
//! the world and the order of its messages (a replay is dropped), and each sender's rate (a flood is cut to
//! an honest person's pace). At most `MOST` others are drawn.
//!
//! The messages, JSON with a kind `k` and a sequence number `s`:
//! - `{"k":"c","s":7}` a call; `{"k":"d","s":8,"m":1}` a dance move (0 bow, 1 leap, 2 a stick tossed);
//!   `{"k":"l","s":9}` up and away at dawn; `{"k":"h","s":10}` still here.
//! - the keeper's `{"k":"w","s":51,"t":61250,"n":3,"e":96,"v":2}`: the night's clock (ms), which night,
//!   the excitement (0..255) and the waves gone.
//!
//! Rates: a person's own messages through a `Pacer` (two at once, then one every four seconds, so at most
//! two in any second and a quarter a second on average, a still-here included); the keeper's word once a
//! second on top.

use crate::roost::{Move, Rng, Roost, Who, CYCLE, DAWN_AT};
use serde::{Deserialize, Serialize};

/// The most other people drawn at once.
pub const MOST: usize = 64;
/// The longest message read (bytes).
pub const LONGEST: usize = 160;
/// The keeper's word, this often (s).
pub const SNAP_EVERY: f64 = 1.0;
/// A still-here when nothing else has been sent for this long (s).
pub const STILL_HERE: f64 = 5.0;
/// The most senders remembered (their order and rate).
const SEEN: usize = 256;

/// The line: the seam the kit's world line plugs into.
pub trait Net {
    /// my seat
    fn me(&self) -> u32;
    /// seats in the world, mine too
    fn here(&self) -> Vec<u32>;
    /// lowest seat (or alone)
    fn keeper(&self) -> bool;
    fn send(&mut self, text: String);
    /// (from seat, text)
    fn take(&mut self) -> Vec<(u32, String)>;
    /// Once an update, before the rest: the kit's line handed to a `Mailbox` (what was sent goes out, who is
    /// here and what came in). Nothing for a line of the toy's own (a harness's crowd).
    fn sync(&mut self, _line: &mut toy_kit::together::Line) {}
}

/// No one else: seat 0, the keeper, sending nowhere.
pub struct Alone;

impl Net for Alone {
    fn me(&self) -> u32 {
        0
    }
    fn here(&self) -> Vec<u32> {
        vec![0]
    }
    fn keeper(&self) -> bool {
        true
    }
    fn send(&mut self, _text: String) {}
    fn take(&mut self) -> Vec<(u32, String)> {
        Vec::new()
    }
}

/// The kit's world line (`toy_kit::together`, world mode): seat 0 of one, the keeper, while alone or while the
/// line is off (a build without the kit's `world` feature), so the toy plays alone as it always did.
impl Net for toy_kit::together::Mailbox {
    fn me(&self) -> u32 {
        toy_kit::together::Mailbox::me(self)
    }
    fn here(&self) -> Vec<u32> {
        toy_kit::together::Mailbox::here(self)
    }
    fn keeper(&self) -> bool {
        toy_kit::together::Mailbox::keeper(self)
    }
    fn send(&mut self, text: String) {
        toy_kit::together::Mailbox::send(self, text)
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        toy_kit::together::Mailbox::take(self)
    }
    fn sync(&mut self, line: &mut toy_kit::together::Line) {
        toy_kit::together::Mailbox::sync(self, line)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", deny_unknown_fields)]
pub enum Msg {
    #[serde(rename = "c")]
    Call { s: u32 },
    #[serde(rename = "d")]
    Dance { s: u32, m: u8 },
    #[serde(rename = "l")]
    Lift { s: u32 },
    #[serde(rename = "h")]
    Here { s: u32 },
    #[serde(rename = "w")]
    World {
        s: u32,
        t: u32,
        n: u32,
        e: u8,
        v: u16,
    },
}

impl Msg {
    pub fn seq(&self) -> u32 {
        match *self {
            Msg::Call { s }
            | Msg::Dance { s, .. }
            | Msg::Lift { s }
            | Msg::Here { s }
            | Msg::World { s, .. } => s,
        }
    }
}

pub fn encode(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// A message read and checked, or None: too long, not JSON, an unknown kind or field, a number out of range.
pub fn decode(text: &str) -> Option<Msg> {
    if text.len() > LONGEST {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match m {
        Msg::Dance { m, .. } => m <= 2,
        Msg::World { t, v, .. } => (t as f64) < CYCLE * 1000.0 && v <= 200,
        _ => true,
    };
    ok.then_some(m)
}

/// The keeper's word, as the roost reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub t: f64,
    pub night: u32,
    pub excite: f32,
    pub waves: u32,
}

impl Snap {
    pub fn of(r: &Roost) -> Snap {
        Snap {
            t: r.t,
            night: r.night,
            excite: r.excite,
            waves: r.waves,
        }
    }
}

/// A token bucket: `most` at once, refilled at `rate` a second.
#[derive(Clone, Debug)]
pub struct Pacer {
    tokens: f64,
    most: f64,
    rate: f64,
    at: f64,
}

impl Pacer {
    pub fn new(most: f64, rate: f64) -> Pacer {
        Pacer {
            tokens: most,
            most,
            rate,
            at: 0.0,
        }
    }
    fn fill(&mut self, now: f64) {
        let dt = (now - self.at).clamp(0.0, 3600.0);
        self.at = now.max(self.at);
        self.tokens = (self.tokens + dt * self.rate).min(self.most);
    }
    pub fn take(&mut self, now: f64) -> bool {
        self.fill(now);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// What was heard this frame, for the roost.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    Came(u32),
    Went(u32),
    Did(u32, Move),
    World(Snap),
}

struct Seen {
    seat: u32,
    seq: Option<u32>,
    pace: Pacer,
}

/// The toy's end of the line.
pub struct Link {
    net: Box<dyn Net>,
    seq: u32,
    pace: Pacer,
    sent_at: f64,
    snap_at: f64,
    seen: Vec<Seen>,
    /// the others drawn now (seats, in order)
    pub present: Vec<u32>,
    /// a keeper's word has been taken (the first is jumped to, the rest eased toward)
    pub followed: bool,
    keeper: bool,
}

impl Link {
    pub fn new(net: Box<dyn Net>) -> Link {
        Link {
            net,
            seq: 0,
            pace: Pacer::new(2.0, 0.25),
            sent_at: 0.0,
            snap_at: -10.0,
            seen: Vec::new(),
            present: Vec::new(),
            followed: false,
            keeper: true,
        }
    }

    pub fn keeper(&self) -> bool {
        self.keeper
    }

    /// The kit's line, once an update before `run` (`Net::sync`).
    pub fn sync(&mut self, line: &mut toy_kit::together::Line) {
        self.net.sync(line);
    }

    fn put(&mut self, m: Msg) {
        self.net.send(encode(&m));
    }

    fn next_seq(&mut self) -> u32 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }

    /// The reader's crane did something: sent if the pace allows (the crane does it anyway).
    pub fn say(&mut self, m: Move, now: f64) -> bool {
        if !self.pace.take(now) {
            return false;
        }
        let s = self.next_seq();
        let msg = match m {
            Move::Call => Msg::Call { s },
            Move::Bow => Msg::Dance { s, m: 0 },
            Move::Leap => Msg::Dance { s, m: 1 },
            Move::Toss => Msg::Dance { s, m: 2 },
            Move::Lift => Msg::Lift { s },
        };
        self.put(msg);
        self.sent_at = now;
        true
    }

    /// Once a frame: the keeper's word if it is the keeper, a still-here if due, and everything heard.
    pub fn tick(&mut self, now: f64, snap: Snap) -> Vec<Heard> {
        self.keeper = self.net.keeper();
        let mut out = Vec::new();
        self.members(&mut out);
        if self.keeper && now - self.snap_at >= SNAP_EVERY {
            self.snap_at = now;
            let s = self.next_seq();
            let t = ((snap.t.rem_euclid(CYCLE)) * 1000.0) as u32;
            let e = (snap.excite.clamp(0.0, 1.0) * 255.0) as u8;
            let v = snap.waves.min(200) as u16;
            self.put(Msg::World {
                s,
                t,
                n: snap.night,
                e,
                v,
            });
        }
        if !self.present.is_empty() && now - self.sent_at >= STILL_HERE && self.pace.take(now) {
            let s = self.next_seq();
            self.put(Msg::Here { s });
            self.sent_at = now;
        }
        let keeper_seat = self.net.here().into_iter().min();
        for (from, text) in self.net.take() {
            if let Some(h) = self.read(from, &text, now, keeper_seat) {
                out.push(h);
            }
        }
        out
    }

    /// Who came and went since the last frame.
    fn members(&mut self, out: &mut Vec<Heard>) {
        let me = self.net.me();
        let mut here: Vec<u32> = self.net.here().into_iter().filter(|&s| s != me).collect();
        here.sort_unstable();
        here.dedup();
        here.truncate(MOST);
        for &s in &self.present {
            if !here.contains(&s) {
                out.push(Heard::Went(s));
            }
        }
        for &s in &here {
            if !self.present.contains(&s) {
                out.push(Heard::Came(s));
            }
        }
        self.seen.retain(|w| here.contains(&w.seat));
        self.present = here;
    }

    fn read(&mut self, from: u32, text: &str, now: f64, keeper: Option<u32>) -> Option<Heard> {
        if !self.present.contains(&from) {
            return None;
        }
        let m = decode(text)?;
        let i = match self.seen.iter().position(|w| w.seat == from) {
            Some(i) => i,
            None => {
                if self.seen.len() >= SEEN {
                    return None;
                }
                self.seen.push(Seen {
                    seat: from,
                    seq: None,
                    pace: Pacer::new(4.0, 1.6),
                });
                self.seen.len() - 1
            }
        };
        let w = &mut self.seen[i];
        let s = m.seq();
        if w.seq.is_some_and(|last| s <= last) || !w.pace.take(now) {
            return None;
        }
        w.seq = Some(s);
        let did = |mv| Some(Heard::Did(from, mv));
        match m {
            Msg::Call { .. } => did(Move::Call),
            Msg::Dance { m: 0, .. } => did(Move::Bow),
            Msg::Dance { m: 1, .. } => did(Move::Leap),
            Msg::Dance { .. } => did(Move::Toss),
            Msg::Lift { .. } => did(Move::Lift),
            Msg::Here { .. } => None,
            Msg::World { t, n, e, v, .. } => {
                if self.keeper || keeper != Some(from) {
                    return None;
                }
                Some(Heard::World(Snap {
                    t: t as f64 / 1000.0,
                    night: n,
                    excite: e as f32 / 255.0,
                    waves: v as u32,
                }))
            }
        }
    }
}

/// The places people's cranes stand, where each can be seen and none is ever bigger than the reader's (each
/// the roost's own until someone comes: `Roost::arrive`). The first is the plainest to see, in the near
/// shallows against the sandbar's light sand, clear of the reader's crane and its mate; the rest go out
/// past the sandbar, nearest first.
pub fn slots() -> Vec<[f32; 2]> {
    let mut r = Rng::new(77);
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(MOST + 2);
    out.push(crate::roost::MATE_AT);
    out.push(FIRST);
    let mut guard = 0;
    while out.len() < MOST + 1 && guard < 40_000 {
        guard += 1;
        // out past the sandbar, where a person's crane is never bigger than the reader's
        let z = 11.2 + 20.0 * r.f().powf(1.3);
        let x = r.s() * 0.3 * z;
        let first = &out[1..out.len().min(1 + crate::place::ROOMY)];
        if crate::place::clear([x, z], &out) && crate::place::roomy([x, z], first) {
            out.push([x, z]);
        }
    }
    out.remove(0);
    out[1..].sort_by(|a, b| a[1].total_cmp(&b[1]));
    out
}

/// The first person's place: in the near shallows left of the reader's crane, its feet above the reader's
/// head on the screen and its body against the sandbar, where no other crane stands.
const FIRST: [f32; 2] = [-1.3, 6.4];

/// Where a person's crane stands: the nearest free place (so with one or two others, they are plain to see).
pub fn place(seat: u32, used: &[[f32; 2]], slots: &[[f32; 2]]) -> [f32; 2] {
    let n = slots.len().max(1);
    let h = (seat.wrapping_mul(2_654_435_761) >> 7) as usize;
    for k in 0..n {
        let s = slots[k % n];
        if !used
            .iter()
            .any(|u| (u[0] - s[0]).abs() < 0.01 && (u[1] - s[1]).abs() < 0.01)
        {
            return s;
        }
    }
    slots[h % n]
}

/// The keeper's word taken by a roost that follows it.
pub fn follow(r: &mut Roost, s: Snap, first: bool) {
    let t = s.t.clamp(0.0, CYCLE - 0.01);
    let mut d = t - r.t;
    if d > CYCLE / 2.0 {
        d -= CYCLE;
    } else if d < -CYCLE / 2.0 {
        d += CYCLE;
    }
    if first || s.night != r.night || d.abs() > 20.0 {
        // a newcomer opens on the world's night as it is (or a night was missed)
        if s.night != r.night && !first && t < r.t {
            r.t = CYCLE - 0.01;
            r.step(0.0);
        }
        r.night = s.night;
        r.settle_for(t);
        r.excite = s.excite;
        r.waves = s.waves;
    } else {
        // eased: never more than a fifth of a second a word
        r.t += d.clamp(-0.2, 0.2) * 0.5;
        r.excite += (s.excite - r.excite) * 0.5;
        let mut k = 0;
        while r.waves < s.waves && r.t >= DAWN_AT && k < 2 {
            crate::dawn::wave(r);
            k += 1;
        }
        r.waves = r.waves.max(s.waves);
    }
}

/// What was heard, done in the roost: a crane comes or goes, a person's crane moves, the keeper's word.
pub fn hear(r: &mut Roost, link: &mut Link, h: Heard) {
    match h {
        Heard::Came(s) => {
            let used: Vec<[f32; 2]> = r
                .cranes
                .iter()
                .filter(|c| matches!(c.who, Who::Other(_)))
                .map(|c| c.home)
                .collect();
            let at = place(s, &used, &r.slots);
            r.arrive(s, at);
        }
        Heard::Went(s) => r.depart(s),
        Heard::Did(s, m) => {
            if let Some(i) = r.cranes.iter().position(|c| c.who == Who::Other(s)) {
                r.act(i, m);
            }
        }
        Heard::World(snap) => {
            let first = !link.followed;
            link.followed = true;
            follow(r, snap, first);
        }
    }
    r.leads = link.keeper();
}

/// Once a frame: the line ticked and all it heard done in the roost.
pub fn run(r: &mut Roost, link: &mut Link, now: f64) {
    let heard = link.tick(now, Snap::of(r));
    for h in heard {
        hear(r, link, h);
    }
    r.leads = link.keeper();
}

/// What a stranger in the roost might send now, for the kit's check (`Toy::stranger`): asked about once a
/// second, a call or a dance a third of the time, a lift at dawn, a still-here now and then; as keeper, the
/// night as this roost has it. Sequence numbers from the clock, so each stranger's only rise.
pub fn stranger(r: &Roost, now: f64, keeper: bool, roll: u64) -> Option<String> {
    let s = (now.max(0.0) * 100.0) as u32 + 1;
    if keeper {
        return Some(encode(&Msg::World {
            s,
            t: (r.t.rem_euclid(CYCLE) * 1000.0) as u32,
            n: r.night,
            e: (r.excite.clamp(0.0, 1.0) * 255.0) as u8,
            v: r.waves.min(200) as u16,
        }));
    }
    let m = match roll % 12 {
        0 | 1 => Msg::Call { s },
        2 => Msg::Dance {
            s,
            m: (roll >> 8) as u8 % 3,
        },
        3 if r.t >= DAWN_AT => Msg::Lift { s },
        4 => Msg::Here { s },
        _ => return None,
    };
    Some(encode(&m))
}

/// A crowd for the harness (`cranes-crowd`): `n` strangers in the world playing at a person's pace, coming
/// and going. Seat 0 is the reader's (the keeper). Its clock is its frames (taken 24 a second).
pub struct Crowd {
    seats: Vec<u32>,
    next_seat: u32,
    r: Rng,
    seq: Vec<u32>,
    frame: u64,
    out: Vec<(u32, String)>,
}

impl Crowd {
    pub fn new(n: usize) -> Crowd {
        let seats: Vec<u32> = (1..=n as u32).collect();
        Crowd {
            seq: vec![0; n + 1],
            next_seat: n as u32 + 1,
            seats,
            r: Rng::new(4242),
            frame: 0,
            out: Vec::new(),
        }
    }
}

impl Net for Crowd {
    fn me(&self) -> u32 {
        0
    }
    fn here(&self) -> Vec<u32> {
        let mut h = vec![0];
        h.extend(&self.seats);
        h
    }
    fn keeper(&self) -> bool {
        true
    }
    fn send(&mut self, _text: String) {}
    fn take(&mut self) -> Vec<(u32, String)> {
        self.frame += 1;
        let dt = 1.0 / 24.0;
        // now and then someone goes, and someone comes
        if self.r.chance(dt * 0.08) && !self.seats.is_empty() {
            let k = (self.r.bits() % self.seats.len() as u64) as usize;
            self.seats.swap_remove(k);
        }
        if self.r.chance(dt * 0.08) && self.seats.len() < 60 {
            self.seats.push(self.next_seat);
            self.next_seat += 1;
        }
        self.out.clear();
        for k in 0..self.seats.len() {
            if !self.r.chance(dt * 0.22) {
                continue;
            }
            let seat = self.seats[k];
            let i = (seat as usize) % self.seq.len();
            self.seq[i] = self.seq[i].wrapping_add(1);
            let s = self.seq[i] + seat * 1000;
            let m = match self.r.bits() % 5 {
                0 | 1 => Msg::Call { s },
                2 => Msg::Dance { s, m: 0 },
                3 => Msg::Dance { s, m: 1 },
                _ => Msg::Dance { s, m: 2 },
            };
            self.out.push((seat, encode(&m)));
        }
        std::mem::take(&mut self.out)
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
