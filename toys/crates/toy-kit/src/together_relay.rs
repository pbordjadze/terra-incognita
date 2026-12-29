//! The relay in memory, for the checks: several hosts in one process (a plan's `friend`, the monkey's), as
//! if each were on its own phone, their sockets to one relay that does what `tools/together/room.mjs` does,
//! each word arriving `lag` seconds after it was sent. A world's room (`/v1/world-<id>`) takes up to
//! `WORLD_MOST` and paces each seat and the whole room as room.mjs does (its day's ceiling is left out: a
//! check never reaches it).

use super::{Ask, Op, MOST, MOST_TEXT, PING_TEXT, WORLD_MOST};
use std::collections::BTreeMap;

/// room.mjs's WORLD_SEAT_RATE, WORLD_SEAT_BURST, WORLD_ROOM_RATE and WORLD_ROOM_BURST.
pub const WORLD_SEAT_RATE: f64 = 4.0;
pub const WORLD_SEAT_BURST: f64 = 12.0;
pub const WORLD_ROOM_RATE: f64 = 25.0;
pub const WORLD_ROOM_BURST: f64 = 50.0;

/// A token bucket: `rate` a second, `burst` at most.
#[derive(Clone, Copy, Default)]
struct Bucket {
    left: f64,
    at: f64,
}

impl Bucket {
    fn full(burst: f64, now: f64) -> Bucket {
        Bucket {
            left: burst,
            at: now,
        }
    }
    fn take(&mut self, rate: f64, burst: f64, now: f64) -> bool {
        self.left = (self.left + (now - self.at).max(0.0) * rate).min(burst);
        self.at = now;
        if self.left >= 1.0 {
            self.left -= 1.0;
            true
        } else {
            false
        }
    }
}

/// One phone's socket.
pub type Phone = usize;

#[derive(Default)]
struct Room {
    most: u8,
    seats: BTreeMap<u8, Phone>,
    /// Each seat's last word (a text, a ping, its arrival).
    heard: BTreeMap<u8, f64>,
    /// A world's: each seat's pace and the room's.
    world: bool,
    paced: BTreeMap<u8, Bucket>,
    pace: Bucket,
    /// Texts a world's room dropped for its pace (for tests).
    dropped: usize,
}

/// A seat not heard from for this long goes to a newcomer the room has no other seat for (room.mjs, STALE).
pub const STALE: f64 = 30.0;

/// A relay and the words on their way.
pub struct Relay {
    lag: f64,
    rooms: BTreeMap<String, Room>,
    /// Each phone's room and seat, while its socket is open.
    on: BTreeMap<Phone, (String, Option<u8>)>,
    /// Words due at a time, in the order sent.
    going: Vec<(f64, Going)>,
}

enum Going {
    /// A socket arriving at its room.
    Arrive(Phone, String),
    /// A text from a phone, to the others in its room.
    Text(Phone, String),
    /// Something for one phone.
    To(Phone, Ask),
}

impl Relay {
    pub fn new(lag: f64) -> Relay {
        Relay {
            lag: lag.max(0.0),
            rooms: BTreeMap::new(),
            on: BTreeMap::new(),
            going: Vec::new(),
        }
    }

    /// What phone `p`'s frame was asked to do, at `now`.
    pub fn op(&mut self, p: Phone, op: Op, now: f64) {
        let at = now + self.lag;
        match op {
            Op::Open { path } => {
                self.leave(p, now);
                self.going.push((at, Going::Arrive(p, path)));
            }
            Op::Send { text } => self.going.push((at, Going::Text(p, text))),
            Op::Close => self.leave(p, now),
        }
    }

    /// Phone `p`'s line drops (a tunnel, a closed lid): its socket says closed, the others see it go.
    pub fn drop_phone(&mut self, p: Phone, now: f64) {
        if self.on.contains_key(&p) {
            self.leave(p, now);
            self.going.push((now, Going::To(p, Ask::Closed)));
        }
    }

    /// Phone `p`'s socket dies without a close reaching the relay (a tunnel, a phone asleep): its frame says
    /// closed, but the relay keeps its seat until it has gone quiet for `STALE`.
    pub fn vanish(&mut self, p: Phone, now: f64) {
        if self.on.remove(&p).is_some() {
            self.going
                .retain(|(_, g)| !matches!(g, Going::Arrive(q, _) | Going::Text(q, _) if *q == p));
            self.going.push((now, Going::To(p, Ask::Closed)));
        }
    }

    /// What reaches each phone by `now`.
    pub fn due(&mut self, now: f64) -> Vec<(Phone, Ask)> {
        let mut out = Vec::new();
        // (all that is due, in the order sent; what that sends at once is due in the next round)
        while self.going.iter().any(|(at, _)| *at <= now) {
            let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.going)
                .into_iter()
                .partition(|(at, _)| *at <= now);
            self.going = rest;
            for (_, g) in due {
                match g {
                    Going::Arrive(p, path) => self.arrive(p, &path, now, &mut out),
                    Going::Text(p, text) => self.pass(p, text, now),
                    Going::To(p, a) => out.push((p, a)),
                }
            }
        }
        out
    }

    fn arrive(&mut self, p: Phone, path: &str, now: f64, out: &mut Vec<(Phone, Ask)>) {
        let world = path.starts_with("/v1/world-");
        let top = if world { WORLD_MOST } else { MOST };
        let (room, most) = match path.split_once("?most=") {
            Some((r, m)) => (r.to_string(), m.parse::<u8>().unwrap_or(2).clamp(2, top)),
            None => (path.to_string(), if world { 64 } else { 2 }),
        };
        out.push((p, Ask::Opened));
        let r = self.rooms.entry(room.clone()).or_insert_with(|| Room {
            most,
            world,
            pace: Bucket::full(WORLD_ROOM_BURST, now),
            ..Room::default()
        });
        if r.seats.len() >= r.most as usize {
            let quiet: Vec<u8> = r
                .seats
                .keys()
                .copied()
                .filter(|s| now - r.heard.get(s).copied().unwrap_or(now) > STALE)
                .collect();
            for s in quiet {
                r.seats.remove(&s);
                r.heard.remove(&s);
            }
        }
        let Some(seat) = (0..r.most).find(|s| !r.seats.contains_key(s)) else {
            out.push((p, Ask::Got(r#"{"full":true}"#.into())));
            out.push((p, Ask::Closed));
            return;
        };
        r.seats.insert(seat, p);
        r.heard.insert(seat, now);
        r.paced.insert(seat, Bucket::full(WORLD_SEAT_BURST, now));
        self.on.insert(p, (room.clone(), Some(seat)));
        let here = self.here(&room);
        out.push((p, Ask::Got(format!(r#"{{"you":{seat},"here":{here}}}"#))));
        self.tell_others(&room, p, format!(r#"{{"here":{here}}}"#), now);
    }

    fn pass(&mut self, p: Phone, text: String, now: f64) {
        let Some((room, Some(seat))) = self.on.get(&p).cloned() else {
            return;
        };
        if text.len() > MOST_TEXT || text.is_empty() {
            return;
        }
        let Some(r) = self.rooms.get_mut(&room) else {
            return;
        };
        r.heard.insert(seat, now);
        if text != PING_TEXT && r.world {
            let keeper = r.seats.keys().next() == Some(&seat);
            let own = r
                .paced
                .entry(seat)
                .or_insert_with(|| Bucket::full(WORLD_SEAT_BURST, now))
                .take(WORLD_SEAT_RATE, WORLD_SEAT_BURST, now);
            // (the keeper's world goes through however busy the room is: only its own pace holds it)
            if !own || !(keeper || r.pace.take(WORLD_ROOM_RATE, WORLD_ROOM_BURST, now)) {
                r.dropped += 1;
                return;
            }
        }
        if text == PING_TEXT {
            self.going
                .push((now + self.lag, Going::To(p, Ask::Got("pong".into()))));
            return;
        }
        let m = serde_json::json!({ "from": seat, "m": text }).to_string();
        self.tell_others(&room, p, m, now);
    }

    fn leave(&mut self, p: Phone, now: f64) {
        let Some((room, seat)) = self.on.remove(&p) else {
            return;
        };
        // (what it sent that hadn't arrived is lost with it)
        self.going
            .retain(|(_, g)| !matches!(g, Going::Arrive(q, _) | Going::Text(q, _) if *q == p));
        if let Some(r) = self.rooms.get_mut(&room) {
            if let Some(s) = seat.filter(|s| r.seats.get(s) == Some(&p)) {
                r.seats.remove(&s);
                r.heard.remove(&s);
                r.paced.remove(&s);
            }
            if r.seats.is_empty() {
                self.rooms.remove(&room);
                return;
            }
        }
        let here = self.here(&room);
        self.tell_others(&room, p, format!(r#"{{"here":{here}}}"#), now);
    }

    fn here(&self, room: &str) -> String {
        let seats: Vec<u8> = self
            .rooms
            .get(room)
            .map(|r| r.seats.keys().copied().collect())
            .unwrap_or_default();
        serde_json::to_string(&seats).unwrap_or_else(|_| "[]".into())
    }

    fn tell_others(&mut self, room: &str, p: Phone, text: String, now: f64) {
        let Some(r) = self.rooms.get(room) else {
            return;
        };
        for q in r.seats.values().copied().filter(|q| *q != p) {
            self.going
                .push((now + self.lag, Going::To(q, Ask::Got(text.clone()))));
        }
    }
}

impl Relay {
    /// How many texts the world rooms dropped for their pace.
    pub fn dropped(&self) -> usize {
        self.rooms.values().map(|r| r.dropped).sum()
    }
}
