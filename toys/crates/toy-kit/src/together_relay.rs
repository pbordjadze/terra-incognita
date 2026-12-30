//! The relay in memory, for the checks: several hosts in one process (a plan's `friend`, the monkey's), as
//! if each were on its own phone, their sockets to one relay that does what `tools/together/room.mjs` does,
//! each word arriving `lag` seconds after it was sent. Round a big screen (`together_screen.rs`) as the relay
//! does: the screen's seat told to all, a pad's words to the screen only, the screen's to every pad.

use super::{Ask, Op, MOST_ROOM, MOST_TEXT, PING_TEXT};
use std::collections::BTreeMap;

/// One phone's socket.
pub type Phone = usize;

#[derive(Default)]
struct Room {
    most: u8,
    seats: BTreeMap<u8, Phone>,
    /// A screen has been in this room (it is played round one), and its seat while it is here.
    screened: bool,
    screen: Option<u8>,
    /// Each seat's last word (a text, a ping, its arrival).
    heard: BTreeMap<u8, f64>,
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
        let (room, query) = path.split_once('?').unwrap_or((path, ""));
        let room = room.to_string();
        let mut most = 2;
        let mut screen = false;
        for kv in query.split('&') {
            match kv.split_once('=') {
                Some(("most", m)) => most = m.parse::<u8>().unwrap_or(2).clamp(2, MOST_ROOM),
                Some(("screen", "1")) => screen = true,
                _ => {}
            }
        }
        out.push((p, Ask::Opened));
        let r = self.rooms.entry(room.clone()).or_insert_with(|| Room {
            most,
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
                if r.screen == Some(s) {
                    r.screen = None;
                }
            }
        }
        let Some(seat) = (0..r.most).find(|s| !r.seats.contains_key(s)) else {
            out.push((p, Ask::Got(r#"{"full":true}"#.into())));
            out.push((p, Ask::Closed));
            return;
        };
        r.seats.insert(seat, p);
        r.heard.insert(seat, now);
        // (the newest to ask is the screen: a screen whose old socket the relay hasn't yet seen close
        // comes back as the screen, and the old seat, if it is still there, plays as a pad)
        if screen {
            r.screen = Some(seat);
            r.screened = true;
        }
        self.on.insert(p, (room.clone(), Some(seat)));
        let here = self.here(&room);
        out.push((p, Ask::Got(format!(r#"{{"you":{seat},{here}}}"#))));
        self.tell_others(&room, p, format!("{{{here}}}"), now, None);
    }

    fn pass(&mut self, p: Phone, text: String, now: f64) {
        let Some((room, Some(seat))) = self.on.get(&p).cloned() else {
            return;
        };
        if text.len() > MOST_TEXT || text.is_empty() {
            return;
        }
        if let Some(r) = self.rooms.get_mut(&room) {
            r.heard.insert(seat, now);
        }
        if text == PING_TEXT {
            self.going
                .push((now + self.lag, Going::To(p, Ask::Got("pong".into()))));
            return;
        }
        let m = serde_json::json!({ "from": seat, "m": text }).to_string();
        // (round a big screen a pad speaks to the screen only; the screen to every pad)
        let only = self
            .rooms
            .get(&room)
            .filter(|r| r.screened && r.screen != Some(seat))
            .map(|r| r.screen);
        match only {
            Some(None) => {}
            Some(Some(s)) => self.tell_others(&room, p, m, now, Some(s)),
            None => self.tell_others(&room, p, m, now, None),
        }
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
                if r.screen == Some(s) {
                    r.screen = None;
                }
                r.heard.remove(&s);
            }
            if r.seats.is_empty() {
                self.rooms.remove(&room);
                return;
            }
        }
        let here = self.here(&room);
        self.tell_others(&room, p, format!("{{{here}}}"), now, None);
    }

    /// `"here":[..]`, and round a big screen `,"screen":<seat or -1>`.
    fn here(&self, room: &str) -> String {
        let Some(r) = self.rooms.get(room) else {
            return r#""here":[]"#.into();
        };
        let seats: Vec<u8> = r.seats.keys().copied().collect();
        let here = serde_json::to_string(&seats).unwrap_or_else(|_| "[]".into());
        if r.screened {
            let s = r.screen.map_or(-1, i16::from);
            format!(r#""here":{here},"screen":{s}"#)
        } else {
            format!(r#""here":{here}"#)
        }
    }

    /// Tells everyone in `room` but phone `p` (or only `seat`).
    fn tell_others(&mut self, room: &str, p: Phone, text: String, now: f64, seat: Option<u8>) {
        let Some(r) = self.rooms.get(room) else {
            return;
        };
        let to = r
            .seats
            .iter()
            .filter(|(s, _)| seat.is_none_or(|only| **s == only))
            .map(|(_, q)| *q);
        for q in to.filter(|q| *q != p) {
            self.going
                .push((now + self.lag, Going::To(q, Ask::Got(text.clone()))));
        }
    }
}
