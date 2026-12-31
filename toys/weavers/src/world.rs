//! The one nest everyone shares while the world is open: what goes over the line, and how every seat comes
//! to see the same nest.
//!
//! What is shared is only the thatch that people have added: one number a cell of the nest's grid
//! (`nest::CELLS`, 0 to `ADDED_MAX` straws). The colony's own nest is the same on every phone without a word
//! sent (`nest::base`), and nothing is kept: when the last person leaves, the next to open starts from the
//! colony's nest alone.
//!
//! Two messages, JSON, short names (`Msg`):
//! - `{"k":"w","s":7,"c":[131,132]}`: a weave. Seat's own sequence number and the cells it laid a straw in
//!   since its last (at most `MAX_CELLS`). Sent by anyone, keeper too, when they weave, no more than
//!   `Pacer::weaver()` lets: a burst of 2, then one every 3.3 s on average, whatever the finger does; the
//!   bird itself takes nearly a second a straw, so a batch holds what a few seconds of weaving made.
//! - `{"k":"n","g":"00a3…","a":[[5,7],[9,2]]}`: the nest, from the keeper alone (the lowest seat): every
//!   cell's added straws as one hex digit (`CELLS` of them), and the last weave of each seat it has laid in
//!   since its last nest (at most `MAX_ACKS`). At most twice a second while it changes, every 4 s while it
//!   doesn't, and at once when someone new arrives: 400-odd bytes.
//!
//! Every seat draws the keeper's nest with the weaves it has seen that the keeper hasn't yet said it laid
//! (`Pending`), so a straw shows where its bird puts it, not a second later; a weave the keeper never
//! acknowledges is let go after `PENDING_S`. When the keeper leaves, the next lowest seat folds what it was
//! waiting on into its own nest and carries on: nothing resets.
//!
//! What comes in is checked before anything is touched: a message longer than `MAX_TEXT`, not JSON, of an
//! unknown kind, with a cell out of the grid, too many cells, a nest of the wrong length or a digit out of
//! range is dropped whole; a nest from anyone but the keeper is ignored; a weave older than the seat's last
//! (a replay) is ignored; and each seat may lay at most `Gate`'s straws (a burst of 12, then one a second),
//! so a stranger sending junk on purpose can't fill the nest or make anyone's screen busy. Memory is
//! capped everywhere (`MAX_SEATS` seats remembered, `MAX_PENDING` pending, `MAX_EVENTS` to animate).

use crate::nest::{ADDED_MAX, CELLS};
use serde::{Deserialize, Serialize};

/// The line to the others, as the frame gives it (the kit's friends line will stand behind this seam).
pub trait Net {
    /// my seat
    fn me(&self) -> u32;
    /// the seats in the world, mine too
    fn here(&self) -> Vec<u32>;
    /// whether I am the lowest seat (or alone)
    fn keeper(&self) -> bool;
    fn send(&mut self, text: String);
    /// what came in since the last call: (from seat, text)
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

/// The most cells one weave carries.
pub const MAX_CELLS: usize = 8;
/// The most seats a nest acknowledges.
pub const MAX_ACKS: usize = 64;
/// The longest text taken in (bytes): a full nest with every ack is under 1,000.
pub const MAX_TEXT: usize = 1400;
/// Seats remembered (their last weave, their gate); the oldest is forgotten past this.
pub const MAX_SEATS: usize = 256;
/// Weaves waiting on the keeper, and how long one waits before it's let go (s).
pub const MAX_PENDING: usize = 512;
pub const PENDING_S: f64 = 12.0;
/// Others' straws waiting to be shown (a bird flies each in).
pub const MAX_EVENTS: usize = 96;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "w")]
    Weave { s: u32, c: Vec<u16> },
    #[serde(rename = "n")]
    Nest { g: String, a: Vec<[u32; 2]> },
}

pub fn encode(m: &Msg) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// A message taken in, or None for anything that isn't exactly one of ours.
pub fn decode(text: &str) -> Option<Msg> {
    if text.len() > MAX_TEXT {
        return None;
    }
    let m: Msg = serde_json::from_str(text).ok()?;
    match &m {
        Msg::Weave { c, .. } => {
            if c.is_empty() || c.len() > MAX_CELLS || c.iter().any(|&x| x as usize >= CELLS) {
                return None;
            }
        }
        Msg::Nest { g, a } => {
            if g.len() != CELLS || a.len() > MAX_ACKS {
                return None;
            }
            if g.bytes().any(|b| hex(b).is_none_or(|v| v > ADDED_MAX)) {
                return None;
            }
        }
    }
    Some(m)
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn digits(g: &[u8; CELLS]) -> String {
    g.iter()
        .map(|&v| char::from(b"0123456789abcdef"[(v & 15) as usize]))
        .collect()
}

/// A rate: a bucket of `cap` tokens, `per_s` back a second, and at least `gap` seconds between takes.
#[derive(Clone, Debug)]
pub struct Pacer {
    pub cap: f64,
    pub per_s: f64,
    pub gap: f64,
    tokens: f64,
    last: f64,
    took: f64,
}

impl Pacer {
    pub fn new(cap: f64, per_s: f64, gap: f64) -> Pacer {
        Pacer {
            cap,
            per_s,
            gap,
            tokens: cap,
            last: f64::NEG_INFINITY,
            took: f64::NEG_INFINITY,
        }
    }
    /// A weaver's sends: a burst of 2, 0.3 a second after.
    pub fn weaver() -> Pacer {
        Pacer::new(2.0, 0.3, 0.5)
    }
    /// The keeper's nests: twice a second at most.
    pub fn keeper() -> Pacer {
        Pacer::new(2.0, 2.0, 0.5)
    }
    fn fill(&mut self, now: f64) {
        if self.last.is_finite() && now > self.last {
            self.tokens = (self.tokens + (now - self.last) * self.per_s).min(self.cap);
        }
        self.last = now;
    }
    pub fn ready(&mut self, now: f64) -> bool {
        self.fill(now);
        self.tokens >= 1.0 && now - self.took >= self.gap
    }
    pub fn take(&mut self, now: f64) -> bool {
        if !self.ready(now) {
            return false;
        }
        self.tokens -= 1.0;
        self.took = now;
        true
    }
    pub fn since(&self, now: f64) -> f64 {
        now - self.took
    }
}

/// What the world knows of one seat.
#[derive(Clone, Debug)]
struct Seat {
    seat: u32,
    /// its last weave taken
    last: Option<u32>,
    /// the keeper's last word on it
    acked: Option<u32>,
    /// how many straws it may still lay now, and when that was
    gate: f64,
    at: f64,
}

/// The straws a seat may lay: a burst of 12, then one a second.
const GATE_CAP: f64 = 12.0;
const GATE_PER_S: f64 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Pending {
    seat: u32,
    seq: u32,
    cell: u16,
    at: f64,
}

/// The shared nest as one seat sees it.
pub struct World {
    /// the keeper's nest (mine, when I keep it): added straws a cell
    pub grid: [u8; CELLS],
    pending: Vec<Pending>,
    seats: Vec<Seat>,
    /// weaves waiting to go, and my next number
    outbox: Vec<u16>,
    seq: u32,
    pacer: Pacer,
    snaps: Pacer,
    /// (keeper) laid since my last nest, and whose
    dirty: bool,
    acks: Vec<[u32; 2]>,
    /// who was here last step, and who kept it
    was_here: Vec<u32>,
    was_keeper: bool,
    /// others' straws to show: (seat, cell)
    pub events: Vec<(u32, u16)>,
    /// seats that arrived and left since the last look
    pub arrived: Vec<u32>,
    pub left: Vec<u32>,
    /// what was sent and taken (for the tests and the crowd's counts)
    pub sent: u64,
    pub dropped: u64,
}

impl Default for World {
    fn default() -> Self {
        World::new()
    }
}

impl World {
    pub fn new() -> World {
        World {
            grid: [0; CELLS],
            pending: Vec::new(),
            seats: Vec::new(),
            outbox: Vec::new(),
            seq: 0,
            pacer: Pacer::weaver(),
            snaps: Pacer::keeper(),
            dirty: false,
            acks: Vec::new(),
            was_here: Vec::new(),
            was_keeper: false,
            events: Vec::new(),
            arrived: Vec::new(),
            left: Vec::new(),
            sent: 0,
            dropped: 0,
        }
    }

    /// The nest to draw: the keeper's, and what is waiting on it.
    pub fn view(&self) -> [u8; CELLS] {
        let mut v = self.grid;
        for p in &self.pending {
            let c = &mut v[p.cell as usize];
            *c = (*c + 1).min(ADDED_MAX);
        }
        v
    }

    /// The keeper's nest as it would send it now, without its acknowledgements (the check's strangers).
    pub fn nest_text(&self) -> String {
        encode(&Msg::Nest {
            g: digits(&self.grid),
            a: Vec::new(),
        })
    }

    /// Whether I may lay a straw now (my outbox has room).
    pub fn can_weave(&self) -> bool {
        self.outbox.len() < MAX_CELLS
    }

    /// I laid a straw in `cell`, at `now`.
    pub fn weave(&mut self, net: &dyn Net, cell: usize, now: f64) -> bool {
        if cell >= CELLS || !self.can_weave() {
            return false;
        }
        self.outbox.push(cell as u16);
        if net.keeper() {
            self.lay(cell);
        } else {
            self.pending_push(Pending {
                seat: net.me(),
                seq: self.seq + 1,
                cell: cell as u16,
                at: now,
            });
        }
        true
    }

    fn lay(&mut self, cell: usize) {
        if self.grid[cell] < ADDED_MAX {
            self.grid[cell] += 1;
            self.dirty = true;
        }
    }

    fn pending_push(&mut self, p: Pending) {
        if self.pending.len() >= MAX_PENDING {
            self.pending.remove(0);
        }
        self.pending.push(p);
    }

    fn seat_mut(&mut self, seat: u32, now: f64) -> &mut Seat {
        if let Some(i) = self.seats.iter().position(|s| s.seat == seat) {
            return &mut self.seats[i];
        }
        if self.seats.len() >= MAX_SEATS {
            // forget the one heard from longest ago
            let old = (0..self.seats.len())
                .min_by(|&a, &b| self.seats[a].at.total_cmp(&self.seats[b].at))
                .unwrap_or(0);
            self.seats.swap_remove(old);
        }
        self.seats.push(Seat {
            seat,
            last: None,
            acked: None,
            gate: GATE_CAP,
            at: now,
        });
        let n = self.seats.len() - 1;
        &mut self.seats[n]
    }

    /// One step: who is here, what came in, what to send.
    pub fn step(&mut self, net: &mut dyn Net, now: f64) {
        self.notice(net);
        for (from, text) in net.take() {
            match decode(&text) {
                Some(m) => self.take(net, from, m, now),
                None => self.dropped += 1,
            }
        }
        let keeper_now = net.keeper();
        if keeper_now && !self.was_keeper {
            // I keep it now: what I was waiting on is laid
            for p in std::mem::take(&mut self.pending) {
                self.lay(p.cell as usize);
                if p.seat != net.me() {
                    self.ack(p.seat, p.seq);
                }
            }
            self.dirty = true;
        }
        self.was_keeper = keeper_now;
        self.pending.retain(|p| now - p.at < PENDING_S);
        self.send(net, now);
    }

    fn notice(&mut self, net: &dyn Net) {
        let mut here = net.here();
        here.sort_unstable();
        here.dedup();
        let me = net.me();
        for s in &here {
            if *s != me && self.was_here.binary_search(s).is_err() && self.arrived.len() < 64 {
                self.arrived.push(*s);
                // a newcomer hears the nest at once
                self.dirty = true;
            }
        }
        for s in &self.was_here {
            if *s != me && here.binary_search(s).is_err() && self.left.len() < 64 {
                self.left.push(*s);
            }
        }
        let gone: Vec<u32> = self
            .was_here
            .iter()
            .filter(|s| here.binary_search(s).is_err())
            .copied()
            .collect();
        if !gone.is_empty() {
            self.events.retain(|e| !gone.contains(&e.0));
        }
        self.was_here = here;
    }

    fn keeper_seat(&self, net: &dyn Net) -> Option<u32> {
        self.was_here.first().copied().or(Some(net.me()))
    }

    fn take(&mut self, net: &dyn Net, from: u32, m: Msg, now: f64) {
        if from == net.me() {
            return;
        }
        match m {
            Msg::Weave { s, c } => self.take_weave(net, from, s, &c, now),
            Msg::Nest { g, a } => {
                if net.keeper() || self.keeper_seat(net) != Some(from) {
                    return;
                }
                for (i, b) in g.bytes().enumerate() {
                    self.grid[i] = hex(b).unwrap_or(0).min(ADDED_MAX);
                }
                for [seat, seq] in a {
                    let st = self.seat_mut(seat, now);
                    st.acked = Some(st.acked.map_or(seq, |x| x.max(seq)));
                }
                let seats = &self.seats;
                self.pending.retain(|p| {
                    seats
                        .iter()
                        .find(|s| s.seat == p.seat)
                        .and_then(|s| s.acked)
                        .is_none_or(|acked| p.seq > acked)
                });
            }
        }
    }

    fn take_weave(&mut self, net: &dyn Net, from: u32, s: u32, cells: &[u16], now: f64) {
        let st = self.seat_mut(from, now);
        if st.last.is_some_and(|l| s <= l) {
            return; // a replay, or out of order
        }
        st.last = Some(s);
        // (its nest may have come first: what the keeper has laid isn't waited on again)
        let laid = st.acked.is_some_and(|a| s <= a);
        st.gate = (st.gate + (now - st.at).max(0.0) * GATE_PER_S).min(GATE_CAP);
        st.at = now;
        let allowed = (st.gate.floor() as usize).min(cells.len());
        st.gate -= allowed as f64;
        let keeper = net.keeper();
        for &c in &cells[..allowed] {
            if keeper {
                self.lay(c as usize);
            } else if !laid {
                self.pending_push(Pending {
                    seat: from,
                    seq: s,
                    cell: c,
                    at: now,
                });
            }
            if self.events.len() < MAX_EVENTS {
                self.events.push((from, c));
            }
        }
        if keeper && allowed > 0 {
            self.ack(from, s);
        }
    }

    fn ack(&mut self, seat: u32, seq: u32) {
        if let Some(a) = self.acks.iter_mut().find(|a| a[0] == seat) {
            a[1] = a[1].max(seq);
        } else if self.acks.len() < MAX_ACKS {
            self.acks.push([seat, seq]);
        }
    }

    fn send(&mut self, net: &mut dyn Net, now: f64) {
        if net.here().len() <= 1 {
            // no one to tell
            self.outbox.clear();
            return;
        }
        if !self.outbox.is_empty() && self.pacer.take(now) {
            self.seq += 1;
            let c = std::mem::take(&mut self.outbox);
            net.send(encode(&Msg::Weave { s: self.seq, c }));
            self.sent += 1;
            if net.keeper() {
                // the keeper laid its own already: its nest says so, so no one waits on them
                self.ack(net.me(), self.seq);
            }
        }
        if net.keeper() && net.here().len() > 1 {
            let due = self.dirty || self.snaps.since(now) >= 4.0;
            if due && self.snaps.take(now) {
                let a = std::mem::take(&mut self.acks);
                net.send(encode(&Msg::Nest {
                    g: digits(&self.grid),
                    a,
                }));
                self.sent += 1;
                self.dirty = false;
            }
        }
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
