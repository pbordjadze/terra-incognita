//! The game: one tide a round. The walkers set out from Genêts as the tide turns; the flood comes in,
//! channels first; the round ends at high water (sooner, if everyone is across or home), the Mount an island
//! at the big tides, then the ebb is painted over and the moon moves on by one tide. Each walker brought
//! across lights a window in the Mount, and the lights stay.
//!
//! Together: each friend leads their own party on their own phone, and a guide beside anyone's stuck walker
//! pulls; the keeper (the lowest seat) keeps the tide, the moon and the channels, and the others follow it.
//! Alone, the bay's own guide crosses with a party of the bay's walkers, and pulls too; when a friend comes,
//! that party turns home, and it comes back the tide after the last friend has gone.

use crate::bay::{Bay, Channels};
use crate::party::{self, Party, State};
use crate::tide::{self, Part, EBB_S, FLOOD_S, HIGH_S, START, TIDE_DAYS};
use crate::wire::{self, Friend, Msg, PartyMsg, World};
use toy_kit::together::{Line, News};

/// Seconds without a lead before a guide goes on by themselves.
const IDLE: f32 = 6.0;
/// The most friends kept (the room holds four).
const FRIENDS: usize = 7;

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
    pub island: bool,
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
    pub seat: u8,
    pub across: u32,
    pub own_across: u32,
    pub leads: u32,
    send_t: f32,
    world_t: f32,
    pub touched: bool,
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
            tau: START,
            part: Part::Flood,
            part_t: 0.0,
            age,
            mine: Party::new(0.0),
            own: None,
            friends: Vec::new(),
            seat: 0,
            across: 0,
            own_across: 0,
            leads: 0,
            send_t: 0.0,
            world_t: 0.0,
            touched: false,
        };
        g.start(0, true);
        g
    }

    /// Lays a round's bay and sets the parties out.
    pub fn start(&mut self, round: u32, alone: bool) {
        self.round = round;
        let before = Channels::at(phase(round.wrapping_sub(1), self.seed));
        self.now = Channels::at(phase(round, self.seed));
        let spring = 0.5 + 0.5 * tide::spring(self.age);
        self.bay.lay(
            &self.now,
            &before,
            spring,
            self.seed ^ round.wrapping_mul(7919),
        );
        self.tau = START;
        self.part = Part::Flood;
        self.part_t = 0.0;
        self.mine = Party::new(lane(self.seat));
        self.own = alone.then(|| Party::new(0.3));
        self.bay.flood(self.sea(), 0.0);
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
        self.mine.done()
            && self.own.as_ref().is_none_or(|p| p.done())
            && self
                .friends
                .iter()
                .all(|f| f.going || f.walkers.iter().all(|w| w.1 >= 2))
    }

    /// A finger leads the guide here (`new`: a finger just down, heard by friends).
    pub fn lead(&mut self, p: [f32; 2], new: bool) {
        if self.part != Part::Flood || !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        self.mine.target = Some(p);
        self.mine.idle = 0.0;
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

    pub fn lights(&self) -> u32 {
        self.across + self.own_across + self.friends.iter().map(|f| f.across).sum::<u32>()
    }

    pub fn step(&mut self, line: &mut Line, dt: f32) -> Events {
        let mut ev = Events::default();
        self.hear(line, &mut ev);
        self.clock(line, dt, &mut ev);
        if self.part != Part::Ebb {
            self.bay.flood(self.sea(), dt);
        }
        let late = self.tau > 0.55;
        let helpers: Vec<[f32; 2]> = self
            .friends
            .iter()
            .filter(|f| f.here > 0.5)
            .map(|f| f.shown)
            .chain(self.own.as_ref().map(|p| p.guide))
            .collect();
        if self.mine.idle > IDLE {
            self.mine.autopilot(&self.bay, late);
        }
        let h = self.mine.step(&self.bay, dt, &helpers);
        self.across += h.across;
        add(&mut ev, &h);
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
        for f in &mut self.friends {
            f.ease(dt);
        }
        self.friends.retain(|f| !(f.going && f.here < 0.02));
        self.tell(line, dt);
        ev
    }

    fn clock(&mut self, line: &Line, dt: f32, ev: &mut Events) {
        // a friend who isn't the keeper waits at the end of the ebb for the keeper's next round
        let follower = line.with_friends() && !line.keeper();
        match self.part {
            Part::Flood => {
                let speed = if self.all_done() { 6.0 } else { 1.0 };
                self.tau += dt * speed / FLOOD_S;
                if self.tau >= 1.0 {
                    self.tau = 1.0;
                    self.part = Part::High;
                    self.part_t = 0.0;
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
        for m in line.take() {
            if Some(m.from) == me || m.from >= 8 {
                continue;
            }
            match wire::read(&m.text) {
                Some(Msg::World(w)) if !keeper => self.follow(w),
                Some(Msg::Party(p)) => {
                    if let Some(f) = self.friend(m.from) {
                        if f.hear(&p) && !f.going {
                            ev.friend_led = Some(((f.guide[1] - 0.2) / 5.8).clamp(0.0, 1.0));
                        }
                    }
                }
                Some(Msg::Moon(a)) => {
                    self.age = a;
                    self.world_t = 0.0;
                }
                _ => {}
            }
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
                    if let Some(own) = self.own.as_mut() {
                        own.leaving.get_or_insert(0.0);
                    }
                }
                News::Went(s) => {
                    ev.went += 1;
                    for f in self.friends.iter_mut().filter(|f| f.seat == s) {
                        f.going = true;
                    }
                }
                News::Parted => {
                    ev.went += self.friends.len().min(1) as u32;
                    for f in &mut self.friends {
                        f.going = true;
                    }
                }
            }
        }
    }

    fn friend(&mut self, seat: u8) -> Option<&mut Friend> {
        if seat >= 8 {
            return None;
        }
        if let Some(i) = self.friends.iter().position(|f| f.seat == seat) {
            self.friends[i].going = false;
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
        if w.r != self.round || w.s != self.seed {
            self.seed = w.s;
            self.age = w.m;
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
mod tests {
    use super::*;

    /// Left alone, at springs, at the mean and at neaps: who gets across in the first tides.
    #[test]
    fn tides_alone() {
        for age in [0.0, 5.0, 7.4, 19.0] {
            let mut g = Game::new(age, 1);
            let mut line = Line::default();
            let mut rounds = 0;
            for i in 0..(400 * 30) {
                let ev = g.step(&mut line, 1.0 / 30.0);
                if age == 0.0 && i % 150 == 0 && i < 2400 {
                    let w: Vec<String> = g
                        .mine
                        .walkers
                        .iter()
                        .map(|w| format!("{:?}@{:.2},{:.2}", w.state, w.at[0], w.at[1]))
                        .collect();
                    println!(
                        "t={} tau={:.2} g={:.2},{:.2} tgt={:?} d={:.2} {:?}",
                        i / 30,
                        g.tau,
                        g.mine.guide[0],
                        g.mine.guide[1],
                        g.mine.target,
                        g.bay.at(g.mine.guide).0,
                        w
                    );
                }
                if ev.new_round {
                    rounds += 1;
                }
            }
            println!(
                "age {age}: {rounds} tides, across {} of mine, {} of the bay's, range {:.1}",
                g.across,
                g.own_across,
                g.range()
            );
        }
    }
}
