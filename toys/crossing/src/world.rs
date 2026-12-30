//! The world everyone with the toy open shares: one herd at the river, each person one wildebeest in it.
//!
//! Everything shared goes through `Net` (the seam: the kit's world line, `Mailbox`, or a harness's crowd).
//! What is sent, all JSON with short names and whole numbers (so nothing received can be NaN):
//!
//! - **A part** (`{"k":"p","q":7,"i":31,"x":-34,"z":452,"s":0,"h":1}`), from each person about their own
//!   animal: which of the herd's it is (`i`, the same number on every phone), where it is (decimetres), its
//!   state (`herd::State` as a number) and whether they are pushing on. Sent when the state or the push
//!   changes, and otherwise once every 5 s to say they are still here; never faster than the pacer lets (a
//!   burst of 2, then 0.3 a second).
//! - **The world** (`{"k":"w","q":3,"c":1,"n":12,"e":140,"o":0,"d":"…","r":"…"}`), from the keeper only (the
//!   lowest seat), twice a second while anyone else is here: whether the herd is crossing, how many crossings
//!   so far, its excitement, and half its herd (`o` the first animal, `d` each one's state and place packed
//!   in four letters, `snap.rs`) with the crocodiles (`r`): about 560 bytes, the whole herd every second.
//!
//! Every phone starts the same herd (one seed), and while it hears a keeper it follows the keeper's
//! (`Herd::follow`): its own animals decide nothing, each takes the keeper's animal's state and is eased to
//! where the keeper's stands, so two phones show one herd, within the line's lag. The reader's own animal is
//! the one thing each phone moves itself: everyone else sees it as its part and the keeper's world say. A
//! person's animal is the herd's animal of the number their part names; two who name the same one, the
//! higher seat takes another. When they leave it goes back to the herd, the mark fading out. One brave jumper
//! anywhere starts the crossing on every phone, and if enough of the people at the edge push at once, the
//! keeper starts it for them. When the keeper leaves, the next lowest seat's herd goes on as the world.
//!
//! Nothing received is trusted: a message past `MOST_TEXT` bytes, of an unknown kind, with a field out of range
//! or a sequence number already seen is dropped; at most `MOST_PEERS` strangers are followed (the rest are not
//! drawn), and a stranger silent for 15 s is let go. Nothing is kept: when the last person leaves, the world
//! is only the herd again.

mod snap;

use crate::herd::{Herd, State, Who, MOST, Z_LIP};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The seam to whatever carries the messages.
pub trait Net {
    /// my seat
    fn me(&self) -> u32;
    /// the seats in the world, mine too
    fn here(&self) -> Vec<u32>;
    /// the lowest seat (or alone)
    fn keeper(&self) -> bool;
    fn send(&mut self, text: String);
    /// (from seat, text)
    fn take(&mut self) -> Vec<(u32, String)>;
    /// The toy's clock, each step before the rest (a simulated world steps its strangers here).
    fn tick(&mut self, _now: f64) {}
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

/// The most strangers followed and drawn at once, and the longest message read.
pub const MOST_PEERS: usize = 64;
pub const MOST_TEXT: usize = 1000;
/// How often a part is sent with nothing changed, the keeper's world, and how long silence is borne.
const STILL_HERE: f64 = 5.0;
const WORLD_EVERY: f64 = 0.5;
const SILENT: f64 = 15.0;
/// How long a phone follows the keeper's herd after its last world.
const FOLLOW_FOR: f64 = 3.0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "k", deny_unknown_fields)]
pub enum Msg {
    #[serde(rename = "p")]
    Part {
        q: u32,
        i: u16,
        x: i16,
        z: i16,
        s: u8,
        h: u8,
    },
    #[serde(rename = "w")]
    World {
        q: u32,
        c: u8,
        n: u16,
        e: u16,
        o: u16,
        d: String,
        r: String,
        #[serde(default)]
        j: String,
    },
}

pub fn encode(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// A message read and checked: `None` for anything too long, malformed, unknown or out of range.
pub fn decode(text: &str) -> Option<Msg> {
    if text.len() > MOST_TEXT {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match &m {
        Msg::Part { i, x, z, s, h, .. } => {
            (*i as usize) < MOST
                && (-300..=300).contains(x)
                && (0..=1200).contains(z)
                && State::from_u8(*s).is_some()
                && *h <= 1
        }
        Msg::World {
            c, e, o, d, r, j, ..
        } => {
            *c <= 1
                && *e <= 300
                && (*o as usize).is_multiple_of(snap::HALF)
                && (*o as usize) < MOST
                && snap::unpack(d).is_some_and(|v| *o as usize + v.len() <= MOST)
                && snap::unpack_crocs(r, 3).is_some()
                && snap::unpack_news(j).is_some()
        }
    };
    ok.then_some(m)
}

/// Spends sends: a burst of `cap`, refilled at `rate` a second.
#[derive(Clone, Debug)]
pub struct Pacer {
    tokens: f64,
    cap: f64,
    rate: f64,
    at: f64,
}

impl Pacer {
    pub fn new(cap: f64, rate: f64) -> Pacer {
        Pacer {
            tokens: cap,
            cap,
            rate,
            at: 0.0,
        }
    }
    /// Whether one may be sent now (and if so, it's spent).
    pub fn ready(&mut self, now: f64) -> bool {
        let dt = (now - self.at).max(0.0);
        self.at = now;
        self.tokens = (self.tokens + dt * self.rate).min(self.cap);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// A stranger in the world: their last part, when it came, and which of the herd's animals is theirs.
#[derive(Clone, Copy, Debug)]
struct Peer {
    q: u32,
    heard: f64,
    x: f64,
    z: f64,
    s: State,
    hold: bool,
    beast: Option<usize>,
}

/// What a part says, as it was last sent: which animal, where, its state, the push.
type Said = (u16, i16, i16, u8, u8);

/// What a stranger in the herd might send now, for the kit's check (`Toy::stranger`): asked about once a
/// second, its part a third of the time, as one of this herd's animals (its seat picks which) would be, pushing
/// on now and then. A keeper stranger says nothing of the world, so the phones carry on with their own.
/// Sequence numbers from the clock, so each stranger's only rise.
pub fn stranger(herd: &Herd, now: f64, seat: u32, keeper: bool, roll: u64) -> Option<String> {
    if keeper || !roll.is_multiple_of(3) || herd.b.is_empty() {
        return None;
    }
    let i = (seat as usize).wrapping_mul(2_654_435_761) % herd.b.len();
    let a = &herd.b[i];
    Some(encode(&Msg::Part {
        q: (now.max(0.0) * 100.0) as u32 + 1,
        i: i as u16,
        x: (a.x * 10.0).round().clamp(-300.0, 300.0) as i16,
        z: (a.z * 10.0).round().clamp(0.0, 1200.0) as i16,
        s: a.state as u8,
        h: u8::from((roll >> 8).is_multiple_of(4)),
    }))
}

pub struct Link {
    pub net: Box<dyn Net>,
    peers: BTreeMap<u32, Peer>,
    pacer: Pacer,
    q: u32,
    said: Option<Said>,
    said_at: f64,
    world_at: f64,
    /// which half of the herd the keeper's next world carries, and each animal's state as last sent
    half: usize,
    told: Vec<u8>,
    /// the keeper last heard from, its last sequence number, and when
    keeper: Option<(u32, u32)>,
    keeper_at: f64,
    /// messages sent, for the tests' and the frame's counts
    pub sent: u64,
}

impl Link {
    pub fn new(net: Box<dyn Net>) -> Link {
        Link {
            net,
            peers: BTreeMap::new(),
            pacer: Pacer::new(2.0, 0.3),
            q: 0,
            said: None,
            said_at: -100.0,
            world_at: -100.0,
            half: 0,
            told: Vec::new(),
            keeper: None,
            keeper_at: -100.0,
            sent: 0,
        }
    }

    /// How many strangers are followed now.
    pub fn others(&self) -> usize {
        self.peers.len()
    }

    /// One step: read what came, let go of whoever left, say what changed, and as keeper, the world.
    pub fn step(&mut self, herd: &mut Herd, now: f64, dt: f64) {
        self.net.tick(now);
        let here = self.net.here();
        let me = self.net.me();
        for (from, text) in self.net.take() {
            if from == me || !here.contains(&from) {
                continue;
            }
            match decode(&text) {
                Some(Msg::Part { q, i, x, z, s, h }) => self.heard_part(
                    herd,
                    from,
                    q,
                    [i as i32, x.into(), z.into(), s.into(), h.into()],
                    now,
                ),
                Some(Msg::World {
                    q,
                    c,
                    e,
                    o,
                    d,
                    r,
                    j,
                    ..
                }) if self.heard_world(herd, &here, from, q, c, e) => {
                    self.keeper_at = now;
                    if let (Some(d), Some(r)) = (snap::unpack(&d), snap::unpack_crocs(&r, 3)) {
                        snap::apply(herd, o as usize, &d);
                        snap::apply_crocs(herd, &r);
                    }
                    for (i, s, x, z) in snap::unpack_news(&j).unwrap_or_default() {
                        herd.apply(i, s, x, z);
                    }
                }
                Some(Msg::World { .. }) | None => {}
            }
        }
        let follow = !self.net.keeper() && now - self.keeper_at < FOLLOW_FOR;
        if herd.follow && !follow {
            herd.lead();
        }
        herd.follow = follow;
        self.let_go(herd, &here, now);
        if !follow {
            for p in self.peers.values() {
                // only a fresh part says where it is now
                if let (Some(i), true) = (p.beast, now - p.heard < 1.0) {
                    lead_to(herd, i, p, dt);
                }
            }
        }
        self.say(herd, now);
        if self.net.keeper() {
            self.keep(herd, &here, now);
        }
    }

    /// A part heard from `from` noted as its peer's latest, unless it names no animal, is a replay or out of
    /// order, or there are peers enough already: the peer as it now is.
    fn heard_peer(&mut self, len: usize, from: u32, q: u32, f: [i32; 5], now: f64) -> Option<Peer> {
        let s = State::from_u8(f[3] as u8)?;
        if f[0] as usize >= len
            || (!self.peers.contains_key(&from) && self.peers.len() >= MOST_PEERS)
        {
            return None;
        }
        let p = self.peers.entry(from).or_insert(Peer {
            q: 0,
            heard: now,
            x: 0.0,
            z: 0.0,
            s,
            hold: false,
            beast: None,
        });
        if q <= p.q && (p.q > 0 || p.beast.is_some()) {
            // a replay, or out of order
            return None;
        }
        p.q = q;
        p.heard = now;
        p.x = f[1] as f64 / 10.0;
        p.z = f[2] as f64 / 10.0;
        p.s = s;
        p.hold = f[4] == 1;
        Some(*p)
    }

    fn heard_part(&mut self, herd: &mut Herd, from: u32, q: u32, f: [i32; 5], now: f64) {
        let Some(p) = self.heard_peer(herd.b.len(), from, q, f, now) else {
            return;
        };
        let i = f[0] as usize;
        // the animal it names: theirs already, or one of the herd's; if it is mine, the higher seat moves on
        let mine = herd.b[i].who == Who::Me;
        if mine && from < self.net.me() {
            let taken: Vec<usize> = self.peers.values().filter_map(|p| p.beast).collect();
            herd.move_me(&taken, i);
        } else if mine {
            // they will hear mine and move on: say it soon
            self.said = None;
        }
        let free = match herd.b[i].who {
            Who::Wild => true,
            Who::Seat(s) => s == from || !self.peers.get(&s).is_some_and(|o| o.beast == Some(i)),
            Who::Me => false,
        };
        let beast = if free { Some(i) } else { p.beast };
        if let Some(old) = p.beast.filter(|&o| Some(o) != beast) {
            release(herd, old);
        }
        if let Some(e) = self.peers.get_mut(&from) {
            e.beast = beast;
        }
        if let Some(i) = beast {
            let a = &mut herd.b[i];
            a.who = Who::Seat(from);
            a.hold = p.hold;
            // its phone says it went down: it goes down here too
            if a.state == State::Plain && p.s != State::Plain && p.s != State::Gone {
                herd.go_down(i);
            }
        }
    }

    /// The keeper's world, if this is it and it is news: the crossing as it says. Whether it was.
    fn heard_world(
        &mut self,
        herd: &mut Herd,
        here: &[u32],
        from: u32,
        q: u32,
        c: u8,
        e: u16,
    ) -> bool {
        // only the keeper's world counts, and only news
        if here.iter().min() != Some(&from) {
            return false;
        }
        if let Some((k, last)) = self.keeper {
            if k == from && q <= last {
                return false;
            }
        }
        self.keeper = Some((from, q));
        if c == 1 {
            herd.start();
            herd.excite = herd.excite.max(e as f64 / 100.0);
        } else if herd.crossing && herd.since > 4.0 {
            // the keeper's herd has stopped: ours lets its jumping die away
            herd.excite = herd.excite.min(0.1);
        }
        true
    }

    /// Strangers who left the world, or fell silent, give their animals back to the herd.
    fn let_go(&mut self, herd: &mut Herd, here: &[u32], now: f64) {
        let gone: Vec<u32> = self
            .peers
            .iter()
            .filter(|(s, p)| !here.contains(s) || now - p.heard > SILENT)
            .map(|(s, _)| *s)
            .collect();
        for s in gone {
            if let Some(p) = self.peers.remove(&s) {
                if let Some(i) = p.beast {
                    release(herd, i);
                }
            }
        }
    }

    /// My own part, when it changed or to say I'm still here, as the pacer allows.
    fn say(&mut self, herd: &Herd, now: f64) {
        let Some(i) = herd.me() else {
            return;
        };
        if self.net.here().len() < 2 {
            return;
        }
        let a = &herd.b[i];
        let now_said: Said = (
            i as u16,
            (a.x * 10.0).round().clamp(-300.0, 300.0) as i16,
            (a.z * 10.0).round().clamp(0.0, 1200.0) as i16,
            a.state as u8,
            u8::from(a.hold),
        );
        let changed = self
            .said
            .is_none_or(|s| s.0 != now_said.0 || s.3 != now_said.3 || s.4 != now_said.4);
        if (changed || now - self.said_at >= STILL_HERE) && self.pacer.ready(now) {
            self.q += 1;
            let (i, x, z, s, h) = now_said;
            self.net.send(encode(&Msg::Part {
                q: self.q,
                i,
                x,
                z,
                s,
                h,
            }));
            self.sent += 1;
            self.said = Some(now_said);
            self.said_at = now;
        }
    }

    /// The keeper: the world twice a second, half the herd each time, and the crossing begun when enough at
    /// the edge push together.
    fn keep(&mut self, herd: &mut Herd, here: &[u32], now: f64) {
        if here.len() < 2 {
            return;
        }
        let at_edge = |s: State, z: f64| s == State::Plain && z < Z_LIP + 3.0;
        let mut people = 0;
        let mut pushing = 0;
        for p in self.peers.values() {
            people += 1;
            pushing += usize::from(p.hold && at_edge(p.s, p.z));
        }
        if let Some(i) = herd.me() {
            let a = &herd.b[i];
            people += 1;
            pushing += usize::from(a.hold && at_edge(a.state, a.z));
        }
        if pushing >= 2 && pushing * 3 >= people {
            herd.start();
        }
        if now - self.world_at >= WORLD_EVERY - 1e-6 {
            self.world_at = now;
            self.q += 1;
            let o = self.half * snap::HALF;
            self.half = (self.half + 1) % 2;
            let j = snap::pack_news(herd, &self.news(herd, o));
            let m = Msg::World {
                q: self.q,
                c: u8::from(herd.crossing),
                n: (herd.crossings % 65_536) as u16,
                e: (herd.excite * 100.0).round().clamp(0.0, 300.0) as u16,
                o: o as u16,
                d: snap::pack(herd, o),
                r: snap::pack_crocs(&herd.crocs),
                j,
            };
            self.net.send(encode(&m));
            self.sent += 1;
        }
    }
}

impl Link {
    /// The animals the keeper's next world tells of: of the half it doesn't carry, those whose state has
    /// changed since they were last sent (a jump, a climb out); and every carried one's state marked sent.
    fn news(&mut self, herd: &Herd, o: usize) -> Vec<usize> {
        self.told.resize(herd.b.len(), u8::MAX);
        let mut news = Vec::new();
        for (i, a) in herd.b.iter().enumerate() {
            let s = a.state as u8;
            let carried = (o..o + snap::HALF).contains(&i);
            if carried || (self.told[i] != s && news.len() < snap::MOST_NEWS) {
                if !carried {
                    news.push(i);
                }
                self.told[i] = s;
            }
        }
        news
    }
}

/// A stranger's animal back to the herd.
fn release(herd: &mut Herd, i: usize) {
    let a = &mut herd.b[i];
    if matches!(a.who, Who::Seat(_)) {
        a.who = Who::Wild;
        a.hold = false;
    }
}

/// On the keeper's phone, a stranger's animal eased toward where their phone says it is.
fn lead_to(herd: &mut Herd, i: usize, p: &Peer, dt: f64) {
    let a = &mut herd.b[i];
    if a.state != p.s || a.state == State::Down {
        return;
    }
    let (dx, dz) = (p.x - a.x, p.z - a.z);
    if dx.hypot(dz) > 3.0 {
        let k = (dt / 0.6).min(1.0);
        a.x += dx * k;
        a.z += dz * k;
    }
}

#[cfg(test)]
mod tests;
