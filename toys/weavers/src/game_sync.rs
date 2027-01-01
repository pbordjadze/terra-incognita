//! The phones' talk, for the game: news of friends coming and going, their taps and straws, and the
//! keeper's world and nest adopted by the others (a child of `game.rs`, so it keeps the game's fields).

use super::{Event, Game, GRID_CELLS, GRID_EVERY, TRUST, WORLD_EVERY};
use crate::birds::{Job, Weaver};
use crate::day::{self, Genet, Phase, RaidNews};
use crate::nest::{self, Nest, CELLS};
use crate::net::{GenetWord, Msg};
use toy_kit::together::{Line, News};

impl Game {
    pub(super) fn news(&mut self, line: &mut Line) {
        for n in line.take_news() {
            match n {
                News::Joined(s) => {
                    let old = self.owner();
                    self.seat = Some(s);
                    let new = self.owner();
                    if old != new {
                        self.recolour(old, new);
                    }
                    // in a room, a weaver lives in its seat's chamber again, and the colony gives it up
                    self.home_k = None;
                    self.me.home = crate::birds::home_perch(new);
                    let k = crate::birds::home_chamber(new);
                    self.moved_in.retain(|&(c, _)| c != k);
                    if !line.keeper() {
                        self.clock.forget();
                        self.events.push(Event::Joined);
                        // joining, this phone's weaver comes in from the page's edge, as the
                        // others see it come; those already there are home
                        self.joined_at = self.t;
                        let now = self.now();
                        self.me = Weaver::new(self.owner(), now, true);
                    }
                }
                News::Came(s) => self.came(s),
                News::Went(s) => {
                    let alone = !self
                        .friends
                        .iter()
                        .any(|f| f.owner != (s % 4) + 1 && f.going.is_none());
                    self.went(s, alone);
                }
                News::Parted => {
                    self.ink = self.owner();
                    self.seat = None;
                    let seats: Vec<u8> = self.friends.iter().map(|f| f.owner - 1).collect();
                    for s in seats {
                        self.went(s, true);
                    }
                }
            }
        }
        self.here.clear();
        self.here.extend_from_slice(line.here());
    }

    pub(super) fn recolour(&mut self, old: u8, new: u8) {
        for cell in &mut self.nest.cells {
            for s in 0..cell.n as usize {
                if cell.who[s] == old {
                    cell.who[s] = new;
                } else if cell.who[s] == new {
                    cell.who[s] = 0;
                }
            }
        }
        self.nest.gen += 1;
        self.me.owner = new;
        self.me.home = crate::birds::home_perch(new);
        // a new seat is a new chamber: a resting weaver goes to it (never sitting on another's)
        if !self.me.busy() {
            let now = self.now();
            self.me.ask(Job::Visit(self.me.home), now);
        }
    }

    pub(super) fn came(&mut self, s: u8) {
        if Some(s) == self.seat {
            return;
        }
        let owner = (s % 4) + 1;
        if owner == self.owner()
            || self
                .friends
                .iter()
                .any(|f| f.owner == owner && f.going.is_none())
        {
            return;
        }
        self.friends.retain(|f| f.owner != owner);
        self.fades.retain(|&(o, _)| o != owner);
        let k = crate::birds::home_chamber(owner);
        self.moved_in.retain(|&(c, _)| c != k);
        if self.friends.len() < 4 {
            let now = self.now();
            let new = self.t - self.joined_at > 0.6;
            self.friends.push(Weaver::new(owner, now, new));
            self.events.push(Event::Came(owner));
        }
    }

    /// Friend `s` went; `alone` when no one else is left in the room with this phone. Their chamber
    /// goes to the colony, a pair of its birds moving in, so no door stands cold for a friend gone. Which
    /// chamber is the room's word, the same on every phone of it: the keeper's (the lowest seat) stays a
    /// person's. So a phone left alone by its keeper moves its own weaver into the keeper's chamber, and
    /// the colony takes its old one: the chamber that goes is the same on both phones of a pair.
    pub(super) fn went(&mut self, s: u8, alone: bool) {
        let owner = (s % 4) + 1;
        let t = self.now();
        let mut left = false;
        for f in self
            .friends
            .iter_mut()
            .filter(|f| f.owner == owner && f.going.is_none())
        {
            f.leave(t);
            left = true;
        }
        if !left {
            return;
        }
        self.events.push(Event::Went(owner));
        let mine = self.my_chamber();
        let theirs = crate::birds::home_chamber(owner);
        // the room as this phone last saw it (a line that dropped has no one left to list)
        let keeper = if self.here.is_empty() {
            self.friends
                .iter()
                .map(|f| f.owner - 1)
                .chain([self.owner() - 1])
                .min()
        } else {
            self.here.iter().copied().min()
        };
        let mut k = theirs;
        if alone && keeper == Some(s) && self.home_k.is_none() && theirs != mine {
            // the keeper went: this weaver takes the keeper's chamber, the colony its own
            self.home_k = Some(theirs);
            self.me.home = crate::birds::perch(theirs);
            if !self.me.busy() {
                self.me.ask(Job::Visit(self.me.home), t);
            }
            k = mine;
        }
        if self.nest.taken(k) && !self.moved_in.iter().any(|&(c, _)| c == k) {
            self.moved_in.push((k, t));
        }
        // their straws stay in their ink: the work is theirs
        if !self.fades.iter().any(|&(o, _)| o == owner) {
            self.fades.push((owner, self.t));
        }
    }

    pub(super) fn friend(&mut self, from: u8) -> Option<&mut Weaver> {
        if Some(from) == self.seat || !self.here.contains(&from) {
            return None;
        }
        let owner = (from % 4) + 1;
        if !self
            .friends
            .iter()
            .any(|f| f.owner == owner && f.going.is_none())
        {
            self.came(from);
        }
        self.friends
            .iter_mut()
            .find(|f| f.owner == owner && f.going.is_none())
    }

    pub(super) fn listen(&mut self, line: &mut Line) {
        for m in line.take() {
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            self.hear(m.from, msg, line);
        }
    }

    pub(super) fn hear(&mut self, from: u8, msg: Msg, line: &mut Line) {
        match msg {
            Msg::Tap { j, x, y, k } => {
                let head = self.genet.head();
                // asked when its owner tapped (never later than now, nor long before)
                let now = self.now();
                let k = k.clamp(now - 1.0, now);
                if let Some(f) = self.friend(from) {
                    f.genet = head;
                    let job = match j {
                        0 => Job::Build([x, y]),
                        1 => Job::Mob,
                        _ => Job::Visit([x, y]),
                    };
                    f.ask(job, k);
                    let owner = f.owner;
                    self.events.push(Event::Sent { owner, at: [x, y] });
                }
            }
            Msg::Straw { c, o } => {
                if o == self.owner() && o != 0 {
                    return;
                }
                if let Some((cell, slot)) = self.nest.add(c as usize, o) {
                    self.recent[cell] = self.t;
                    self.events.push(Event::Straw {
                        cell,
                        slot,
                        owner: o,
                        mine: false,
                    });
                }
            }
            Msg::Peck => {
                if self.keeper {
                    if let Some(n) = self.genet.peck() {
                        self.genet_news(n);
                    }
                }
            }
            Msg::World { .. } => self.adopt(from, msg, line),
            Msg::Grid { i, c } => self.grid(from, i, &c),
            Msg::Ask { c } => {
                if self.keeper {
                    line.send(
                        Msg::Answer {
                            c,
                            k: self.t + self.clock.off,
                            to: from,
                        }
                        .text(),
                    );
                }
            }
            Msg::Answer { c, k, to } => {
                if Some(to) == self.seat && self.is_keeper(from) {
                    self.clock.answer(c, k, self.t);
                }
            }
        }
    }

    /// A chunk of the keeper's nest, adopted where this phone's own straws aren't fresher.
    pub(super) fn grid(&mut self, from: u8, i: u16, c: &str) {
        if self.keeper || !self.is_keeper(from) {
            return;
        }
        if let Some(cells) = Nest::read_chunk(i as usize, c) {
            for (k, cell) in cells {
                if self.nest.inside[k]
                    && self.t - self.recent[k] > TRUST
                    && self.nest.cells[k] != cell
                {
                    self.nest.cells[k] = cell;
                    self.nest.gen += 1;
                }
            }
        }
    }

    pub(super) fn is_keeper(&self, from: u8) -> bool {
        self.here.iter().copied().min() == Some(from)
    }

    /// The keeper's world, adopted.
    pub(super) fn adopt(&mut self, from: u8, msg: Msg, _line: &mut Line) {
        let Msg::World {
            r,
            t0,
            kt,
            open,
            rd,
            g,
        } = msg
        else {
            return;
        };
        if self.keeper || !self.is_keeper(from) {
            return;
        }
        self.clock.told(kt, self.t);
        if r != self.round {
            self.new_round(r);
        }
        self.t0 = t0;
        let open = open.clamp(1, nest::CHAMBERS as u8);
        while self.nest.open < open {
            let k = nest::ORDER[self.nest.open as usize];
            self.nest.open += 1;
            // a chamber opened by the keeper just now is seen opening; one from long ago just is
            if (day::OPENS..day::OPENS + 3.0).contains(&self.d()) {
                self.opened(k);
            }
        }
        self.nest.open = open;
        let fresh_raid = rd & !self.nest.raided;
        self.nest.raided = rd;
        if fresh_raid != 0 {
            self.events.push(Event::Genet(RaidNews::Raided(
                fresh_raid.trailing_zeros() as u8
            )));
        }
        self.genet_word(g, kt);
    }

    /// The keeper's genet as it was at `kt` (its clock), run on by the same rules to this phone's last
    /// step, so both phones see it at one height.
    fn genet_word(&mut self, g: GenetWord, kt: f64) {
        let was = self.genet.phase;
        let people = g.h > self.genet.hits;
        self.genet = Genet {
            phase: Phase::from(g.n).unwrap_or_default(),
            s: g.s,
            hits: g.h,
            chamber: g.c,
            since: g.i,
            came: g.a,
            waited: g.w,
            mob: g.m,
        };
        let last = self.step_n as f64 * super::STEP + self.clock.off;
        let behind = (last - kt).clamp(0.0, 0.6);
        let steps = (behind / super::STEP).round() as i64;
        let d0 = kt - self.t0;
        for i in 0..steps {
            let d = d0 + (i + 1) as f64 * super::STEP;
            self.genet
                .run(d, super::STEP, self.round, &self.nest, self.on[2]);
        }
        let phase = self.genet.phase;
        if phase != was {
            if was == Phase::Away && phase != Phase::Away {
                self.tell(RaidNews::Came);
            }
            if phase == Phase::Falling {
                self.tell(RaidNews::Fell);
            }
        }
        if people && phase != Phase::Away {
            // a friend's peck, as the keeper counted it
            if let Some(at) = self.genet.head() {
                self.events.push(Event::Peck { owner: 0, at });
            }
        }
    }

    pub(super) fn clock_ask(&mut self, line: &mut Line) {
        if self.keeper || !line.with_friends() {
            return;
        }
        let every = if self.clock.heard { 3.0 } else { 0.8 };
        if self.t - self.ask_at >= every {
            self.ask_at = self.t;
            line.send(Msg::Ask { c: self.t }.text());
        }
    }

    /// The keeper's world and nest, a few times a second.
    pub(super) fn speak(&mut self, line: &mut Line) {
        if !self.keeper || !line.with_friends() {
            return;
        }
        if self.t - self.world_at >= WORLD_EVERY {
            self.world_at = self.t;
            line.send(
                Msg::World {
                    r: self.round,
                    t0: self.t0,
                    // the genet is as of the last step: its time, on the shared clock
                    kt: self.step_n as f64 * super::STEP + self.clock.off,
                    open: self.nest.open,
                    rd: self.nest.raided,
                    g: GenetWord {
                        n: self.genet.phase as u8,
                        s: self.genet.s.clamp(0.0, 1.0),
                        h: self.genet.hits.min(20),
                        c: self.genet.chamber.min(nest::CHAMBERS as u8 - 1),
                        i: self.genet.since.clamp(0.0, 99.0),
                        w: self.genet.waited.clamp(0.0, 99.0),
                        m: self.genet.mob.clamp(0.0, 9.0),
                        a: self.genet.came,
                    },
                }
                .text(),
            );
        }
        if self.t - self.grid_at >= GRID_EVERY {
            self.grid_at = self.t;
            let i = self.grid_i;
            line.send(
                Msg::Grid {
                    i: i as u16,
                    c: self.nest.chunk(i, GRID_CELLS),
                }
                .text(),
            );
            self.grid_i = (i + GRID_CELLS) % CELLS;
        }
    }
}
