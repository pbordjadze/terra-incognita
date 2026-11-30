//! The colony's rules. Foragers leave the fungus garden and walk the trail out, following its scent
//! (the trail pheromone of *Atta cephalotes* is methyl 4-methylpyrrole-2-carboxylate: Riley et al.
//! 1974), laying more as they go. At the leaves each cuts a piece pivoting at the edge, and carries it
//! home, slower, often with a minim riding on it; at home the piece goes into the garden. Where the
//! scent is gone (a finger wiped it) an ant stops and casts about, until a few venture across, lay it
//! again and the rest follow. A cutting ant stridulates, and the squeak through the leaf calls others
//! to it (Roces & Hölldobler 1996), so a leaf on the trail is swarmed.

use crate::cut::Rng;
use crate::leaf::{Leaves, Spot, BITE};
use crate::puppet::Caste;
use crate::world::World;

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Scent marks the trail",
    "Cutters call others",
    "Minims ride the leaves",
];
pub const SCENT: usize = 0;
pub const CALL: usize = 1;
pub const RIDE: usize = 2;

/// Points a second, walking out empty and home laden (slower than life: a real forager does about
/// four body lengths a second, which on this stage would be a blur).
pub const OUT_SPEED: f32 = 46.0;
pub const HOME_SPEED: f32 = 31.0;
/// The room an ant keeps behind the one ahead, points.
const GAP: f32 = 40.0;
/// Foragers leaving the nest a second (by day).
const RATE: f32 = 0.42;
/// The most ants on the stage.
pub const MAX_ANTS: usize = 140;
/// Scent below this, and an ant has lost the trail.
const LOST: f32 = 0.25;
/// Seconds the scent takes to fade by e (an old trunk trail lasts).
const FADE: f32 = 150.0;
/// A cut takes this long, seconds (and its mandible closes this often a second).
const CUT_S: [f32; 2] = [2.6, 4.4];
pub const CHOP_HZ: f32 = 2.6;
/// Fragments lying in the garden at once.
pub const GARDEN: usize = 26;

/// What an ant is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    /// On the trail, following it.
    Walk,
    /// Lost the scent: casting about near `home` (distance along).
    Mill { home: f32 },
    /// Venturing across a gap in the scent: points left to go.
    Cross { left: f32 },
    /// Off the trail to a leaf: from the trail at `from_s`, `u` of the way.
    ToSpot { from_s: f32, u: f32 },
    /// Cutting, `t` seconds in, for `len`.
    Cut { t: f32, len: f32, tries: u8 },
    /// Back to the trail at `to_s`, `u` of the way.
    Back { to_s: f32, u: f32 },
}

/// A minim riding a fragment: how far it is in the head-up (guarding) posture, and its snap.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rider {
    pub up: f32,
    pub snap: f32,
}

#[derive(Clone, Debug)]
pub struct Ant {
    pub id: u32,
    pub caste: Caste,
    /// Distance along the trail, and +1 out (toward the leaves) or -1 home.
    pub s: f32,
    pub dir: f32,
    /// Speed along the trail now (signed), and the way the figure faces (+1 out, -1 home).
    pub v: f32,
    pub face: f32,
    /// Its place across the trail (-1..1), and its own pace.
    pub lane: f32,
    pub pace: f32,
    /// The walk's phase (cycles).
    pub gait: f32,
    pub job: Job,
    pub load: Option<usize>,
    pub rider: Option<Rider>,
    /// Seconds left fighting a fly off, or stopped nose to nose.
    pub flail: f32,
    pub pause: f32,
    /// Where it is cutting.
    pub spot: Option<Spot>,
    /// The leaf on the trail it has already passed (so it decides once).
    pub passed: Option<usize>,
    /// The mandible's chop (0..1, closing at 1).
    pub chop: f32,
    /// Seconds wandering without the trail's scent.
    pub wander: f32,
    /// The most speed the ant ahead leaves it room for.
    pub room: f32,
}

/// What happened this step, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A mandible closing on a leaf: where (x, 0..1 across) and the ant's size.
    Click { x: f32, big: bool },
    /// A piece came free.
    Bite { x: f32 },
    /// A wiped stretch of trail: the first ant to find the scent gone.
    Lost { x: f32 },
    /// The trail is whole again where it was broken.
    Found { x: f32 },
    /// A leaf on the trail is all carried off.
    Gone { x: f32 },
}

pub struct Colony {
    pub ants: Vec<Ant>,
    /// The scent at each station of the trail (0..1).
    pub scent: Vec<f32>,
    pub on: [bool; 3],
    /// The garden's fragments: which, where (points), and how long they have lain.
    pub garden: Vec<(usize, [f32; 2], f32)>,
    pub events: Vec<Event>,
    /// Hours on the clock (0..24).
    pub hour: f32,
    /// Stretches broken now: their middle (distance along); healed ones are reported and dropped.
    pub breaks: Vec<f32>,
    rng: Rng,
    next_id: u32,
    owed: f32,
}

impl Colony {
    pub fn new(world: &World, seed: u32) -> Colony {
        Colony {
            ants: Vec::with_capacity(MAX_ANTS),
            scent: vec![1.0; world.trail.len()],
            on: [true; 3],
            garden: Vec::with_capacity(GARDEN + 1),
            events: Vec::with_capacity(64),
            hour: 13.0,
            breaks: Vec::new(),
            rng: Rng(0xa77a_cefa_1075 ^ seed as u64),
            next_id: 1,
            owed: 0.0,
        }
    }

    /// Night: the colonies at La Selva forage mostly in the dark (Linksvayer et al. 2002).
    pub fn night(&self) -> f32 {
        let h = self.hour;
        let dusk = smooth(17.4, 19.0, h);
        let dawn = 1.0 - smooth(5.2, 6.6, h);
        dusk.max(dawn)
    }

    fn scent_at(&self, s: f32) -> f32 {
        let i = (s / crate::world::STEP).round() as isize;
        if i < 0 || i as usize >= self.scent.len() {
            return 1.0;
        }
        self.scent[i as usize]
    }

    fn lay(&mut self, s: f32, amount: f32) {
        let i = (s / crate::world::STEP).round() as isize;
        if i >= 0 && (i as usize) < self.scent.len() {
            let v = &mut self.scent[i as usize];
            *v = (*v + amount).min(1.0);
        }
    }

    /// A finger drew across the trail at distance `s`: the scent is gone a little either side.
    pub fn wipe(&mut self, s: f32, half: f32) {
        let k = crate::world::STEP;
        let (a, b) = (
            ((s - half) / k).max(0.0) as usize,
            ((s + half) / k) as usize,
        );
        for i in a..=b.min(self.scent.len().saturating_sub(1)) {
            self.scent[i] = 0.0;
        }
        if !self.breaks.iter().any(|&x| (x - s).abs() < half) {
            self.breaks.push(s);
        }
    }

    fn spawn(&mut self, world: &World) {
        if self.ants.len() >= MAX_ANTS {
            return;
        }
        let r = self.rng.f();
        let caste = if r < 0.07 {
            Caste::Minim
        } else if r < 0.11 {
            Caste::Major
        } else {
            Caste::Media
        };
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let _ = world;
        self.ants.push(Ant {
            id,
            caste,
            s: 0.0,
            dir: 1.0,
            v: 0.0,
            face: 1.0,
            lane: self.rng.range(-1.0, 1.0),
            pace: self.rng.range(0.85, 1.15),
            gait: self.rng.f(),
            job: Job::Walk,
            load: None,
            rider: None,
            flail: 0.0,
            pause: 0.0,
            spot: None,
            passed: None,
            chop: 0.0,
            wander: 0.0,
            room: f32::MAX,
        });
    }

    /// One step of the colony.
    pub fn step(
        &mut self,
        world: &World,
        leaves: &mut Leaves,
        atlas: &mut crate::cut::Atlas,
        dt: f32,
    ) {
        self.hour = (self.hour + dt * 24.0 / crate::DAY_S).rem_euclid(24.0);
        let night = self.night();
        // foragers come out, more by night, more again while a leaf on the trail calls
        let calling = leaves
            .leaves
            .iter()
            .filter(|l| l.on_trail.is_some())
            .map(|l| l.cutters)
            .sum::<u32>() as f32;
        let call = if self.on[CALL] {
            calling.min(8.0) * 0.12
        } else {
            0.0
        };
        self.owed += dt * RATE * (1.0 + 0.6 * night + call);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            self.spawn(world);
        }
        for v in &mut self.scent {
            *v *= 1.0 - dt / FADE;
        }
        self.crowd();
        let mut i = 0;
        while i < self.ants.len() {
            if self.ant(i, world, leaves, atlas, dt) {
                let a = self.ants.swap_remove(i);
                self.home(a, world, leaves);
            } else {
                i += 1;
            }
        }
        self.heal(world);
        for g in &mut self.garden {
            g.2 += dt;
        }
    }

    /// The trail as it is mid-afternoon: foragers spread along it going out, carriers coming home with
    /// pieces cut from the sapling, and the garden holding some already (so it opens busy).
    pub fn seed(&mut self, world: &World, leaves: &mut Leaves, atlas: &mut crate::cut::Atlas) {
        let len = world.len();
        let out = (len / (OUT_SPEED / RATE)) as usize;
        let home = (len / (HOME_SPEED / RATE)) as usize;
        let top = world.at(len).p;
        for k in 0..out + home + GARDEN / 3 {
            let laden = k >= out;
            let mut frag = None;
            if laden {
                for _ in 0..4 {
                    let l = (self.rng.bits() as usize) % crate::leaf::PLANT;
                    if let Some(sp) = leaves.spot(atlas, l, top) {
                        let grip = [
                            sp.at[0] + sp.along[0] * BITE * 0.95,
                            sp.at[1] + sp.along[1] * BITE * 0.95,
                        ];
                        frag = leaves.bite(atlas, l, sp.at, grip);
                        if frag.is_some() {
                            break;
                        }
                    }
                }
            }
            if k >= out + home {
                if let Some(f) = frag {
                    let (c, h) = world.garden;
                    let at = [
                        c[0] + h[0] * self.rng.range(-0.75, 0.75),
                        c[1] + h[1] * self.rng.range(-0.55, 0.45),
                    ];
                    self.garden.push((f, at, self.rng.range(0.0, 60.0)));
                }
                continue;
            }
            self.spawn(world);
            let Some(a) = self.ants.last_mut() else { break };
            a.s = self.rng.range(0.0, len);
            if laden {
                a.dir = -1.0;
                a.face = -1.0;
                a.load = frag;
                if frag.is_some() && a.caste != Caste::Minim && self.rng.f() < 0.45 {
                    a.rider = Some(Rider { up: 0.8, snap: 0.0 });
                }
            }
        }
    }

    /// An ant got home: its piece goes into the garden.
    fn home(&mut self, a: Ant, world: &World, leaves: &mut Leaves) {
        let Some(f) = a.load else {
            return;
        };
        let (c, h) = world.garden;
        let u = self.rng.range(-0.75, 0.75);
        let v = self.rng.range(-0.55, 0.45);
        self.garden
            .push((f, [c[0] + h[0] * u, c[1] + h[1] * v], 0.0));
        if self.garden.len() > GARDEN {
            let (old, _, _) = self.garden.remove(0);
            leaves.release(old);
        }
    }

    /// The ant ahead slows the one behind (same way, near in lane).
    fn crowd(&mut self) {
        let n = self.ants.len();
        for i in 0..n {
            if !matches!(self.ants[i].job, Job::Walk | Job::Cross { .. }) {
                continue;
            }
            let (s, dir, lane) = (self.ants[i].s, self.ants[i].dir, self.ants[i].lane);
            let mut limit = f32::MAX;
            let mut meet = false;
            for j in 0..n {
                if i == j
                    || !matches!(
                        self.ants[j].job,
                        Job::Walk | Job::Cross { .. } | Job::Mill { .. }
                    )
                {
                    continue;
                }
                let o = &self.ants[j];
                let ahead = (o.s - s) * dir;
                if ahead <= 0.0 || ahead > 60.0 {
                    continue;
                }
                if o.dir == dir {
                    limit = limit.min((o.v.abs() + (ahead - GAP) * 3.0).max(0.0));
                } else if o.dir != dir && ahead < 5.0 && (o.lane - lane).abs() < 0.5 {
                    meet = true;
                }
            }
            let a = &mut self.ants[i];
            a.room = limit;
            if meet && a.pause <= 0.0 && self.rng.f() < 0.04 {
                // nose to nose: a touch of antennae
                a.pause = 0.35;
            }
        }
    }

    /// The trail's broken stretches: when the scent is back over one, it is found again.
    fn heal(&mut self, world: &World) {
        let mut k = 0;
        while k < self.breaks.len() {
            let s = self.breaks[k];
            if self.scent_at(s) > LOST * 1.2
                && self.scent_at(s - 8.0) > LOST
                && self.scent_at(s + 8.0) > LOST
            {
                self.events.push(Event::Found {
                    x: world.at(s).p[0] / world.w,
                });
                self.breaks.remove(k);
            } else {
                k += 1;
            }
        }
    }

    /// One ant's step; true when it has gone home (to be taken off).
    fn ant(
        &mut self,
        i: usize,
        world: &World,
        leaves: &mut Leaves,
        atlas: &mut crate::cut::Atlas,
        dt: f32,
    ) -> bool {
        let mut a = self.ants[i].clone();
        let size = match a.caste {
            Caste::Minim => 0.8,
            Caste::Media => 1.0,
            Caste::Major => 0.9,
        };
        let laden = a.load.is_some();
        let base = if laden || a.dir < 0.0 {
            HOME_SPEED
        } else {
            OUT_SPEED
        } * a.pace
            * size;
        if let Some(r) = a.rider.as_mut() {
            let want = if self.night() > 0.5 { 0.15 } else { 0.85 };
            r.up += (want - r.up) * (dt * 0.8).min(1.0);
            r.snap = (r.snap - dt * 3.0).max(0.0);
        }
        a.flail = (a.flail - dt).max(0.0);
        a.pause = (a.pause - dt).max(0.0);
        let stopped = a.flail > 0.0 || a.pause > 0.0;
        let mut gone = false;
        match a.job {
            Job::Walk => gone = self.walk(&mut a, world, leaves, atlas, base, stopped, dt),
            Job::Mill { home } => self.mill(&mut a, home, base, dt),
            Job::Cross { left } => {
                a.v = a.dir * base * 0.55;
                let step = a.v * dt;
                a.s += step;
                self.lay(a.s, 0.10);
                let left = left - step.abs();
                a.job = if left <= 0.0 {
                    Job::Walk
                } else {
                    Job::Cross { left }
                };
            }
            Job::ToSpot { from_s, u } => self.go_to_spot(&mut a, world, leaves, from_s, u, base, dt),
            Job::Cut { t, len, tries } => self.cut(&mut a, world, leaves, atlas, t, len, tries, dt),
            Job::Back { to_s, u } => {
                let from = a.spot.map_or(world.at(to_s).p, |sp| sp.at);
                let dist = dist(from, world.at(to_s).p).max(1.0);
                let u = u + dt * base * 0.8 / dist;
                a.v = base * 0.8;
                if u >= 1.0 {
                    a.s = to_s;
                    a.dir = -1.0;
                    a.face = -1.0;
                    a.spot = None;
                    a.job = Job::Walk;
                } else {
                    a.job = Job::Back { to_s, u };
                }
            }
        }
        // a step cycle carries the body two strides (puppet.rs: 5.2 points, at the caste's size)
        let cut = match a.caste {
            Caste::Minim => 0.6,
            Caste::Media => 1.35,
            Caste::Major => 1.6,
        };
        a.gait += a.v.abs() * dt / (10.4 * cut);
        self.ants[i] = a;
        gone
    }

    #[allow(clippy::too_many_arguments)] // the walk reads the stage, the leaves and the paper
    fn walk(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        atlas: &mut crate::cut::Atlas,
        base: f32,
        stopped: bool,
        dt: f32,
    ) -> bool {
        if !self.on[SCENT] {
            // no scent to follow: each goes its own way, turning at random
            a.wander += dt;
            if self.rng.f() < dt * 0.7 {
                a.face = -a.face;
            }
            a.v = if stopped { 0.0 } else { a.face * base * 0.7 };
            a.s = (a.s + a.v * dt).clamp(world.mouth_s() * 0.5, world.len() - 1.0);
            return false;
        }
        if a.wander > 0.0 {
            // the scent again: back to the way it was going
            a.wander = 0.0;
            a.face = a.dir;
        }
        a.face = a.dir;
        let want = if stopped { 0.0 } else { base.min(a.room) };
        // speed eases up, and drops at once for the one ahead
        let speed = a.v.abs();
        let speed = if speed < want {
            speed + (want - speed) * (dt * 3.0).min(1.0)
        } else {
            want
        };
        a.v = a.dir * speed;
        let ahead = a.s + a.dir * 6.0;
        if self.scent_at(ahead) < LOST && ahead > world.mouth_s() {
            if !self
                .ants
                .iter()
                .any(|o| matches!(o.job, Job::Mill { home } if (home - ahead).abs() < 30.0))
            {
                self.events.push(Event::Lost {
                    x: world.at(ahead).p[0] / world.w,
                });
            }
            a.job = Job::Mill { home: a.s };
            return false;
        }
        a.s += a.v * dt;
        self.lay(a.s, dt * if a.load.is_some() { 0.9 } else { 0.5 });
        if a.dir > 0.0 && a.load.is_none() {
            if let Some(l) = self.dropped_here(a, leaves) {
                a.passed = Some(l);
                let p = match (self.on[CALL], leaves.leaves[l].cutters > 0) {
                    (true, true) => 0.9,
                    (true, false) => 0.5,
                    (false, _) => 0.2,
                };
                if self.rng.f() < p {
                    return self.go_cut(a, world, leaves, atlas, l, a.s);
                }
            }
            if a.s >= world.len() - 0.5 {
                let l = self.plant_leaf(leaves, a.id);
                if let Some(l) = l {
                    return self.go_cut(a, world, leaves, atlas, l, world.len());
                }
                a.dir = -1.0;
            }
        }
        if a.dir < 0.0 {
            if a.s < world.mouth_s() - 10.0 {
                a.rider = None;
            }
            if a.s <= 0.0 {
                return true;
            }
        }
        a.s = a.s.clamp(0.0, world.len());
        false
    }

    /// A dropped leaf lying where the ant is, that it hasn't passed yet.
    fn dropped_here(&self, a: &Ant, leaves: &Leaves) -> Option<usize> {
        leaves.leaves.iter().enumerate().find_map(|(k, l)| {
            let s = l.on_trail?;
            let near = (s - a.s).abs() < 36.0;
            (near && l.fall.is_none() && l.gone.is_none() && a.passed != Some(k)).then_some(k)
        })
    }

    /// A sapling leaf to cut: one with paper left, the ant's own choice among them.
    fn plant_leaf(&mut self, leaves: &Leaves, id: u32) -> Option<usize> {
        let ok: Vec<usize> = (0..leaves.leaves.len())
            .filter(|&k| {
                let l = &leaves.leaves[k];
                l.on_trail.is_none() && l.gone.is_none() && l.left > 0.15 && l.cutters < 6
            })
            .collect();
        if ok.is_empty() {
            return None;
        }
        let r = (self.rng.bits() ^ id) as usize;
        Some(ok[r % ok.len()])
    }

    fn go_cut(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        atlas: &crate::cut::Atlas,
        l: usize,
        from_s: f32,
    ) -> bool {
        let from = world.at(from_s).p;
        if let Some(sp) = leaves.spot(atlas, l, from) {
            a.spot = Some(sp);
            a.job = Job::ToSpot { from_s, u: 0.0 };
            leaves.leaves[l].cutters += 1;
        } else if from_s >= world.len() - 1.0 {
            a.dir = -1.0;
        }
        false
    }

    #[allow(clippy::too_many_arguments)] // as walk
    fn go_to_spot(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        from_s: f32,
        u: f32,
        base: f32,
        dt: f32,
    ) {
        let Some(sp) = a.spot else {
            a.job = Job::Walk;
            return;
        };
        let leaf_ok = leaves.leaves.get(sp.leaf).is_some_and(|l| l.gone.is_none());
        if !leaf_ok {
            self.unclaim(a, leaves);
            a.job = Job::Back {
                to_s: from_s,
                u: 0.0,
            };
            return;
        }
        let from = world.at(from_s).p;
        let d = dist(from, sp.at).max(1.0);
        let u = u + dt * base * 0.8 / d;
        a.v = base * 0.8;
        a.job = if u >= 1.0 {
            let len = self.rng.range(CUT_S[0], CUT_S[1]);
            a.chop = self.rng.f();
            Job::Cut {
                t: 0.0,
                len,
                tries: 0,
            }
        } else {
            Job::ToSpot { from_s, u }
        };
    }

    fn unclaim(&mut self, a: &Ant, leaves: &mut Leaves) {
        if let Some(sp) = a.spot {
            if let Some(l) = leaves.leaves.get_mut(sp.leaf) {
                l.cutters = l.cutters.saturating_sub(1);
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // as walk
    fn cut(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        atlas: &mut crate::cut::Atlas,
        t: f32,
        len: f32,
        tries: u8,
        dt: f32,
    ) {
        a.v = 0.0;
        let Some(sp) = a.spot else {
            a.job = Job::Walk;
            return;
        };
        let back_s = leaves
            .leaves
            .get(sp.leaf)
            .and_then(|l| l.on_trail)
            .unwrap_or(world.len());
        let before = a.chop;
        a.chop = (a.chop + dt * CHOP_HZ).fract();
        if a.chop < before && a.flail <= 0.0 {
            self.events.push(Event::Click {
                x: sp.at[0] / world.w,
                big: a.caste == Caste::Major,
            });
        }
        let t = t + dt;
        if t < len {
            a.job = Job::Cut { t, len, tries };
            return;
        }
        // the piece comes free: a disc ahead of the ant, into the leaf
        // pivoting on its hind legs at the edge, the ant has cut round a half disc: the piece's
        // middle is on the edge where it stood, and it holds the piece where the cut ended
        let c = sp.at;
        let grip = [
            sp.at[0] + sp.along[0] * BITE * 0.95,
            sp.at[1] + sp.along[1] * BITE * 0.95,
        ];
        match leaves.bite(atlas, sp.leaf, c, grip) {
            Some(f) => {
                self.events.push(Event::Bite {
                    x: sp.at[0] / world.w,
                });
                a.load = Some(f);
                if self.on[RIDE] && a.caste != Caste::Minim && self.rng.f() < 0.45 {
                    a.rider = Some(Rider { up: 0.5, snap: 0.0 });
                }
                self.unclaim(a, leaves);
                self.leaf_done(sp.leaf, world, leaves);
                a.job = Job::Back {
                    to_s: back_s,
                    u: 0.0,
                };
            }
            None if tries < 2 => {
                if let Some(next) = leaves.spot(atlas, sp.leaf, sp.at) {
                    a.spot = Some(Spot { ..next });
                    a.job = Job::Cut {
                        t: len * 0.5,
                        len,
                        tries: tries + 1,
                    };
                } else {
                    self.unclaim(a, leaves);
                    a.job = Job::Back {
                        to_s: back_s,
                        u: 0.0,
                    };
                }
            }
            None => {
                self.unclaim(a, leaves);
                a.job = Job::Back {
                    to_s: back_s,
                    u: 0.0,
                };
            }
        }
    }

    fn leaf_done(&mut self, l: usize, world: &World, leaves: &Leaves) {
        let leaf = &leaves.leaves[l];
        if let Some(s) = leaf.on_trail {
            if leaf.left < 0.12 && leaf.cutters == 0 {
                self.events.push(Event::Gone {
                    x: world.at(s).p[0] / world.w,
                });
            }
        }
    }

    /// Lost: casting about, turning, now and then one ventures across and lays the scent again.
    fn mill(&mut self, a: &mut Ant, home: f32, base: f32, dt: f32) {
        if self.rng.f() < dt * 1.8 {
            a.face = -a.face;
        }
        let pull = ((home - a.s) / 14.0).clamp(-1.0, 1.0);
        a.v = (a.face * 0.5 + pull * 0.5) * base * 0.6;
        a.s += a.v * dt;
        a.lane = (a.lane + self.rng.range(-1.0, 1.0) * dt * 2.0).clamp(-1.0, 1.0);
        if self.scent_at(a.s + a.dir * 6.0) >= LOST {
            a.job = Job::Walk;
            return;
        }
        if self.rng.f() < dt * 0.22 {
            a.face = a.dir;
            a.job = Job::Cross { left: 46.0 };
        }
    }

    /// Where an ant is and which way it faces, on the stage (points): its foot point, its way, its up.
    pub fn place(&self, a: &Ant, world: &World) -> ([f32; 2], [f32; 2], [f32; 2]) {
        let on_trail = |s: f32| {
            let st = world.at(s);
            let up = surface_up(st.t);
            let lift = a.lane * 2.0;
            ([st.p[0] + up[0] * lift, st.p[1] + up[1] * lift], st.t, up)
        };
        match (a.job, a.spot) {
            (Job::ToSpot { from_s, u }, Some(sp)) => {
                let (p, _, _) = on_trail(from_s);
                walk_line(p, sp.at, u)
            }
            (Job::Back { to_s, u }, Some(sp)) => {
                let (p, _, _) = on_trail(to_s);
                walk_line(sp.at, p, u)
            }
            (Job::Cut { .. }, Some(sp)) => (sp.at, sp.along, sp.out),
            _ => {
                let (p, t, up) = on_trail(a.s);
                let f = a.face;
                (p, [t[0] * f, t[1] * f], up)
            }
        }
    }
}

/// The side of a surface an ant walks on: the upper side (on a vertical stem, its right).
pub fn surface_up(t: [f32; 2]) -> [f32; 2] {
    let up = [t[1], -t[0]];
    if up[1] > 0.05 || (up[1].abs() <= 0.05 && up[0] < 0.0) {
        [-up[0], -up[1]]
    } else {
        up
    }
}

/// Walking a straight line from `a` to `b`, `u` of the way: where, which way, which side is up.
fn walk_line(a: [f32; 2], b: [f32; 2], u: f32) -> ([f32; 2], [f32; 2], [f32; 2]) {
    let u = u.clamp(0.0, 1.0);
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-4);
    let t = [d[0] / l, d[1] / l];
    ([a[0] + d[0] * u, a[1] + d[1] * u], t, surface_up(t))
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
