//! The keeper's rules: each frame, from where every hunter is and what they have done, it moves the hunt on
//! (the reserve's own bird comes to a call and leads; the smoke rises; a cut opens the nest or angers the
//! bees; the day turns). A friend's bird is theirs to fly: the keeper only reads where it is.

use crate::hunt::{
    perch, tree_at, tree_x, wax_at, Bird, Dice, Hunter, Phase, World, CALL, CHOPS, DAY, FEAST,
    REACH, WAITS,
};

/// The chance a call brings a bird when none is leading (the study's 66%), and how often one comes
/// unasked (drawn: about one every half minute).
pub const ANSWER: f64 = 0.66;
const UNASKED: f64 = 30.0;

/// What the keeper remembers between frames.
#[derive(Clone, Debug)]
pub struct Keep {
    pub dice: Dice,
    /// each seat's calls and cuts as last seen: (seat, calls, chops)
    seen: Vec<(u8, u32, u32)>,
    /// when a bird that heard the call will come (clock)
    pending: Option<f64>,
    last_roll: f64,
    next_chat: f64,
    /// how long the reserve's bird has had a hunter beneath it
    under: f64,
    /// the reserve's bird is flying off
    leaving: bool,
}

impl Keep {
    pub fn new(seed: u32) -> Keep {
        Keep {
            dice: Dice(seed ^ 0x51ed_270b),
            seen: Vec::with_capacity(8),
            pending: None,
            last_roll: -10.0,
            next_chat: 0.0,
            under: 0.0,
            leaving: false,
        }
    }

    /// The calls and cuts made by `seat` since last seen (none the first time a seat is seen).
    fn news(&mut self, seat: u8, h: &Hunter) -> (u32, u32) {
        if let Some(s) = self.seen.iter_mut().find(|s| s.0 == seat) {
            let calls = h.calls.wrapping_sub(s.1).min(3);
            let chops = h.chops.wrapping_sub(s.2).min(3);
            s.1 = h.calls;
            s.2 = h.chops;
            (calls, chops)
        } else {
            if self.seen.len() >= 8 {
                self.seen.remove(0);
            }
            self.seen.push((seat, h.calls, h.chops));
            (0, 0)
        }
    }

    pub fn forget(&mut self, seat: u8) {
        self.seen.retain(|s| s.0 != seat);
    }
}

/// Who is in the woods this frame: every hunter (seat and state) and a friend's bird, if one plays it.
pub struct Party<'a> {
    pub hunters: &'a [(u8, Hunter)],
    pub bird: Option<&'a Bird>,
}

impl Party<'_> {
    /// Where the hunters are, on the whole: the one furthest along the trail (the bird leads him).
    pub fn lead(&self) -> f64 {
        self.hunters
            .iter()
            .map(|h| h.1.x)
            .fold(f64::NEG_INFINITY, f64::max)
            .max(-crate::hunt::FAR)
    }

    fn nearest(&self, x: f64) -> f64 {
        self.hunters
            .iter()
            .map(|h| (h.1.x - x).abs())
            .fold(f64::INFINITY, f64::min)
    }

    pub fn bird<'b>(&'b self, w: &'b World) -> &'b Bird {
        self.bird.unwrap_or(&w.bird)
    }
}

/// One frame of the hunt, `dt` seconds on.
pub fn step(w: &mut World, k: &mut Keep, p: &Party, dt: f64) {
    let day = (w.clock / DAY).floor();
    w.clock += dt;
    if (w.clock / DAY).floor() > day {
        w.best = w.best.max(w.combs);
        w.combs = 0;
    }
    let mut calls = 0;
    let mut chops = 0;
    let nest = w.nest_x();
    for (seat, h) in p.hunters {
        let (c, x) = k.news(*seat, h);
        calls += c;
        if (h.x - nest).abs() < REACH + 0.8 {
            chops += x;
        }
    }
    if calls > 0 {
        w.patience = (w.patience + 0.45 * calls as f64).min(1.0);
    }
    match p.bird {
        Some(b) => led_by_friend(w, k, p, b),
        None => reserve(w, k, p, calls > 0, dt),
    }
    work(w, p, chops, dt);
}

/// The hunters at the nest: the smoke they hold up, the cuts they make.
fn work(w: &mut World, p: &Party, chops: u32, dt: f64) {
    let nest = w.nest_x();
    let near = p.nearest(nest) < REACH;
    if w.phase == Phase::Guide && near {
        w.set(Phase::Found);
    }
    let smoking = p
        .hunters
        .iter()
        .filter(|h| h.1.smoking && (h.1.x - nest).abs() < REACH)
        .count();
    if w.phase == Phase::Feast {
        // the nest is open: the bundle comes down and the smoke clears off the comb
        w.smoke = (w.smoke - 0.6 * dt).max(0.0);
    } else if w.phase == Phase::Found {
        w.smoke = (w.smoke + 0.45 * smoking as f64 * dt - 0.05 * dt).clamp(0.0, 1.0);
    } else {
        w.smoke = (w.smoke - 0.3 * dt).max(0.0);
    }
    if w.phase == Phase::Found && chops > 0 && !w.stinging() {
        if w.calm() {
            w.chops = (w.chops + chops.min(1) as u8).min(CHOPS);
            if w.chops >= CHOPS {
                w.combs = w.combs.saturating_add(1).min(99);
                w.set(Phase::Feast);
            }
        } else {
            w.angry = w.clock;
        }
    }
    if w.phase == Phase::Feast && w.clock - w.since > FEAST {
        w.chops = 0;
        w.set(Phase::Search);
    }
}

/// A friend is the bird: the hunt follows where they fly.
fn led_by_friend(w: &mut World, k: &mut Keep, p: &Party, b: &Bird) {
    // the reserve's own bird, if it was leading, gives way and flies off
    if w.bird.here && !w.bird.flying(w.clock) {
        if k.leaving {
            w.bird.here = false;
            k.leaving = false;
        } else {
            let phase = w.phase;
            leave(w);
            w.phase = phase;
            k.leaving = true;
        }
    }
    match w.phase {
        Phase::Search if b.here && !w.dusk() => {
            let from = tree_at(w.seed, p.lead().max(b.to[0] - 8.0));
            w.nest = from + 5;
            w.set(Phase::Guide);
        }
        Phase::Guide if b.tree == w.nest && !b.flying(w.clock) => w.set(Phase::Found),
        _ => {}
    }
}

/// The reserve's own bird: comes to a call (or now and then unasked), leads, waits, gives up.
fn reserve(w: &mut World, k: &mut Keep, p: &Party, called: bool, dt: f64) {
    match w.phase {
        Phase::Search => {
            if w.bird.here && !w.bird.flying(w.clock) {
                if k.leaving {
                    w.bird.here = false;
                    k.leaving = false;
                } else {
                    leave(w);
                    k.leaving = true;
                }
            }
            if !w.bird.here {
                come(w, k, p, called, dt);
            }
        }
        Phase::Guide => lead(w, k, p, dt),
        Phase::Found => {
            w.bird.chatting = false;
            w.patience = (w.patience - dt / 60.0).max(0.0);
            if w.patience <= 0.0 {
                leave(w);
                k.leaving = true;
            }
        }
        Phase::Feast => {
            let at = wax_at(w.seed, w.nest);
            if w.bird.to != at && w.clock - w.since > 0.8 {
                let n = w.nest;
                w.bird.fly(w.clock, n, at);
            }
            if w.clock - w.since > FEAST - 0.3 && !k.leaving {
                leave(w);
                k.leaving = true;
            }
        }
    }
}

fn come(w: &mut World, k: &mut Keep, p: &Party, called: bool, dt: f64) {
    if w.dusk() {
        k.pending = None;
        return;
    }
    if called && w.on[CALL] && k.pending.is_none() && w.clock - k.last_roll > 2.0 {
        k.last_roll = w.clock;
        if k.dice.roll() < ANSWER {
            k.pending = Some(w.clock + 1.0 + 1.2 * k.dice.roll());
        }
    }
    if k.pending.is_none() && k.dice.roll() < dt / UNASKED {
        k.pending = Some(w.clock + 0.4);
    }
    if let Some(at) = k.pending {
        if w.clock >= at && !w.bird.here {
            k.pending = None;
            arrive(w, k, p);
        }
    }
}

/// The bird comes in over the trees ahead, chattering, and the nest it knows is a few trees on.
pub fn arrive(w: &mut World, k: &mut Keep, p: &Party) {
    let lead = p.lead();
    let t = tree_at(w.seed, lead) + 1;
    w.bird.from = [lead + 13.0, 15.0];
    w.bird.to = w.bird.from;
    w.bird.t0 = w.clock;
    let to = perch(w.seed, t, -1.0);
    w.bird.fly(w.clock, t, to);
    w.bird.here = true;
    w.bird.chats = w.bird.chats.wrapping_add(1);
    w.nest = t + 3 + (k.dice.roll() * 3.0) as i64;
    w.patience = 1.0;
    k.under = 0.0;
    k.leaving = false;
    k.next_chat = w.clock + 1.2;
    w.set(Phase::Guide);
}

fn lead(w: &mut World, k: &mut Keep, p: &Party, dt: f64) {
    let b = w.bird;
    let flying = b.flying(w.clock);
    // chatter while perched, a burst every second or so: the tail flashes as it calls
    if !flying && w.clock >= k.next_chat {
        w.bird.chats = w.bird.chats.wrapping_add(1);
        k.next_chat = w.clock + 0.9 + 0.7 * k.dice.roll();
    }
    w.bird.chatting = !flying && k.next_chat - w.clock > 0.55;
    if flying {
        return;
    }
    if b.tree == w.nest {
        w.set(Phase::Found);
        return;
    }
    let below = p.nearest(tree_x(w.seed, b.tree)) < 4.5;
    k.under = if below { k.under + dt } else { 0.0 };
    let landed = w.clock - (b.t0 + b.dur);
    let go = if w.on[WAITS] {
        k.under > 0.5
    } else {
        landed > 1.3
    };
    if go {
        let next = b.tree + 1;
        let to = perch(w.seed, next, -1.0);
        w.bird.fly(w.clock, next, to);
        w.bird.chats = w.bird.chats.wrapping_add(1);
        k.under = 0.0;
    }
    let ahead = b.to[0] - p.lead();
    let tire = if ahead > 15.0 { 1.0 / 2.5 } else { 1.0 / 22.0 };
    w.patience = (w.patience - tire * dt).max(0.0);
    if w.patience <= 0.0 {
        leave(w);
        k.leaving = true;
    }
}

/// It gives up, or has eaten: away over the trees.
pub fn leave(w: &mut World) {
    let (at, _) = w.bird.pos(w.clock);
    let n = w.bird.tree;
    w.bird.fly(w.clock, n, [at[0] + 16.0, at[1] + 7.0]);
    w.bird.chatting = false;
    if w.phase != Phase::Feast {
        w.set(Phase::Search);
    }
}

/// The opening: hunters already out, a call made a moment ago, and the bird coming in to it.
pub fn opening(w: &mut World, k: &mut Keep, lead: f64) {
    let hunters = [(0u8, Hunter::at(lead))];
    let p = Party {
        hunters: &hunters,
        bird: None,
    };
    arrive(w, k, &p);
    // already part way in
    w.bird.t0 -= 0.8;
    k.next_chat = w.clock + 0.4;
}
