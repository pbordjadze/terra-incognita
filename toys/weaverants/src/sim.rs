//! The nest, as the screen keeps it: one seam at a time between two leaves, a row of chains of ants
//! across the gap, and the leaf's own spring against them.
//!
//! What the sources give (SOURCES.md): workers pull a leaf's edge; others join, beside a pulling ant or by
//! gripping the one in front, so a gap wider than one ant is crossed by a chain of bodies (Bochynek & Robson
//! 2014); newcomers join an existing pulling group rather than start one; once enough pull at once the leaf
//! comes; larvae carried to the seam spin the silk that holds it. In a team each ant pulls more, not less
//! (per-ant force nearly doubled as teams grew): some pull while those behind anchor and store the pull, a
//! "force ratchet" (Stewardson, Carlesso, Labonte & Reid 2025).
//!
//! Our reading, not measured: the leaf as a spring that grows stiffer as it bends; a chain pulls only while
//! the ants from its front back to the far edge all grip; a chain of `n` multiplies its ants' pull by
//! `2 - 1/n` (the doubling, approached); the ratchet as a band where the pull is short of the spring but
//! holds what was gained; the colony's own ants as a share of the spring, growing slowly while the leaf
//! won't move (recruitment).

/// A seam's chains at most (on a TV), and ants a chain at most.
pub const SLOTS_MAX: usize = 9;
pub const CHAIN_MAX: usize = 7;
/// Seams a nest.
pub const SEAMS: usize = 3;
/// The gaps of a nest's seams, in ant lengths: wide ones that take chains, and one an ant can reach across.
const GAPS: [[f32; SEAMS]; 3] = [[2.4, 1.0, 2.9], [2.7, 1.5, 2.2], [2.2, 2.9, 1.2]];
/// Seconds of silk a seam takes, held shut.
const SPIN: f32 = 7.0;
/// Seconds into a nest when the rain comes, and how long it lasts.
pub const RAIN_AT: f32 = 170.0;
const RAIN_FOR: f32 = 12.0;
/// The finale, and the beat on a woven seam before the next.
pub const DONE_FOR: f32 = 12.0;
pub const SHIFT_FOR: f32 = 3.6;
/// The ratchet: short of the spring but past this share of it, the leaf holds where it is.
const HOLD: f32 = 0.6;
/// A pad's ant that hasn't gripped for this long steps to the back of its chain.
const IDLE: f32 = 1.5;
/// A player who hasn't gripped for this long no longer counts in the leaf's stiffness.
const ENGAGED: f32 = 6.0;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Chains cross gaps",
    "Larvae spin silk",
    "Pull harder together",
];

/// Who an ant is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// One of the colony's own (the screen's).
    Colony(u16),
    /// A phone in the room, by its seat.
    Pad(u8),
    /// A finger on this device.
    Hand,
}

#[derive(Clone, Copy, Debug)]
pub struct Ant {
    pub who: Who,
    /// How hard it pulls now (0 let go, 1 its hardest).
    pub effort: f32,
    /// What it's asked to pull (a pad's message, a finger).
    pub want: f32,
    /// Seconds since it last gripped.
    pub slack: f32,
    /// Seconds since it came to this chain (it walks in).
    pub age: f32,
    pub seed: u32,
}

impl Ant {
    fn new(who: Who, seed: u32) -> Ant {
        Ant {
            who,
            effort: 0.0,
            want: 0.0,
            slack: 0.0,
            age: 0.0,
            seed,
        }
    }
    pub fn grips(&self) -> bool {
        self.effort > 0.08
    }
    pub fn player(&self) -> bool {
        !matches!(self.who, Who::Colony(_))
    }
}

/// How long a gone player's ant takes to walk off, and the most walking off at once.
pub const GO_FOR: f32 = 2.2;
const GOING_MOST: usize = 16;

/// A player's ant walking off: where it was (its chain, its place) and how long since it let go.
#[derive(Clone, Copy, Debug)]
pub struct Going {
    pub ant: Ant,
    pub ci: usize,
    pub k: usize,
    pub t: f32,
}

/// One chain, front first: the front ant's jaws on the far leaf's edge.
#[derive(Clone, Debug, Default)]
pub struct Chain {
    pub ants: Vec<Ant>,
}

impl Chain {
    /// The ants gripping one behind the other from the front.
    pub fn run(&self) -> usize {
        self.ants.iter().take_while(|a| a.grips()).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Pulling the gap shut.
    Pull,
    /// Shut, the larvae spinning: silk 0..1.
    Weave,
    /// Woven: a beat before the next seam (seconds in).
    Shift(f32),
    /// The nest done (seconds in).
    Done(f32),
    /// The rain (seconds in).
    Rain(f32),
}

impl Stage {
    pub fn code(&self) -> u8 {
        match self {
            Stage::Pull => 0,
            Stage::Weave => 1,
            Stage::Shift(_) => 2,
            Stage::Done(_) => 3,
            Stage::Rain(_) => 4,
        }
    }
}

/// What happened this step, for the sound and the pads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The leaf started to come.
    Gives,
    /// It started to spring back.
    Slips,
    /// The edges met.
    Shut,
    /// The silk holds: a seam woven.
    Woven,
    /// The nest is done.
    Built,
    RainCame,
    RainGone,
    /// A new nest begins.
    Begin,
}

pub struct Nest {
    pub chains: Vec<Chain>,
    pub stage: Stage,
    /// Which seam of the nest, and its gap now and at first (ant lengths).
    pub seam: usize,
    pub gap: f32,
    pub gap0: f32,
    pub silk: f32,
    /// The gap's speed (ant lengths a second, minus closing).
    pub speed: f32,
    /// The pull against the spring (1: equal).
    pub tension: f32,
    /// The colony's own share of the spring.
    pub colony: f32,
    /// Seconds into this nest (the rain's clock), and nests built.
    pub clock: f32,
    /// Seconds since this seam began (the stand slides the next seam in).
    pub seam_t: f32,
    pub built: u32,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    /// Players' ants walking off up the far leaf after their phones went (drawn, never pulling).
    pub going: Vec<Going>,
    /// Seconds since the leaf last came (recruitment's clock).
    stuck: f32,
    moving: i8,
    gaps: [f32; SEAMS],
    rng: u32,
    next_id: u16,
}

fn rnd(s: &mut u32) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    (*s >> 8) as f32 / 16_777_216.0
}

/// A chain of `n` pulls this many times its ants' own pull (switch on); 1 off.
pub fn team(n: usize, on: bool) -> f32 {
    if on && n > 0 {
        2.0 - 1.0 / n as f32
    } else {
        1.0
    }
}

impl Nest {
    pub fn new(slots: usize, seed: u32) -> Nest {
        let mut n = Nest {
            chains: Vec::new(),
            stage: Stage::Pull,
            seam: 0,
            gap: 1.0,
            gap0: 1.0,
            silk: 0.0,
            speed: 0.0,
            tension: 0.0,
            colony: 0.45,
            clock: 0.0,
            seam_t: 0.0,
            built: 0,
            on: [true; 3],
            events: Vec::with_capacity(16),
            going: Vec::with_capacity(GOING_MOST),
            stuck: 0.0,
            moving: 0,
            gaps: GAPS[0],
            rng: seed | 1,
            next_id: 0,
        };
        n.slots(slots);
        n.begin_nest();
        n
    }

    /// How many chains the seam holds (the screen's width decides).
    pub fn slots(&mut self, slots: usize) {
        let slots = slots.clamp(2, SLOTS_MAX);
        while self.chains.len() > slots {
            let gone = self.chains.pop().unwrap_or_default();
            for a in gone.ants.into_iter().filter(Ant::player) {
                self.place(a);
            }
        }
        while self.chains.len() < slots {
            self.chains.push(Chain::default());
        }
        self.fill();
    }

    fn begin_nest(&mut self) {
        let k = (rnd(&mut self.rng) * GAPS.len() as f32) as usize;
        self.gaps = GAPS[k.min(GAPS.len() - 1)];
        self.clock = 0.0;
        self.begin_seam(0);
        self.events.push(Event::Begin);
    }

    fn begin_seam(&mut self, i: usize) {
        self.seam = i.min(SEAMS - 1);
        self.gap0 = self.gaps[self.seam];
        self.gap = self.gap0;
        self.silk = 0.0;
        self.speed = 0.0;
        self.stuck = 0.0;
        self.colony = 0.45;
        self.seam_t = 0.0;
        self.stage = Stage::Pull;
        for c in &mut self.chains {
            c.ants.retain(Ant::player);
            for a in &mut c.ants {
                a.age = 0.0;
            }
        }
        self.fill();
    }

    /// The next seam's gap, if this nest has another.
    pub fn next_gap(&self) -> Option<f32> {
        self.gaps.get(self.seam + 1).copied()
    }

    /// The ants needed in a row to reach across the gap now.
    pub fn need(&self) -> usize {
        need(self.gap)
    }

    /// The players here (phones and fingers).
    pub fn players(&self) -> usize {
        self.chains
            .iter()
            .flat_map(|c| &c.ants)
            .filter(|a| a.player())
            .count()
    }

    /// Colony ants so every chain can reach across the gap with one to spare (as it closes, the spare ones
    /// at the back go back to the colony).
    fn fill(&mut self) {
        for ci in 0..self.chains.len() {
            // no two chains alike: some keep an ant or two more standing behind
            let want = need(self.gap) + 1 + [0, 1, 0, 2, 1, 0, 0, 1, 2][ci % SLOTS_MAX];
            let have = self.chains[ci].ants.len();
            for _ in have..want.min(CHAIN_MAX) {
                self.next_id = self.next_id.wrapping_add(1);
                let seed = self.rng.wrapping_mul(2_654_435_761) ^ u32::from(self.next_id);
                rnd(&mut self.rng);
                let mut a = Ant::new(Who::Colony(self.next_id), seed);
                a.effort = 0.5;
                self.chains[ci].ants.push(a);
            }
            // a chain fuller than it needs gives back colony ants from its back
            while self.chains[ci].ants.len() > want.max(2)
                && self.chains[ci].ants.last().is_some_and(|a| !a.player())
            {
                self.chains[ci].ants.pop();
            }
        }
    }

    /// A player's ant comes: to the chain with fewest players, behind the players already in it.
    pub fn join(&mut self, who: Who) {
        if self.find(who).is_some() {
            return;
        }
        rnd(&mut self.rng);
        let a = Ant::new(who, self.rng);
        self.place(a);
        self.fill();
    }

    fn place(&mut self, a: Ant) {
        let n = self.chains.len();
        let mid = (n as f32 - 1.0) * 0.5;
        // every other chain first (from the middle out), so players' marks on the big screen never touch
        let apart = |i: usize| (i as isize - mid.round() as isize).rem_euclid(2);
        let best = (0..n).min_by(|&i, &j| {
            let pi = self.chains[i].ants.iter().filter(|a| a.player()).count();
            let pj = self.chains[j].ants.iter().filter(|a| a.player()).count();
            let di = (i as f32 - mid).abs();
            let dj = (j as f32 - mid).abs();
            pi.cmp(&pj)
                .then(apart(i).cmp(&apart(j)))
                .then(di.total_cmp(&dj))
        });
        if let Some(ci) = best {
            let c = &mut self.chains[ci];
            let at = c.ants.iter().take_while(|a| a.player()).count();
            if c.ants.len() >= CHAIN_MAX {
                // full of players: the colony's last ant makes way
                if let Some(k) = c.ants.iter().rposition(|a| !a.player()) {
                    c.ants.remove(k);
                } else {
                    return;
                }
            }
            c.ants.insert(at.min(c.ants.len()), a);
        }
    }

    /// A player's ant goes: it lets go and walks off up the far leaf, and the colony closes up behind it.
    pub fn leave(&mut self, who: Who) {
        if let Some((ci, k)) = self.find(who) {
            if self.going.len() >= GOING_MOST {
                self.going.remove(0);
            }
            let mut ant = self.chains[ci].ants[k];
            ant.effort = 0.0;
            ant.want = 0.0;
            self.going.push(Going { ant, ci, k, t: 0.0 });
        }
        for c in &mut self.chains {
            c.ants.retain(|a| a.who != who);
        }
        self.fill();
    }

    /// Where a player's ant is: its chain and place in it.
    pub fn find(&self, who: Who) -> Option<(usize, usize)> {
        self.chains
            .iter()
            .enumerate()
            .find_map(|(ci, c)| c.ants.iter().position(|a| a.who == who).map(|k| (ci, k)))
    }

    /// What a player asks its ant to pull (0 let go .. 1).
    pub fn want(&mut self, who: Who, e: f32) {
        let e = if e.is_finite() {
            e.clamp(0.0, 1.0)
        } else {
            0.0
        };
        for c in &mut self.chains {
            for a in c.ants.iter_mut().filter(|a| a.who == who) {
                a.want = e;
            }
        }
    }

    /// The pull on the leaf now, and the spring's.
    fn forces(&self) -> (f32, f32) {
        let chains = self.on[0];
        let need = if chains { self.need() } else { 1 };
        let reach_ok = chains || self.gap <= 1.05;
        let mut pull = 0.0;
        let mut capacity = 0.0;
        let mut reach = 0usize;
        for c in &self.chains {
            let run = c.run();
            // a phone put down a while ago doesn't stiffen the leaf: only the players still at it count
            let players = c
                .ants
                .iter()
                .filter(|a| a.player() && a.slack < ENGAGED)
                .count();
            let s = team(c.ants.len().min(need.max(1) + 2), self.on[2]);
            capacity += s * players as f32;
            if run >= need && reach_ok {
                reach += 1;
                let k = if chains { run } else { 1 };
                let s = team(k, self.on[2]);
                pull += s * c.ants[..k]
                    .iter()
                    .filter(|a| a.player())
                    .map(|a| a.effort)
                    .sum::<f32>();
            }
        }
        let r0 = (0.7 * capacity).max(1.0);
        let progress = 1.0 - self.gap / self.gap0.max(0.01);
        let spring = r0 * (0.8 + 0.2 * progress);
        let n = self.chains.len().max(1) as f32;
        let colony_team = if self.on[2] { 1.0 } else { 1.0 / 1.6 };
        pull += self.colony * spring * colony_team * reach as f32 / n;
        (pull, spring)
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.clock += dt;
        self.seam_t += dt;
        for g in &mut self.going {
            g.t += dt;
        }
        self.going.retain(|g| g.t < GO_FOR);
        self.efforts(dt);
        match self.stage {
            Stage::Pull | Stage::Weave => self.pull(dt),
            Stage::Shift(s) => {
                let s = s + dt;
                if s >= SHIFT_FOR {
                    if self.seam + 1 >= SEAMS {
                        self.stage = Stage::Done(0.0);
                        self.built = self.built.saturating_add(1);
                        self.events.push(Event::Built);
                    } else {
                        self.begin_seam(self.seam + 1);
                    }
                } else {
                    self.stage = Stage::Shift(s);
                }
            }
            Stage::Done(s) => {
                let s = s + dt;
                if s >= DONE_FOR {
                    self.begin_nest();
                } else {
                    self.stage = Stage::Done(s);
                }
            }
            Stage::Rain(s) => {
                let s = s + dt;
                // the wet leaf springs open again; what is woven holds
                self.gap = (self.gap + dt * 0.6).min(self.gap0);
                self.silk = 0.0;
                if s >= RAIN_FOR {
                    self.events.push(Event::RainGone);
                    self.clock = 0.0;
                    self.stuck = 0.0;
                    self.colony = 0.45;
                    self.stage = Stage::Pull;
                } else {
                    self.stage = Stage::Rain(s);
                }
            }
        }
        if matches!(self.stage, Stage::Pull | Stage::Weave) && self.clock >= RAIN_AT {
            self.stage = Stage::Rain(0.0);
            self.events.push(Event::RainCame);
        }
    }

    fn efforts(&mut self, dt: f32) {
        let raining = matches!(self.stage, Stage::Rain(_) | Stage::Done(_));
        let colony = (0.35 + 0.5 * self.colony).min(1.0);
        let t = self.clock;
        for c in &mut self.chains {
            for a in &mut c.ants {
                a.age += dt;
                let want = match a.who {
                    Who::Colony(_) => {
                        let w = (t * 0.7 + (a.seed % 97) as f32).sin() * 0.08;
                        if a.age < 0.8 {
                            0.0
                        } else {
                            colony + w
                        }
                    }
                    // alone, the hand's ant pulls at least as the colony's do: a touch can only help
                    Who::Hand => a.want.max(colony),
                    _ => a.want,
                };
                let want = if raining { 0.0 } else { want };
                let k = (dt / 0.1).min(1.0);
                a.effort += (want - a.effort) * k;
                a.slack = if a.grips() { 0.0 } else { a.slack + dt };
            }
            // a player's ant that has let go for a while steps to the back, and the rest close up
            if let Some(k) = c
                .ants
                .iter()
                .position(|a| a.player() && a.slack > IDLE && !a.grips())
            {
                if k + 1 < c.ants.len() && c.ants[k + 1..].iter().any(Ant::grips) {
                    let mut a = c.ants.remove(k);
                    a.slack = 0.0;
                    c.ants.push(a);
                }
            }
        }
    }

    fn pull(&mut self, dt: f32) {
        let need = self.need();
        if self
            .chains
            .iter()
            .any(|c| c.ants.len() > need + 3 && c.ants.last().is_some_and(|a| !a.player()))
            || self.chains.iter().any(|c| c.ants.len() < need + 1)
        {
            self.fill();
        }
        let (pull, spring) = self.forces();
        self.tension = if spring > 0.0 { pull / spring } else { 0.0 };
        let r = self.tension;
        let target = if r >= 1.0 {
            -0.42 * ((r.min(2.2) - 1.0) + 0.25)
        } else if r >= HOLD {
            0.0
        } else {
            0.9 * (1.0 - r / HOLD)
        };
        let k = (dt / 0.25).min(1.0);
        self.speed += (target - self.speed) * k;
        self.gap = (self.gap + self.speed * dt).clamp(0.0, self.gap0);
        self.recruit(dt);
        self.seal(dt, r);
    }

    /// Whether the seam gives or slips (an event when that changes); and when nobody's pull has moved it for a
    /// while, more of the colony comes to the groups already pulling.
    fn recruit(&mut self, dt: f32) {
        let moving = if self.speed < -0.04 {
            -1
        } else if self.speed > 0.04 && self.gap < self.gap0 - 0.02 {
            1
        } else {
            0
        };
        if moving != self.moving {
            if moving == -1 {
                self.events.push(Event::Gives);
            } else if moving == 1 {
                self.events.push(Event::Slips);
            }
            self.moving = moving;
        }
        self.stuck = if moving == -1 { 0.0 } else { self.stuck + dt };
        // with phones in the room the colony only holds what they win: the room must pull. Alone (a finger
        // or nobody) the colony can finish by itself, and a finger only makes it quicker
        let phones = self
            .chains
            .iter()
            .flat_map(|c| &c.ants)
            .any(|a| matches!(a.who, Who::Pad(_)));
        let (cap, rate) = if phones { (0.8, 0.035) } else { (1.25, 0.07) };
        if self.stuck > 2.5 {
            self.colony = (self.colony + dt * rate).min(cap);
        }
    }

    /// The seam shut, then held shut while the larvae spin it.
    fn seal(&mut self, dt: f32, r: f32) {
        match self.stage {
            Stage::Pull if self.gap < 0.06 => {
                self.events.push(Event::Shut);
                self.stage = Stage::Weave;
            }
            Stage::Weave => {
                if self.gap > 0.3 {
                    self.stage = Stage::Pull;
                } else if self.on[1] && r >= HOLD {
                    self.silk += dt / SPIN;
                    if self.silk >= 1.0 {
                        self.silk = 1.0;
                        self.events.push(Event::Woven);
                        self.stage = Stage::Shift(0.0);
                    }
                }
            }
            _ => {}
        }
    }

    /// The seam's closing, 0 open .. 1 shut (for the pads and the piano).
    pub fn progress(&self) -> f32 {
        (1.0 - self.gap / self.gap0.max(0.01)).clamp(0.0, 1.0)
    }

    /// The rain coming, 0 far .. 1 here.
    pub fn rain(&self) -> f32 {
        match self.stage {
            Stage::Rain(s) => (1.0 - (s - RAIN_FOR + 2.0).max(0.0) / 2.0).clamp(0.0, 1.0),
            Stage::Done(s) => (s / 3.0).min(1.0) * 0.7,
            _ => ((self.clock - (RAIN_AT - 30.0)) / 30.0).clamp(0.0, 0.6),
        }
    }

    /// Whether the leaf is moving now: -1 closing, 1 springing back, 0 held.
    pub fn moving(&self) -> i8 {
        self.moving
    }

    pub fn rand(&mut self) -> f32 {
        rnd(&mut self.rng)
    }
}

pub fn need(gap: f32) -> usize {
    ((gap - 0.12).ceil().max(1.0) as usize).min(CHAIN_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(n: &mut Nest, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            n.step(1.0 / 60.0);
        }
    }

    #[test]
    fn the_colony_alone_shuts_a_seam_in_time() {
        let mut n = Nest::new(6, 7);
        run(&mut n, 60.0);
        assert!(
            n.seam > 0 || n.stage != Stage::Pull,
            "{:?} {}",
            n.stage,
            n.gap
        );
    }

    #[test]
    fn too_few_pulling_and_it_springs_back() {
        let mut n = Nest::new(6, 3);
        for s in 0..8 {
            n.join(Who::Pad(s));
        }
        for s in 0..8 {
            n.want(Who::Pad(s), 1.0);
        }
        run(&mut n, 3.0);
        let g = n.gap;
        assert!(g < n.gap0, "all pulling: it comes ({g})");
        for s in 0..8 {
            n.want(Who::Pad(s), 0.0);
        }
        run(&mut n, 3.0);
        assert!(n.gap > g, "nobody pulling: it springs back");
    }

    #[test]
    fn chains_off_and_a_wide_gap_never_comes() {
        let mut n = Nest::new(6, 3);
        n.begin_seam(0);
        n.on[0] = false;
        n.join(Who::Hand);
        n.want(Who::Hand, 1.0);
        run(&mut n, 30.0);
        assert!((n.gap - n.gap0).abs() < 1e-3);
    }

    #[test]
    fn players_come_and_go_without_losing_ants() {
        let mut n = Nest::new(4, 9);
        for s in 0..15 {
            n.join(Who::Pad(s));
        }
        assert_eq!(n.players(), 15);
        for s in (0..15).step_by(2) {
            n.leave(Who::Pad(s));
        }
        assert_eq!(n.players(), 7);
        assert!(n.chains.iter().all(|c| c.ants.len() <= CHAIN_MAX));
        n.slots(2);
        assert_eq!(n.players(), 7);
    }
}

#[cfg(test)]
mod trying_wins {
    //! A room's playtests found that doing nothing often beat trying: here pulling must always win, harder
    //! faster, and a room of phones that does nothing never shuts a seam.
    use super::*;

    /// Seconds until the first seam is woven, with `f` playing the players each step.
    fn woven(slots: usize, pads: u8, mut f: impl FnMut(&mut Nest, f32)) -> Option<f32> {
        let mut n = Nest::new(slots, 1);
        for s in 0..pads {
            n.join(Who::Pad(s));
        }
        let mut t = 0.0;
        while t < RAIN_AT - 1.0 {
            f(&mut n, t);
            n.step(1.0 / 30.0);
            t += 1.0 / 30.0;
            if n.seam > 0 || matches!(n.stage, Stage::Shift(_)) {
                return Some(t);
            }
        }
        None
    }

    fn pads(n: &mut Nest, k: u8, e: f32) {
        for s in 0..k {
            n.want(Who::Pad(s), e);
        }
    }

    #[test]
    fn alone_a_finger_only_makes_it_quicker() {
        let idle = woven(8, 0, |_, _| {}).expect("the colony alone finishes");
        let once = woven(8, 0, |n, t| {
            if t < 0.1 {
                n.join(Who::Hand);
            }
            n.want(Who::Hand, if t < 0.5 { 1.0 } else { 0.0 });
        })
        .expect("a touch and let go still finishes");
        let pull = woven(8, 0, |n, t| {
            if t < 0.1 {
                n.join(Who::Hand);
            }
            n.want(Who::Hand, 1.0);
        })
        .expect("pulling finishes");
        println!("alone: idle {idle:.1} s, touch once {once:.1} s, pulling {pull:.1} s to a seam");
        assert!(once < idle, "a touch never slows it ({once} vs {idle})");
        assert!(
            pull < 0.5 * idle,
            "pulling is far quicker ({pull} vs {idle})"
        );
    }

    #[test]
    fn a_room_must_pull_and_harder_is_quicker() {
        assert!(woven(8, 3, |_, _| {}).is_none(), "phones doing nothing");
        let hold = woven(8, 3, |n, _| pads(n, 3, 0.4)).expect("holding");
        let pull = woven(8, 3, |n, _| pads(n, 3, 1.0)).expect("pulling");
        println!("three phones: idle never, holding {hold:.1} s, pulling {pull:.1} s to a seam");
        assert!(pull < 0.7 * hold, "{pull} vs {hold}");
        // phones left on a table don't stop the ones that try
        assert!(woven(8, 8, |n, _| pads(n, 3, 1.0)).is_some());
    }
}
