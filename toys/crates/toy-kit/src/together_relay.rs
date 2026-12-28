//! The relay in memory, for the checks: several hosts in one process (a plan's `friend`, the monkey's), as
//! if each were on its own phone, their sockets to one relay that does what `tools/together/room.mjs` does,
//! each word arriving `lag` seconds after it was sent.

use super::{Ask, Op, MOST, MOST_TEXT};
use std::collections::BTreeMap;

/// One phone's socket.
pub type Phone = usize;

#[derive(Default)]
struct Room {
    most: u8,
    seats: BTreeMap<u8, Phone>,
}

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

    /// What reaches each phone by `now`.
    pub fn due(&mut self, now: f64) -> Vec<(Phone, Ask)> {
        let mut out = Vec::new();
        while let Some(i) = self.going.iter().position(|(at, _)| *at <= now) {
            let (_, g) = self.going.remove(i);
            match g {
                Going::Arrive(p, path) => self.arrive(p, &path, now, &mut out),
                Going::Text(p, text) => self.pass(p, text, now),
                Going::To(p, a) => out.push((p, a)),
            }
        }
        out
    }

    fn arrive(&mut self, p: Phone, path: &str, now: f64, out: &mut Vec<(Phone, Ask)>) {
        let (room, most) = match path.split_once("?most=") {
            Some((r, m)) => (r.to_string(), m.parse::<u8>().unwrap_or(2).clamp(2, MOST)),
            None => (path.to_string(), 2),
        };
        out.push((p, Ask::Opened));
        let r = self.rooms.entry(room.clone()).or_insert_with(|| Room {
            most,
            ..Room::default()
        });
        let Some(seat) = (0..r.most).find(|s| !r.seats.contains_key(s)) else {
            out.push((p, Ask::Got(r#"{"full":true}"#.into())));
            out.push((p, Ask::Closed));
            return;
        };
        r.seats.insert(seat, p);
        self.on.insert(p, (room.clone(), Some(seat)));
        let here = self.here(&room);
        out.push((p, Ask::Got(format!(r#"{{"you":{seat},"here":{here}}}"#))));
        self.tell_others(&room, p, format!(r#"{{"here":{here}}}"#), now);
    }

    fn pass(&mut self, p: Phone, text: String, now: f64) {
        let Some((room, Some(seat))) = self.on.get(&p).cloned() else {
            return;
        };
        if text.len() > MOST_TEXT {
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
            if let Some(s) = seat {
                r.seats.remove(&s);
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
