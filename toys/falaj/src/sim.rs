//! The falaj's water and its shares: the game's rules, without pictures.
//!
//! The water comes out of the mother well's tunnel at the head of the village and runs downhill. By custom
//! it is taken highest for drinking (the houses' step) and the mosque's washing pool before any of it
//! reaches the gardens (`RULES[0]`). Below them a spine channel carries it down past the gardens, a gate for
//! each; the water divides between the gates that are open and, with none open, runs on to the wadi.
//!
//! Each garden's owner holds a share of time, in athars, the half hour read from the sundial's shadow by
//! day and from stars rising over the ridge by night (`RULES[2]`): its stones, one for each athar, are
//! spent while its gate is open (two gates open at once spend half as fast each, as the channel's flow is
//! divided between them). The sun dries the ground (`RULES[1]`): a garden left too long turns its palms
//! brown, and when they are gone the go is lost. A go is won when the sun sets (or dawn comes) with every
//! garden green. In a dry year the flow is half and the falaj's own share, rented to whoever bids for it,
//! sits at the head as gold stones a garden draws on once its own are spent.

use crate::level::Plan;

/// The rules a switch turns off.
pub const RULES: [&str; 3] = [
    "Drinking water first",
    "The sun dries the ground",
    "Shares kept by time",
];

/// Of the falaj's flow, what the houses' drinking step and the mosque's pool each take.
pub const DRINK: f64 = 0.09;
/// The soil's water, 0..1, a full athar of the whole flow gives a garden of `gain` 1.
const FILL: f64 = 0.62;
/// Below this the palms brown; above `GREEN` they come back.
pub const DRY: f64 = 0.2;
const GREEN: f64 = 0.32;
/// Palms lost a second when the soil is bone dry (so about five seconds from first brown to gone).
const BROWN: f64 = 0.2;
/// How fast water runs down the channel (of a branch's length, a second).
const RUN: f64 = 1.1;
/// After the go ends: seconds of its ending shown before the next begins.
pub const WON_FOR: f64 = 4.5;
pub const LOST_FOR: f64 = 5.5;
/// How much faster the sun goes once a go's outcome is decided.
const HURRY: f64 = 4.0;
/// A garden this far from its share's end is "nearly done": its last stone is shown wobbling.
const NEAR: f64 = 0.15;

#[derive(Clone, Debug)]
pub struct Garden {
    /// which row of the slope (0 the highest) and side of the spine (-1 left, 1 right)
    pub row: usize,
    pub side: f64,
    /// soil water lost an athar in full sun
    pub thirst: f64,
    /// what an athar of the whole flow does for its soil (its size and soil)
    pub gain: f64,
    pub wet: f64,
    /// 1 green, 0 gone
    pub palms: f64,
    /// athars it owns this go, and how many spent
    pub share: f64,
    pub spent: f64,
    /// athars drawn from the falaj's own rented share
    pub rented: f64,
    pub open: bool,
    /// the water's front along its branch, 0 at the spine, 1 at the garden
    pub front: f64,
    /// what flows into it now (of the falaj's flow)
    pub flow: f64,
    /// water lately run over its full basins (for the picture and the sound)
    pub spill: f64,
}

impl Garden {
    pub fn left(&self) -> f64 {
        (self.share - self.spent).max(0.0)
    }
    /// Its own stones spent, and no gold left at the head to draw on.
    pub fn done(&self, gold: f64) -> bool {
        self.left() <= 1e-9 && gold <= 1e-9
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Running,
    /// every garden green at the go's end: since when (s)
    Won(f64),
    /// a garden's palms gone: which, and since when
    Lost(usize, f64),
}

/// What happened in a step, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Opened(usize),
    Shut(usize),
    /// the custom shut its gate: its share was given
    Given(usize),
    /// a tap on a garden whose share is gone: the gate holds
    Refused(usize),
    /// the water reached a garden
    Arrived(usize),
    /// one of a garden's stones spent
    Stone(usize),
    /// a gold stone of the falaj's own share drawn
    Gold(usize),
    /// an athar's line crossed by the shadow (or its star risen): which
    Athar(u32),
    /// a garden's palms turned past brown, for the first time this go
    Browning(usize),
    Won,
    Lost(usize),
    /// the next go begins
    Begin,
}

pub struct Water {
    pub plan: Plan,
    pub gardens: Vec<Garden>,
    /// the go's clock (s) and its length in athars and seconds an athar
    pub t: f64,
    pub phase: Phase,
    /// the falaj's own share at the head, athars of gold not yet drawn
    pub gold: f64,
    /// what the drinking step and the pool take now, and what runs on to the wadi
    pub drink: f64,
    pub wadi: f64,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    /// goes played: won and lost, the latest last (true won); kept to the last 24
    pub tally: Vec<bool>,
    browned: Vec<bool>,
}

impl Water {
    pub fn new(plan: Plan) -> Water {
        let mut f = Water {
            gardens: Vec::new(),
            plan: plan.clone(),
            t: 0.0,
            phase: Phase::Running,
            gold: 0.0,
            drink: 0.0,
            wadi: 0.0,
            on: [true; 3],
            events: Vec::with_capacity(32),
            tally: Vec::with_capacity(25),
            browned: Vec::new(),
        };
        f.begin(plan);
        f
    }

    /// A new go from its plan.
    pub fn begin(&mut self, plan: Plan) {
        self.gardens = plan
            .gardens
            .iter()
            .map(|g| Garden {
                row: g.row,
                side: g.side,
                thirst: g.thirst,
                gain: g.gain,
                wet: g.wet,
                palms: 1.0,
                share: g.share,
                spent: 0.0,
                rented: 0.0,
                open: false,
                front: 0.0,
                flow: 0.0,
                spill: 0.0,
            })
            .collect();
        self.browned = vec![false; self.gardens.len()];
        self.gold = plan.gold;
        self.t = 0.0;
        self.phase = Phase::Running;
        self.plan = plan;
        // it opens with the water already running into the first owner's garden
        if let Some(g) = self.gardens.get_mut(self.plan.first) {
            g.open = true;
            g.front = 0.6;
        }
        self.events.push(Event::Begin);
    }

    /// The go's length (s).
    pub fn length(&self) -> f64 {
        self.plan.athars as f64 * self.plan.athar
    }

    /// How far through the go, 0..1.
    pub fn day(&self) -> f64 {
        (self.t / self.length()).clamp(0.0, 1.0)
    }

    /// A tap on garden `i`: its gate opens or shuts.
    pub fn tap(&mut self, i: usize) {
        if self.phase != Phase::Running {
            return;
        }
        let gold = self.gold;
        let shares = self.on[2];
        let Some(g) = self.gardens.get_mut(i) else {
            return;
        };
        if g.open {
            g.open = false;
            self.events.push(Event::Shut(i));
        } else if shares && g.done(gold) {
            self.events.push(Event::Refused(i));
        } else if g.palms > 0.0 {
            g.open = true;
            self.events.push(Event::Opened(i));
        }
    }

    /// The flow of the falaj now, of its full flow: half in a dry year.
    pub fn flow(&self) -> f64 {
        if self.plan.dry {
            0.5
        } else {
            1.0
        }
    }

    /// How strongly the sun dries the ground now: an afternoon easing toward sunset, or the cool night.
    pub fn sun(&self) -> f64 {
        if !self.on[1] {
            return 0.0;
        }
        let d = self.day();
        if self.plan.night {
            0.55
        } else {
            1.0 - 0.25 * d
        }
    }

    /// One step of `dt` seconds. Returns true when the go is over and the next should begin.
    pub fn run(&mut self, dt: f64) -> bool {
        let dt = dt.clamp(0.0, 0.25);
        match self.phase {
            Phase::Won(at) => {
                self.t += dt;
                self.settle(dt);
                return self.t - at > WON_FOR;
            }
            Phase::Lost(_, at) => {
                self.t += dt;
                self.settle(dt);
                return self.t - at > LOST_FOR;
            }
            Phase::Running => {}
        }
        // once the go's outcome is decided, the sun hurries on to it
        let dt = if self.decided() {
            (dt * HURRY).min(0.25)
        } else {
            dt
        };
        let a = self.plan.athar;
        let before = (self.t / a).floor() as i64;
        self.t += dt;
        let after = (self.t / a).floor() as i64;
        if after > before && after < self.plan.athars as i64 {
            self.events.push(Event::Athar(after as u32));
        }
        self.water(dt);
        self.soil(dt);
        if let Some(i) = self.gardens.iter().position(|g| g.palms <= 0.0) {
            self.phase = Phase::Lost(i, self.t);
            self.tally_push(false);
            self.events.push(Event::Lost(i));
        } else if self.t >= self.length() {
            self.phase = Phase::Won(self.t);
            self.tally_push(true);
            self.events.push(Event::Won);
        }
        false
    }

    /// Whether the go's outcome is settled whatever is tapped now: every garden has water enough in its
    /// soil to stay green till the end, or a garden that can get no more (its stones and the gold spent)
    /// will go dry before it.
    pub fn decided(&self) -> bool {
        if self.phase != Phase::Running || self.t < self.plan.athar {
            return false;
        }
        let a = self.plan.athar;
        let left = self.length() - self.t;
        let sun_now = self.sun();
        if self
            .gardens
            .iter()
            .all(|g| g.wet - sun_now * g.thirst * left / a > DRY + 0.02)
        {
            return true;
        }
        self.on[2]
            && self
                .gardens
                .iter()
                .any(|g| !g.open && g.done(self.gold) && self.dries(g, left))
    }

    /// Whether garden `g`, given no more water, loses its palms in the `left` seconds of the go.
    fn dries(&self, g: &Garden, left: f64) -> bool {
        let a = self.plan.athar;
        let (mut wet, mut palms, mut t) = (g.wet, g.palms, 0.0);
        let step = 0.25;
        while t < left {
            let d = ((self.t + t) / self.length()).clamp(0.0, 1.0);
            let sun = match (self.on[1], self.plan.night) {
                (false, _) => 0.0,
                (true, true) => 0.55,
                (true, false) => 1.0 - 0.25 * d,
            };
            wet = (wet - step / a * sun * g.thirst).max(0.0);
            if wet < DRY {
                palms -= step * BROWN * (1.0 - wet / DRY).max(0.15);
                if palms <= 0.0 {
                    return true;
                }
            }
            t += step;
        }
        false
    }

    fn tally_push(&mut self, won: bool) {
        if self.tally.len() >= 24 {
            self.tally.remove(0);
        }
        self.tally.push(won);
    }

    /// The water: drinking first, then the open gates' shares of what is left, the rest to the wadi.
    fn water(&mut self, dt: f64) {
        let q = self.flow();
        self.drink = if self.on[0] { 2.0 * DRINK * q } else { 0.0 };
        let left = q - self.drink;
        let open = self.gardens.iter().filter(|g| g.open).count();
        let each = if open > 0 { left / open as f64 } else { 0.0 };
        let mut reached = 0.0;
        let a = self.plan.athar;
        for i in 0..self.gardens.len() {
            let (was, gold) = (self.gardens[i].front, self.gold);
            let g = &mut self.gardens[i];
            if g.open {
                // the water runs down the spine and along the branch: lower gardens wait longer
                let reach = RUN / (1.0 + 0.45 * g.row as f64);
                g.front = (g.front + dt * reach).min(1.0);
                if was < 1.0 && g.front >= 1.0 {
                    self.events.push(Event::Arrived(i));
                }
                // the time is the owner's from the gate's opening, whether or not the water has arrived
                if self.on[2] {
                    let spend = dt / (a * open as f64);
                    let own = g.left();
                    if own > 1e-9 {
                        let s0 = g.spent.floor();
                        g.spent = (g.spent + spend).min(g.share);
                        if g.spent.floor() > s0 || g.spent >= g.share {
                            self.events.push(Event::Stone(i));
                        }
                    } else if gold > 1e-9 {
                        let r0 = g.rented.floor();
                        let take = spend.min(gold);
                        g.rented += take;
                        self.gold -= take;
                        if g.rented.floor() > r0 {
                            self.events.push(Event::Gold(i));
                        }
                    }
                }
                g.flow = if g.front >= 1.0 { each } else { 0.0 };
                reached += g.flow;
                if self.on[2] && g.done(self.gold) {
                    g.open = false;
                    self.events.push(Event::Given(i));
                }
            } else {
                // a shut branch drains
                g.front = (g.front - dt * 1.5).max(0.0);
                g.flow = 0.0;
            }
        }
        self.wadi = (left - reached).max(0.0);
    }

    fn soil(&mut self, dt: f64) {
        let a = self.plan.athar;
        let sun = self.sun();
        for (i, g) in self.gardens.iter_mut().enumerate() {
            let wet = g.wet + dt / a * (g.flow * FILL * g.gain - sun * g.thirst);
            g.spill = (g.spill - dt * 0.8).max(0.0);
            if wet > 1.0 {
                g.spill = (g.spill + (wet - 1.0) * 40.0).min(1.0);
            }
            g.wet = wet.clamp(0.0, 1.0);
            if g.wet < DRY {
                g.palms -= dt * BROWN * (1.0 - g.wet / DRY).max(0.15);
                if !self.browned[i] && g.palms < 0.85 {
                    self.browned[i] = true;
                    self.events.push(Event::Browning(i));
                }
            } else if g.wet > GREEN {
                g.palms += dt * 0.12;
            }
            g.palms = g.palms.clamp(0.0, 1.0);
        }
    }

    /// After a go ends: the water still runs, the dead garden stays dead, the rest settle.
    fn settle(&mut self, dt: f64) {
        for g in &mut self.gardens {
            if !g.open {
                g.front = (g.front - dt * 1.5).max(0.0);
                g.flow = 0.0;
            }
            g.spill = (g.spill - dt * 0.8).max(0.0);
        }
    }

    /// Whether garden `i` is on its last stone (shown wobbling).
    pub fn nearly(&self, i: usize) -> bool {
        self.gardens.get(i).is_some_and(|g| {
            g.open && g.left() > 0.0 && g.left() < NEAR && self.on[2] && self.gold <= 0.0
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level;
    use crate::player::greedy;

    #[test]
    fn idle_go_ends() {
        for seed in 0..20u64 {
            let mut f = Water::new(level::plan(seed as u32 % 7, seed));
            let mut over = false;
            for _ in 0..(200.0 / 0.05) as usize {
                if f.run(0.05) {
                    over = true;
                    break;
                }
            }
            assert!(over, "seed {seed} never ended");
        }
    }

    #[test]
    fn idle_loses_the_first_go() {
        let mut f = Water::new(level::plan(0, 3));
        while f.phase == Phase::Running {
            f.run(0.05);
        }
        assert!(matches!(f.phase, Phase::Lost(..)));
    }

    /// A simple player who opens the driest garden that has stones left wins the easy goes.
    #[test]
    fn a_newcomer_can_win_the_first_goes() {
        let mut wins = 0;
        for seed in 0..30u64 {
            let mut f = Water::new(level::plan(0, seed));
            while f.phase == Phase::Running {
                greedy(&mut f);
                f.run(0.05);
            }
            if f.phase == Phase::Won(f.length().max(0.0)) || matches!(f.phase, Phase::Won(_)) {
                wins += 1;
            }
        }
        assert!(wins >= 24, "only {wins} of 30 won");
    }

    /// Every level is winnable by a careful player most of the time.
    #[test]
    fn later_goes_can_be_won() {
        let mut all = Vec::new();
        for lv in 1..8 {
            let mut wins = 0;
            for seed in 0..20u64 {
                let mut f = Water::new(level::plan(lv, seed));
                while f.phase == Phase::Running {
                    greedy(&mut f);
                    f.run(0.05);
                }
                if matches!(f.phase, Phase::Won(_)) {
                    wins += 1;
                }
            }
            eprintln!("level {lv}: {wins} of 20 won");
            all.push(wins);
        }
        assert!(all.iter().all(|&w| w >= 12), "{all:?}");
    }
}
