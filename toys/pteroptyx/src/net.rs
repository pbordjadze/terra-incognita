//! Playing together (toy-kit `together`): each friend a firefly on the same river, on their own phone, every
//! phone showing the same river at the same moment (`sim.rs`).
//!
//! The keeper (the lowest seat here; alone, you) sets the shared clock and numbers every input in the order
//! it takes them, at its own tick. What crosses the line, as small JSON:
//! - `{"k":"t","x":..,"y":..,"at":..,"id":..}` a friend's tap (in 10000ths of the river's width, at a time
//!   on the shared clock, with the tapper's own count): every phone flies that friend's firefly there at
//!   once, as at `at`; the keeper numbers it. `{"k":"v","i":..,"on":..,"id":..}` a rule switched, likewise.
//! - `{"k":"o","e":..,"n":..,"i":[[tick,seat,kind,a,b,c,id],..]}` from the keeper: inputs numbered from
//!   `n` in its stream `e`, at their ticks. A phone plays each where it falls, going back if it must.
//! - `{"k":"w","s":..,"e":..,"n":..,"h":..,"x":..,"ec":[..]}` from the keeper, a few times a second: its
//!   clock, its stream and next number, the fingerprint of its river at tick `h`, and the echoes of the
//!   others' clocks (`{"k":"c","s":..}`, twice a second from each of them), by which each sets its clock
//!   to the keeper's. A phone whose own river at `h` has another fingerprint, or which missed a number,
//!   asks (`{"k":"r"}`) for the keeper's whole river.
//! - `{"k":"p","e":..,"id":..,"tk":..,"n":..,"i":..,"of":..,"d":..}` the keeper's whole river at tick
//!   `tk` (`snap.rs`), in pieces, when someone comes, asks, or the keeper is new; `n` its stream's first
//!   number not yet in it.
//!
//! Everything received is checked (finite, in range, short) and anything else dropped, and nothing kept
//! grows past its bound: junk, duplicates and a friend's own messages sent back mangled do nothing worse
//! than a stray tap. The relay passes at most 40 messages a second from each phone; the keeper keeps under
//! that (`Budget`).

use crate::players::GO_S;
use crate::sim::{Input, Key, What, World, HZ};
use crate::snap::{b64, unb64, Snap, MOST_PIECES, PIECE};
use serde::{Deserialize, Serialize};
use toy_kit::together::{Line, News};

/// How often the keeper shares its clock and fingerprint, the others their clocks, and the keeper its
/// numbered inputs (s).
const WORLD_EVERY: f64 = 0.4;
const CLOCK_EVERY: f64 = 0.5;
const ORDER_EVERY: f64 = 0.05;
/// The soonest the keeper sends its whole river again, and the others ask again (s).
const SNAP_EVERY: f64 = 1.0;
const ASK_EVERY: f64 = 1.0;
/// Round trips kept to set the shared clock by (the quickest is the truest).
const SAMPLES: usize = 8;
/// The most friends drawn (seats past it are ignored).
pub const MOST_FRIENDS: usize = 7;
/// A guess the keeper hasn't numbered in this long is taken back (ticks).
const GUESS_TICKS: u64 = 180;
/// Inputs in one message, and held for a stream not yet joined.
const IN_A_MESSAGE: usize = 16;
const HELD: usize = 128;
/// Messages a second this phone keeps under (the relay's limit is 40).
const BUDGET: u32 = 34;

/// One numbered input as it crosses: tick, seat, kind (0 a tap, 1 a switch), a, b, c, the tapper's count.
type Wire = (u64, u8, u8, i32, i32, u32, u32);

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "t")]
    Tap { x: i32, y: i32, at: f64, id: u32 },
    #[serde(rename = "v")]
    Switch { i: u8, on: bool, id: u32 },
    #[serde(rename = "c")]
    Clock { s: f64 },
    #[serde(rename = "r")]
    Ask,
    #[serde(rename = "o")]
    Order { e: u32, n: u32, i: Vec<Wire> },
    #[serde(rename = "w")]
    World {
        s: f64,
        e: u32,
        n: u32,
        h: u64,
        x: u64,
        /// Echoes: seat, their clock as sent, how long the keeper held it.
        ec: Vec<(u8, f64, f64)>,
    },
    #[serde(rename = "p")]
    Piece {
        e: u32,
        id: u32,
        tk: u64,
        n: u32,
        i: u8,
        of: u8,
        d: String,
    },
}

/// A friend's firefly as this phone draws it.
#[derive(Clone, Debug)]
pub struct Friend {
    pub seat: u8,
    pub p: [f32; 2],
    pub from: [f32; 2],
    /// Seconds since it last flashed, and since it last flew.
    pub lit: f32,
    pub flew: f32,
    /// Seconds since it came (it flies in), and since it went, once it has (it flies off).
    pub here: f32,
    pub gone: Option<f32>,
}

impl Friend {
    fn new(seat: u8) -> Friend {
        Friend {
            seat,
            p: HOME,
            from: edge(seat),
            lit: 9.0,
            flew: 0.0,
            here: 0.0,
            gone: None,
        }
    }
}

/// Where a firefly coming into a room flies to, on every phone (its own too).
pub const HOME: [f32; 2] = [0.5, 0.45];

/// Where a seat's firefly flies in from: the river's edge, low over the water.
pub fn edge(seat: u8) -> [f32; 2] {
    let x = if seat.is_multiple_of(2) { -0.08 } else { 1.08 };
    [x, 0.7]
}

/// What the toy should do after hearing the line this frame.
#[derive(Default, Debug)]
pub struct Heard {
    /// Friends' taps: where, and which seat (for the sound).
    pub taps: Vec<([f32; 2], u8)>,
    /// A friend came, or went.
    pub came: bool,
    pub went: bool,
    /// This phone came into a room, as this seat: its own firefly flies in as the others see it do.
    pub joined: Option<u8>,
}

/// Messages sent in the current second.
#[derive(Default)]
struct Budget {
    second: i64,
    sent: u32,
}

impl Budget {
    fn room(&mut self, t: f64, n: u32) -> bool {
        let s = t.floor() as i64;
        if s != self.second {
            self.second = s;
            self.sent = 0;
        }
        self.sent + n <= BUDGET
    }
}

/// The keeper's whole river as it comes in pieces.
#[derive(Default)]
struct Pieces {
    from: (u8, u32, u32),
    tick: u64,
    n: u32,
    got: Vec<Option<String>>,
}

#[derive(Default)]
pub struct Net {
    /// The shared clock is the toy's own `t` plus this.
    pub off: f64,
    aim: f64,
    synced: bool,
    samples: Vec<(f64, f64)>,
    /// The keeper's: each seat's last clock and when it came.
    heard: [Option<(f64, f64)>; 8],
    pub friends: Vec<Friend>,
    next_clock: f64,
    next_world: f64,
    next_order: f64,
    budget: Budget,
    /// Keeping: whether this phone was the keeper last frame, its stream, the next number, the numbered
    /// inputs waiting to go, when its whole river is next due and was last sent, and its count of them.
    was_keeper: bool,
    nonce: u32,
    seq: u32,
    batch: Vec<(u32, Wire)>,
    snap_due: Option<f64>,
    snap_at: f64,
    snaps: u32,
    /// Following: the keeper's stream this river is joined to (its seat and stream), the next number
    /// expected, inputs held for a stream not yet joined, the pieces coming, and when this phone last asked.
    pub stream: Option<(u8, u32)>,
    expect: u32,
    held: Vec<((u8, u32), u32, Input)>,
    pieces: Pieces,
    asked: f64,
    want: bool,
    /// The keeper's fingerprint to hold this river to, once it has played that far.
    check: Option<(u64, u64)>,
    /// This phone's own count of its guesses.
    mine: u32,
}

fn ok(x: f64) -> bool {
    x.is_finite() && x.abs() < 1e9
}

/// The most a keeper's snap tick may stand from this phone's own idea of the shared clock (40 s).
const NEAR_TICKS: u64 = 4800;

/// A keeper's snap tick that could be the shared clock's: below 2^40 (centuries at `HZ`) and within
/// `NEAR_TICKS` of `target`, so the sums on it can't wrap.
fn near(tk: u64, target: u64) -> bool {
    tk < 1 << 40 && tk.abs_diff(target) <= NEAR_TICKS
}

/// A numbered input from the line, checked.
fn input(w: &Wire, seq: u32, near: u64) -> Option<Input> {
    let &(tick, seat, kind, a, b, c, _) = w;
    if seat >= 8 || tick > near.saturating_add(1200) || tick.saturating_add(2400) < near {
        return None;
    }
    let what = match kind {
        0 if a.abs() <= 12_000 && b.abs() <= 12_000 && c <= 1000 => What::Tap {
            x: a,
            y: b,
            late: c as u16,
        },
        1 if (0..2).contains(&a) && (0..2).contains(&b) => What::Switch {
            i: a as u8,
            on: b == 1,
        },
        _ => return None,
    };
    Some(Input {
        tick,
        key: Key::Seq(seq),
        seat,
        what,
    })
}

fn wire(i: &Input, id: u32) -> Wire {
    match i.what {
        What::Tap { x, y, late } => (i.tick, i.seat, 0, x, y, late as u32, id),
        What::Switch { i: n, on } => (i.tick, i.seat, 1, n as i32, on as i32, 0, id),
    }
}

impl Net {
    /// The shared clock at the toy's `t`.
    pub fn now(&self, t: f64) -> f64 {
        t + self.off
    }

    /// The tick the river should stand at, at the toy's `t`.
    pub fn target(&self, t: f64) -> u64 {
        (self.now(t) * HZ).floor().max(0.0) as u64
    }

    /// One frame, before the river is played on: who came and went, what they sent, and what this phone
    /// sends.
    pub fn tick(&mut self, line: &mut Line, world: &mut World, t: f64, dt: f32) -> Heard {
        let mut heard = Heard::default();
        self.news(line, &mut heard);
        self.keeping(line, world, t);
        let me = line.me();
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            if Some(m.from) == me || m.text.len() > toy_kit::together::MOST_TEXT {
                continue;
            }
            let Ok(msg) = serde_json::from_str::<Msg>(&m.text) else {
                continue;
            };
            let from_keeper = keeper_seat == Some(m.from) && !line.keeper();
            self.hear(msg, m.from, from_keeper, line, world, t, &mut heard);
        }
        self.guesses_expire(world);
        self.slew(dt as f64, line.keeper());
        self.send(line, world, t);
        for f in self.friends.iter_mut() {
            f.lit += dt;
            f.flew += dt;
            f.here += dt;
            if let Some(g) = f.gone.as_mut() {
                *g += dt;
            }
        }
        self.friends.retain(|f| f.gone.is_none_or(|g| g < GO_S));
        heard
    }

    fn news(&mut self, line: &mut Line, heard: &mut Heard) {
        for n in line.take_news() {
            match n {
                News::Came(s) => {
                    self.came(s, heard);
                    if line.keeper() {
                        self.snap_due = Some(self.snap_at + SNAP_EVERY);
                    }
                }
                News::Went(s) => {
                    for f in self
                        .friends
                        .iter_mut()
                        .filter(|f| f.seat == s && f.gone.is_none())
                    {
                        f.gone = Some(0.0);
                        heard.went = true;
                    }
                    if let Some(h) = self.heard.get_mut(s as usize) {
                        *h = None;
                    }
                }
                News::Parted => {
                    for f in self.friends.iter_mut().filter(|f| f.gone.is_none()) {
                        f.gone = Some(0.0);
                        heard.went = true;
                    }
                    self.heard = [None; 8];
                }
                News::Joined(s) => {
                    heard.joined = Some(s);
                    // a new room: its keeper's clock and river are learned afresh
                    self.synced = false;
                    self.samples.clear();
                    self.stream = None;
                    self.held.clear();
                    self.pieces = Pieces::default();
                    self.check = None;
                    self.want = true;
                    // and its clock sent at once, for the keeper to echo
                    self.next_clock = f64::MIN;
                }
            }
        }
    }

    fn came(&mut self, s: u8, heard: &mut Heard) {
        if (s as usize) < 8 && self.friends.iter().all(|f| f.seat != s || f.gone.is_some()) {
            self.friends.retain(|f| f.seat != s);
            if self.friends.len() < MOST_FRIENDS {
                self.friends.push(Friend::new(s));
                heard.came = true;
            }
        }
    }

    /// Becoming the keeper (alone again, or the keeper left): what this phone guessed is now so, and a
    /// new stream begins; no longer the keeper, it waits for the keeper's river.
    fn keeping(&mut self, line: &Line, world: &mut World, t: f64) {
        let keeper = line.keeper();
        if keeper && !self.was_keeper {
            self.nonce = self.nonce.wrapping_add(1) ^ ((t * 1000.0) as u32 & 0xffff) << 12;
            self.seq = world.settle_guesses(0);
            self.batch.clear();
            self.stream = None;
            self.held.clear();
            self.check = None;
            if line.with_friends() {
                self.snap_due = Some(t);
            }
        } else if !keeper && self.was_keeper {
            self.stream = None;
            self.want = true;
        }
        self.was_keeper = keeper;
    }

    fn friend(&mut self, seat: u8) -> Option<&mut Friend> {
        if !self
            .friends
            .iter()
            .any(|f| f.seat == seat && f.gone.is_none())
        {
            if (seat as usize) >= 8 || self.friends.len() >= MOST_FRIENDS {
                return None;
            }
            self.friends.retain(|f| f.seat != seat);
            self.friends.push(Friend::new(seat));
        }
        self.friends
            .iter_mut()
            .find(|f| f.seat == seat && f.gone.is_none())
    }

    /// A friend's firefly flown to `p`, as it was at `at` on the shared clock (so every phone shows it
    /// at the same point of its flight).
    fn flown(&mut self, seat: u8, p: [f32; 2], at: f64, t: f64, heard: &mut Heard) {
        let since = (self.now(t) - at).clamp(0.0, 1.0) as f32;
        if let Some(f) = self.friend(seat) {
            f.from = f.p;
            f.p = p;
            f.lit = since;
            f.flew = since;
        }
        heard.taps.push((p, seat));
    }

    #[allow(clippy::too_many_arguments)] // one message's whole context: who, whether the keeper, the line and river it reaches
    fn hear(
        &mut self,
        msg: Msg,
        from: u8,
        from_keeper: bool,
        line: &mut Line,
        world: &mut World,
        t: f64,
        heard: &mut Heard,
    ) {
        match msg {
            Msg::Tap { x, y, at, id } => {
                self.friend_tap(from, (x, y), at, id, line, world, t, heard)
            }
            Msg::Switch { i, on, id } => {
                if line.keeper() && i < 2 {
                    self.order(world, from, What::Switch { i, on }, id);
                }
            }
            Msg::Clock { s } => {
                if let Some(h) = self.heard.get_mut(from as usize).filter(|_| ok(s)) {
                    // a phone's first clock is echoed at once, so it learns the shared clock soon
                    if h.is_none() {
                        self.next_world = self.next_world.min(t);
                    }
                    *h = Some((s, t));
                }
            }
            Msg::Ask => {
                if line.keeper() {
                    self.snap_due.get_or_insert(self.snap_at + SNAP_EVERY);
                }
            }
            Msg::Order { e, n, i } if from_keeper => {
                self.ordered(from, e, n, &i, line, world, t, heard)
            }
            Msg::World { s, e, n, h, x, ec } if from_keeper && ok(s) && ec.len() <= 8 => {
                self.sample(s, &ec, line.me(), t);
                if self.stream != Some((from, e)) || n > self.expect {
                    self.want = true;
                } else {
                    self.check = Some((h, x));
                }
            }
            Msg::Piece {
                e,
                id,
                tk,
                n,
                i,
                of,
                d,
            } if from_keeper => {
                let tk = (tk, self.target(t));
                self.piece((from, e, id), tk, n, i, of, d, world);
            }
            _ => {}
        }
    }

    /// A friend's tap: its firefly flown there on this phone, and numbered if this phone keeps.
    #[allow(clippy::too_many_arguments)] // one tap's whole context
    fn friend_tap(
        &mut self,
        from: u8,
        (x, y): (i32, i32),
        at: f64,
        id: u32,
        line: &Line,
        world: &mut World,
        t: f64,
        heard: &mut Heard,
    ) {
        if x.abs() > 12_000 || y.abs() > 12_000 || !ok(at) {
            return;
        }
        self.flown(from, What::point(x, y), at, t, heard);
        if line.keeper() {
            let late = ((self.now(t) - at).clamp(0.0, 1.0) * 1000.0) as u16;
            self.order(world, from, What::Tap { x, y, late }, id);
        }
    }

    /// The keeper numbers an input, plays it at its own tick, and sends it on.
    fn order(&mut self, world: &mut World, seat: u8, what: What, id: u32) {
        let inp = Input {
            tick: world.tick,
            key: Key::Seq(self.seq),
            seat,
            what,
        };
        world.add(inp);
        if self.batch.len() < HELD {
            self.batch.push((self.seq, wire(&inp, id)));
        }
        self.seq = self.seq.wrapping_add(1);
    }

    /// The round trip, from the keeper's echo of this phone's clock, and the shared clock it gives.
    fn sample(&mut self, s: f64, ec: &[(u8, f64, f64)], me: Option<u8>, t: f64) {
        let Some(&(_, sent, held)) = ec.iter().find(|e| Some(e.0) == me) else {
            if !self.synced {
                self.off = s + 0.05 - t;
                self.aim = self.off;
            }
            return;
        };
        let rtt = t - sent - held;
        if !(ok(sent) && held.is_finite() && (0.0..3.0).contains(&rtt)) {
            return;
        }
        if self.samples.len() >= SAMPLES {
            self.samples.remove(0);
        }
        self.samples.push((rtt, s + rtt / 2.0 - t));
        if let Some(best) = self.samples.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
            self.aim = best.1;
            if !self.synced {
                self.off = self.aim;
            }
            self.synced = true;
        }
    }

    /// The shared clock eases toward what the round trips say (a jump only when far out).
    fn slew(&mut self, dt: f64, keeper: bool) {
        if keeper {
            self.aim = self.off;
            return;
        }
        let d = self.aim - self.off;
        if d.abs() > 0.5 {
            self.off = self.aim;
        } else {
            self.off += d.clamp(-0.1 * dt, 0.1 * dt);
        }
    }

    fn say(&mut self, line: &mut Line, t: f64, msg: &Msg) -> bool {
        if !self.budget.room(t, 1) {
            return false;
        }
        let Ok(s) = serde_json::to_string(msg) else {
            return false;
        };
        line.send(s);
        self.budget.sent += 1;
        true
    }

    fn send(&mut self, line: &mut Line, world: &mut World, t: f64) {
        if !line.with_friends() {
            self.batch.clear();
            return;
        }
        if t < self.next_clock - 5.0 || t < self.next_world - 5.0 || t < self.asked - 5.0 {
            // the toy's clock went back (a restore): start the cadence again
            self.next_clock = t;
            self.next_world = t;
            self.next_order = t;
            self.asked = t - ASK_EVERY;
            self.snap_at = t - SNAP_EVERY;
        }
        if line.keeper() {
            self.send_keeper(line, world, t);
            return;
        }
        if t >= self.next_clock {
            self.next_clock = t + CLOCK_EVERY;
            self.say(line, t, &Msg::Clock { s: t });
        }
        if self.want && t >= self.asked + ASK_EVERY {
            self.asked = t;
            self.say(line, t, &Msg::Ask);
        }
    }

    fn send_keeper(&mut self, line: &mut Line, world: &mut World, t: f64) {
        let beat = t >= self.next_world;
        let snap = self.snap_due.is_some_and(|d| t >= d);
        if !self.batch.is_empty() && (t >= self.next_order || beat || snap) {
            self.flush(line, t);
        }
        if snap && self.batch.is_empty() && self.budget.room(t, MOST_PIECES as u32 + 1) {
            self.snap_due = None;
            self.snap_at = t;
            self.send_river(line, world, t);
        }
        if beat {
            self.next_world = t + WORLD_EVERY;
            let msg = self.world_msg(world, t);
            self.say(line, t, &msg);
        }
    }

    fn flush(&mut self, line: &mut Line, t: f64) {
        while let Some(&(first, _)) = self.batch.first() {
            // a run of numbers one after another (one held back for want of room breaks it)
            let k = self
                .batch
                .iter()
                .take(IN_A_MESSAGE)
                .enumerate()
                .take_while(|(j, (n, _))| *n == first.wrapping_add(*j as u32))
                .count();
            let msg = Msg::Order {
                e: self.nonce,
                n: first,
                i: self.batch[..k].iter().map(|b| b.1).collect(),
            };
            if !self.say(line, t, &msg) {
                return;
            }
            self.batch.drain(..k);
        }
        self.next_order = t + ORDER_EVERY;
    }

    /// The keeper's whole river, rounded as the line carries it, in pieces.
    fn send_river(&mut self, line: &mut Line, world: &mut World, t: f64) {
        let snap = world.round_now();
        let tk = snap.tick;
        let text = b64(&snap.bytes());
        let n = world.first_seq_from(tk, self.seq);
        self.snaps = self.snaps.wrapping_add(1);
        let pieces: Vec<&str> = text
            .as_bytes()
            .chunks(PIECE)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect();
        let of = pieces.len().min(MOST_PIECES) as u8;
        for (i, d) in pieces.iter().take(MOST_PIECES).enumerate() {
            let msg = Msg::Piece {
                e: self.nonce,
                id: self.snaps,
                tk,
                n,
                i: i as u8,
                of,
                d: (*d).to_string(),
            };
            self.say(line, t, &msg);
        }
    }

    fn world_msg(&self, world: &World, t: f64) -> Msg {
        let ec = self
            .heard
            .iter()
            .enumerate()
            .filter_map(|(seat, h)| h.map(|(s, at)| (seat as u8, s, (t - at).max(0.0))))
            .collect();
        let (h, x) = world.newest().unwrap_or((0, 0));
        Msg::World {
            s: self.now(t),
            e: self.nonce,
            n: self.seq,
            h,
            x,
            ec,
        }
    }

    /// A tap of this phone's own: numbered at once by the keeper (this phone, alone or keeping), else
    /// played as a guess and sent to the others.
    pub fn tap(&mut self, line: &mut Line, world: &mut World, p: [f32; 2], t: f64) {
        let (x, y) = What::q(p);
        let seat = line.me().unwrap_or(0);
        if line.keeper() {
            self.order(world, seat, What::Tap { x, y, late: 0 }, 0);
            return;
        }
        self.mine = self.mine.wrapping_add(1);
        world.add(Input {
            tick: world.tick,
            key: Key::Mine(self.mine),
            seat,
            what: What::Tap { x, y, late: 0 },
        });
        let msg = Msg::Tap {
            x,
            y,
            at: self.now(t),
            id: self.mine,
        };
        self.say(line, t, &msg);
    }

    /// A rule switched on this phone: as a tap is.
    pub fn switch(&mut self, line: &mut Line, world: &mut World, i: u8, on: bool, t: f64) {
        let seat = line.me().unwrap_or(0);
        if line.keeper() {
            self.order(world, seat, What::Switch { i, on }, 0);
            return;
        }
        self.mine = self.mine.wrapping_add(1);
        world.add(Input {
            tick: world.tick,
            key: Key::Mine(self.mine),
            seat,
            what: What::Switch { i, on },
        });
        self.say(
            line,
            t,
            &Msg::Switch {
                i,
                on,
                id: self.mine,
            },
        );
    }
}

#[path = "net_follow.rs"]
mod follow;

#[cfg(test)]
#[path = "net_tests.rs"]
mod tests;
