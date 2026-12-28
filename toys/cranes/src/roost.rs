//! The roost: sandhill cranes standing in the Platte's shallow channels for the night, with no GPU in sight
//! (the world's test steps forty of them headless). Each crane near the blind is its own: it sleeps, stands,
//! calls, and dances in bouts of bows, leaps and tossed sticks. A call is answered at once by its mate (the
//! unison call) and, a beat later, by neighbours, so calls run through the roost; a dance catches the same way.
//! The far roost, too far for any of that to be seen, is a held sheet of small figures (`Far`).
//!
//! One night is `CYCLE` seconds: the cranes glide in at dusk, settle, quiet in the deep night, wake in the grey
//! before sunrise and leave at dawn in waves (`dawn.rs`). The roost's excitement (`excite`), raised by every
//! dance, makes the waves bigger and sooner. Each person in the world is one crane here (`Who::Other`), and
//! the reader is the one nearest the blind (`Who::Me`).

use crate::dawn::{Coyote, Flier};

/// One night, dusk to the end of the lift-off (s).
pub const CYCLE: f64 = 150.0;
/// Where a night opens when nobody else is here: settled, the calls going (s).
pub const OPEN_AT: f64 = 34.0;
/// The scenes' starts (s): each is its own background and its own tint, spliced as a silent print was.
pub const NIGHT_AT: f64 = 20.0;
pub const PREDAWN_AT: f64 = 95.0;
pub const DAWN_AT: f64 = 115.0;
/// The last of them gone, the iris closes.
pub const OUT_AT: f64 = 146.0;

/// The shallows nearest the blind end and the sandbar begins (m from the blind); the bar ends and the water
/// beyond begins; the near roost's far edge, past which cranes are the held sheet's.
pub const BAR: [f32; 2] = [7.4, 10.6];
pub const NEAR_FAR: f32 = 38.0;
/// The reader's crane: where it stands (x across, z out from the blind, m).
pub const ME_AT: [f32; 2] = [-0.28, 3.0];

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Answer a call",
    "Dance when a neighbour dances",
    "Sleep standing in the river",
];
pub const ANSWER: usize = 0;
pub const CATCH: usize = 1;
pub const WATER: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Dusk,
    Night,
    Predawn,
    Dawn,
}

pub fn scene_at(t: f64) -> Scene {
    if t < NIGHT_AT {
        Scene::Dusk
    } else if t < PREDAWN_AT {
        Scene::Night
    } else if t < DAWN_AT {
        Scene::Predawn
    } else {
        Scene::Dawn
    }
}

/// A small seeded generator (xorshift): the roost is the same every run of a plan.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn bits(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// Who a crane is: one of the roost's own, the reader's, or a person somewhere else with the toy open
/// (their seat), shown only as their crane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Wild,
    Me,
    Other(u32),
}

/// What a crane on the ground is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Stand,
    /// head laid back on its shoulders, on one leg
    Sleep,
    /// the unison call: head thrown back, bill to the sky
    Call,
    Bow,
    Leap,
    /// a stick picked up and thrown
    Toss,
    /// neck straight up, watching
    Alert,
}

impl Act {
    /// How long one lasts (s).
    pub fn lasts(self) -> f32 {
        match self {
            Act::Stand | Act::Sleep | Act::Alert => f32::INFINITY,
            Act::Call => 1.5,
            Act::Bow => 0.9,
            Act::Leap => 1.15,
            Act::Toss => 1.3,
        }
    }
    pub fn dancing(self) -> bool {
        matches!(self, Act::Bow | Act::Leap | Act::Toss)
    }
}

/// A dance move, as it travels between people.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Call,
    Bow,
    Leap,
    Toss,
    /// at dawn: up and away
    Lift,
}

/// Where a crane is in the air: on the ground, gliding in to land, or gone (flown, a `Flier` now).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Air {
    Ground,
    /// height (m) and when it touches down (s, the roost's clock)
    Landing {
        h: f32,
        from: f32,
        at: f32,
    },
    Gone,
}

#[derive(Clone, Debug)]
pub struct Crane {
    pub x: f32,
    pub z: f32,
    /// where it stands when the river is its bed (m)
    pub home: [f32; 2],
    /// where it is walking to
    pub to: [f32; 2],
    /// +1 facing right, -1 left
    pub face: f32,
    pub who: Who,
    pub act: Act,
    /// seconds into the act
    pub at: f32,
    /// the higher voice of a pair (two notes to the other's one)
    pub female: bool,
    pub mate: Option<usize>,
    pub air: Air,
    /// moves still to come in this dance bout
    pub bout: u8,
    cool: f32,
    /// a call or a dance caught from a neighbour, due in this many seconds
    answer_in: f32,
    catch_in: f32,
    /// a stick in the air: where (x, height, z) and its speed
    pub stick: Option<([f32; 3], [f32; 3])>,
    pub seed: u32,
}

impl Crane {
    pub fn new(x: f32, z: f32, who: Who, r: &mut Rng) -> Crane {
        Crane {
            x,
            z,
            home: [x, z],
            to: [x, z],
            face: if r.chance(0.5) { 1.0 } else { -1.0 },
            who,
            act: Act::Stand,
            at: r.range(0.0, 10.0),
            female: r.chance(0.5),
            mate: None,
            air: Air::Ground,
            bout: 0,
            cool: r.range(0.0, 4.0),
            answer_in: -1.0,
            catch_in: -1.0,
            stick: None,
            seed: r.bits() as u32,
        }
    }
    pub fn here(&self) -> bool {
        self.air != Air::Gone
    }
    pub fn grounded(&self) -> bool {
        self.air == Air::Ground
    }
    /// How far through its act (0..1).
    pub fn u(&self) -> f32 {
        let l = self.act.lasts();
        if l.is_finite() {
            (self.at / l).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// A crane of the far roost: a small figure on the held sheet.
#[derive(Clone, Copy, Debug)]
pub struct Far {
    pub x: f32,
    pub z: f32,
    /// 0 head up, 1 head down, 2 asleep
    pub pose: u8,
    pub here: bool,
    pub face: f32,
}

/// What happened this step, for the sound, the haptics and the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// a crane called (where, and whose; a mate's unison is its own event)
    Call {
        x: f32,
        z: f32,
        female: bool,
        who: Who,
    },
    /// a leap's wings, a bow's ruffle, a stick tossed
    Wings {
        x: f32,
        z: f32,
        who: Who,
    },
    Stick {
        x: f32,
        z: f32,
    },
    /// so many cranes went up at once (a wave), and where
    Wave {
        n: u32,
        x: f32,
    },
    /// a crane came down on the water
    Splash {
        x: f32,
        z: f32,
    },
    /// the coyote put cranes up
    Flush {
        x: f32,
        z: f32,
    },
}

pub struct Roost {
    pub cranes: Vec<Crane>,
    pub far: Vec<Far>,
    pub fliers: Vec<Flier>,
    pub coyote: Option<Coyote>,
    /// the night's clock (s, 0..CYCLE) and which night it is
    pub t: f64,
    pub night: u32,
    /// the roost's excitement (0..1): every dance raises it, the waves at dawn grow with it
    pub excite: f32,
    /// the waves that have gone this dawn, and when the next goes
    pub waves: u32,
    pub next_wave: f64,
    pub on: [bool; 3],
    pub events: Vec<Ev>,
    pub r: Rng,
    /// calls and dances caught this second: a hundred people tapping still makes a roost, not a storm
    answers: f32,
    pub coyote_in: f32,
    /// the reader, holding: the dance goes on while the finger stays
    pub held: bool,
    /// whether this roost times the dawn's waves (alone, or the world's keeper)
    pub leads: bool,
    /// the places people's cranes stand (`world::slots`)
    pub slots: Vec<[f32; 2]>,
}

/// The most cranes near the blind (the roost's own; people's are on top, up to `world::MOST`).
pub const NEAR: usize = 150;
pub const FAR: usize = 900;
/// Calls and dances caught from neighbours, at most this many a second across the roost.
const ANSWERS: f32 = 7.0;

impl Roost {
    pub fn new(seed: u64) -> Roost {
        let mut r = Rng::new(seed);
        let mut cranes = vec![Crane::new(ME_AT[0], ME_AT[1], Who::Me, &mut r)];
        cranes[0].face = 1.0;
        let slots = crate::world::slots();
        crate::place::place_near(&mut cranes, &slots, &mut r);
        crate::place::pair(&mut cranes);
        let far = crate::place::place_far(&mut r);
        let mut roost = Roost {
            cranes,
            far,
            fliers: Vec::new(),
            coyote: None,
            t: OPEN_AT,
            night: 1,
            excite: 0.25,
            waves: 0,
            next_wave: DAWN_AT + 3.0,
            on: [true; 3],
            events: Vec::new(),
            r,
            answers: ANSWERS,
            coyote_in: 4.0,
            held: false,
            leads: true,
            slots,
        };
        roost.settle_for(OPEN_AT);
        roost
    }

    /// Everything as it would be at `t` into a night: those due to have landed down, the rest in the air.
    pub fn settle_for(&mut self, t: f64) {
        self.t = t;
        let n = self.cranes.len();
        for i in 0..n {
            let c = &mut self.cranes[i];
            if c.who == Who::Wild || c.who == Who::Me {
                let due = landing_due(c.seed, c.who == Who::Me);
                if (t as f32) < due {
                    let h = self.r.range(14.0, 40.0);
                    c.air = Air::Landing {
                        h,
                        from: due - 6.0,
                        at: due,
                    };
                } else {
                    c.air = Air::Ground;
                }
            }
        }
        for f in &mut self.far {
            f.here = true;
        }
    }

    /// The scene now.
    pub fn scene(&self) -> Scene {
        scene_at(self.t)
    }

    pub fn me(&self) -> Option<&Crane> {
        self.cranes.iter().find(|c| c.who == Who::Me)
    }
    pub fn me_index(&self) -> usize {
        self.cranes
            .iter()
            .position(|c| c.who == Who::Me)
            .unwrap_or(0)
    }

    /// A move by crane `i`, by its own choice, a finger's, or a person's far away.
    pub fn act(&mut self, i: usize, m: Move) {
        let Some(c) = self.cranes.get(i) else { return };
        if !c.grounded() {
            return;
        }
        let who = c.who;
        match m {
            Move::Call => self.call(i),
            Move::Bow => self.dance(i, Act::Bow),
            Move::Leap => self.dance(i, Act::Leap),
            Move::Toss => self.dance(i, Act::Toss),
            Move::Lift => {
                if self.t >= DAWN_AT {
                    self.lift_around(i, if who == Who::Wild { 0.0 } else { 1.0 });
                } else {
                    self.dance(i, Act::Leap);
                }
            }
        }
    }

    fn call(&mut self, i: usize) {
        let c = &mut self.cranes[i];
        c.act = Act::Call;
        c.at = 0.0;
        c.cool = 2.2;
        c.answer_in = -1.0;
        let (x, z, female, who, mate) = (c.x, c.z, c.female, c.who, c.mate);
        self.events.push(Ev::Call { x, z, female, who });
        // the mate joins at once: the unison call is the pair's
        if let Some(m) = mate {
            if let Some(o) = self.cranes.get_mut(m) {
                if o.grounded() && o.act != Act::Call {
                    o.act = Act::Call;
                    o.at = -0.08;
                    o.cool = 2.2;
                    let (x, z, female, who) = (o.x, o.z, o.female, o.who);
                    self.events.push(Ev::Call { x, z, female, who });
                }
            }
        }
        if self.on[ANSWER] {
            self.spread(i, 4.0, 0.3, true);
        }
    }

    fn dance(&mut self, i: usize, a: Act) {
        let mine = self.cranes[i].who != Who::Wild;
        let c = &mut self.cranes[i];
        if c.act.dancing() && c.u() < 0.6 && !mine {
            return;
        }
        c.act = a;
        c.at = 0.0;
        c.cool = 1.5;
        if c.bout == 0 {
            c.bout = 1 + (c.seed % 3) as u8;
        }
        if a == Act::Toss {
            c.stick = None;
        }
        let (x, z, who) = (c.x, c.z, c.who);
        if a != Act::Toss {
            self.events.push(Ev::Wings { x, z, who });
        }
        self.excite = (self.excite + if mine { 0.06 } else { 0.0015 }).min(1.0);
        if self.on[CATCH] {
            self.spread(i, 4.5, 0.32, false);
        }
    }

    /// Neighbours within `r` m catch a call (or a dance) with chance `p`, a beat later.
    fn spread(&mut self, i: usize, r: f32, p: f32, call: bool) {
        let (x, z) = (self.cranes[i].x, self.cranes[i].z);
        for j in 0..self.cranes.len() {
            if j == i || self.answers < 1.0 {
                continue;
            }
            let o = &self.cranes[j];
            if !o.grounded() || o.who != Who::Wild || o.cool > 0.0 {
                continue;
            }
            let d = ((o.x - x).powi(2) + (o.z - z).powi(2)).sqrt();
            if d > r || !self.r.chance(p * (1.0 - 0.5 * d / r)) {
                continue;
            }
            self.answers -= 1.0;
            let delay = 0.35 + d * 0.22 + self.r.range(0.0, 0.5);
            let o = &mut self.cranes[j];
            if call {
                o.answer_in = delay;
            } else {
                o.catch_in = delay;
            }
            o.cool = delay + 0.2;
        }
    }

    /// One step of the night.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt as f64;
        if self.t >= CYCLE {
            self.new_night();
        }
        self.answers = (self.answers + ANSWERS * dt).min(ANSWERS);
        self.excite *= (-dt / 25.0).exp();
        let n = self.cranes.len();
        for i in 0..n {
            self.step_crane(i, dt);
        }
        crate::dawn::step(self, dt);
    }

    fn step_crane(&mut self, i: usize, dt: f32) {
        let t = self.t as f32;
        let c = &mut self.cranes[i];
        c.at += dt;
        c.cool -= dt;
        if let Air::Landing { at, .. } = c.air {
            if t >= at {
                c.air = Air::Ground;
                c.act = Act::Stand;
                c.at = 0.0;
                let (x, z) = (c.x, c.z);
                self.events.push(Ev::Splash { x, z });
            }
            return;
        }
        if !c.grounded() {
            return;
        }
        // walking to where it means to stand (the sand or the water)
        let d = [c.to[0] - c.x, c.to[1] - c.z];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len > 0.02 {
            let s = (0.55 * dt).min(len);
            c.x += d[0] / len * s;
            c.z += d[1] / len * s;
            if d[0].abs() > 0.05 {
                c.face = d[0].signum();
            }
        }
        if let Some((p, v)) = c.stick.as_mut() {
            for k in 0..3 {
                p[k] += v[k] * dt;
            }
            v[1] -= 9.8 * dt;
            if p[1] < 0.0 {
                c.stick = None;
            }
        }
        if c.act == Act::Toss && c.stick.is_none() && c.at > 0.62 && c.at < 0.7 {
            let up = 3.2 + (c.seed % 7) as f32 * 0.2;
            c.stick = Some(([c.x + c.face * 0.35, 0.9, c.z], [c.face * 0.6, up, 0.0]));
            let (x, z) = (c.x, c.z);
            self.events.push(Ev::Stick { x, z });
        }
        let c = &mut self.cranes[i];
        if c.answer_in >= 0.0 {
            c.answer_in -= dt;
            if c.answer_in < 0.0 {
                self.call(i);
                return;
            }
        }
        let c = &mut self.cranes[i];
        if c.catch_in >= 0.0 {
            c.catch_in -= dt;
            if c.catch_in < 0.0 {
                let a = self.pick_move(i);
                self.dance(i, a);
                return;
            }
        }
        if self.cranes[i].at >= self.cranes[i].act.lasts() {
            self.end_act(i);
        }
        if self.cranes[i].who == Who::Wild {
            self.wild_choice(i, dt);
        }
    }

    fn pick_move(&mut self, i: usize) -> Act {
        let k = self.r.f();
        let _ = i;
        if k < 0.42 {
            Act::Bow
        } else if k < 0.82 {
            Act::Leap
        } else {
            Act::Toss
        }
    }

    fn end_act(&mut self, i: usize) {
        let held = self.held && self.cranes[i].who == Who::Me;
        let c = &mut self.cranes[i];
        let was = c.act;
        if was.dancing() && (c.bout > 1 || held) {
            c.bout = c.bout.saturating_sub(1).max(1);
            let next = if held { Act::Bow } else { self.pick_move(i) };
            let c = &mut self.cranes[i];
            if !held {
                c.bout -= 1;
            }
            c.bout = c.bout.max(if held { 1 } else { 0 });
            self.dance(i, next);
            return;
        }
        let c = &mut self.cranes[i];
        c.bout = 0;
        c.act = Act::Stand;
        c.at = 0.0;
    }

    /// A crane of the roost's own, choosing: sleep, wake, call, dance.
    fn wild_choice(&mut self, i: usize, dt: f32) {
        let s = self.scene();
        let wakeful = !self.on[WATER];
        let (call, dance, sleep) = match s {
            Scene::Dusk => (0.05, 0.012, 0.0),
            Scene::Night => {
                // the roost quiets in the deep of the night
                let deep = 1.0 - ((self.t - 57.0).abs() / 37.0).min(1.0) as f32;
                (0.032 - 0.02 * deep, 0.003, 0.05 * deep)
            }
            Scene::Predawn => (0.045, 0.008, 0.0),
            Scene::Dawn => (0.06, 0.016, 0.0),
        };
        let c = &self.cranes[i];
        if c.cool > 0.0 {
            return;
        }
        let act = c.act;
        let r = self.r.f();
        let p = dt;
        if act == Act::Sleep {
            if wakeful || s != Scene::Night || r < p * 0.03 {
                self.cranes[i].act = Act::Stand;
                self.cranes[i].at = 0.0;
            }
            return;
        }
        if act != Act::Stand && act != Act::Alert {
            return;
        }
        if r < p * call {
            self.call(i);
        } else if r < p * (call + dance) {
            let a = self.pick_move(i);
            self.dance(i, a);
        } else if !wakeful && r < p * (call + dance + sleep) {
            let c = &mut self.cranes[i];
            c.act = Act::Sleep;
            c.at = 0.0;
        } else if r > 1.0 - p * 0.08 {
            let c = &mut self.cranes[i];
            c.face = -c.face;
            c.act = if wakeful { Act::Alert } else { Act::Stand };
            c.at = 0.0;
        }
    }

    fn new_night(&mut self) {
        self.t -= CYCLE;
        self.night = self.night.wrapping_add(1);
        self.waves = 0;
        self.next_wave = DAWN_AT + 3.0;
        self.fliers.clear();
        self.coyote = None;
        let t = self.t;
        for c in &mut self.cranes {
            c.x = c.home[0];
            c.z = c.home[1];
            c.to = c.home;
            c.act = Act::Stand;
            c.bout = 0;
            c.stick = None;
            c.answer_in = -1.0;
            c.catch_in = -1.0;
            if c.who != Who::Wild && c.who != Who::Me {
                // a person's crane comes in with the others
                c.air = Air::Gone;
            }
        }
        self.settle_for(t);
        for i in 0..self.cranes.len() {
            if let Who::Other(_) = self.cranes[i].who {
                let due = landing_due(self.cranes[i].seed, false);
                let h = self.r.range(14.0, 40.0);
                self.cranes[i].air = Air::Landing {
                    h,
                    from: due - 6.0,
                    at: due,
                };
            }
        }
        self.walk_all();
    }

    /// The water rule turned: the near roost walks out of the channels onto the sand, or back.
    pub fn walk_all(&mut self) {
        let dry = !self.on[WATER];
        for c in &mut self.cranes {
            if c.who == Who::Wild || matches!(c.who, Who::Other(_)) {
                c.to = if dry && c.home[1] < 20.0 {
                    let z = BAR[0] + 0.4 + (c.seed % 997) as f32 / 997.0 * (BAR[1] - BAR[0] - 0.8);
                    [c.home[0] * z / c.home[1].max(1.0), z]
                } else {
                    c.home
                };
            }
            if !c.grounded() {
                c.x = c.to[0];
                c.z = c.to[1];
            }
        }
    }

    /// The near cranes still on the ground, in the order they are drawn (far to near).
    pub fn draw_order(&self) -> Vec<usize> {
        let mut o: Vec<usize> = (0..self.cranes.len())
            .filter(|&i| self.cranes[i].here())
            .collect();
        o.sort_by(|&a, &b| self.cranes[b].z.total_cmp(&self.cranes[a].z));
        o
    }

    /// A person came: their crane glides in and lands in their place.
    pub fn arrive(&mut self, seat: u32, at: [f32; 2]) {
        if self.cranes.iter().any(|c| c.who == Who::Other(seat)) {
            return;
        }
        let mut c = Crane::new(at[0], at[1], Who::Other(seat), &mut self.r);
        let t = self.t as f32;
        if self.t < DAWN_AT {
            c.air = Air::Landing {
                h: self.r.range(10.0, 22.0),
                from: t,
                at: t + 4.5,
            };
        } else {
            c.air = Air::Gone;
        }
        if !self.on[WATER] {
            let z = BAR[0] + 1.0;
            c.to = [at[0] * z / at[1].max(1.0), z];
            c.x = c.to[0];
            c.z = c.to[1];
        }
        self.cranes.push(c);
    }

    /// A person left: their crane goes up and away, quietly.
    pub fn depart(&mut self, seat: u32) {
        if let Some(i) = self.cranes.iter().position(|c| c.who == Who::Other(seat)) {
            if self.cranes[i].grounded() {
                crate::dawn::take_off(self, i, 0.6);
            }
            self.cranes.swap_remove(i);
            // (the mates are re-paired: the indices moved)
            crate::place::pair(&mut self.cranes);
        }
    }

    /// Up and away, with the cranes around it: a wave started by one crane (a person's, at dawn).
    pub fn lift_around(&mut self, i: usize, boost: f32) {
        crate::dawn::lift_around(self, i, boost);
    }
}

/// When a crane of the roost's own lands at dusk (s into the night).
pub fn landing_due(seed: u32, me: bool) -> f32 {
    if me {
        4.0
    } else {
        2.0 + (seed % 1601) as f32 / 1600.0 * 16.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_runs_through_the_roost() {
        let mut r = Roost::new(3);
        r.t = 50.0;
        for _ in 0..60 {
            r.step(1.0 / 60.0);
        }
        r.events.clear();
        let me = r.me_index();
        r.act(me, Move::Call);
        let mut calls = 0;
        for _ in 0..240 {
            r.step(1.0 / 60.0);
            calls += r
                .events
                .iter()
                .filter(|e| matches!(e, Ev::Call { .. }))
                .count();
            r.events.clear();
        }
        assert!(calls >= 3, "only {calls} calls followed");
    }

    #[test]
    fn the_night_comes_round() {
        let mut r = Roost::new(5);
        for _ in 0..(160 * 30) {
            r.step(1.0 / 30.0);
            r.events.clear();
        }
        assert!(r.t < 50.0, "{}", r.t);
        assert!(r.night == 2);
        assert!(r.fliers.len() < 600);
    }
}

#[cfg(test)]
mod dawn_tests {
    use super::*;

    #[test]
    fn all_are_gone_by_the_iris() {
        let mut r = Roost::new(11);
        while r.t < OUT_AT + 0.5 {
            r.step(1.0 / 24.0);
            r.events.clear();
        }
        let left: Vec<_> = r
            .cranes
            .iter()
            .filter(|c| c.here())
            .map(|c| (c.who, c.air))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }
}
