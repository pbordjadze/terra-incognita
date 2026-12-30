//! Playing together: who keeps which station, what each phone says and what it takes from the others.
//!
//! Each reader's phone runs their own station (their arms, the signals they finish) and says it whenever it
//! changes; the keeper runs the rest of the line on its clock and says all of it four times a second; the
//! others adopt it. A friend who comes is seen running their pennant up the mast of the station beside
//! yours, in their colour, with a light behind it, and heard on their own stop; one who goes takes it down,
//! and the station's stationnaire carries on from where they left it.

use crate::line::{Keep, TOWERS};
use crate::sig::Arms;
use crate::{keeps, net, Chappe, ALONE};
use toy_kit::together::{Msg, News};
use toy_kit::Ctx;

/// What this phone last said of its own station: its arms, its carry and its count.
pub(crate) type Said = (Arms, Option<(u8, Arms)>, u32);

/// The keeper's line this often, a reader's own station at least this often (seconds).
const SNAP_S: f64 = 0.25;
const MINE_S: f64 = 1.0;
const MINE_MIN_S: f64 = 0.07;
/// A friend's station heard from directly in this long is not taken from the keeper's line.
const FRESH_S: f64 = 1.0;

impl Chappe {
    pub(crate) fn together(&mut self, ctx: &mut Ctx) {
        let news = ctx.together.take_news();
        for n in news {
            match n {
                News::Joined(_) => self.adopted = false,
                News::Parted => {
                    self.adopted = true;
                }
                News::Came(_) | News::Went(_) => {}
            }
        }
        let line = &ctx.together;
        // in a room (even before a friend comes) the reader keeps their seat's station; alone, the one they had
        let seat = line.me();
        let mine = match seat {
            Some(s) => net::tower_of(s).unwrap_or(ALONE),
            None => self.world.mine,
        };
        if mine != self.world.mine {
            self.turning = self.now;
            self.world.mine = mine;
            self.fingers.clear();
        }
        if self.seat.is_some() && seat.is_none() {
            self.left = self.world.clock;
        }
        self.seat = seat;
        if let Some(s) = seat {
            self.was_seat = s;
        }
        self.world.keeper = line.keeper() || seat.is_none();
        let ks = if seat.is_some() {
            keeps(line.here(), None)
        } else {
            keeps(&[], Some(mine))
        };
        self.handed(ks);
        let msgs = ctx.together.take();
        let me = ctx.together.me();
        let keeper_seat = ctx.together.here().first().copied();
        for m in msgs {
            if Some(m.from) == me {
                continue;
            }
            self.heard_from(&m, keeper_seat);
        }
        if self.world.keeper && ctx.together.with_friends() && self.now - self.snap_t >= SNAP_S {
            self.snap_t = self.now;
            ctx.together.send(net::snapshot(&self.world));
        }
    }

    /// Stations changing hands: a reader coming up one or going, marked on the line's clock and heard.
    fn handed(&mut self, ks: [Keep; TOWERS]) {
        let clock = self.world.clock;
        let ear = crate::score::Ear {
            mine: self.world.mine,
            seat: self.seat,
        };
        let mut cues = Vec::new();
        for (t, k) in ks.iter().enumerate() {
            let was = self.world.towers[t].keep;
            if was == *k {
                continue;
            }
            let tw = &mut self.world.towers[t];
            match (was, *k) {
                (Keep::Itself, Keep::Seat(_)) => tw.came = clock,
                (Keep::Seat(s), Keep::Itself) => {
                    tw.went = clock;
                    self.last[t] = s;
                    tw.ai = crate::ai::Ai::default();
                }
                _ => {}
            }
            if let Keep::Seat(s) = *k {
                self.last[t] = s;
            }
            tw.keep = *k;
            if self.seat.is_some() && t != self.world.mine {
                ear.friend(t, matches!(k, Keep::Seat(_)), &mut cues);
            }
        }
        if !cues.is_empty() {
            let light = self.world.light();
            self.sound.tell(&cues, 0.35 + 0.35 * light, 0.0, 0.0);
        }
    }

    fn heard_from(&mut self, m: &Msg, keeper_seat: Option<u8>) {
        let Some(msg) = net::read(&m.text) else {
            return;
        };
        if let Some(v) = &msg.t {
            if let Some(nums) = net::tower(v) {
                let t = nums.0;
                let theirs = net::tower_of(m.from) == Some(t)
                    && self.world.towers[t].keep == Keep::Seat(m.from)
                    && t != self.world.mine;
                if theirs {
                    self.heard[t] = self.world.clock;
                    net::take_tower(&mut self.world, nums);
                }
            }
        }
        if let Some((i, on)) = msg.r {
            if (i as usize) < self.world.on.len() {
                self.world.on[i as usize] = on;
            }
        }
        if let Some(s) = &msg.s {
            if !self.world.keeper && Some(m.from) == keeper_seat {
                let mut fresh = [false; TOWERS];
                for (t, f) in fresh.iter_mut().enumerate() {
                    *f = self.world.clock - self.heard[t] < FRESH_S;
                }
                if net::apply(&mut self.world, s, self.adopted, &fresh).is_some() {
                    self.adopted = true;
                }
            }
        }
    }

    /// Says this reader's own station when it changed (or now and then).
    pub(crate) fn send_mine(&mut self, ctx: &mut Ctx) {
        if !ctx.together.with_friends() || self.seat.is_none() {
            return;
        }
        let t = &self.world.towers[self.world.mine];
        let now = (t.want, t.carry, t.finishes);
        let changed = self.sent != Some(now);
        let due = self.now - self.sent_t >= MINE_S;
        if (changed && self.now - self.sent_t >= MINE_MIN_S) || due {
            self.sent = Some(now);
            self.sent_t = self.now;
            ctx.together.send(net::mine(&self.world, self.world.mine));
        }
    }
}
