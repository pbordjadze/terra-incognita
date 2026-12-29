//! The one sea everyone shares. Each person with the toy open has one toy in it (their seat's kind: a duck,
//! turtle, frog or beaver), dropped in at once among the 1992 toys and moved wherever they tap. The keeper (the
//! lowest seat) owns every person's toy: it drifts them all on the sea, pairs those that meet, and sends the
//! whole world twice a second; everyone else sends only where they drop theirs, and a "still here" when they
//! have said nothing for five seconds. Nothing is kept: when the last person leaves, the world ends, and the
//! 1992 spill drifts on in the next to open it.
//!
//! Written against `Net`, a seam the frame's world line will fill; `Alone` until then.
//!
//! The messages (JSON, `k` the kind), every one checked on arrival (`decode`), anything else ignored:
//! - `{"k":"d","x":lon,"y":lat}`: where a person dropped their toy (degrees). To the keeper only; at most two
//!   a second in a burst and 0.3 a second on average with the still-heres (`Pacer`).
//! - `{"k":"h"}`: still here.
//! - `{"k":"w","t":day,"c":cycle,"p":[[seat,x,y,lead],...]}`: the keeper's world: the spill's calendar (its
//!   cycle and day, so every phone's 1992 toys are where the keeper's are), and up to 40 toys, places in
//!   twentieths of a degree, `lead` the seat of the toy it sits with (its own when alone). Toys that changed
//!   go first, the rest in turn, cut to fit 1024 bytes; twice a second.

use crate::drift;
use crate::sea::{self, Sea};
use serde::{Deserialize, Serialize};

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

/// Nobody else: seat 0, the keeper, and what it sends goes nowhere.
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

/// The most other people's toys kept and drawn.
pub const MOST: usize = 64;
/// The longest message read; a snapshot is cut to fit `SNAP_BYTES`.
pub const MAX_TEXT: usize = 1100;
pub const SNAP_BYTES: usize = 1024;
/// The most toys in one snapshot.
pub const SNAP_TOYS: usize = 40;
/// The keeper's snapshots' spacing, and a quiet person's "still here" (seconds).
pub const SNAP_EVERY: f64 = 0.5;
pub const HI_EVERY: f64 = 5.0;
/// Two toys this near (km) come together and drift as one.
pub const MEET_KM: f32 = 30.0;
/// A toy whose person has gone fades out over this long (seconds).
pub const LEAVE_S: f64 = 20.0;
/// A seat no one may claim (and the most a seat may be).
const SEAT_MOST: u32 = 1 << 24;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "d")]
    Drop { x: f32, y: f32 },
    #[serde(rename = "h")]
    Hi,
    #[serde(rename = "w")]
    World { t: f64, c: u32, p: Vec<[i32; 4]> },
}

pub fn encode(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// A message, if it is one and in range; `None` for anything else, never a panic.
pub fn decode(text: &str) -> Option<Msg> {
    if text.len() > MAX_TEXT {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    let ok = match &m {
        Msg::Drop { x, y } => x.is_finite() && y.is_finite() && x.abs() <= 180.0 && y.abs() <= 85.0,
        Msg::Hi => true,
        Msg::World { t, p, .. } => {
            t.is_finite()
                && (0.0..=drift::CYCLE).contains(t)
                && p.len() <= SNAP_TOYS
                && p.iter().all(|e| {
                    (0..SEAT_MOST as i32).contains(&e[0])
                        && e[1].abs() <= 3600
                        && e[2].abs() <= 1700
                        && (0..SEAT_MOST as i32).contains(&e[3])
                })
        }
    };
    ok.then_some(m)
}

/// A token bucket: at most `burst` at once, `rate` a second on average, and never two within `gap`.
pub struct Pacer {
    tokens: f64,
    last: f64,
    sent: f64,
    pub rate: f64,
    pub burst: f64,
    pub gap: f64,
}

impl Pacer {
    pub fn new(rate: f64, burst: f64, gap: f64) -> Pacer {
        Pacer {
            tokens: burst.min(1.0),
            last: 0.0,
            sent: f64::NEG_INFINITY,
            rate,
            burst,
            gap,
        }
    }
    /// One message's worth, if there is one now.
    pub fn take(&mut self, now: f64) -> bool {
        let dt = (now - self.last).clamp(0.0, 3600.0);
        self.last = now;
        self.tokens = (self.tokens + dt * self.rate).min(self.burst);
        if self.tokens >= 1.0 && now - self.sent >= self.gap {
            self.tokens -= 1.0;
            self.sent = now;
            true
        } else {
            false
        }
    }
}

/// What happened that the picture and the sound show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a toy went into the sea here (dropped, or its person arrived)
    Splash {
        lon: f32,
        lat: f32,
        kind: u8,
        mine: bool,
    },
    /// two toys came together here
    Meet { lon: f32, lat: f32, mine: bool },
    /// a person left: their toy lets go
    Leave { lon: f32, lat: f32 },
}

/// One person's toy.
#[derive(Clone, Debug)]
pub struct Floater {
    pub seat: u32,
    pub lon: f32,
    pub lat: f32,
    /// where the keeper last said it was (a non-keeper eases towards it)
    tlon: f32,
    tlat: f32,
    /// the seat of the toy it drifts with (its own when alone)
    pub lead: u32,
    /// when its person left (it fades out), if they have
    pub gone: Option<f64>,
    /// when it came (it fades in)
    pub born: f64,
    /// changed since the last snapshot (the keeper sends it first)
    dirty: bool,
}

impl Floater {
    pub fn kind(&self) -> u8 {
        (self.seat % 4) as u8
    }
    /// How strongly it shows: in over a second as it comes, out as its person leaves.
    pub fn shown(&self, now: f64) -> f32 {
        let inn = ((now - self.born) / 1.0).clamp(0.0, 1.0);
        let out = self
            .gone
            .map_or(1.0, |g| 1.0 - ((now - g) / LEAVE_S).clamp(0.0, 1.0));
        (inn * out) as f32
    }
}

pub struct World {
    pub toys: Vec<Floater>,
    pacer: Pacer,
    last_sent: f64,
    next_snap: f64,
    turn: usize,
    pending: Option<(f32, f32)>,
    /// the keeper's spill calendar, last heard (cycle, day), and from whom
    pub sync: Option<(u32, f64)>,
    heard_from: Option<u32>,
    /// each seat's last drop, for the keeper's own limit on strangers
    drops: Vec<(u32, f64)>,
    pub events: Vec<Event>,
    seed: u32,
    /// how many messages and bytes I sent (for the tests and the report)
    pub sent: (usize, usize),
}

/// The most events held between frames.
const EVENTS_MOST: usize = 64;

impl Default for World {
    fn default() -> World {
        World::new()
    }
}

impl World {
    pub fn new() -> World {
        World {
            toys: Vec::new(),
            pacer: Pacer::new(0.3, 2.0, 0.5),
            last_sent: 0.0,
            next_snap: 0.0,
            turn: 0,
            pending: None,
            sync: None,
            heard_from: None,
            drops: Vec::new(),
            events: Vec::new(),
            seed: 0x51DE,
            sent: (0, 0),
        }
    }

    fn event(&mut self, e: Event) {
        if self.events.len() < EVENTS_MOST {
            self.events.push(e);
        }
    }

    fn find(&self, seat: u32) -> Option<usize> {
        self.toys.iter().position(|t| t.seat == seat)
    }

    pub fn mine<'a>(&'a self, net: &dyn Net) -> Option<&'a Floater> {
        let me = net.me();
        self.toys.iter().find(|t| t.seat == me && t.gone.is_none())
    }

    /// Puts `seat`'s toy at (lon, lat), making it if it is new.
    fn place(&mut self, seat: u32, lon: f32, lat: f32, now: f64, mine: bool) {
        let kind = (seat % 4) as u8;
        match self.find(seat) {
            Some(i) => {
                let t = &mut self.toys[i];
                (t.lon, t.lat, t.tlon, t.tlat) = (lon, lat, lon, lat);
                t.lead = seat;
                t.gone = None;
                t.dirty = true;
            }
            None => {
                if self.toys.len() > MOST && !mine {
                    return;
                }
                self.toys.push(Floater {
                    seat,
                    lon,
                    lat,
                    tlon: lon,
                    tlat: lat,
                    lead: seat,
                    gone: None,
                    born: now,
                    dirty: true,
                });
            }
        }
        // whoever sat with it goes on alone
        for t in &mut self.toys {
            if t.lead == seat && t.seat != seat {
                t.lead = t.seat;
                t.dirty = true;
            }
        }
        self.event(Event::Splash {
            lon,
            lat,
            kind,
            mine,
        });
    }

    /// My finger dropped my toy here (already checked to be sea).
    pub fn drop_mine(&mut self, net: &dyn Net, lon: f32, lat: f32, now: f64) {
        self.place(net.me(), lon, lat, now, true);
        if !net.keeper() {
            self.pending = Some((lon, lat));
        }
    }

    /// A frame of the shared sea: what came in, who came and went, the toys' drift over `days` of the sea's
    /// time at `month`, and what goes out. `spill` is the keeper's calendar to send (cycle, day); `arrive`
    /// gives a place among the 1992 toys for a newcomer's toy.
    #[allow(clippy::too_many_arguments)] // the frame's state, each part needed once
    pub fn tick(
        &mut self,
        net: &mut dyn Net,
        sea: &Sea,
        now: f64,
        days: f32,
        month: f32,
        spill: (u32, f64),
        arrive: &mut dyn FnMut(u32) -> (f32, f32),
    ) {
        let here = net.here();
        let (me, keeper) = (net.me(), net.keeper());
        let lowest = here.iter().copied().min().unwrap_or(me);
        for (from, text) in net.take().into_iter().take(256) {
            let Some(m) = decode(&text) else { continue };
            if from == me || !here.contains(&from) {
                continue;
            }
            match m {
                Msg::Drop { x, y } if keeper => self.dropped(from, x, y, sea, now),
                Msg::World { t, c, p } if !keeper && from == lowest => {
                    self.apply(from, t, c, &p, sea, now)
                }
                _ => {}
            }
        }
        self.presence(&here, now);
        if keeper {
            for &s in here.iter().take(MOST + 1) {
                if self.find(s).is_none() {
                    let (lon, lat) = arrive(s);
                    self.place(s, lon, lat, now, s == me);
                }
            }
        }
        self.drift(sea, days, month, keeper);
        if keeper {
            self.meet(me);
            if now >= self.next_snap {
                self.next_snap = now + SNAP_EVERY;
                let text = self.snapshot(spill);
                self.send(net, text, now);
            }
        } else {
            self.next_snap = now + SNAP_EVERY;
            if let Some((x, y)) = self.pending {
                if self.pacer.take(now) {
                    self.pending = None;
                    self.send(net, encode(&Msg::Drop { x, y }), now);
                }
            } else if now - self.last_sent >= HI_EVERY && self.pacer.take(now) {
                self.send(net, encode(&Msg::Hi), now);
            }
        }
    }

    fn send(&mut self, net: &mut dyn Net, text: String, now: f64) {
        self.sent.0 += 1;
        self.sent.1 += text.len();
        self.last_sent = now;
        net.send(text);
    }

    /// The keeper hears a drop: placed if it is sea and its sender isn't dropping faster than a person can.
    fn dropped(&mut self, from: u32, x: f32, y: f32, sea: &Sea, now: f64) {
        if !sea.is_sea(x, y) {
            return;
        }
        if let Some(d) = self.drops.iter_mut().find(|d| d.0 == from) {
            if now - d.1 < 0.4 {
                return;
            }
            d.1 = now;
        } else {
            if self.drops.len() >= 2 * MOST {
                self.drops.remove(0);
            }
            self.drops.push((from, now));
        }
        self.place(from, x, y, now, false);
    }

    /// A non-keeper takes the keeper's world.
    fn apply(&mut self, from: u32, t: f64, c: u32, p: &[[i32; 4]], sea: &Sea, now: f64) {
        let first = self.heard_from != Some(from);
        self.heard_from = Some(from);
        self.sync = Some((c, t));
        for e in p {
            let (seat, lon, lat, lead) = (
                e[0] as u32,
                e[1] as f32 / 20.0,
                e[2] as f32 / 20.0,
                e[3] as u32,
            );
            if !sea.is_sea(lon, lat) && sea.shore(lon, lat) > 40.0 {
                continue;
            }
            match self.find(seat) {
                Some(i) => {
                    let jumped =
                        sea::km((lon, lat), (self.toys[i].tlon, self.toys[i].tlat)) > 150.0;
                    let t = &mut self.toys[i];
                    if jumped && !first {
                        let kind = t.kind();
                        (t.lon, t.lat) = (lon, lat);
                        self.event(Event::Splash {
                            lon,
                            lat,
                            kind,
                            mine: false,
                        });
                    }
                    let t = &mut self.toys[i];
                    let met = t.lead == t.seat && lead != seat;
                    (t.tlon, t.tlat, t.lead) = (lon, lat, lead);
                    if t.gone.is_some() {
                        t.gone = None;
                    }
                    if met {
                        self.event(Event::Meet {
                            lon,
                            lat,
                            mine: false,
                        });
                    }
                }
                None if self.toys.len() <= MOST => {
                    self.toys.push(Floater {
                        seat,
                        lon,
                        lat,
                        tlon: lon,
                        tlat: lat,
                        lead,
                        gone: None,
                        born: now,
                        dirty: false,
                    });
                    if !first {
                        let kind = (seat % 4) as u8;
                        self.event(Event::Splash {
                            lon,
                            lat,
                            kind,
                            mine: false,
                        });
                    }
                }
                None => {}
            }
        }
    }

    /// Who left (their toys let go and fade) and whose toys have faded.
    fn presence(&mut self, here: &[u32], now: f64) {
        let mut left = Vec::new();
        for t in &mut self.toys {
            if t.gone.is_none() && !here.contains(&t.seat) {
                t.gone = Some(now);
                left.push((t.lon, t.lat));
            }
        }
        for (lon, lat) in left {
            self.event(Event::Leave { lon, lat });
        }
        self.toys
            .retain(|t| t.gone.is_none_or(|g| now - g < LEAVE_S));
        let gone: Vec<u32> = self
            .toys
            .iter()
            .filter(|t| t.gone.is_some())
            .map(|t| t.seat)
            .collect();
        for t in &mut self.toys {
            if gone.contains(&t.lead) {
                t.lead = t.seat;
            }
        }
    }

    /// Every toy on the sea: a toy alone by its drift, one sitting with another round it.
    fn drift(&mut self, sea: &Sea, days: f32, month: f32, keeper: bool) {
        if days <= 0.0 {
            return;
        }
        for t in &mut self.toys {
            let v = sea.drift(month, t.lon, t.lat, true);
            let (lon, lat) = sea::moved(t.lon, t.lat, v, days);
            if sea.is_sea(lon, lat) {
                (t.lon, t.lat) = (lon, lat);
            }
            let (tl, ta) = sea::moved(t.tlon, t.tlat, v, days);
            if sea.is_sea(tl, ta) {
                (t.tlon, t.tlat) = (tl, ta);
            }
            if !keeper {
                // towards where the keeper says, its drift between its words
                let k = 0.08;
                let dl = ((t.tlon - t.lon + 540.0).rem_euclid(360.0)) - 180.0;
                t.lon = ((t.lon + dl * k) + 540.0).rem_euclid(360.0) - 180.0;
                t.lat += (t.tlat - t.lat) * k;
            }
        }
        if keeper {
            // a toy sitting with another stays a few kilometres off it
            for i in 0..self.toys.len() {
                let lead = self.toys[i].lead;
                if lead == self.toys[i].seat {
                    continue;
                }
                if let Some(j) = self.find(lead) {
                    let (ol, oa) = (self.toys[j].lon, self.toys[j].lat);
                    let t = &mut self.toys[i];
                    let d = sea::km((t.lon, t.lat), (ol, oa));
                    if d > 200.0 {
                        // too far to be together: it goes on alone
                        t.lead = t.seat;
                        t.dirty = true;
                    } else if d > 8.0 {
                        let k = (1.0 - 8.0 / d) * 0.2;
                        let dl = ((ol - t.lon + 540.0).rem_euclid(360.0)) - 180.0;
                        t.lon = ((t.lon + dl * k) + 540.0).rem_euclid(360.0) - 180.0;
                        t.lat += (oa - t.lat) * k;
                    }
                }
            }
            for t in &mut self.toys {
                (t.tlon, t.tlat) = (t.lon, t.lat);
            }
        }
    }

    /// The keeper pairs toys that have come within `MEET_KM`: the later one sits with the other.
    fn meet(&mut self, me: u32) {
        let n = self.toys.len();
        for i in 0..n {
            if self.toys[i].gone.is_some() || self.toys[i].lead != self.toys[i].seat {
                continue;
            }
            for j in 0..n {
                if i == j || self.toys[j].gone.is_some() {
                    continue;
                }
                let (a, b) = (&self.toys[i], &self.toys[j]);
                // a leader of others doesn't follow; only a toy alone joins another
                if self
                    .toys
                    .iter()
                    .any(|t| t.lead == a.seat && t.seat != a.seat)
                {
                    break;
                }
                if b.lead != b.seat && b.lead == a.seat {
                    continue;
                }
                let lead = b.lead;
                let near_lead = self.find(lead).is_some_and(|k| {
                    sea::km((a.lon, a.lat), (self.toys[k].lon, self.toys[k].lat)) < 2.0 * MEET_KM
                });
                if near_lead && sea::km((a.lon, a.lat), (b.lon, b.lat)) < MEET_KM {
                    let (lon, lat, mine) =
                        (b.lon, b.lat, a.seat == me || b.seat == me || lead == me);
                    self.toys[i].lead = lead;
                    self.toys[i].dirty = true;
                    self.event(Event::Meet { lon, lat, mine });
                    break;
                }
            }
        }
    }

    /// The keeper's world as text: changed toys first, then the rest in turn, cut to fit.
    fn snapshot(&mut self, spill: (u32, f64)) -> String {
        let live: Vec<usize> = (0..self.toys.len())
            .filter(|&i| self.toys[i].gone.is_none())
            .collect();
        let mut order: Vec<usize> = live
            .iter()
            .copied()
            .filter(|&i| self.toys[i].dirty)
            .collect();
        if !live.is_empty() {
            for k in 0..live.len() {
                let i = live[(self.turn + k) % live.len()];
                if !order.contains(&i) {
                    order.push(i);
                }
            }
        }
        let t = (spill.1 * 100.0).round() / 100.0;
        let mut p: Vec<[i32; 4]> = order
            .iter()
            .take(SNAP_TOYS)
            .map(|&i| {
                let f = &self.toys[i];
                [
                    f.seat as i32,
                    (f.lon * 20.0).round() as i32,
                    (f.lat * 20.0).round() as i32,
                    f.lead as i32,
                ]
            })
            .collect();
        loop {
            let text = encode(&Msg::World {
                t,
                c: spill.0,
                p: p.clone(),
            });
            if text.len() <= SNAP_BYTES || p.is_empty() {
                let sent = p.len();
                for &i in order.iter().take(sent) {
                    self.toys[i].dirty = false;
                }
                self.turn = self.turn.wrapping_add(sent);
                return text;
            }
            p.pop();
        }
    }

    /// A newcomer's place among the 1992 toys, chosen by the keeper: one afloat, picked at random.
    pub fn among(&mut self, spill: &drift::Spill) -> (f32, f32) {
        for _ in 0..64 {
            self.seed = drift::hash(self.seed, 0xF10A7);
            let i = self.seed as usize % drift::COUNT;
            if spill.state[i] == drift::State::Afloat {
                return (spill.lon[i], spill.lat[i]);
            }
        }
        drift::SPILL
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
