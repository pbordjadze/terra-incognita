//! The one Earth everyone shares: what goes over the line, and what is made of what comes back.
//!
//! Everyone with the toy open is in one world. Each person is one bird and sends only that: where it sits
//! (when it moves, and once every five seconds as "still here") and when it is asked to sing. The lowest seat,
//! the keeper, also sends the world's clock once a second, so that with the hour hurried everyone's dawn is in
//! the same place. Nothing is kept: when the last person leaves the world ends, and the next one opens on the
//! wild birds alone, which were always there.
//!
//! Messages (JSON, short names; `k` the kind, `q` the sender's sequence number, which only rises: a message
//! from a seat no newer than the last taken from it is a replay, and dropped):
//! - `{"k":"b","x":-94,"y":5110,"s":0,"q":4}`: my bird sits at lon x/100, lat y/100 and sings song kind s.
//! - `{"k":"c","n":123,"q":5}`: my bird sings now (n seeds the phrase, so everyone hears the same one).
//! - `{"k":"w","u":846720000000,"r":1,"q":6}`: the keeper's clock, milliseconds since J2000; r 1 hurried, 0 real.
//!
//! Rates: a person's own messages are paced by a bucket of 2 that refills at 0.3 a second (bursts of 2, at
//! most 0.3 a second on average: the bird every 5 s is 0.2); the keeper's clock once a second, under 50 bytes.
//! Everything received is checked (length, kind, finite and in range, and newer than the last from its seat);
//! anything else is dropped. At most [`PEERS`] others are kept and [`MOST`] drawn; a seat's calls are heard at
//! most every 0.6 s and all calls at most [`CALLS_A_SECOND`] a second, so a hundred people tapping at once
//! stays a chorus.

use crate::songs::KINDS;
use serde::{Deserialize, Serialize};

/// The line the toy talks on (the kit's friends line in world mode, when it lands; `Alone` until then).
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

/// No one else: seat 0, the keeper, and what is sent goes nowhere.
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

/// The most others kept.
pub const PEERS: usize = 128;
/// The most others drawn and heard (the seats the world asks the relay for).
pub const MOST: usize = 64;
/// The most calls from others heard in a second, all together.
pub const CALLS_A_SECOND: usize = 6;
/// The longest text taken.
pub const LONGEST: usize = 160;
/// Seconds between "still here"s, and how long unheard before a bird is let go.
pub const STILL_HERE: f64 = 5.0;
pub const UNHEARD: f64 = 16.0;
/// Seconds a bird that left takes to fall quiet.
pub const FADE: f64 = 2.0;
/// The most seats whose last sequence number is remembered (more than the relay's world holds).
const SEEN: usize = 256;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k", deny_unknown_fields)]
pub enum Msg {
    #[serde(rename = "b")]
    Bird { x: i32, y: i32, s: u8, q: u32 },
    #[serde(rename = "c")]
    Call { n: u32, q: u32 },
    #[serde(rename = "w")]
    World { u: i64, r: u8, q: u32 },
}

impl Msg {
    /// The sender's sequence number.
    pub fn seq(&self) -> u32 {
        match *self {
            Msg::Bird { q, .. } | Msg::Call { q, .. } | Msg::World { q, .. } => q,
        }
    }
}

pub fn encode(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// A message, if it is one: known kind, every field in range.
pub fn decode(text: &str) -> Option<Msg> {
    if text.len() > LONGEST {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match &m {
        // (ranges, not abs: i32::MIN has none)
        Msg::Bird { x, y, s, .. } => {
            (-18_000..=18_000).contains(x) && (-9_000..=9_000).contains(y) && *s < KINDS
        }
        Msg::Call { .. } => true,
        // 1990 to 2100 is plenty
        Msg::World { u, r, .. } => (-3.2e11..3.2e12).contains(&(*u as f64)) && *r <= 1,
    };
    ok.then_some(m)
}

/// A bucket of messages: `cap` at most at once, refilled at `rate` a second.
#[derive(Clone, Debug)]
pub struct Pacer {
    tokens: f64,
    cap: f64,
    rate: f64,
    t: f64,
}

impl Pacer {
    pub fn new(cap: f64, rate: f64) -> Pacer {
        Pacer {
            tokens: cap,
            cap,
            rate,
            t: f64::NAN,
        }
    }

    fn fill(&mut self, t: f64) {
        if self.t.is_finite() && t > self.t {
            self.tokens = (self.tokens + (t - self.t) * self.rate).min(self.cap);
        }
        if !self.t.is_finite() || t > self.t {
            self.t = t;
        }
    }

    /// Whether one may go now (and spends it).
    pub fn take(&mut self, t: f64) -> bool {
        self.fill(t);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    pub fn ready(&mut self, t: f64) -> bool {
        self.fill(t);
        self.tokens >= 1.0
    }
}

/// Someone else's bird.
#[derive(Clone, Debug)]
pub struct Peer {
    pub seat: u32,
    pub lon: f64,
    pub lat: f64,
    pub song: u8,
    /// when it arrived (it lands), when last heard from, when it moved (and from where)
    pub born: f64,
    pub heard: f64,
    pub moved: f64,
    pub from: (f64, f64),
    /// when it left (it falls quiet), if it has
    pub gone: Option<f64>,
    last_call: f64,
}

/// What a step brought: others' calls (seat, seed) and the keeper's clock (days since J2000, hurried).
#[derive(Default, Debug)]
pub struct News {
    pub calls: Vec<(u32, u32)>,
    pub clock: Option<(f64, bool)>,
}

/// The world as one seat sees it.
pub struct World {
    pub net: Box<dyn Net>,
    pub peers: Vec<Peer>,
    mine: Option<(i32, i32, u8)>,
    dirty: bool,
    sent_bird: f64,
    resend_at: Option<f64>,
    pace: Pacer,
    sent_world: f64,
    seen: Vec<u32>,
    /// my last sequence number, and each seat's last taken (pruned to those here)
    seq: u32,
    seqs: Vec<(u32, u32)>,
    calls_t: f64,
    calls_n: usize,
    queued_call: Option<u32>,
}

impl World {
    pub fn new(net: Box<dyn Net>) -> World {
        World {
            net,
            peers: Vec::new(),
            mine: None,
            dirty: false,
            sent_bird: f64::NEG_INFINITY,
            resend_at: None,
            pace: Pacer::new(2.0, 0.3),
            sent_world: f64::NEG_INFINITY,
            seen: Vec::new(),
            seq: 0,
            seqs: Vec::new(),
            calls_t: f64::NEG_INFINITY,
            calls_n: 0,
            queued_call: None,
        }
    }

    /// My bird sits here now.
    pub fn place(&mut self, lon: f64, lat: f64, song: u8) {
        if !(lon.is_finite() && lat.is_finite()) {
            return;
        }
        let q = (
            (lon * 100.0).round().clamp(-18_000.0, 18_000.0) as i32,
            (lat * 100.0).round().clamp(-9_000.0, 9_000.0) as i32,
            song.min(KINDS - 1),
        );
        if self.mine != Some(q) {
            self.mine = Some(q);
            self.dirty = true;
        }
    }

    /// My bird sings now: sent if the bucket allows (the newest call waits for it, older ones are dropped).
    pub fn call(&mut self, seed: u32) {
        self.queued_call = Some(seed);
    }

    /// Others there now, not counting those falling quiet.
    pub fn others(&self) -> usize {
        self.peers.iter().filter(|p| p.gone.is_none()).count()
    }

    fn keeper_seat(here: &[u32]) -> Option<u32> {
        here.iter().copied().min()
    }

    fn receive(&mut self, t: f64, here: &[u32], news: &mut News) {
        let me = self.net.me();
        let keeper = Self::keeper_seat(here);
        for (from, text) in self.net.take() {
            // my own echo, or a seat that isn't in the world
            if from == me || !here.contains(&from) {
                continue;
            }
            let Some(m) = decode(&text) else { continue };
            if !self.fresh(from, m.seq()) {
                continue;
            }
            match m {
                Msg::Bird { x, y, s, .. } => self.bird(from, x, y, s, t),
                Msg::Call { n, .. } => self.heard_call(from, n, t, news),
                Msg::World { u, r, .. } => {
                    if Some(from) == keeper && !self.net.keeper() {
                        news.clock = Some((u as f64 / 86_400_000.0, r == 1));
                    }
                }
            }
        }
    }

    /// Whether `q` is newer than the last taken from `from` (and remembers it): a replay is not.
    fn fresh(&mut self, from: u32, q: u32) -> bool {
        let full = self.seqs.len() >= SEEN;
        match self.seqs.iter_mut().find(|(s, _)| *s == from) {
            Some((_, last)) if q <= *last => false,
            Some((_, last)) => {
                *last = q;
                true
            }
            None if full => false,
            None => {
                self.seqs.push((from, q));
                true
            }
        }
    }

    fn next_seq(&mut self) -> u32 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }

    fn bird(&mut self, from: u32, x: i32, y: i32, s: u8, t: f64) {
        let (lon, lat) = (x as f64 / 100.0, y as f64 / 100.0);
        if let Some(p) = self.peers.iter_mut().find(|p| p.seat == from) {
            if (p.lon, p.lat) != (lon, lat) {
                p.from = (p.lon, p.lat);
                p.moved = t;
            }
            (p.lon, p.lat, p.song, p.heard, p.gone) = (lon, lat, s, t, None);
            return;
        }
        if self.peers.len() >= PEERS {
            return;
        }
        self.peers.push(Peer {
            seat: from,
            lon,
            lat,
            song: s,
            born: t,
            heard: t,
            moved: f64::NEG_INFINITY,
            from: (lon, lat),
            gone: None,
            last_call: f64::NEG_INFINITY,
        });
    }

    fn heard_call(&mut self, from: u32, n: u32, t: f64, news: &mut News) {
        if t - self.calls_t >= 1.0 {
            (self.calls_t, self.calls_n) = (t, 0);
        }
        let Some(p) = self.peers.iter_mut().find(|p| p.seat == from) else {
            return;
        };
        if p.gone.is_some() || t - p.last_call < 0.6 || self.calls_n >= CALLS_A_SECOND {
            return;
        }
        p.last_call = t;
        p.heard = t;
        self.calls_n += 1;
        news.calls.push((from, n));
    }

    fn forget(&mut self, t: f64, here: &[u32]) {
        for p in &mut self.peers {
            let left = !here.contains(&p.seat) || t - p.heard > UNHEARD;
            if left && p.gone.is_none() {
                p.gone = Some(t);
            }
        }
        self.peers
            .retain(|p| p.gone.is_none_or(|g| t - g < FADE) && t >= p.born - 1.0);
        // a seat that left forgets its numbers: the relay may give it to someone new, who counts from 1
        self.seqs.retain(|(s, _)| here.contains(s));
    }

    fn send(&mut self, t: f64, days: f64, hurried: bool, here: &[u32]) {
        let me = self.net.me();
        // someone new: tell them where my bird is soon, each seat at its own moment so they don't all at once
        if here.iter().any(|s| *s != me && !self.seen.contains(s)) && self.resend_at.is_none() {
            let jitter = (me.wrapping_mul(2_654_435_761) >> 8) as f64 / (1u32 << 24) as f64;
            self.resend_at = Some(t + 0.2 + 1.8 * jitter);
        }
        self.seen.clear();
        self.seen.extend_from_slice(here);
        let alone = here.len() <= 1;
        if let Some((x, y, s)) = self.mine {
            let due = self.dirty
                || t - self.sent_bird >= STILL_HERE
                || self.resend_at.is_some_and(|r| t >= r);
            if due && !alone && self.pace.take(t) {
                let q = self.next_seq();
                self.net.send(encode(&Msg::Bird { x, y, s, q }));
                (self.dirty, self.sent_bird, self.resend_at) = (false, t, None);
            }
        }
        if let Some(n) = self.queued_call {
            if alone {
                self.queued_call = None;
            } else if self.mine.is_some() && !self.dirty && self.pace.take(t) {
                let q = self.next_seq();
                self.net.send(encode(&Msg::Call { n, q }));
                self.queued_call = None;
            }
        }
        if self.net.keeper() && !alone && t - self.sent_world >= 1.0 {
            let u = (days * 86_400_000.0).round() as i64;
            let q = self.next_seq();
            self.net.send(encode(&Msg::World {
                u,
                r: hurried as u8,
                q,
            }));
            self.sent_world = t;
        }
    }

    /// Takes what came, lets go of who left, sends what is due. `days` is my clock (days since J2000).
    pub fn step(&mut self, t: f64, days: f64, hurried: bool) -> News {
        let mut news = News::default();
        if !t.is_finite() {
            return news;
        }
        let here = self.net.here();
        self.receive(t, &here, &mut news);
        self.forget(t, &here);
        self.send(t, days, hurried, &here);
        news
    }

    /// The others drawn: those not falling quiet first, by seat, at most [`MOST`].
    pub fn shown(&self) -> impl Iterator<Item = &Peer> {
        self.peers.iter().take(MOST)
    }
}

/// The world's clock: days since J2000, hurried (an hour in five seconds) or the real time.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub days: f64,
    pub hurried: bool,
}

/// Hurried: a day in this many seconds.
pub const DAY_S: f64 = 120.0;

impl Clock {
    pub fn advance(&mut self, dt: f64, now_days: f64) {
        if self.hurried {
            self.days += dt / DAY_S;
        } else {
            self.days = now_days;
        }
    }

    /// Eases toward the keeper's clock when both are hurried (a jump if far off).
    pub fn follow(&mut self, keeper: f64, hurried: bool, dt: f64) {
        if !(self.hurried && hurried && keeper.is_finite()) {
            return;
        }
        let d = keeper - self.days;
        if d.abs() > 0.05 {
            self.days = keeper;
        } else {
            self.days += d * (dt / 0.8).min(1.0);
        }
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
