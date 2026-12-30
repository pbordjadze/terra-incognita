//! A round: one evening's hatch (`HATCH` seconds) of mayflies on the stretch, and one angler's casts to its
//! rising trout, as many as they can take before dusk. A stroke is a back cast, or a forward cast once a
//! back cast is in the air, or a strike once a trout has the fly. Struck too soon the fly comes away; too
//! late the trout has spat it out. A trout hooked is played along the line to the net, lifted in it, and
//! laid in its angler's row on the bank; its lie is soon taken by another. Dusk falls as the hatch ends,
//! and the evening's row is shown. Left alone, the angler casts by itself, and what it hooks throws the hook
//! before the net: an untouched evening lands nothing.

use crate::cast::{self, Cast, Ev, Kind};
use crate::river::{self, HAND};
use crate::trout::{Fish, Trout, Water, SIP};

/// How long a hatch lasts (s), how many anglers' rows are kept, and how many trout a row holds.
pub const HATCH: f64 = 40.0;
pub const PLAYERS: usize = 4;
pub const KEPT: usize = 8;
/// The strike's window after the trout's mouth closes on the fly (s).
pub const STRIKE_FROM: f64 = 0.3;
pub const STRIKE_TO: f64 = 2.0;
/// A trout netted (s from the net's lift): lifted, held up, laid in the row.
pub const LIFTED: f64 = 0.6;
pub const HELD: f64 = 1.5;
pub const LANDED: f64 = 2.5;
/// The show after a round (s from its end, at dusk); and the pause before the angler fishes on by itself.
pub const SHOWN: f64 = 4.5;
/// How far through its fight (a share) a trout on no one's line throws the hook.
const SHED: f64 = 0.6;
pub const IDLE: f64 = 6.0;
/// The dusk's fall over a hatch's last seconds, how far it falls before the evening's row is shown (the
/// last of it falls with the lantern), how fast that last falls (/s), and how fast the next evening's
/// light comes back (/s).
const DUSK: f64 = 5.0;
const DUSK_HELD: f64 = 0.75;
const NIGHTFALL: f64 = 0.5;
const DAWN: f64 = 0.45;

/// The rules the river follows, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Faster water mid-stream",
    "Trout refuse a pulled fly",
    "A line over a trout scares it",
];

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub player: usize,
    /// The trout's lengths (m), in the order netted; none, a blank evening.
    pub trout: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Fishing,
    /// Trout `fish` rose to the fly at `at`.
    Take {
        fish: usize,
        at: f64,
    },
    /// Trout `fish` hooked at `at`, being played.
    Playing {
        fish: usize,
        at: f64,
    },
    /// Trout `fish` in the net since `at`: lifted, then laid on the bank.
    Landing {
        fish: usize,
        at: f64,
    },
    /// The hatch ended at `at`, at dusk.
    Ended {
        at: f64,
    },
    /// No one's round: waiting for the next angler since `at`.
    Waiting {
        at: f64,
    },
}

/// What happened, counted, for the sound and the feel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    pub strokes: u32,
    pub turned: u32,
    pub cracked: u32,
    pub landed: u32,
    pub rises: u32,
    pub takes: u32,
    pub hooked: u32,
    pub missed: u32,
    pub netted: u32,
    pub blank: u32,
    pub spooked: u32,
    pub shed: u32,
}

pub struct Game {
    pub t: f64,
    pub start: f64,
    pub player: Option<usize>,
    pub next: usize,
    pub marks: [Option<Mark>; PLAYERS],
    pub cast: Cast,
    pub fish: [Trout; 3],
    pub water: Water,
    pub phase: Phase,
    /// The trout the angler faces: the last to rise.
    pub target: usize,
    pub on: [bool; 3],
    /// Where the fly last came down, and whether a trout has turned from it since.
    pub fly_down: Option<[f64; 2]>,
    pub counts: Counts,
    /// The last rise's place and the last stroke's power, for the sound.
    pub rise_at: [f64; 2],
    pub stroke_power: f64,
    /// How far dusk has fallen (0 the evening's light .. 1 dusk).
    pub dusk: f64,
    ghost_at: f64,
    ghost_wait: f64,
    luck: u64,
}

/// Where a hooked trout is netted, at the angler's feet (m).
pub const NET: [f64; 2] = [0.25, 1.3];

impl Game {
    pub fn new(seed: u64) -> Game {
        Game {
            t: 0.0,
            start: 0.0,
            player: None,
            next: 0,
            marks: Default::default(),
            cast: Cast::new(),
            fish: [Trout::new(0), Trout::new(1), Trout::new(2)],
            water: Water::new(seed),
            phase: Phase::Fishing,
            target: 1,
            on: [true; 3],
            fly_down: None,
            counts: Counts::default(),
            rise_at: [0.0, 0.0],
            stroke_power: 0.0,
            dusk: 0.0,
            ghost_at: 0.0,
            ghost_wait: 0.6,
            luck: seed.rotate_left(17) | 1,
        }
    }

    /// How strong the hatch is now (0..1): it builds, holds, and thins out at the end.
    pub fn hatch(&self) -> f64 {
        let k = self.t - self.start;
        let up = (k / 4.0).clamp(0.0, 1.0);
        let down = ((HATCH - k) / 9.0).clamp(0.0, 1.0);
        let w = (up * down).max(0.12);
        w * w * (3.0 - 2.0 * w)
    }

    /// A round begins: an angler's (`Some`), or the angler's own.
    pub fn begin(&mut self, player: Option<usize>) {
        self.start = self.t;
        self.player = player;
        self.phase = Phase::Fishing;
        if self.cast.held.is_some() {
            self.cast.reset();
        }
        if let Some(p) = player {
            self.cast.settle();
            // this angler's row, begun bare: the evening's trout are laid in it as they are netted
            self.marks[p] = Some(Mark {
                player: p,
                trout: Vec::new(),
            });
        }
        for i in 0..3 {
            if !matches!(self.fish[i].state, Fish::Holding | Fish::Rising { .. }) {
                self.restock(i);
            }
        }
        self.ghost_at = self.t + 0.8;
    }

    /// Whether a new angler's stroke now starts their round.
    fn opens(&self) -> bool {
        match self.phase {
            Phase::Waiting { .. } => true,
            Phase::Ended { at } => self.t - at > SHOWN - 1.5,
            _ => self.player.is_none(),
        }
    }

    /// A stroke of `power` (0..1), a reader's (`player`) or the angler's own.
    pub fn stroke(&mut self, power: f64, player: bool) {
        if player && self.opens() {
            // the angler's own trout, if one was rising to its fly or on, is let go
            if let Phase::Take { fish, .. }
            | Phase::Playing { fish, .. }
            | Phase::Landing { fish, .. } = self.phase
            {
                self.fish[fish].state = Fish::Holding;
                self.fish[fish].pos = self.fish[fish].lie;
                if self.cast.held.take().is_some() {
                    self.cast.reset();
                }
                self.phase = Phase::Fishing;
            }
            let p = self.next;
            self.next = (self.next + 1) % PLAYERS;
            self.begin(Some(p));
        }
        if !player && self.player.is_some() {
            return;
        }
        match self.phase {
            Phase::Take { fish, at } => {
                let e = self.t - (at + SIP);
                if (STRIKE_FROM..=STRIKE_TO).contains(&e) {
                    self.cast.strike();
                    self.fish[fish].state = Fish::Hooked;
                    self.phase = Phase::Playing { fish, at: self.t };
                    self.counts.hooked += 1;
                    self.counts.strokes += 1;
                    self.stroke_power = power;
                    return;
                }
                // too soon: the fly pulled from its mouth
                self.fish[fish].spook(self.t);
                self.counts.missed += 1;
                self.phase = Phase::Fishing;
                self.cast_stroke(power);
            }
            Phase::Fishing => self.cast_stroke(power),
            _ => {}
        }
    }

    fn cast_stroke(&mut self, power: f64) {
        let aim = self.aim();
        let phi = (aim[0] - HAND[0]).atan2(aim[1] - HAND[1]);
        let (kind, _) = self.cast.stroke(power, phi);
        self.counts.strokes += 1;
        self.stroke_power = power;
        if kind == Kind::Back {
            self.fly_down = None;
        }
    }

    /// The trout the angler casts to: the last to rise, or, if it has gone down, the last of the others.
    pub fn aimed(&self) -> usize {
        if self.fish[self.target].looking() {
            return self.target;
        }
        (0..3)
            .filter(|&i| self.fish[i].looking())
            .max_by(|&a, &b| self.fish[a].last_rise.total_cmp(&self.fish[b].last_rise))
            .unwrap_or(self.target)
    }

    /// Where the angler aims: a little above the trout that rose last.
    pub fn aim(&self) -> [f64; 2] {
        let f = &self.fish[self.aimed()];
        [f.lie[0], f.lie[1] + 1.0]
    }

    pub fn step(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.cast.thread = self.on[0];
        match self.phase {
            Phase::Playing { fish, at } => {
                let p = self.played(fish, self.t - at);
                self.fish[fish].pos = p;
                self.cast.held = Some([p[0], p[1], 0.0]);
            }
            Phase::Landing { fish, at } => {
                // the line still to its jaw as the net comes up with it
                self.cast.held = Some(self.in_net(fish, self.t - at));
            }
            _ => {}
        }
        self.cast.step(dt);
        self.line_events();
        let hatch = self.hatch() * if self.fishing_time() { 1.0 } else { 0.5 };
        self.water.step(self.t, dt, hatch, self.on[0]);
        for i in 0..3 {
            if matches!(self.fish[i].state, Fish::Caught { until } if self.t > until) {
                self.restock(i);
            }
            self.fish[i].step(self.t, dt);
        }
        self.evening(dt);
        self.rises();
        self.takes();
        self.rounds();
        if self.player.is_none() {
            self.ghost(false);
        }
    }

    fn fishing_time(&self) -> bool {
        matches!(
            self.phase,
            Phase::Fishing | Phase::Take { .. } | Phase::Playing { .. } | Phase::Landing { .. }
        )
    }

    /// A new trout on lie `i` (a good lie is soon taken again), a little bigger or smaller than the last.
    fn restock(&mut self, i: usize) {
        let k = 0.86 + 0.28 * self.water.rand();
        self.fish[i] = Trout::new(i);
        self.fish[i].size = (crate::trout::LIES[i].1 * k).clamp(0.2, 0.7);
        self.fish[i].last_rise = self.t - 1.0;
    }

    /// Dusk falls over the hatch's last seconds and holds through its end; the next evening's light comes
    /// back when a new hatch begins.
    fn evening(&mut self, dt: f64) {
        let k = self.t - self.start;
        let want = match self.phase {
            Phase::Ended { .. } => 1.0,
            Phase::Waiting { .. } => 0.0,
            _ => {
                let e = ((k - (HATCH - DUSK)) / DUSK).clamp(0.0, 1.0);
                DUSK_HELD * e * e * (3.0 - 2.0 * e)
            }
        };
        if want >= self.dusk {
            self.dusk = want.min(self.dusk + NIGHTFALL * dt);
        } else {
            self.dusk = (self.dusk - DAWN * dt).max(want);
        }
    }

    /// Where trout `fish`'s jaw is (m, with its height) `k` s after the net came up under it: lifted
    /// out at the angler's side and held there.
    pub fn in_net(&self, _fish: usize, k: f64) -> [f64; 3] {
        let u = (k / LIFTED).clamp(0.0, 1.0);
        let u = u * (2.0 - u);
        [NET[0] - 0.55 * u, NET[1] - 0.5 * u, 1.1 * u]
    }

    /// The line's landings: the fly coming down (a slap scares the trout near it) and the line itself
    /// falling over a trout.
    fn line_events(&mut self) {
        let n = self.cast.events.len();
        for k in 0..n {
            match self.cast.events[k] {
                Ev::Turned(_) => self.counts.turned += 1,
                Ev::Cracked => self.counts.cracked += 1,
                Ev::Landed { at, slap } => {
                    self.counts.landed += 1;
                    self.fly_down = Some(at);
                    if slap {
                        self.scare_near(at, 1.6);
                    }
                }
                Ev::Touched(at) => {
                    if self.on[2] {
                        self.scare_near(at, 0.6);
                    }
                }
            }
        }
    }

    fn scare_near(&mut self, at: [f64; 2], r: f64) {
        for f in self.fish.iter_mut() {
            let d = (f.pos[0] - at[0]).hypot(f.pos[1] - at[1]);
            if d < r && f.looking() {
                f.spook(self.t);
                self.counts.spooked += 1;
            }
        }
    }

    /// Trout rise to duns drifting over their noses.
    fn rises(&mut self) {
        let t = self.t;
        for i in 0..3 {
            for k in 0..crate::trout::DUNS {
                let d = self.water.duns[k];
                if !d.alive || d.z > 0.0 || !self.fish[i].over_nose(d.pos) {
                    continue;
                }
                if self.fish[i].rise(t, d.pos, false) {
                    self.water.duns[k].alive = false;
                    self.target = i;
                    let at = d.pos;
                    let size = self.fish[i].size;
                    self.water.ring([at[0], at[1]], t + SIP, size);
                    self.rise_at = at;
                    self.counts.rises += 1;
                }
            }
        }
    }

    /// A trout takes the fly drifting naturally over its nose, from above; one dragging it refuses.
    fn takes(&mut self) {
        if self.phase != Phase::Fishing || !self.cast.fishing() {
            if let Phase::Take { fish, at } = self.phase {
                if self.t > at + SIP + STRIKE_TO {
                    // it felt the fly was false, and spat it out
                    self.fish[fish].spook(self.t);
                    self.counts.missed += 1;
                    self.phase = Phase::Fishing;
                }
            }
            return;
        }
        let fly = self.cast.fly();
        let p = [fly[0], fly[1]];
        let Some(down) = self.fly_down else { return };
        for i in 0..3 {
            let f = &self.fish[i];
            if !f.looking() || !f.over_nose(p) || down[1] < f.lie[1] + 0.15 {
                continue;
            }
            if self.on[1] && self.cast.dragging > 0.12 {
                self.fish[i].state = Fish::Refused { at: self.t, to: p };
                self.fly_down = None;
                return;
            }
            if self.fish[i].rise(self.t, p, true) {
                self.phase = Phase::Take {
                    fish: i,
                    at: self.t,
                };
                self.target = i;
                self.water.ring(p, self.t + SIP, self.fish[i].size);
                self.rise_at = p;
                self.counts.takes += 1;
                self.counts.rises += 1;
                return;
            }
        }
    }

    /// A hooked trout's way through the water `k` s after the strike: a run upstream and out, turns,
    /// then drawn in to the net.
    pub fn played(&self, fish: usize, k: f64) -> [f64; 2] {
        let f = &self.fish[fish];
        let d = Self::fight(f.size);
        let u = (k / d).clamp(0.0, 1.0);
        let run = [f.lie[0] + 0.9, f.lie[1] + 2.0 + 4.0 * f.size];
        let wob = (k * 3.1).sin() * 0.5 * (1.0 - u);
        if u < 0.35 {
            let g = u / 0.35;
            let g = g * (2.0 - g);
            [
                f.lie[0] + (run[0] - f.lie[0]) * g + wob,
                f.lie[1] + (run[1] - f.lie[1]) * g,
            ]
        } else {
            let g = (u - 0.35) / 0.65;
            let g = g * g * (3.0 - 2.0 * g);
            [
                run[0] + (NET[0] - run[0]) * g + wob,
                run[1] + (NET[1] - run[1]) * g,
            ]
        }
    }

    /// How long a trout of `size` (m) takes to play (s).
    pub fn fight(size: f64) -> f64 {
        3.2 + 9.0 * (size - 0.25).max(0.0)
    }

    /// A trout is netted and laid on the bank; the hatch ends at dusk; then the show, the wait, the
    /// angler's own.
    fn rounds(&mut self) {
        let over = self.t - self.start > HATCH;
        match self.phase {
            Phase::Playing { fish, at } => {
                let fight = Self::fight(self.fish[fish].size);
                if self.player.is_none() && self.t - at > fight * SHED {
                    // no one's evening: the trout throws the hook, and nothing is landed
                    self.shed(fish);
                } else if self.t - at > fight {
                    self.phase = Phase::Landing { fish, at: self.t };
                    self.counts.netted += 1;
                }
            }
            Phase::Landing { fish, at } if self.t - at > LANDED => {
                let size = self.fish[fish].size;
                self.fish[fish].state = Fish::Caught {
                    until: self.t + 3.0,
                };
                self.cast.held = None;
                self.cast.reset();
                if let Some(m) = self.player.and_then(|p| self.marks[p].as_mut()) {
                    if m.trout.len() < KEPT {
                        m.trout.push(size);
                    }
                }
                self.phase = Phase::Fishing;
                // the angler's own next cast waits a breath after the trout is laid down
                self.ghost_at = self.ghost_at.max(self.t + 0.5);
                if over {
                    self.end();
                }
            }
            Phase::Fishing | Phase::Take { .. } if over => {
                if let Phase::Take { fish, .. } = self.phase {
                    self.fish[fish].state = Fish::Holding;
                }
                self.end();
            }
            Phase::Ended { at } if self.t - at > SHOWN => {
                if self.player.is_some() {
                    self.player = None;
                    self.phase = Phase::Waiting { at: self.t };
                } else {
                    self.begin(None);
                }
            }
            Phase::Waiting { at } if self.t - at > IDLE => self.begin(None),
            _ => {}
        }
    }

    /// A hooked trout comes off: the line goes slack and it bolts for the weed.
    fn shed(&mut self, fish: usize) {
        self.fish[fish].state = Fish::Spooked {
            at: self.t,
            until: self.t + 9.0 + 4.0 * self.fish[fish].size,
        };
        self.cast.held = None;
        self.cast.reset();
        self.counts.shed += 1;
        self.phase = Phase::Fishing;
        self.ghost_at = self.ghost_at.max(self.t + 1.0);
    }

    fn end(&mut self) {
        self.phase = Phase::Ended { at: self.t };
        let blank = self
            .player
            .and_then(|p| self.marks[p].as_ref())
            .is_some_and(|m| m.trout.is_empty());
        if blank {
            self.counts.blank += 1;
        }
    }

    /// The trout this round has laid on the bank so far.
    pub fn caught(&self) -> usize {
        self.player
            .and_then(|p| self.marks[p].as_ref())
            .map_or(0, |m| m.trout.len())
    }

    /// The angler's own casting, when no one plays: to the last rise, as a fair angler would.
    /// The angler's own casting, when no one plays; `player` true plays it as a reader would (a plan's
    /// helper, `lib.rs` `timeline`). Its chances are its own, so a reader's river runs the same with it
    /// or without.
    pub fn ghost(&mut self, player: bool) {
        if self.t < self.ghost_at {
            return;
        }
        let wait = self.ghost_wait;
        let noise = self.luck();
        match self.phase {
            Phase::Take { at, .. } => {
                let when = if noise < 0.15 && !player {
                    0.1
                } else {
                    0.5 + wait * 0.6
                };
                if self.t > at + SIP + when {
                    self.stroke(0.4, player);
                    self.later(0.8);
                }
            }
            Phase::Fishing => {
                if self.cast.next() == Kind::Forward {
                    let due = self.cast.back_due().unwrap_or(0.0);
                    if due < -0.05 - 0.25 * wait {
                        let aim = self.aim();
                        let d = (aim[0] - HAND[0]).hypot(aim[1] - HAND[1]);
                        let p = cast::power_for(d) + (noise - 0.5) * 0.14;
                        self.stroke(p, player);
                        self.later(1.2);
                    }
                    return;
                }
                let a = self.aimed();
                let rose = self.t - self.fish[a].last_rise < 6.0;
                let fly = self.cast.fly();
                let idle = self.cast.unrolling().is_none();
                if idle && fly[2] > 1e-6 {
                    // still falling to the water
                    return;
                }
                let past = fly[1] < self.fish[a].lie[1] - 1.0;
                let grass = !river::wet(fly[0], fly[1]);
                let tired = grass || self.cast.dragging > 0.4 || past;
                if idle && rose && tired {
                    self.stroke(0.5, player);
                    self.later(0.3);
                }
            }
            _ => {}
        }
    }

    fn later(&mut self, s: f64) {
        self.ghost_at = self.t + s;
        self.ghost_wait = self.luck();
    }

    fn luck(&mut self) -> f64 {
        // xorshift64*
        self.luck ^= self.luck >> 12;
        self.luck ^= self.luck << 25;
        self.luck ^= self.luck >> 27;
        (self.luck.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn clear_marks(&mut self) {
        self.marks = Default::default();
        self.next = 0;
    }

    /// The trout `fish` drawn as on the water now: its place and how far up toward the surface it is.
    pub fn risen(&self, fish: usize) -> f64 {
        match self.fish[fish].state {
            crate::trout::Fish::Rising { at, .. } => {
                let k = ((self.t - at) / crate::trout::RISE).clamp(0.0, 1.0);
                (k * std::f64::consts::PI).sin()
            }
            Fish::Hooked => 0.6,
            _ => 0.0,
        }
    }

    /// Whether the fly is on the water where it can be seen (not in a trout's mouth).
    pub fn fly_shown(&self) -> bool {
        !matches!(self.phase, Phase::Take { at, .. } if self.t > at + SIP)
            && !matches!(
                self.phase,
                Phase::Playing { .. } | Phase::Landing { .. } | Phase::Ended { .. }
            )
    }

    /// A plan point's water speed, for the picture.
    pub fn flow(&self, x: f64, y: f64) -> f64 {
        river::flow(x, y, self.on[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_alone_the_angler_fishes_and_hooks_and_lands_nothing() {
        let mut g = Game::new(3);
        for _ in 0..(240.0 * 30.0) as usize {
            g.step(1.0 / 30.0);
        }
        assert!(g.counts.strokes > 20, "{:?}", g.counts);
        assert!(g.counts.rises > 10, "{:?}", g.counts);
        assert!(g.counts.shed >= 1, "{:?}", g.counts);
        assert_eq!(g.counts.netted, 0, "{:?}", g.counts);
        assert!(g.marks.iter().all(|m| m.is_none()));
    }

    #[test]
    fn a_reader_who_never_casts_gets_a_blank_and_the_next_round_is_the_next_readers() {
        let mut g = Game::new(4);
        g.step(1.0);
        g.stroke(0.3, true);
        assert_eq!(g.player, Some(0));
        for _ in 0..(60.0 * 30.0) as usize {
            g.step(1.0 / 30.0);
        }
        assert_eq!(
            g.marks[0],
            Some(Mark {
                player: 0,
                trout: Vec::new()
            })
        );
        g.stroke(0.3, true);
        assert_eq!(g.player, Some(1));
    }
}
