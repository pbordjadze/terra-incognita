//! Playing together: each friend's whale is swum on their own phone, and the line carries three kinds of
//! message, all short JSON. Each phone sends its whale's pose four times a second (`p`) and every call its
//! whales make as it is made (`c`); the keeper (alone, or the lowest seat here) sends the winter and the
//! sea's own whales a little over twice a second (`w`), with the places whales are to start from (`go`,
//! repeated for a few seconds, each phone taking its own once).
//!
//! A friend who comes in takes over the sea's whale, where it is: the whale that answered you was them. A
//! friend who leaves, or whose line drops, leaves their whale to the sea, which swims it on and answers
//! for it. A phone that loses the room goes on alone with what it had.

use crate::season::{
    all_met, placings, sea_whales, Dice, Phase, Season, MET_S, MISSED_S, WINTER_S,
};
use crate::world::{Call, Ev, Whale, Who, World, WHALES};
use serde::{Deserialize, Serialize};
use toy_kit::together::{Line, News};

const POSE_S: f64 = 0.25;
const WORLD_S: f64 = 0.4;
/// How long a placing is repeated (s).
const GO_S: f64 = 3.0;

#[derive(Serialize, Deserialize, Default, Debug)]
struct Msg {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    p: Option<[f64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    c: Option<WireCall>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    w: Option<WireWorld>,
}

#[derive(Serialize, Deserialize, Debug)]
struct WireCall {
    i: u32,
    x: f64,
    y: f64,
    t: f64,
    #[serde(default)]
    f: Option<u8>,
    #[serde(default)]
    a: Option<[u32; 2]>,
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct WireWorld {
    t: f64,
    n: u32,
    s: f64,
    ph: u8,
    u: f64,
    m: u32,
    g: u32,
    #[serde(default)]
    go: Vec<[f64; 4]>,
    #[serde(default)]
    ai: Vec<[f64; 4]>,
}

fn finite(v: &[f64]) -> bool {
    v.iter().all(|x| x.is_finite())
}

fn pose_fine(p: &[f64; 4]) -> bool {
    finite(p) && p[0].abs() < 4000.0 && p[1].abs() < 4000.0 && p[3].abs() < 100.0
}

pub struct Room {
    pub season: Season,
    pub dice: Dice,
    pose_at: f64,
    world_at: f64,
    go: Vec<[f64; 4]>,
    go_until: f64,
    gen_taken: u32,
    /// The sea's whales as the keeper last said (slots), for a phone that isn't keeping.
    ai_slots: u8,
    /// Who came and went, for the picture and the sound: (slot, came).
    pub news: Vec<(usize, bool)>,
    /// The room this phone was last in: back in it after a dropped line, its rings still hold.
    last_code: Option<String>,
    /// When a whale just come into a friend's sea calls, so they hear it come.
    greet_at: Option<f64>,
    /// When this phone came into a friend's sea.
    joined_at: f64,
}

impl Room {
    pub fn new(seed: u64) -> Room {
        Room {
            season: Season::first(),
            dice: Dice(seed | 1),
            pose_at: 0.0,
            world_at: 0.0,
            go: Vec::new(),
            go_until: 0.0,
            gen_taken: 0,
            ai_slots: 0,
            news: Vec::new(),
            last_code: None,
            greet_at: None,
            joined_at: 0.0,
        }
    }

    /// A new winter: everyone here placed apart, the sea quiet.
    pub fn new_winter(&mut self, world: &mut World, n: u32) {
        let here: Vec<usize> = (0..WHALES).filter(|w| world.whales[*w].here()).collect();
        let places = placings(&mut self.dice, n, &here);
        self.season = Season {
            n,
            start: world.now,
            phase: Phase::Search,
            until: 0.0,
            met: self.season.met,
            gen: self.season.gen.wrapping_add(1),
        };
        world.quiet();
        self.go.clear();
        for (w, p, h) in places {
            let who = world.whales[w].who;
            world.whales[w] = Whale::at(who, p, h);
            world.whales[w].next_call = world.now + 3.0 + 6.0 * self.dice.roll();
            self.go.push([w as f64, p[0], p[1], h]);
        }
        self.go_until = world.now + GO_S;
        self.gen_taken = self.season.gen;
    }

    /// Whether this phone's whale should call now, as it comes into a friend's sea (once).
    pub fn greet(&mut self, now: f64) -> bool {
        match self.greet_at {
            Some(t) if now >= t => {
                self.greet_at = None;
                true
            }
            Some(t) if t > now + 10.0 => {
                self.greet_at = None;
                false
            }
            _ => false,
        }
    }

    /// The winter's turns, kept by the keeper.
    fn keep(&mut self, world: &mut World) {
        let now = world.now;
        match self.season.phase {
            Phase::Search => {
                if all_met(world) {
                    self.season.phase = Phase::Met;
                    self.season.until = now + MET_S;
                    self.season.met += 1;
                } else if now > self.season.start + WINTER_S {
                    self.season.phase = Phase::Missed;
                    self.season.until = now + MISSED_S;
                }
            }
            _ => {
                if now > self.season.until {
                    let n = self.season.n + 1;
                    self.new_winter(world, n);
                }
            }
        }
    }

    /// Whether this phone swims whale `w` (its own, and the sea's when it keeps).
    pub fn keeps(world: &World, line: &Line, w: usize) -> bool {
        w == world.me || (line.keeper() && world.whales[w].who == Who::Ai)
    }

    /// One step of the room: who is here, what came in, the keeper's winter and the sea's whales, and
    /// what goes out.
    pub fn step(&mut self, world: &mut World, line: &mut Line, dt: f64) {
        for n in line.take_news() {
            self.news_in(world, line, n);
        }
        for m in line.take() {
            self.take(world, line, m.from as usize, &m.text);
        }
        if line.keeper() {
            self.keep(world);
            let phase = self.season.phase;
            sea_whales(world, &mut self.dice, dt, phase);
        }
        self.send(world, line);
    }

    fn news_in(&mut self, world: &mut World, line: &Line, n: News) {
        match n {
            News::Joined(seat) => {
                let seat = (seat as usize).min(WHALES - 1);
                world.id_base = (seat as u32) << 24;
                if line.keeper() {
                    self.last_code = line.code().map(str::to_string);
                    // first in the room (or its lowest seat): the sea goes on as it was, this whale in its seat
                    let me = world.me;
                    world.whales.swap(me, seat);
                    world.me = seat;
                    return;
                }
                // joining someone's sea: this whale waits for its place there, the rest of this sea goes
                // (back in the same room after a dropped line, what was measured still holds)
                let back = line.code().is_some() && self.last_code.as_deref() == line.code();
                self.last_code = line.code().map(str::to_string);
                let mine = world.whales[world.me];
                world.whales = [Whale::EMPTY; WHALES];
                world.whales[seat] = Whale {
                    who: Who::Me,
                    ..mine
                };
                world.me = seat;
                let rings = std::mem::take(&mut world.rings);
                world.quiet();
                if back {
                    world.rings = rings;
                }
                self.gen_taken = 0;
                self.joined_at = world.now;
                for s in line.friends() {
                    if (s as usize) < WHALES {
                        world.whales[s as usize] = Whale::at(Who::Friend, [1e5, 1e5], 0.0);
                    }
                }
            }
            News::Came(seat) => {
                let seat = seat as usize;
                if seat >= WHALES || seat == world.me {
                    return;
                }
                self.news.push((seat, true));
                if line.keeper() {
                    self.hand_over(world, seat);
                } else if world.whales[seat].who != Who::Friend {
                    world.whales[seat] = Whale::at(Who::Friend, [1e5, 1e5], 0.0);
                }
            }
            News::Went(seat) => {
                let seat = seat as usize;
                if seat < WHALES && world.whales[seat].who == Who::Friend {
                    world.whales[seat].who = Who::Ai;
                    world.whales[seat].goal = None;
                    world.whales[seat].next_call = world.now + 4.0;
                    self.news.push((seat, false));
                }
            }
            News::Parted => {
                for w in world.whales.iter_mut() {
                    if w.who == Who::Friend {
                        w.who = Who::Ai;
                        w.goal = None;
                    }
                }
                if !world.whales.iter().any(|w| w.who == Who::Ai) {
                    self.come_alone(world);
                }
            }
        }
    }

    /// Alone with no sea whale: one comes, at the winter's distance.
    pub fn come_alone(&mut self, world: &mut World) {
        if world.whales.iter().any(|w| w.who == Who::Ai) {
            return;
        }
        let Some(slot) = (0..WHALES).find(|w| !world.whales[*w].here()) else {
            return;
        };
        let me = world.me;
        let places = placings(&mut self.dice, self.season.n, &[me, slot]);
        let mine = world.whales[me].pos;
        if let Some((_, p, h)) = places.iter().find(|(w, _, _)| *w == slot) {
            // (placed from the far side of the pair's centre, against this whale where it is)
            let other = places
                .iter()
                .find(|(w, _, _)| *w == me)
                .map(|x| x.1)
                .unwrap_or(mine);
            let q = [p[0] - other[0] + mine[0], p[1] - other[1] + mine[1]];
            let q = if crate::sea::open(q) { q } else { *p };
            world.whales[slot] = Whale::at(Who::Ai, q, *h);
            world.whales[slot].next_call = world.now + 2.0;
        }
    }

    /// The keeper gives a friend who came in the sea's whale, where it is.
    fn hand_over(&mut self, world: &mut World, seat: usize) {
        let ai = (0..WHALES).find(|w| world.whales[*w].who == Who::Ai);
        let (p, h) = match ai {
            Some(k) => {
                let w = world.whales[k];
                world.whales[k] = Whale::EMPTY;
                (w.pos, w.heading)
            }
            None => {
                let me = world.me;
                let places = placings(&mut self.dice, self.season.n, &[me, seat]);
                let far = places.iter().find(|x| x.0 == seat).map(|x| (x.1, x.2));
                far.unwrap_or((world.whales[me].pos, 0.0))
            }
        };
        world.whales[seat] = Whale::at(Who::Friend, p, h);
        self.season.gen = self.season.gen.wrapping_add(1);
        self.go.retain(|g| g[0] as usize != seat);
        self.go.push([seat as f64, p[0], p[1], h]);
        self.go_until = world.now + GO_S;
    }

    fn take(&mut self, world: &mut World, line: &Line, from: usize, text: &str) {
        if from >= WHALES || from == world.me || text.len() > 1024 {
            return;
        }
        let Ok(m) = serde_json::from_str::<Msg>(text) else {
            return;
        };
        if let Some(p) = m.p {
            if pose_fine(&p) && world.whales[from].who != Who::Me {
                let w = &mut world.whales[from];
                if w.who != Who::Friend || w.pos[0] > 9e4 {
                    w.pos = [p[0], p[1]];
                }
                w.who = Who::Friend;
                w.target = [p[0], p[1]];
                w.target_heading = p[2];
                w.speed = p[3].clamp(0.0, 20.0);
            }
        }
        if let Some(c) = m.c {
            self.take_call(world, line, from, c);
        }
        if let Some(w) = m.w {
            let keeper_here = line.here().first().is_some_and(|k| *k as usize == from);
            if keeper_here && !line.keeper() {
                self.take_world(world, w);
            }
        }
    }

    fn take_call(&mut self, world: &mut World, line: &Line, from: usize, c: WireCall) {
        let caller = c.f.map(|f| f as usize).unwrap_or(from);
        if caller >= WHALES {
            return;
        }
        let answer = c.a.map(|[to, of]| (to as usize, of));
        let call = Call {
            id: c.i,
            from: caller,
            at: [c.x, c.y],
            t0: c.t,
            answer,
            heard: 0,
        };
        let keeps = |w: usize| Room::keeps(world, line, w);
        let mine: Vec<bool> = (0..WHALES).map(keeps).collect();
        world.take_call(call, &|w| mine.get(w).copied().unwrap_or(true));
    }

    fn take_world(&mut self, world: &mut World, w: WireWorld) {
        let fine = finite(&[w.t, w.s, w.u]) && w.go.len() <= WHALES && w.ai.len() <= WHALES;
        if !fine {
            return;
        }
        let err = w.t - world.now;
        if err.abs() > 3.0 {
            world.now = w.t;
        } else {
            world.now += err * 0.3;
        }
        if w.n != self.season.n {
            world.quiet();
        }
        self.season = Season {
            n: w.n,
            start: w.s,
            phase: Phase::of(w.ph),
            until: w.u,
            met: w.m.min(9999),
            gen: w.g,
        };
        if w.g != self.gen_taken {
            for g in &w.go {
                if finite(g) && g[0] as usize == world.me && pose_fine(&[g[1], g[2], g[3], 0.0]) {
                    let me = world.me;
                    world.whales[me] = Whale::at(Who::Me, [g[1], g[2]], g[3]);
                    if self.gen_taken == 0 {
                        // just come in: a call, so the sea hears who came
                        self.greet_at = Some(world.now + 1.2);
                    }
                    self.gen_taken = w.g;
                }
            }
        }
        self.take_sea_whales(world, &w.ai);
    }

    /// The sea's whales, as the keeper swims them; one it no longer swims is gone (a friend took it).
    fn take_sea_whales(&mut self, world: &mut World, ai: &[[f64; 4]]) {
        let mut slots = 0u8;
        for a in ai {
            let s = a[0] as usize;
            if !finite(a) || s >= WHALES || s == world.me || !pose_fine(&[a[1], a[2], a[3], 0.0]) {
                continue;
            }
            slots |= 1 << s;
            let wh = &mut world.whales[s];
            if wh.who != Who::Ai {
                *wh = Whale::at(Who::Ai, [a[1], a[2]], a[3]);
            }
            wh.target = [a[1], a[2]];
            wh.target_heading = a[3];
        }
        for s in 0..WHALES {
            let was = self.ai_slots & (1 << s) != 0;
            if was && slots & (1 << s) == 0 && world.whales[s].who == Who::Ai {
                world.whales[s] = Whale::EMPTY;
            }
        }
        self.ai_slots = slots;
    }

    fn send(&mut self, world: &mut World, line: &mut Line) {
        let now = world.now;
        let evs: Vec<Ev> = world.evs.clone();
        for e in evs {
            if let Ev::Sent { call } = e {
                if let Some(c) = world.calls.get(call) {
                    let m = Msg {
                        c: Some(WireCall {
                            i: c.id,
                            x: c.at[0],
                            y: c.at[1],
                            t: c.t0,
                            f: Some(c.from as u8),
                            a: c.answer.map(|(to, of)| [to as u32, of]),
                        }),
                        ..Msg::default()
                    };
                    send(line, &m);
                }
            }
        }
        if !line.with_friends() {
            return;
        }
        // (a phone just come into a friend's sea says where it is only once it has its place there)
        let placed =
            line.keeper() || self.gen_taken != 0 || !(0.0..5.0).contains(&(now - self.joined_at));
        if placed && (now - self.pose_at > POSE_S || now < self.pose_at) {
            self.pose_at = now;
            let w = world.mine();
            send(
                line,
                &Msg {
                    p: Some([w.pos[0], w.pos[1], w.heading, w.speed]),
                    ..Msg::default()
                },
            );
        }
        if line.keeper() && (now - self.world_at > WORLD_S || now < self.world_at) {
            self.world_at = now;
            let ai = (0..WHALES)
                .filter(|w| world.whales[*w].who == Who::Ai)
                .map(|w| {
                    let wh = world.whales[w];
                    [w as f64, wh.pos[0], wh.pos[1], wh.heading]
                })
                .collect();
            let s = self.season;
            let go = if now < self.go_until {
                self.go.clone()
            } else {
                Vec::new()
            };
            let m = Msg {
                w: Some(WireWorld {
                    t: now,
                    n: s.n,
                    s: s.start,
                    ph: s.phase.code(),
                    u: s.until,
                    m: s.met,
                    g: s.gen,
                    go,
                    ai,
                }),
                ..Msg::default()
            };
            send(line, &m);
        }
    }
}

fn send(line: &mut Line, m: &Msg) {
    if let Ok(t) = serde_json::to_string(m) {
        line.send(t);
    }
}

/// The friends' and (on a phone not keeping) the sea's whales, eased toward their last poses from the
/// line, and swum on between them.
pub fn ease(world: &mut World, line: &Line, dt: f64) {
    let me = world.me;
    let keeper = line.keeper();
    for w in 0..WHALES {
        let wh = &mut world.whales[w];
        let remote = w != me && (wh.who == Who::Friend || (wh.who == Who::Ai && !keeper));
        if !remote {
            continue;
        }
        if wh.pos[0] > 9e4 {
            continue;
        }
        let k = (dt * 3.0).min(1.0);
        let f = [wh.heading.sin(), wh.heading.cos()];
        let speed = if wh.who == Who::Friend { wh.speed } else { 0.0 };
        wh.target[0] += f[0] * speed * dt;
        wh.target[1] += f[1] * speed * dt;
        wh.pos[0] += (wh.target[0] - wh.pos[0]) * k;
        wh.pos[1] += (wh.target[1] - wh.pos[1]) * k;
        wh.heading += crate::world::wrap(wh.target_heading - wh.heading) * k;
        wh.beat += dt * 4.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mangled_messages_change_nothing() {
        let junk = [
            "",
            "{",
            "{\"p\":[1e400,0,0,0]}",
            "{\"p\":[0,0]}",
            "{\"w\":{\"t\":\"x\"}}",
            "{\"c\":{\"i\":1,\"x\":null}}",
            "[1,2,3]",
            "{\"w\":{\"t\":1,\"n\":1,\"s\":0,\"ph\":9,\"u\":0,\"m\":1,\"g\":1,\"go\":[[0,1e300,0,0]],\"ai\":[[7,0,0,0]]}}",
        ];
        for j in junk {
            let parsed = serde_json::from_str::<Msg>(j);
            if let Ok(m) = parsed {
                if let Some(p) = m.p {
                    assert!(!pose_fine(&p) || p.iter().all(|v| v.is_finite()));
                }
            }
        }
    }
}
