//! The court and who comes to it: one male Lawes's parotia on the bare earth he keeps swept, the females
//! who come to the sapling above to watch him and go on to other courts, and the leaves the forest drops.
//!
//! His display runs in the order the Australian Museum's account gives (after Frith & Frith 1981): upright
//! with his plumage sleeked; a bow with the crest spread forward over the bill; a flick of the wings, a
//! stretch up and the flank plumes raised into the skirt; the dance about the court with the head plumes
//! moving (the "ballerina dance", Scholes 2008); a still posture raising and lowering the body; a lunge
//! across the court, sleeked, head forward. He displays when a female is on the perch; between displays,
//! and whenever a leaf lands on his court, he clears it. Durations, distances and the females' patience are
//! ours (SOURCES.md).

use crate::stage::{Rng, COURT, PERCH_X, PERCH_Y, PERCH_Z};

/// The rules a switch can turn off.
/// The rules a switch can turn off: he keeps his court clear of leaves; he dances turned to the female
/// watching (off, he turns any way, and she tires of him sooner).
pub const RULES: [&str; 2] = ["Keep the court clear", "Face her"];
pub const CLEAR: usize = 0;
pub const FACE: usize = 1;

/// What the sound hears.
#[derive(Clone, Copy, Debug)]
pub enum Ev {
    Step { pan: f32, vel: f32 },
    Skirt { open: bool, pan: f32 },
    Flick { pan: f32 },
    Peck { pan: f32 },
    Toss { pan: f32 },
    Land { pan: f32 },
    Rustle { pan: f32 },
    Wings { pan: f32, beats: u8 },
    Call { pan: f32 },
    Chuck { pan: f32 },
    Lunge { pan: f32 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Sleek,
    Bow,
    Raise,
    Ballet,
    Bounce,
    Lunge,
    Rest,
}

impl Phase {
    fn len(self) -> f32 {
        match self {
            Phase::Sleek => 0.9,
            Phase::Bow => 1.2,
            Phase::Raise => 0.6,
            Phase::Ballet => 5.6,
            Phase::Bounce => 1.7,
            Phase::Lunge => 0.6,
            Phase::Rest => 1.4,
        }
    }
    fn next(self) -> Phase {
        match self {
            Phase::Sleek => Phase::Bow,
            Phase::Bow => Phase::Raise,
            Phase::Raise => Phase::Ballet,
            Phase::Ballet => Phase::Bounce,
            Phase::Bounce => Phase::Lunge,
            Phase::Lunge => Phase::Rest,
            Phase::Rest => Phase::Sleek,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    /// pottering on the court, pecking, calling now and then
    Idle,
    Display(Phase),
    /// a leaf: going to it, picking it up, throwing it
    Clear {
        leaf: usize,
        step: u8,
    },
}

/// The male as the rig draws him.
#[derive(Clone, Copy, Debug, Default)]
pub struct MalePose {
    pub pos: [f32; 3],
    /// 0 faces the lens; positive turns him to his left (our right)
    pub yaw: f32,
    pub crouch: f32,
    pub lean: f32,
    pub skirt: f32,
    pub wires: f32,
    pub waggle: f32,
    pub crest: f32,
    pub flick: f32,
    pub peck: f32,
    pub carry: bool,
}

pub struct Male {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub act: Act,
    pub t: f32,
    /// where he's going on the court (x, z) and how fast
    goal: [f32; 2],
    step_in: f32,
    call_in: f32,
    /// the dance's sideways swing and the facing it swings about
    swing: f32,
    face: f32,
    /// his turning when he can't see who he dances for
    wander: f32,
    pub pose: MalePose,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fly {
    In,
    Sit,
    Out,
}

#[derive(Clone, Copy, Debug)]
pub struct Female {
    pub x: f32,
    /// where she flew from or goes to
    pub far: [f32; 3],
    pub fly: Fly,
    pub t: f32,
    /// seconds she'll stay; drains faster when he dances turned from her
    pub patience: f32,
    /// her head turned toward him (-1..1) and her wings (0 folded, 1 spread)
    pub look: f32,
    pub wings: f32,
    pub seed: u32,
    /// how many times the hand has moved her (her clay's marks)
    pub touch: u32,
}

impl Female {
    /// Where she is now (m).
    pub fn at(&self) -> [f32; 3] {
        let sit = [self.x, perch_y(self.x) + 0.012, PERCH_Z];
        let k = match self.fly {
            Fly::Sit => return sit,
            Fly::In => 1.0 - ease(self.t / FLY),
            Fly::Out => ease(self.t / FLY),
        };
        let arc = (k * std::f32::consts::PI).sin() * 0.12;
        [
            sit[0] + (self.far[0] - sit[0]) * k,
            sit[1] + (self.far[1] - sit[1]) * k + arc,
            sit[2] + (self.far[2] - sit[2]) * k,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LeafState {
    Falling,
    Lying,
    Carried,
    Thrown,
}

#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub turn: f32,
    pub spin: f32,
    pub state: LeafState,
    pub mat: f32,
    pub seed: u32,
    pub touch: u32,
    pub age: f32,
}

pub const FLY: f32 = 1.0;
const MOST_FEMALES: usize = 4;
const MOST_LEAVES: usize = 36;

pub fn perch_y(x: f32) -> f32 {
    PERCH_Y - 0.03 * (1.0 - (x / PERCH_X[1]).powi(2)) + 0.013
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn on_court(x: f32, z: f32) -> bool {
    (x / COURT[0]).powi(2) + (z / COURT[1]).powi(2) < 0.92
}

/// Left and right in the sound, from x (m).
pub fn pan_of(x: f32) -> f32 {
    (x / 0.7).clamp(-1.0, 1.0)
}

pub struct Court {
    pub male: Male,
    pub females: Vec<Female>,
    pub leaves: Vec<Leaf>,
    pub on: [bool; 2],
    pub events: Vec<Ev>,
    rng: Rng,
    next_female: f32,
    next_leaf: f32,
    next_rival: f32,
    seeds: u32,
    pub t: f32,
}

impl Court {
    pub fn new() -> Court {
        let mut c = Court {
            male: Male {
                x: -0.05,
                z: 0.04,
                yaw: 0.0,
                act: Act::Display(Phase::Ballet),
                t: 1.2,
                goal: [-0.05, 0.04],
                step_in: 0.0,
                call_in: 6.0,
                swing: 0.0,
                face: 0.0,
                wander: 0.0,
                pose: MalePose::default(),
            },
            females: Vec::with_capacity(MOST_FEMALES + 1),
            leaves: Vec::with_capacity(MOST_LEAVES + 4),
            on: [true; 2],
            events: Vec::with_capacity(64),
            rng: Rng::new(11),
            next_female: 16.0,
            next_leaf: 3.5,
            next_rival: 2.5,
            seeds: 1,
            t: 0.0,
        };
        // it opens on a dance already going: two females on the sapling, one leaf at the court's edge
        for (x, look) in [(-0.16, -0.4), (0.24, -0.8)] {
            let s = c.seed();
            c.females.push(Female {
                x,
                far: [x, 1.2, PERCH_Z],
                fly: Fly::Sit,
                t: 0.0,
                patience: 30.0 + 10.0 * x,
                look,
                wings: 0.0,
                seed: s,
                touch: 0,
            });
        }
        let s = c.seed();
        c.leaves.push(Leaf {
            p: [0.34, 0.006, 0.1],
            v: [0.0; 3],
            turn: 0.6,
            spin: 0.0,
            state: LeafState::Lying,
            mat: 21.0,
            seed: s,
            touch: 0,
            age: 0.0,
        });
        c.male.pose = c.male_pose();
        c
    }

    fn seed(&mut self) -> u32 {
        self.seeds = self.seeds.wrapping_add(1);
        self.seeds
    }

    /// A leaf let go from above the floor point (x, z).
    pub fn drop_leaf(&mut self, x: f32, z: f32, from: f32) {
        if self.leaves.len() >= MOST_LEAVES {
            // the oldest leaf lying off the court rots into the litter
            if let Some(i) = self
                .leaves
                .iter()
                .enumerate()
                .filter(|(_, l)| l.state == LeafState::Lying && !on_court(l.p[0], l.p[2]))
                .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                .map(|(i, _)| i)
            {
                self.forget_leaf(i);
            } else {
                return;
            }
        }
        let s = self.seed();
        let mat = 20.0 + (self.rng.f() * 4.0).floor();
        let turn = self.rng.range(0.0, 3.1);
        self.leaves.push(Leaf {
            p: [x.clamp(-1.2, 1.2), from, z.clamp(-0.8, 0.8)],
            v: [0.0, -0.4, 0.0],
            turn,
            spin: self.rng.range(-3.0, 3.0),
            state: LeafState::Falling,
            mat,
            seed: s,
            touch: 0,
            age: 0.0,
        });
        self.events.push(Ev::Rustle { pan: pan_of(x) });
    }

    fn forget_leaf(&mut self, i: usize) {
        self.leaves.swap_remove(i);
        let n = self.leaves.len();
        // the leaf he was after may have moved index
        if let Act::Clear { leaf, step } = self.male.act {
            if leaf == i {
                self.male.act = Act::Idle;
            } else if leaf == n {
                self.male.act = Act::Clear { leaf: i, step };
            }
        }
    }

    /// A female called to the sapling near x (m), or, if it's full, the nearest one shuffles along.
    pub fn call_female(&mut self, x: f32) {
        let x = x.clamp(PERCH_X[0] + 0.08, PERCH_X[1] - 0.08);
        let sitting = self.females.iter().filter(|f| f.fly != Fly::Out).count();
        if sitting >= MOST_FEMALES {
            if let Some(f) = self
                .females
                .iter_mut()
                .filter(|f| f.fly == Fly::Sit)
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            {
                f.x = (f.x + (x - f.x).clamp(-0.08, 0.08)).clamp(PERCH_X[0], PERCH_X[1]);
                f.touch += 1;
                f.patience += 6.0;
                self.events.push(Ev::Chuck { pan: pan_of(f.x) });
            }
            return;
        }
        // keep a little room between them
        let mut x = x;
        for f in &self.females {
            if f.fly != Fly::Out && (f.x - x).abs() < 0.12 {
                x = if x > f.x { f.x + 0.12 } else { f.x - 0.12 };
            }
        }
        // (on a phone the branch shows about 0.35 m either side of the court's middle)
        let x = x.clamp(-0.34, 0.34);
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let s = self.seed();
        let patience = self.rng.range(22.0, 40.0);
        self.females.push(Female {
            x,
            far: [x + side * 0.35, 0.98, PERCH_Z + 0.12],
            fly: Fly::In,
            t: 0.0,
            patience,
            look: 0.0,
            wings: 1.0,
            seed: s,
            touch: 0,
        });
        self.events.push(Ev::Wings {
            pan: pan_of(side),
            beats: 9,
        });
        self.events.push(Ev::Chuck { pan: pan_of(x) });
    }

    /// The one being danced for: the nearest female sitting, if any.
    fn watcher(&self) -> Option<f32> {
        self.females
            .iter()
            .filter(|f| f.fly == Fly::Sit)
            .map(|f| f.x)
            .min_by(|a, b| (a - self.male.x).abs().total_cmp(&(b - self.male.x).abs()))
    }

    pub fn run(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.run_leaves(dt);
        self.run_females(dt);
        self.run_male(dt);
        // the rest of the lek: other males calling from their own courts, out of sight
        self.next_rival -= dt;
        if self.next_rival <= 0.0 {
            self.next_rival = self.rng.range(4.0, 11.0);
            let pan = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
            self.events.push(Ev::Call { pan: pan * 2.0 });
        }
        // the forest lets a leaf go now and then
        self.next_leaf -= dt;
        if self.next_leaf <= 0.0 {
            self.next_leaf = self.rng.range(5.0, 10.0);
            let x = self.rng.range(-0.6, 0.6);
            let z = self.rng.range(-0.25, 0.25);
            self.drop_leaf(x, z, 1.5);
        }
        // females come and go from the other courts
        self.next_female -= dt;
        let sitting = self.females.iter().filter(|f| f.fly != Fly::Out).count();
        if self.next_female <= 0.0 || (sitting == 0 && self.next_female > 7.0) {
            self.next_female = self.rng.range(14.0, 30.0);
            if sitting < 3 {
                let x = self.rng.range(-0.45, 0.45);
                self.call_female(x);
            }
        }
        self.male.pose = self.male_pose();
    }

    fn run_leaves(&mut self, dt: f32) {
        let mut landed: Vec<(f32, bool)> = Vec::new();
        for l in &mut self.leaves {
            l.age += dt;
            match l.state {
                LeafState::Falling => {
                    // a leaf falls slowly, swinging side to side as it goes
                    l.p[1] += -0.55 * dt;
                    l.p[0] += (l.age * 3.1 + l.seed as f32).sin() * 0.25 * dt;
                    l.turn += l.spin * dt;
                    if l.p[1] <= 0.006 {
                        l.p[1] = 0.006;
                        l.state = LeafState::Lying;
                        landed.push((l.p[0], false));
                    }
                    l.touch += 1;
                }
                LeafState::Thrown => {
                    l.v[1] -= 6.0 * dt;
                    for k in 0..3 {
                        l.p[k] += l.v[k] * dt;
                    }
                    l.turn += l.spin * dt;
                    l.touch += 1;
                    if l.p[1] <= 0.006 {
                        l.p[1] = 0.006;
                        l.v = [0.0; 3];
                        l.state = LeafState::Lying;
                        landed.push((l.p[0], true));
                    }
                }
                LeafState::Lying | LeafState::Carried => {}
            }
        }
        for (x, thrown) in landed {
            if thrown {
                self.events.push(Ev::Land { pan: pan_of(x) });
            } else {
                self.events.push(Ev::Land { pan: pan_of(x) });
            }
        }
    }

    fn run_females(&mut self, dt: f32) {
        let mx = self.male.x;
        let displaying = matches!(self.male.act, Act::Display(p) if p != Phase::Rest);
        let facing = self.on[FACE];
        let mut gone = Vec::new();
        for (i, f) in self.females.iter_mut().enumerate() {
            f.t += dt;
            match f.fly {
                Fly::In => {
                    f.wings = 1.0;
                    if f.t >= FLY {
                        f.fly = Fly::Sit;
                        f.t = 0.0;
                        self.events.push(Ev::Chuck { pan: pan_of(f.x) });
                    }
                    f.touch += 1;
                }
                Fly::Out => {
                    f.wings = 1.0;
                    f.touch += 1;
                    if f.t >= FLY {
                        gone.push(i);
                    }
                }
                Fly::Sit => {
                    f.wings = (f.wings - dt * 4.0).max(0.0);
                    // she watches him: her head follows, a moment behind
                    let want = ((mx - f.x) / 0.3).clamp(-1.0, 1.0);
                    let before = f.look;
                    f.look += (want - f.look) * (dt * 3.0).min(1.0);
                    if (f.look - before).abs() > 0.004 {
                        f.touch += 1;
                    }
                    // watched from the side he turns away to, she tires of him faster
                    let drain = if displaying && !facing { 3.0 } else { 1.0 };
                    f.patience -= dt * drain;
                    if f.patience <= 0.0 {
                        f.fly = Fly::Out;
                        f.t = 0.0;
                        let side = if f.x < 0.0 { -1.0 } else { 1.0 };
                        f.far = [f.x + side * 0.9, 1.2, PERCH_Z + 0.2];
                        self.events.push(Ev::Wings {
                            pan: pan_of(f.x),
                            beats: 8,
                        });
                    }
                }
            }
        }
        for i in gone.into_iter().rev() {
            self.females.swap_remove(i);
        }
    }

    fn male_pose(&self) -> MalePose {
        crate::dance::pose(&self.male, self.t, &self.leaves)
    }

    fn run_male(&mut self, dt: f32) {
        let watcher = self.watcher();
        let m = &mut self.male;
        m.t += dt;
        m.call_in -= dt;
        // a leaf on the court is cleared first, between the figures of a dance
        let litter = if self.on[CLEAR] {
            self.leaves
                .iter()
                .enumerate()
                .filter(|(_, l)| l.state == LeafState::Lying && on_court(l.p[0], l.p[2]))
                .min_by(|a, b| {
                    let da = (a.1.p[0] - m.x).hypot(a.1.p[2] - m.z);
                    let db = (b.1.p[0] - m.x).hypot(b.1.p[2] - m.z);
                    da.total_cmp(&db)
                })
                .map(|(i, _)| i)
        } else {
            None
        };
        let between = match m.act {
            Act::Idle => true,
            Act::Display(p) => matches!(p, Phase::Rest | Phase::Sleek) || m.t > p.len(),
            Act::Clear { .. } => false,
        };
        if let (Some(i), true) = (litter, between) {
            if !matches!(m.act, Act::Clear { .. }) {
                if matches!(m.act, Act::Display(p) if p != Phase::Rest && p != Phase::Sleek) {
                    self.events.push(Ev::Skirt {
                        open: false,
                        pan: pan_of(m.x),
                    });
                }
                m.act = Act::Clear { leaf: i, step: 0 };
                m.t = 0.0;
            }
        }
        match m.act {
            Act::Idle => self.idle(dt, watcher),
            Act::Display(p) => self.display(dt, p, watcher),
            Act::Clear { leaf, step } => self.clear(dt, leaf, step),
        }
        let m = &mut self.male;
        m.x = m.x.clamp(-COURT[0] * 0.9, COURT[0] * 0.9);
        m.z = m.z.clamp(-COURT[1] * 0.8, COURT[1] * 0.8);
        if !m.x.is_finite() || !m.z.is_finite() || !m.yaw.is_finite() {
            m.x = 0.0;
            m.z = 0.0;
            m.yaw = 0.0;
        }
    }

    /// Walks toward his goal in small quick steps; true when there.
    fn walk(&mut self, dt: f32, speed: f32) -> bool {
        let m = &mut self.male;
        let d = [m.goal[0] - m.x, m.goal[1] - m.z];
        let dist = d[0].hypot(d[1]);
        if dist < 0.015 {
            return true;
        }
        let s = (speed * dt).min(dist);
        m.x += d[0] / dist * s;
        m.z += d[1] / dist * s;
        // he turns to where he goes
        let want = d[0].atan2(d[1]);
        m.yaw += wrap(want - m.yaw) * (dt * 8.0).min(1.0);
        m.step_in -= dt;
        if m.step_in <= 0.0 {
            m.step_in = 0.11;
            self.events.push(Ev::Step {
                pan: pan_of(m.x),
                vel: 0.5,
            });
        }
        false
    }

    fn idle(&mut self, dt: f32, watcher: Option<f32>) {
        if watcher.is_some() {
            let m = &mut self.male;
            m.act = Act::Display(Phase::Sleek);
            m.t = 0.0;
            return;
        }
        if self.walk(dt, 0.25) {
            let m = &mut self.male;
            if m.t > 1.6 {
                m.t = 0.0;
                m.goal = [self.rng.range(-0.3, 0.3), self.rng.range(-0.15, 0.15)];
                self.events.push(Ev::Peck {
                    pan: pan_of(self.male.x),
                });
            }
        }
        if self.male.call_in <= 0.0 {
            self.male.call_in = self.rng.range(5.0, 9.0);
            self.events.push(Ev::Call {
                pan: pan_of(self.male.x),
            });
        }
    }

    fn display(&mut self, dt: f32, p: Phase, watcher: Option<f32>) {
        let pan = pan_of(self.male.x);
        // where she is decides where he dances and which way he faces
        if let Some(fx) = watcher {
            self.male.goal = [(fx * 0.8).clamp(-COURT[0] * 0.6, COURT[0] * 0.6), 0.04];
        }
        let face_her = watcher
            .map(|fx| ((fx - self.male.x) / 0.5).atan().clamp(-0.7, 0.7))
            .unwrap_or(0.0);
        if self.on[FACE] {
            self.male.face = face_her;
        } else {
            // he turns about as if no one were there
            self.male.wander += dt * self.rng.range(-0.6, 1.4);
            self.male.face = 1.6 * (self.male.wander * 0.7).sin() + 1.4;
        }
        match p {
            Phase::Sleek => {
                self.walk(dt, 0.35);
            }
            Phase::Ballet => {
                // side to side across the court in small steps, turning with each swing
                let m = &mut self.male;
                let w = std::f32::consts::TAU / 1.4;
                let before = (m.swing * w).sin();
                m.swing += dt;
                let s = (m.swing * w).sin();
                m.x += (s - before) * 0.07;
                m.step_in -= dt;
                if m.step_in <= 0.0 {
                    m.step_in = 0.175;
                    self.events.push(Ev::Step { pan, vel: 0.8 });
                }
            }
            Phase::Lunge => {
                let m = &mut self.male;
                let dir = if m.x > 0.0 { -1.0 } else { 1.0 };
                m.x += dir * 0.6 * dt;
            }
            _ => {}
        }
        let m = &mut self.male;
        let target = m.face;
        m.yaw += wrap(target - m.yaw) * (dt * 5.0).min(1.0);
        if m.t >= p.len() {
            let next = p.next();
            m.t = 0.0;
            match next {
                Phase::Raise => {
                    self.events.push(Ev::Flick { pan });
                    self.events.push(Ev::Skirt { open: true, pan });
                }
                Phase::Lunge => self.events.push(Ev::Lunge { pan }),
                Phase::Rest => self.events.push(Ev::Skirt { open: false, pan }),
                _ => {}
            }
            if next == Phase::Sleek && watcher.is_none() {
                m.act = Act::Idle;
            } else {
                m.act = Act::Display(next);
            }
        }
    }

    fn clear(&mut self, dt: f32, i: usize, step: u8) {
        let Some(l) = self.leaves.get(i).copied() else {
            self.male.act = Act::Idle;
            return;
        };
        let pan = pan_of(self.male.x);
        match step {
            0 => {
                self.male.goal = [l.p[0] - 0.05 * self.male.yaw.sin(), l.p[2] - 0.05];
                let there = self.walk(dt, 0.55);
                if there || self.male.t > 4.0 {
                    self.male.act = Act::Clear { leaf: i, step: 1 };
                    self.male.t = 0.0;
                    self.events.push(Ev::Peck { pan });
                }
                if l.state != LeafState::Lying {
                    self.male.act = Act::Idle;
                }
            }
            1 => {
                if self.male.t > 0.35 {
                    self.leaves[i].state = LeafState::Carried;
                    self.male.act = Act::Clear { leaf: i, step: 2 };
                    self.male.t = 0.0;
                }
            }
            _ => {
                let m = &self.male;
                if let Some(l) = self.leaves.get_mut(i) {
                    // in his bill until the flick of the head throws it
                    l.p = [m.x + 0.06 * m.yaw.sin(), 0.09, m.z + 0.06 * m.yaw.cos()];
                    l.touch += 1;
                }
                if self.male.t > 0.3 {
                    let out = [self.male.x, self.male.z];
                    let len = out[0].hypot(out[1]).max(0.05);
                    let dir = [out[0] / len, out[1] / len];
                    let spin = self.rng.range(-8.0, 8.0);
                    if let Some(l) = self.leaves.get_mut(i) {
                        l.state = LeafState::Thrown;
                        l.v = [dir[0] * 1.6, 1.1, dir[1] * 1.1];
                        l.spin = spin;
                    }
                    self.events.push(Ev::Toss { pan });
                    self.male.act = Act::Idle;
                    self.male.t = 0.0;
                }
            }
        }
    }
}

impl Default for Court {
    fn default() -> Self {
        Court::new()
    }
}

pub fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let mut a = a % t;
    if a > std::f32::consts::PI {
        a -= t;
    }
    if a < -std::f32::consts::PI {
        a += t;
    }
    a
}
