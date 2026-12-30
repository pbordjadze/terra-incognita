//! The game, without a picture: the nest, the round's clock, the snake, your weaver and your friends',
//! and everything the phones say to each other. Alone, the colony builds beside you and the snake comes
//! for you to chase; with friends, the keeper (the lowest seat) keeps the clock, the snake and the nest,
//! and the others adopt them, so every phone shows the same day.

use crate::birds::{Done, Job, Weaver};
use crate::day::{self, Phase, Snake, SnakeNews};
use crate::nest::{self, Nest, CELLS};
use crate::net::{Clock, Msg};
use toy_kit::together::{Line, News};

/// The rules a reader can switch off.
pub const RULES: [&str; 3] = [
    "Thatch holds the heat",
    "The colony builds too",
    "Spiky straws guard the doors",
];

/// What happened, for the picture and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a straw in: where it landed, its owner, whether it was this phone's own
    Straw {
        cell: usize,
        slot: usize,
        owner: u8,
        mine: bool,
    },
    /// a weaver sent off by a tap
    Sent {
        owner: u8,
        at: [f64; 2],
    },
    Peck {
        owner: u8,
        at: [f64; 2],
    },
    Call {
        owner: u8,
        at: [f64; 2],
    },
    Snake(SnakeNews),
    Came(u8),
    Went(u8),
    /// a chamber judged at night
    Judged {
        k: usize,
        warm: bool,
    },
    /// the night's count: warm birds of the colony
    Night {
        warm: u32,
        of: u32,
    },
    Dawn,
    Joined,
}

/// How long a leaving friend's ink takes to dry into the colony's (s).
pub const FADE: f64 = 6.0;
const WORLD_EVERY: f64 = 0.25;
const GRID_EVERY: f64 = 0.3;
const GRID_CELLS: usize = 18;
/// How long a phone trusts its own fresh straw over the keeper's older word (s).
const TRUST: f64 = 1.6;

pub struct Game {
    pub nest: Nest,
    pub round: u32,
    /// the round's start on the shared clock
    pub t0: f64,
    pub clock: Clock,
    pub snake: Snake,
    pub on: [bool; 3],
    pub me: Weaver,
    pub friends: Vec<Weaver>,
    pub events: Vec<Event>,
    /// owners whose ink is drying, and since when (local)
    pub fades: Vec<(u8, f64)>,
    pub best: u32,
    /// the last night's count
    pub last: Option<(u32, u32)>,
    pub t: f64,
    seat: Option<u8>,
    here: Vec<u8>,
    last_d: f64,
    started: bool,
    keeper: bool,
    world_at: f64,
    grid_at: f64,
    grid_i: usize,
    ask_at: f64,
    mob_at: f64,
    recent: Vec<f64>,
    scratch: Vec<(usize, usize)>,
    done: Vec<Done>,
}

impl Default for Game {
    fn default() -> Game {
        Game::new()
    }
}

impl Game {
    pub fn new() -> Game {
        Game {
            nest: Nest::new(),
            round: 0,
            t0: -day::OPENING,
            clock: Clock::default(),
            snake: Snake::default(),
            on: [true; 3],
            me: Weaver::new(1, 0.0, false),
            friends: Vec::with_capacity(4),
            events: Vec::with_capacity(64),
            fades: Vec::with_capacity(4),
            best: 0,
            last: None,
            t: 0.0,
            seat: None,
            here: Vec::with_capacity(8),
            last_d: day::OPENING,
            started: false,
            keeper: true,
            world_at: 0.0,
            grid_at: 0.0,
            grid_i: 0,
            ask_at: 0.0,
            mob_at: 0.0,
            recent: vec![-100.0; CELLS],
            scratch: Vec::with_capacity(16),
            done: Vec::with_capacity(8),
        }
    }

    /// The day's time now (s into the round).
    pub fn d(&self) -> f64 {
        self.t + self.clock.off - self.t0
    }

    pub fn owner(&self) -> u8 {
        self.seat.map_or(1, |s| (s % 4) + 1)
    }

    pub fn building(&self) -> bool {
        (day::BUILD_FROM..day::BUILD_TO).contains(&self.d())
    }

    pub fn air(&self) -> f64 {
        day::air(self.round)
    }

    /// A tap at world point `p`.
    pub fn tap(&mut self, p: [f64; 2], line: &mut Line) {
        let near_snake = self.snake.about()
            && matches!(self.snake.phase, Phase::Climbing | Phase::AtDoor)
            && (0..=10).any(|i| {
                let q = day::snake_way(self.snake.chamber as usize, self.snake.s - 0.03 * i as f64);
                nest::dist2(p, q) < 0.07 * 0.07
            });
        let (job, j) = if near_snake {
            (Job::Mob, 1)
        } else if self.building() && self.nest.cell_at(p).is_some() {
            (Job::Build(p), 0)
        } else if self.d() > day::DUSK + 1.0 {
            (Job::Visit(self.me.home), 2)
        } else {
            (Job::Visit(p), 2)
        };
        self.me.snake = self.snake.head();
        self.me.ask(job);
        self.events.push(Event::Sent {
            owner: self.owner(),
            at: p,
        });
        if line.with_friends() {
            line.send(
                Msg::Tap {
                    j,
                    x: p[0],
                    y: p[1],
                }
                .text(),
            );
        }
    }

    pub fn run(&mut self, t: f64, dt: f64, line: &mut Line) {
        self.t = t;
        if !self.started {
            self.started = true;
            self.t0 = t - day::OPENING;
            self.last_d = day::OPENING;
            self.me = Weaver::new(self.owner(), t, false);
        }
        self.clock.age(dt);
        self.news(line);
        self.listen(line);
        self.keeper = line.keeper();
        self.clock_ask(line);
        self.roll(line);
        let d = self.d();
        self.colony(d);
        self.snake_step(d, dt);
        self.weavers(d, line);
        self.night(d);
        self.fades_dry();
        self.speak(line);
        self.last_d = d;
    }

    /// A new round when the day runs out (the keeper's; a follower moves on with it).
    fn roll(&mut self, _line: &mut Line) {
        if self.d() < day::ROUND {
            return;
        }
        let steps = ((self.d() / day::ROUND).floor() as u32).clamp(1, 1000);
        self.t0 += day::ROUND * steps as f64;
        self.new_round(self.round + steps);
    }

    fn new_round(&mut self, round: u32) {
        if let Some((warm, of)) = self.last {
            if warm >= of && self.keeper {
                self.nest.open = (self.nest.open + 1).min(nest::CHAMBERS as u8);
            }
        }
        self.round = round.min(999_999);
        self.nest.weather(self.round);
        self.nest.raided = 0;
        self.snake.new_round();
        self.me.wake();
        for f in &mut self.friends {
            f.wake();
        }
        self.last_d = 0.0;
        self.events.push(Event::Dawn);
    }

    fn colony(&mut self, d: f64) {
        if !self.on[1] || d < self.last_d {
            return;
        }
        let mut out = std::mem::take(&mut self.scratch);
        day::colony_straws(self.last_d, d, self.round, &self.nest.inside, &mut out);
        for &(_, c) in &out {
            if let Some((cell, slot)) = self.nest.add(c, 0) {
                self.events.push(Event::Straw {
                    cell,
                    slot,
                    owner: 0,
                    mine: false,
                });
            }
        }
        self.scratch = out;
    }

    fn snake_step(&mut self, d: f64, dt: f64) {
        if self.keeper {
            if let Some(n) = self.snake.run(d, dt, self.round, &self.nest, self.on[2]) {
                self.snake_news(n);
            }
            // the colony mobs it too, with alarm calls, now and then
            if self.snake.phase == Phase::Climbing
                && self.snake.s > 0.35
                && self.t - self.mob_at > 4.0
            {
                self.mob_at = self.t;
                if let Some(at) = self.snake.head() {
                    self.events.push(Event::Peck { owner: 0, at });
                }
                if let Some(n) = self.snake.peck() {
                    self.snake_news(n);
                }
            }
        } else if self.snake.phase == Phase::Climbing {
            // between the keeper's words, it climbs on as it was climbing
            self.snake.s = (self.snake.s + 0.062 * dt).min(1.0);
            self.snake.since += dt;
        } else {
            self.snake.since += dt;
        }
    }

    fn snake_news(&mut self, n: SnakeNews) {
        if let SnakeNews::Raided(k) = n {
            self.nest.raided |= 1 << k;
        }
        self.events.push(Event::Snake(n));
    }

    fn weavers(&mut self, d: f64, line: &mut Line) {
        let head = self.snake.head();
        let t = self.t;
        let bedtime = d > day::DUSK + 1.5;
        let mut done = std::mem::take(&mut self.done);
        self.me.snake = head;
        if bedtime && !self.me.busy() {
            self.me.bed(t);
        }
        done.clear();
        self.me.run(t, &mut done);
        let owner = self.owner();
        for k in 0..done.len() {
            self.mine_done(done[k], owner, line);
        }
        for f in &mut self.friends {
            f.snake = head;
            if bedtime && !f.busy() {
                f.bed(t);
            }
            done.clear();
            f.run(t, &mut done);
            for x in &done {
                match *x {
                    Done::Pecked => {
                        if let Some(at) = head {
                            self.events.push(Event::Peck { owner: f.owner, at });
                        }
                    }
                    Done::Called(at) => self.events.push(Event::Call { owner: f.owner, at }),
                    Done::Pushed(_) => {}
                }
            }
        }
        self.friends.retain(|f| !f.gone(t));
        self.done = done;
    }

    fn mine_done(&mut self, x: Done, owner: u8, line: &mut Line) {
        match x {
            Done::Pushed(p) => {
                let Some(c) = self.nest.cell_at(p) else {
                    return;
                };
                if let Some((cell, slot)) = self.nest.add(c, owner) {
                    self.recent[cell] = self.t;
                    self.events.push(Event::Straw {
                        cell,
                        slot,
                        owner,
                        mine: true,
                    });
                }
                if line.with_friends() {
                    line.send(
                        Msg::Straw {
                            c: c as u16,
                            o: owner,
                        }
                        .text(),
                    );
                }
            }
            Done::Pecked => {
                if let Some(at) = self.snake.head() {
                    self.events.push(Event::Peck { owner, at });
                }
                if self.keeper {
                    if let Some(n) = self.snake.peck() {
                        self.snake_news(n);
                    }
                } else if line.with_friends() {
                    line.send(Msg::Peck.text());
                }
            }
            Done::Called(at) => self.events.push(Event::Call { owner, at }),
        }
    }

    /// The night: chambers judged one by one, then the count.
    fn night(&mut self, d: f64) {
        let a = self.last_d;
        let air = self.air();
        for k in 0..nest::CHAMBERS {
            let at = day::LIGHTS + 0.3 * k as f64;
            if a < at && d >= at && self.nest.taken(k) {
                let warm = self.nest.warm(k, air, self.on[0]);
                self.events.push(Event::Judged { k, warm });
            }
        }
        if a < day::HOLD && d >= day::HOLD {
            let warm = self.nest.warm_birds(air, self.on[0]);
            let of = self.nest.colony();
            self.best = self.best.max(warm);
            self.last = Some((warm, of));
            self.events.push(Event::Night { warm, of });
        }
    }

    fn fades_dry(&mut self) {
        let t = self.t;
        let mut i = 0;
        while i < self.fades.len() {
            let (o, since) = self.fades[i];
            if t - since >= FADE {
                self.fades.swap_remove(i);
                if o != self.owner() {
                    self.nest.hand_over(o);
                }
            } else {
                i += 1;
            }
        }
    }

    fn news(&mut self, line: &mut Line) {
        for n in line.take_news() {
            match n {
                News::Joined(s) => {
                    let old = self.owner();
                    self.seat = Some(s);
                    let new = self.owner();
                    if old != new {
                        self.recolour(old, new);
                    }
                    if !line.keeper() {
                        self.clock.forget();
                        self.events.push(Event::Joined);
                    }
                }
                News::Came(s) => self.came(s),
                News::Went(s) => self.went(s),
                News::Parted => {
                    let old = self.owner();
                    self.seat = None;
                    let seats: Vec<u8> = self.friends.iter().map(|f| f.owner - 1).collect();
                    for s in seats {
                        self.went(s);
                    }
                    if old != 1 {
                        self.recolour(old, 1);
                    }
                }
            }
        }
        self.here.clear();
        self.here.extend_from_slice(line.here());
    }

    fn recolour(&mut self, old: u8, new: u8) {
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
    }

    fn came(&mut self, s: u8) {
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
        if self.friends.len() < 4 {
            self.friends.push(Weaver::new(owner, self.t, true));
            self.events.push(Event::Came(owner));
        }
    }

    fn went(&mut self, s: u8) {
        let owner = (s % 4) + 1;
        let t = self.t;
        let mut left = false;
        for f in self
            .friends
            .iter_mut()
            .filter(|f| f.owner == owner && f.going.is_none())
        {
            f.leave(t);
            left = true;
        }
        if left {
            self.events.push(Event::Went(owner));
            if !self.fades.iter().any(|&(o, _)| o == owner) {
                self.fades.push((owner, t));
            }
        }
    }

    fn friend(&mut self, from: u8) -> Option<&mut Weaver> {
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

    fn listen(&mut self, line: &mut Line) {
        for m in line.take() {
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            self.hear(m.from, msg, line);
        }
    }

    fn hear(&mut self, from: u8, msg: Msg, line: &mut Line) {
        match msg {
            Msg::Tap { j, x, y } => {
                let head = self.snake.head();
                if let Some(f) = self.friend(from) {
                    f.snake = head;
                    let job = match j {
                        0 => Job::Build([x, y]),
                        1 => Job::Mob,
                        _ => Job::Visit([x, y]),
                    };
                    f.ask(job);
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
                    if let Some(n) = self.snake.peck() {
                        self.snake_news(n);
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
                if Some(to) == self.seat && self.from_keeper(from) {
                    self.clock.answer(c, k, self.t);
                }
            }
        }
    }

    /// A chunk of the keeper's nest, adopted where this phone's own straws aren't fresher.
    fn grid(&mut self, from: u8, i: u16, c: &str) {
        if self.keeper || !self.from_keeper(from) {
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

    fn from_keeper(&self, from: u8) -> bool {
        self.here.iter().copied().min() == Some(from)
    }

    /// The keeper's world, adopted.
    fn adopt(&mut self, from: u8, msg: Msg, _line: &mut Line) {
        let Msg::World {
            r,
            t0,
            kt,
            open,
            sn,
            ss,
            sh,
            sc,
            rd,
        } = msg
        else {
            return;
        };
        if self.keeper || !self.from_keeper(from) {
            return;
        }
        self.clock.told(kt, self.t);
        if r != self.round {
            self.new_round(r);
        }
        self.t0 = t0;
        self.nest.open = open.clamp(1, nest::CHAMBERS as u8);
        let fresh_raid = rd & !self.nest.raided;
        self.nest.raided = rd;
        let phase = day::Phase::from(sn).unwrap_or_default();
        let was = self.snake.phase;
        if phase != was {
            if was == Phase::Away && phase == Phase::Climbing {
                self.events.push(Event::Snake(SnakeNews::Came));
            }
            if phase == Phase::Falling {
                self.events.push(Event::Snake(SnakeNews::Fell));
            }
            self.snake.since = 0.0;
        }
        if fresh_raid != 0 {
            self.events.push(Event::Snake(SnakeNews::Raided(
                fresh_raid.trailing_zeros() as u8
            )));
        }
        self.snake.phase = phase;
        // a small jump is eased; a big one taken
        if (ss - self.snake.s).abs() > 0.15 || phase != Phase::Climbing {
            self.snake.s = ss;
        } else {
            self.snake.s += (ss - self.snake.s) * 0.5;
        }
        self.snake.hits = sh;
        self.snake.chamber = sc;
        self.snake.came = phase != Phase::Away || self.snake.came;
    }

    fn clock_ask(&mut self, line: &mut Line) {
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
    fn speak(&mut self, line: &mut Line) {
        if !self.keeper || !line.with_friends() {
            return;
        }
        if self.t - self.world_at >= WORLD_EVERY {
            self.world_at = self.t;
            line.send(
                Msg::World {
                    r: self.round,
                    t0: self.t0,
                    kt: self.t + self.clock.off,
                    open: self.nest.open,
                    sn: self.snake.phase as u8,
                    ss: self.snake.s.clamp(0.0, 1.0),
                    sh: self.snake.hits.min(20),
                    sc: self.snake.chamber.min(nest::CHAMBERS as u8 - 1),
                    rd: self.nest.raided,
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

    pub fn save(&self) -> String {
        format!("w1 {} {} {}", self.round, self.best, self.nest.save())
    }

    pub fn restore(&mut self, text: &str) {
        let mut it = text.splitn(4, ' ');
        if it.next() != Some("w1") {
            return;
        }
        let round = it.next().and_then(|s| s.parse::<u32>().ok());
        let best = it.next().and_then(|s| s.parse::<u32>().ok());
        let rest = it.next().unwrap_or("");
        if let (Some(r), Some(b)) = (round, best) {
            let mut n = Nest::new();
            if n.restore(rest) {
                self.nest = n;
                self.round = r.min(999_999);
                self.best = b.min(1000);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_alone_builds_and_ends_in_a_count() {
        let mut g = Game::new();
        let mut line = Line::default();
        let mut t = 0.0;
        let mut counted = None;
        let p = nest::door(nest::ORDER[5]);
        while t < day::ROUND {
            if (t * 2.0).fract() < 1.0 / 60.0 * 2.0 && g.building() {
                g.tap([p[0], p[1] + 0.03], &mut line);
            }
            g.run(t, 1.0 / 60.0, &mut line);
            for e in g.events.drain(..) {
                if let Event::Night { warm, of } = e {
                    counted = Some((warm, of));
                }
            }
            t += 1.0 / 60.0;
        }
        let (warm, of) = counted.expect("the night was counted");
        assert!(warm <= of && of == nest::FIRST_OPEN as u32 * nest::PER_CHAMBER);
    }
}
