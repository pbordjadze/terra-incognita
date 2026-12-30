//! The game: one tide a round. The walkers set out from Genêts as the tide turns; the flood comes in,
//! channels first; the round ends at high water (sooner, if everyone is across or home), the Mount an island
//! at the big tides, then the ebb is painted over and the moon moves on by one tide. Each walker brought
//! across lights a window in the Mount, and the lights stay.
//!
//! Together: each friend leads their own party on their own phone, and a guide beside anyone's stuck walker
//! pulls; the keeper (the lowest seat) keeps the tide, the moon and the channels, and the others follow it.
//! Alone, the bay's own guide crosses with a party of the bay's walkers, and pulls too; when a friend comes,
//! that party turns home, and it comes back the tide after the last friend has gone. A friend who leaves
//! leaves their party to the bay (`left`), walking on from where it stood, as each phone does with the other's,
//! so both phones still show the same walkers.

use crate::bay::{Bay, Channels};
use crate::party::{self, Party, State};
use crate::tide::{self, Part, EBB_S, FLOOD_S, HIGH_S, OPENING, OPENING_RUSH, START, TIDE_DAYS};
use crate::wire::{self, Friend, Msg, PartyMsg, World};
use toy_kit::together::{Line, News};

/// Seconds without a lead before a guide goes on by themselves.
const IDLE: f32 = 6.0;
/// Seconds without a lead before a guide goes back by themselves to pull out one of theirs who is stuck.
const IDLE_STUCK: f32 = 2.0;
/// The most friends kept (the room holds four).
const FRIENDS: usize = 7;

/// A moment painted on the sand for a while, so what a friend does can be seen: their party coming out from
/// Genêts, their finger leading, a walker of theirs stuck or pulled out (theirs or yours), one reaching the
/// Mount, their party turning home as they go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Came,
    Led,
    Freed,
    Across,
    Went,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: [f32; 2],
    pub seat: u8,
    pub kind: Kind,
    /// seconds since it was made
    pub t: f32,
}

impl Mark {
    /// How long it stays (seconds).
    pub fn life(&self) -> f32 {
        match self.kind {
            Kind::Came | Kind::Went => 4.0,
            Kind::Led => 1.2,
            Kind::Freed | Kind::Across => 2.0,
        }
    }
}

/// The most marks kept at once.
const MARKS: usize = 24;

/// What happened in a step: for the sound, the haptics and the score.
#[derive(Default, Clone, Copy, Debug)]
pub struct Events {
    pub across: u32,
    pub stuck: u32,
    pub freed: u32,
    pub back: u32,
    pub steps: u32,
    pub splashes: u32,
    pub came: u32,
    pub went: u32,
    /// a friend's finger led, this far out (0 to 1)
    pub friend_led: Option<f32>,
    /// a friend's walker newly stuck, or pulled out
    pub friend_stuck: u32,
    pub friend_freed: u32,
    pub island: bool,
    /// high water: the round's end
    pub high: bool,
    pub new_round: bool,
}

pub struct Game {
    pub bay: Bay,
    now: Channels,
    pub round: u32,
    pub seed: u32,
    pub tau: f32,
    pub part: Part,
    pub part_t: f32,
    /// the moon's age at this tide (days)
    pub age: f64,
    pub mine: Party,
    /// the bay's own guide and walkers (alone)
    pub own: Option<Party>,
    pub friends: Vec<Friend>,
    /// the parties of friends who have left, taken on by the bay (seat, party): they walk on from where they
    /// were, as they do on the phone they came from, so both phones still show them
    pub left: Vec<(u8, Party, u32)>,
    pub seat: u8,
    pub across: u32,
    pub own_across: u32,
    pub leads: u32,
    send_t: f32,
    world_t: f32,
    pub touched: bool,
    /// the moon's age this round's bay was laid at
    laid: f64,
    /// how far through the flood the bay's water has come (a bay laid again floods on from `OPENING`)
    flooded: f32,
    /// the walkers friends brought across before they left (their lights stay)
    banked: u32,
    pub marks: Vec<Mark>,
    /// walkers brought across this tide, everyone's
    pub round_across: u32,
    /// a friend left during this tide
    parted: bool,
    /// the last of my party sent: what a friend who goes takes it on from, so I take it on from there too
    sent: Option<PartyMsg>,
}

/// The channels' meander for a round of a bay.
fn phase(round: u32, seed: u32) -> f32 {
    (seed % 97) as f32 * 0.37 + round as f32 * 0.95
}

/// Where a seat's party walks out (km to the side of the others).
fn lane(seat: u8) -> f32 {
    [0.0, 0.16, -0.16, 0.3, -0.3, 0.42, -0.42, 0.54][seat as usize % 8]
}

impl Game {
    pub fn new(age: f64, seed: u32) -> Game {
        let mut g = Game {
            bay: Bay::new(),
            now: Channels::at(0.0),
            round: 0,
            seed,
            tau: OPENING,
            part: Part::Flood,
            part_t: 0.0,
            age,
            mine: Party::new(0.0),
            own: None,
            friends: Vec::new(),
            left: Vec::new(),
            seat: 0,
            across: 0,
            own_across: 0,
            leads: 0,
            send_t: 0.0,
            world_t: 0.0,
            touched: false,
            laid: age,
            flooded: OPENING,
            banked: 0,
            marks: Vec::with_capacity(MARKS),
            round_across: 0,
            parted: false,
            sent: None,
        };
        g.start(0, true);
        g
    }

    /// Lays a round's bay and sets the parties out.
    pub fn start(&mut self, round: u32, alone: bool) {
        self.round = round;
        self.laid = self.age;
        self.flooded = OPENING;
        self.round_across = 0;
        self.parted = false;
        self.sent = None;
        let before = Channels::at(phase(round.wrapping_sub(1), self.seed));
        self.now = Channels::at(phase(round, self.seed));
        let spring = 0.5 + 0.5 * tide::spring(self.age);
        self.bay.lay(
            &self.now,
            &before,
            spring,
            self.seed ^ round.wrapping_mul(7919),
        );
        self.tau = OPENING;
        self.part = Part::Flood;
        self.part_t = 0.0;
        self.mine = Party::new(lane(self.seat));
        self.own = alone.then(|| Party::new(0.3));
        for (_, _, n) in self.left.drain(..) {
            self.banked = self.banked.saturating_add(n).min(10_000);
        }
        // the tide has been rising since low water: the sea is already in the channels as the walkers set out
        let r = self.range();
        self.bay
            .flood_span(|f| tide::level(OPENING * f, r), OPENING * FLOOD_S);
    }

    pub fn range(&self) -> f32 {
        tide::range(self.age, self.bay.on[1])
    }

    /// The sea's level now (m): rising through the flood, held at high water, falling as the ebb is painted.
    pub fn sea(&self) -> f32 {
        let r = self.range();
        match self.part {
            Part::Flood => tide::level(self.tau, r),
            Part::High => tide::level(1.0, r),
            Part::Ebb => tide::level(1.0 - self.part_t / EBB_S, r),
        }
    }

    /// Everyone on the sand is across or home.
    fn all_done(&self) -> bool {
        // a tide a friend left part way through runs on at its own pace, as it does on their phone
        !self.parted
            && self.mine.done()
            && self.own.as_ref().is_none_or(|p| p.done())
            && self.left.iter().all(|(_, p, _)| p.done())
            && self
                .friends
                .iter()
                .all(|f| f.walkers.iter().all(|w| w.state >= 2))
    }

    /// A finger leads the guide here (`new`: a finger just down, heard by friends).
    pub fn lead(&mut self, p: [f32; 2], new: bool) {
        if self.part != Part::Flood || !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        self.mine.target = Some(p);
        self.mine.idle = 0.0;
        // the guide turns to the finger at once, before the first step
        if (p[0] - self.mine.guide[0]).abs() > 0.01 {
            self.mine.west = p[0] > self.mine.guide[0];
        }
        if new {
            self.leads = self.leads.wrapping_add(1);
            self.touched = true;
        }
    }

    /// The moon dragged to this age.
    pub fn moon(&mut self, line: &mut Line, age: f64) {
        if !age.is_finite() {
            return;
        }
        self.age = age.rem_euclid(tide::MONTH);
        if line.with_friends() {
            if let Ok(t) = serde_json::to_string(&Msg::Moon(self.age)) {
                line.send(t);
            }
        }
    }

    /// A rule switched here: the room's, so everyone is told.
    pub fn set_rule(&mut self, line: &mut Line, i: usize, on: bool) {
        let Some(r) = self.bay.on.get_mut(i) else {
            return;
        };
        *r = on;
        if line.with_friends() {
            if let Ok(t) = serde_json::to_string(&Msg::On(wire::bits(&self.bay.on))) {
                line.send(t);
            }
        }
    }

    pub fn lights(&self) -> u32 {
        self.across
            + self.own_across
            + self.banked
            + self.friends.iter().map(|f| f.across).sum::<u32>()
            + self.left.iter().map(|l| l.2).sum::<u32>()
    }

    fn mark(&mut self, at: [f32; 2], seat: u8, kind: Kind) {
        if self.marks.len() >= MARKS {
            self.marks.remove(0);
        }
        self.marks.push(Mark {
            at,
            seat,
            kind,
            t: 0.0,
        });
    }

    pub fn step(&mut self, line: &mut Line, dt: f32) -> Events {
        let mut ev = Events::default();
        self.hear(line, &mut ev);
        self.clock(line, dt, &mut ev);
        // the flood runs on the tide's own clock: a tide run on fast, or a phone caught up to the keeper's,
        // floods as far as the tide has come, the sea rising along the way as the tide does
        let from = self.flooded;
        self.flooded = self.flooded.max(self.tau);
        let r = self.range();
        if self.part == Part::Ebb {
            self.bay.sea = self.sea();
            self.bay.filled = 0;
        } else {
            let to = self.tau.max(from);
            let more = if self.part == Part::High { dt } else { 0.0 };
            let span = (to - from) * FLOOD_S;
            let secs = span + more;
            self.bay.flood_span(
                |f| tide::level(from + (to - from) * (f * secs / span.max(1e-6)).min(1.0), r),
                secs,
            );
        }
        let late = self.tau > 0.55;
        let helpers: Vec<[f32; 2]> = self
            .friends
            .iter()
            .filter(|f| f.here > 0.5)
            .map(|f| f.shown)
            .chain(self.own.as_ref().map(|p| p.guide))
            .chain(self.left.iter().map(|(_, p, _)| p.guide))
            .collect();
        let stuck = self
            .mine
            .walkers
            .iter()
            .any(|w| matches!(w.state, State::Stuck(..)));
        if self.mine.idle > IDLE || (stuck && self.mine.idle > IDLE_STUCK) {
            self.mine.autopilot(&self.bay, late);
        }
        let h = self.mine.step(&self.bay, dt, &helpers);
        self.across += h.across;
        add(&mut ev, &h);
        if let Some(at) = h.freed_at {
            // pulled out by whoever stood beside them: a friend's colour if it was theirs
            let by = self
                .friends
                .iter()
                .find(|f| f.here > 0.5 && party::dist(f.shown, at) < party::BESIDE * 1.5)
                .map_or(self.seat, |f| f.seat);
            self.mark(at, by, Kind::Freed);
        }
        if h.across > 0 {
            self.mark(island_foot(self.seat), self.seat, Kind::Across);
        }
        if let Some(own) = self.own.as_mut() {
            if own.leaving.is_none() {
                own.autopilot(&self.bay, late);
            }
            let h = own.step(&self.bay, dt, &[self.mine.guide]);
            self.own_across += h.across;
            add(&mut ev, &h);
            if own.leaving.is_some_and(|f| f >= 1.0) {
                self.own = None;
            }
        }
        self.step_left(dt, late, &mut ev);
        for f in &mut self.friends {
            f.ease(dt);
        }
        for m in &mut self.marks {
            m.t += dt;
        }
        self.marks.retain(|m| m.t < m.life());
        self.round_across = self.round_across.saturating_add(ev.across);
        self.tell(line, dt);
        ev
    }

    /// The parties friends left behind walk on as the bay's guides would lead them, pulling each other out.
    fn step_left(&mut self, dt: f32, late: bool, ev: &mut Events) {
        let guides: Vec<[f32; 2]> = self.left.iter().map(|(_, p, _)| p.guide).collect();
        for (i, (seat, p, n)) in self.left.iter_mut().enumerate() {
            p.autopilot(&self.bay, late);
            let mut helpers = vec![self.mine.guide];
            helpers.extend(
                guides
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, g)| *g),
            );
            let h = p.step(&self.bay, dt, &helpers);
            if h.across > 0 {
                *n = n.saturating_add(h.across).min(10_000);
                ev.across += h.across;
                let at = island_foot(*seat);
                if self.marks.len() >= MARKS {
                    self.marks.remove(0);
                }
                self.marks.push(Mark {
                    at,
                    seat: *seat,
                    kind: Kind::Across,
                    t: 0.0,
                });
            }
        }
    }

    fn clock(&mut self, line: &Line, dt: f32, ev: &mut Events) {
        // a friend who isn't the keeper waits at the end of the ebb for the keeper's next round
        let follower = line.with_friends() && !line.keeper();
        match self.part {
            Part::Flood => {
                let speed = if self.all_done() {
                    6.0
                } else if self.tau < START {
                    OPENING_RUSH
                } else {
                    1.0
                };
                self.tau += dt * speed / FLOOD_S;
                if self.tau >= 1.0 {
                    self.tau = 1.0;
                    self.part = Part::High;
                    self.part_t = 0.0;
                    ev.high = true;
                    ev.island = self
                        .bay
                        .depth(crate::bay::cell(island_point()).unwrap_or(0))
                        > 0.1;
                }
            }
            Part::High => {
                self.part_t += dt;
                if self.part_t >= HIGH_S {
                    self.part = Part::Ebb;
                    self.part_t = 0.0;
                }
            }
            Part::Ebb => {
                self.part_t = (self.part_t + dt).min(EBB_S);
                if self.part_t >= EBB_S && !follower {
                    self.age = (self.age + TIDE_DAYS).rem_euclid(tide::MONTH);
                    self.start(self.round.wrapping_add(1), !line.with_friends());
                    ev.new_round = true;
                    self.world_t = 0.0;
                }
            }
        }
    }

    /// What the others said, and who came and went.
    fn hear(&mut self, line: &mut Line, ev: &mut Events) {
        self.news(line, ev);
        let me = line.me();
        let keeper = line.keeper();
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            if Some(m.from) == me || m.from >= 8 {
                continue;
            }
            match wire::read(&m.text) {
                // the bay is the keeper's alone to say
                Some(Msg::World(w)) if !keeper && Some(m.from) == keeper_seat => self.follow(w),
                Some(Msg::Party(p)) => self.heard(m.from, &p, ev),
                Some(Msg::Moon(a)) => {
                    self.age = a;
                    self.world_t = 0.0;
                }
                Some(Msg::On(b)) => {
                    self.bay.on = wire::rules(b);
                    self.world_t = 0.0;
                }
                _ => {}
            }
        }
    }

    /// A friend's party heard: what they did, marked on the sand.
    fn heard(&mut self, seat: u8, p: &PartyMsg, ev: &mut Events) {
        // first heard since they came (back): the party the bay took on from them, if this is it, is theirs again
        let known = self.friends.iter().position(|f| f.seat == seat);
        let unheard = known.is_none_or(|i| self.friends[i].walkers.is_empty());
        if unheard && seat < 8 && (known.is_some() || self.friends.len() < FRIENDS) {
            if let Some(f) = wire::km(p.g).and_then(|g| self.back_from_left(seat, g)) {
                match known {
                    Some(i) => self.friends[i] = f,
                    None => self.friends.push(f),
                }
            }
        }
        let Some(f) = self.friend(seat) else { return };
        let h = f.hear(p);
        let guide = f.guide;
        if h.led {
            ev.friend_led = Some(((guide[1] - 0.2) / 5.8).clamp(0.0, 1.0));
            self.mark(guide, seat, Kind::Led);
        }
        ev.friend_stuck += h.stuck;
        if let Some(at) = h.freed {
            ev.friend_freed += 1;
            // pulled out by their guide, or by yours if it stood beside them
            let by = if party::dist(self.mine.guide, at) < party::BESIDE * 1.5 {
                self.seat
            } else {
                seat
            };
            self.mark(at, by, Kind::Freed);
        }
        if h.across > 0 {
            ev.across += h.across;
            self.mark(island_foot(seat), seat, Kind::Across);
        }
    }

    /// Who came and went.
    fn news(&mut self, line: &mut Line, ev: &mut Events) {
        for n in line.take_news() {
            match n {
                News::Joined(s) => {
                    self.seat = s;
                    self.friends.clear();
                    // not yet led: walk out in this seat's own lane, beside the others
                    if self.leads == 0 && self.part == Part::Flood && self.tau < START + 0.05 {
                        self.mine = Party::new(lane(s));
                    }
                }
                News::Came(s) => {
                    ev.came += 1;
                    self.friend(s);
                    self.mark(
                        [crate::bay::GENETS[0] + lane(s), crate::bay::GENETS[1]],
                        s,
                        Kind::Came,
                    );
                    // tell them the tide at once
                    self.world_t = 0.0;
                    if let Some(own) = self.own.as_mut() {
                        own.leaving.get_or_insert(0.0);
                    }
                }
                News::Went(s) => {
                    ev.went += 1;
                    self.part_from(|f| f.seat == s);
                }
                News::Parted => {
                    ev.went += self.friends.len().min(1) as u32;
                    self.part_from(|_| true);
                }
            }
        }
    }

    /// Friends gone: a ring where each guide stood, and their party taken on by the bay from where it was, so
    /// it walks on here as it does on their phone.
    fn part_from(&mut self, which: impl Fn(&Friend) -> bool) {
        let (gone, stay): (Vec<Friend>, Vec<Friend>) = std::mem::take(&mut self.friends)
            .into_iter()
            .partition(which);
        self.friends = stay;
        if !gone.is_empty() {
            self.mine_as_sent();
        }
        for f in gone {
            self.mark(f.shown, f.seat, Kind::Went);
            self.parted = true;
            let walkers: Vec<([f32; 2], i32)> = f.walkers.iter().map(|w| (w.at, w.state)).collect();
            if self.left.len() < FRIENDS && !walkers.is_empty() {
                self.left
                    .push((f.seat, Party::adopt(f.guide, &walkers), f.across));
            } else {
                self.banked = self.banked.saturating_add(f.across).min(10_000);
            }
        }
    }

    /// A friend gone takes my party on from the last they heard of it and leads it as the bay's guide would; so
    /// do I (unless a finger is leading it now), from the same message, so both phones walk it on alike.
    fn mine_as_sent(&mut self) {
        if self.mine.idle < 0.5 {
            return;
        }
        let Some(sent) = self.sent.take() else { return };
        let mut heard = Friend::new(self.seat);
        heard.hear(&sent);
        if heard.walkers.is_empty() {
            return;
        }
        let walkers: Vec<([f32; 2], i32)> = heard.walkers.iter().map(|w| (w.at, w.state)).collect();
        let mut p = Party::adopt(heard.guide, &walkers);
        p.prints = std::mem::take(&mut self.mine.prints);
        self.mine = p;
    }

    /// A friend back (after a drop, perhaps in another seat): the party the bay took on from them, if it is the
    /// one their message is about (its guide near theirs), is theirs again.
    fn back_from_left(&mut self, seat: u8, g: [f32; 2]) -> Option<Friend> {
        let i = self
            .left
            .iter()
            .position(|(_, p, _)| party::dist(p.guide, g) < 0.4)?;
        // its lights go with it: their own message carries their count
        let (_, p, _) = self.left.remove(i);
        let mut f = Friend::new(seat);
        f.adopt_shown(&p);
        Some(f)
    }

    fn friend(&mut self, seat: u8) -> Option<&mut Friend> {
        if seat >= 8 {
            return None;
        }
        if let Some(i) = self.friends.iter().position(|f| f.seat == seat) {
            return self.friends.get_mut(i);
        }
        if self.friends.len() >= FRIENDS {
            return None;
        }
        self.friends.push(Friend::new(seat));
        self.friends.last_mut()
    }

    /// The keeper's tide, taken.
    fn follow(&mut self, w: World) {
        let part = match w.p {
            0 => Part::Flood,
            1 => Part::High,
            _ => Part::Ebb,
        };
        self.bay.on = wire::rules(w.o);
        if w.r != self.round || w.s != self.seed || (w.l - self.laid).abs() > 1e-3 {
            // the keeper's bay: its channels, and its quicksand as laid at the moon of its round
            self.seed = w.s;
            self.age = w.l;
            self.start(w.r, false);
            self.tau = w.t;
        } else if (w.t - self.tau).abs() > 0.04 {
            self.tau = w.t;
        } else {
            self.tau += (w.t - self.tau) * 0.3;
        }
        self.age = w.m;
        if part != self.part && !(part == Part::Ebb && self.part == Part::Flood && self.tau < 0.9) {
            self.part = part;
            self.part_t = 0.0;
        }
    }

    fn tell(&mut self, line: &mut Line, dt: f32) {
        if !line.with_friends() {
            return;
        }
        self.send_t -= dt;
        if self.send_t <= 0.0 || self.touched {
            self.send_t = 0.2;
            self.touched = false;
            let m = Msg::Party(PartyMsg {
                g: wire::metres(self.mine.guide),
                k: self
                    .mine
                    .walkers
                    .iter()
                    .map(|w| {
                        let [a, b] = wire::metres(w.at);
                        [a, b, wire::code(w.state)]
                    })
                    .collect(),
                a: self.across,
                n: self.leads,
            });
            if let Ok(t) = serde_json::to_string(&m) {
                line.send(t);
            }
            if let Msg::Party(p) = m {
                self.sent = Some(p);
            }
        }
        if line.keeper() {
            self.world_t -= dt;
            if self.world_t <= 0.0 {
                self.world_t = 0.5;
                let p = match self.part {
                    Part::Flood => 0,
                    Part::High => 1,
                    Part::Ebb => 2,
                };
                let m = Msg::World(World {
                    r: self.round,
                    t: self.tau,
                    m: self.age,
                    s: self.seed,
                    p,
                    l: self.laid,
                    o: wire::bits(&self.bay.on),
                });
                if let Ok(t) = serde_json::to_string(&m) {
                    line.send(t);
                }
            }
        }
    }

    /// Everyone's walkers and guides, for the painting: (party colour index, guide?, where, state).
    pub fn stuck_near(&self, p: [f32; 2]) -> bool {
        self.mine
            .walkers
            .iter()
            .any(|w| matches!(w.state, State::Stuck(..)) && party::dist(w.at, p) < 0.15)
    }
}

/// Where a seat's walkers stand once across: on the rocks at the Mount's foot, each party a little apart.
pub fn island_foot(seat: u8) -> [f32; 2] {
    [
        crate::bay::MOUNT[0] + lane(seat) * 0.6,
        crate::bay::MOUNT[1] - crate::bay::MOUNT_R * 0.8,
    ]
}

/// A point on the sand by the Mount's foot, to see whether the sea has closed round it.
fn island_point() -> [f32; 2] {
    [crate::bay::MOUNT[0], crate::bay::MOUNT[1] - 0.45]
}

fn add(ev: &mut Events, h: &party::Happened) {
    ev.across += h.across;
    ev.stuck += h.stuck;
    ev.freed += h.freed;
    ev.back += h.back;
    ev.steps += h.steps;
    ev.splashes += h.splashes;
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
