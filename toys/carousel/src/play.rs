//! One phone's game, apart from its picture and sound: its sea, its line to the others, the orca it swims
//! and the room's comings and goings, moved one frame on by `step`. The toy's `update` calls it, and so do
//! the tests that put two phones on one relay (`tests/together.rs`), so what they prove is what plays.

use crate::net::{self, Net, Seen};
use crate::sea::{Sea, Steer, RING, STEP};
use toy_kit::together::Line;

pub struct Play {
    pub sea: Sea,
    pub net: Net,
    /// the slot this phone swims
    pub me: usize,
    pub seats: Vec<u8>,
    pub steer: Steer,
    /// this phone has left its room: its orca dives with the friends' (as it does on theirs), and comes up
    /// again alone once it is gone
    pub away: bool,
    pub started: bool,
}

impl Play {
    /// A sea already going: `ahead` seconds of it run before the clock's 0.
    pub fn new(ahead: f64) -> Play {
        let mut sea = Sea::new(-ahead);
        sea.seat(&[0], -ahead);
        let mut upto = -ahead;
        while upto < 0.0 {
            upto += STEP;
            while let Some(t) = sea.due(upto) {
                sea.swim(0, Steer::default(), STEP, t);
                sea.run(t, STEP);
            }
        }
        Play {
            sea,
            net: Net::default(),
            me: 0,
            seats: Vec::with_capacity(RING),
            steer: Steer::default(),
            away: false,
            started: false,
        }
    }

    /// The shared clock now, from this phone's `t`.
    pub fn now(&self, t: f64) -> f64 {
        self.net.now(t)
    }

    /// One frame at this phone's time `t`: the line's news and messages taken in, the seats, the keeper's
    /// slaps decided, the world stepped on the shared clock's grid, and this phone's word sent. Returns what
    /// the picture and sound should show of the news.
    pub fn step(&mut self, line: &mut Line, t: f64) -> Vec<Seen> {
        if !self.started {
            self.started = true;
            // the opening ran up to 0 on its own clock: bring it to the shell's
            self.sea.shift(t);
        }
        let asks = self.net.take(line, &mut self.sea, t);
        let seen = std::mem::take(&mut self.net.seen);
        for s in &seen {
            match *s {
                Seen::Went(i) => self.net.forget(i),
                Seen::Parted => self.away = true,
                _ => {}
            }
        }
        self.seat(line, t);
        let now = self.now(t);
        let me = self.me;
        let keeper = line.keeper();
        if keeper {
            for (by, a, at) in asks {
                if let Some(s) = self.sea.strike(by, a, at) {
                    Net::struck(line, &s);
                }
            }
        }
        // the world moves on the shared clock's fixed steps, never by this phone's frames
        let offset = now - t;
        while let Some(ts) = self.sea.due(now) {
            self.sea.swim(me, self.steer, STEP, ts);
            self.net.friends(&mut self.sea, me, ts - offset, STEP);
            if keeper {
                self.sea.run(ts, STEP);
            } else {
                self.sea.follow(STEP);
            }
        }
        self.net.tell(line, &self.sea, me, t);
        seen
    }

    /// The room's comings and goings, and which orca is this phone's.
    fn seat(&mut self, line: &Line, t: f64) {
        let me = net::mine(line, self.me);
        net::seats(line, me, &mut self.seats);
        self.net.me = me;
        if me != self.me {
            // a new seat (joining a room, or a reconnect): my orca comes up again where it was, under its
            // new seat's figure, and blows; so do the friends already in the water here, as they do on
            // their phones when I come
            let mut o = self.sea.orcas[self.me];
            o.on = true;
            o.here = 0.02;
            self.sea.orcas[me] = o;
            for (i, f) in self.sea.orcas[..RING].iter_mut().enumerate() {
                if i != me && f.on {
                    f.here = f.here.min(0.02);
                }
            }
            self.me = me;
        }
        if self.away {
            let o = self.sea.orcas[me];
            if line.with_friends() || (!o.on && o.here <= 0.0) {
                self.away = false;
            } else {
                self.seats.retain(|&s| s as usize != me);
            }
        }
        let now = self.now(t);
        self.sea.seat(&self.seats, now);
    }
}
