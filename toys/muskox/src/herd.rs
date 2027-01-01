//! The herd: ten adult muskoxen in a ring on the snow, their calves inside, and the pack that circles them
//! (`wolves.rs`). Everything here is on the ground, in metres, the ring's middle at the origin: x to the
//! right, z away from the camera; an angle is measured from +x toward +z.
//!
//! The rules are the real ones (SOURCES.md): against a pack the adults stand in a ring, shoulder to shoulder,
//! facing out, the calves inside; each turns its horns to the wolf nearest it; now and then one charges
//! the wolf and quickly rejoins the others. A wolf that runs at horns turned to it balks; one that finds a
//! back turned, or the place of a bull still out on his charge, gets in, and a calf bolts. The pack gives up
//! when its nerve runs out: every balk costs it a little, every charge that lands a lot.
//!
//! One phone keeps this world (the keeper: alone, or the lowest seat in the room) and sends it to the
//! others a few times a second (`net.rs`); a friend's ox is steered by their touches, sent to the keeper.

use crate::wolves::{Wolf, Wolves};
use std::f64::consts::{PI, TAU};

/// Adults in the ring.
pub const N: usize = 10;
/// Calves inside it.
pub const CALVES: usize = 4;
/// The ring's radius, to the middle of each ox (m).
pub const R: f64 = 2.6;
/// How far a charge goes at most (m).
pub const REACH: f64 = 3.4;
/// The front of the set, toward the lens: no charge goes past it (m, z).
const FRONT: f64 = -3.9;
/// The most a head turns from straight out (rad).
pub const SWING: f64 = 1.35;
/// The players' places in the ring, seat by seat (slot 0 faces the camera, 9 and 1 beside it, so the players are all in front).
pub const SEAT_SLOTS: [usize; 4] = [0, 9, 1, 5];
/// The pack's nerve at a round's start, and what costs it.
pub const NERVE: f64 = 100.0;
const BALK_COST: f64 = 4.0;
const HIT_COST: f64 = 21.0;
const HERD_HIT_COST: f64 = 6.0;
/// Nerve lost each second just for waiting in the cold.
const WEARY: f64 = 0.5;
/// How long the wolves' leaving holds (the round's payoff), and the herd's rest after it (s).
pub const WON_FOR: f64 = 7.5;
pub const REST_FOR: f64 = 6.0;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Close the ring",
    "Face the wolf",
    "Come back after a charge",
];

pub fn slot_angle(k: usize) -> f64 {
    -PI / 2.0 + TAU * k as f64 / N as f64
}

pub fn slot_home(k: usize) -> [f64; 2] {
    let a = slot_angle(k);
    [R * a.cos(), R * a.sin()]
}

/// The smallest turn from `a` to `b` (rad), in -π..π.
pub fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI {
        d - TAU
    } else {
        d
    }
}

pub fn bearing(from: [f64; 2], to: [f64; 2]) -> f64 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// A seeded stream of numbers (xorshift): the keeper's world plays the same for the same seed.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f64 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    /// True with probability `rate * dt` (an event that comes `rate` times a second).
    pub fn chance(&mut self, rate: f64, dt: f64) -> bool {
        self.unit() < rate * dt
    }
}

/// Where an ox is in its charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    Home,
    Out,
    /// Out and staying out (the rule "Come back after a charge" switched off).
    Linger,
    Back,
}

impl Charge {
    pub fn code(self) -> u8 {
        match self {
            Charge::Home => 0,
            Charge::Out => 1,
            Charge::Linger => 2,
            Charge::Back => 3,
        }
    }
    pub fn from_code(c: u8) -> Charge {
        match c {
            1 => Charge::Out,
            2 => Charge::Linger,
            3 => Charge::Back,
            _ => Charge::Home,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ox {
    /// Which way the horns point (rad, on the ground).
    pub face: f64,
    /// Which way it means to turn them.
    pub aim: f64,
    /// How far out on a charge it is (m), and which way it went.
    pub out: f64,
    pub dir: f64,
    pub reach: f64,
    pub charge: Charge,
    /// Seconds into the charge's present part.
    pub ct: f64,
    /// A step along the ring toward a neighbour's empty place (-1 .. 1, of half a place).
    pub cover: f64,
    /// Seconds until it looks round again.
    pub think: f64,
    /// A toss of the horns at a balked wolf, 1 fading to 0.
    pub hook: f64,
    /// Head down to graze, 0 .. 1.
    pub graze: f64,
    /// Where it stands when the ring is loose: a wander off its place (m, along and out).
    pub stray: [f64; 2],
}

impl Ox {
    fn new(k: usize) -> Ox {
        let a = slot_angle(k);
        Ox {
            face: a,
            aim: a,
            out: 0.0,
            dir: a,
            reach: 0.0,
            charge: Charge::Home,
            ct: 0.0,
            cover: 0.0,
            think: 0.1 * k as f64,
            hook: 0.0,
            graze: 0.0,
            stray: [0.0, 0.0],
        }
    }

    pub fn home(&self) -> bool {
        self.charge == Charge::Home
    }
}

/// Where the ox `k` stands now: its place, stepped along the ring to cover, strayed, and out on its charge.
pub fn ox_at(k: usize, o: &Ox) -> [f64; 2] {
    let a = slot_angle(k) + o.cover * 0.5 * TAU / N as f64 + o.stray[0] / R;
    let r = R + o.stray[1];
    [
        r * a.cos() + o.out * o.dir.cos(),
        r * a.sin() + o.out * o.dir.sin(),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalfState {
    Inside,
    Bolting,
    Gone,
}

#[derive(Clone, Copy, Debug)]
pub struct Calf {
    pub at: [f64; 2],
    pub to: [f64; 2],
    pub face: f64,
    pub state: CalfState,
    pub t: f64,
    /// A fright (a wolf staring at a gap in the ring near it, or getting in), 1 fading to 0.
    pub fright: f64,
}

/// The round: the siege, the wolves leaving (won), the herd at rest before the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Siege,
    Won,
    /// The calves all gone: the wolves leave with them, and the herd stands.
    Lost,
    Rest,
}

impl Phase {
    pub fn code(self) -> u8 {
        match self {
            Phase::Siege => 0,
            Phase::Won => 1,
            Phase::Lost => 2,
            Phase::Rest => 3,
        }
    }
    pub fn from_code(c: u8) -> Phase {
        match c {
            1 => Phase::Won,
            2 => Phase::Lost,
            3 => Phase::Rest,
            _ => Phase::Siege,
        }
    }
}

/// What happened, for the pictures and the sound: every phone plays each once, by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub id: u32,
    pub kind: Kind,
    pub at: [f64; 2],
    /// The ox it concerns (its slot), or N for none.
    pub slot: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A wolf ran at horns and turned away.
    Balk,
    /// A wolf found a way in; a calf bolts.
    Breach,
    /// An ox went out on a charge.
    Charge,
    /// The charge caught the wolf.
    Hit,
    /// A wolf stops and stares, choosing.
    Stare,
    /// The pack gives up: the round's payoff.
    Won,
    /// The calves all lost.
    Lost,
    /// The wolves come back over the ridge.
    Round,
    /// A wolf stares at a place in the ring that would let it in (a back turned, a place empty): a calf
    /// near it starts and bleats.
    Warn,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Balk,
        Kind::Breach,
        Kind::Charge,
        Kind::Hit,
        Kind::Stare,
        Kind::Won,
        Kind::Lost,
        Kind::Round,
        Kind::Warn,
    ];
    pub fn code(self) -> u8 {
        Kind::ALL.iter().position(|k| *k == self).unwrap_or(0) as u8
    }
    pub fn from_code(c: u8) -> Option<Kind> {
        Kind::ALL.get(c as usize).copied()
    }
}

/// The events kept (the newest), long enough for a lost snapshot or two.
pub const KEPT: usize = 10;

/// A touch from a player, steering their ox.
#[derive(Clone, Copy, Debug, Default)]
pub struct Steer {
    /// Turn the horns toward this bearing, until `until` (the world's seconds).
    pub aim: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct World {
    pub t: f64,
    pub round: u32,
    pub phase: Phase,
    /// Seconds into the phase.
    pub pt: f64,
    pub nerve: f64,
    pub oxen: [Ox; N],
    pub calves: [Calf; CALVES],
    pub pack: Wolves,
    pub events: Vec<Event>,
    pub next_id: u32,
    pub steer: [Steer; N],
    /// The rules: close the ring, face the wolf, come back.
    pub on: [bool; 3],
    /// Which slots players hold (no herd charges there).
    pub played: [bool; N],
    pub rng: Rng,
    /// A follower's own run between the keeper's messages makes no events (only the keeper's are played).
    pub quiet: bool,
}

impl World {
    /// The herd mid-siege, the wolves already circling.
    pub fn new(seed: u64) -> World {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let calves = std::array::from_fn(|i| {
            let a = TAU * i as f64 / CALVES as f64 + 0.4;
            let at = [0.7 * a.cos(), 0.5 * a.sin() + 0.6];
            Calf {
                at,
                to: at,
                face: a + 1.6,
                state: CalfState::Inside,
                t: rng.range(0.0, 2.0),
                fright: 0.0,
            }
        });
        let pack = Wolves::new(&mut rng);
        let mut events = Vec::with_capacity(KEPT + 1);
        events.clear();
        World {
            t: 0.0,
            round: 1,
            phase: Phase::Siege,
            pt: 0.0,
            nerve: NERVE * 0.4,
            oxen: std::array::from_fn(Ox::new),
            calves,
            pack,
            events,
            next_id: 1,
            steer: [Steer::default(); N],
            on: [true; 3],
            played: [false; N],
            rng,
            quiet: false,
        }
    }

    pub fn event(&mut self, kind: Kind, at: [f64; 2], slot: usize) {
        if self.quiet {
            return;
        }
        if self.events.len() >= KEPT {
            self.events.remove(0);
        }
        self.events.push(Event {
            id: self.next_id,
            kind,
            at,
            slot: slot.min(N) as u8,
        });
        self.next_id = self.next_id.wrapping_add(1).max(1);
    }

    pub fn calves_in(&self) -> usize {
        self.calves
            .iter()
            .filter(|c| c.state == CalfState::Inside)
            .count()
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.pt += dt;
        self.round_step(dt);
        self.oxen_step(dt);
        self.cover_step(dt);
        crate::wolves::step(self, dt);
        self.calves_step(dt);
    }

    fn round_step(&mut self, dt: f64) {
        match self.phase {
            Phase::Siege => {
                self.nerve -= WEARY * dt;
                if self.nerve <= 0.0 {
                    self.nerve = 0.0;
                    self.phase = Phase::Won;
                    self.pt = 0.0;
                    self.event(Kind::Won, [0.0, 0.0], N);
                } else if self.calves_in() == 0 {
                    self.phase = Phase::Lost;
                    self.pt = 0.0;
                    self.event(Kind::Lost, [0.0, 0.0], N);
                }
            }
            Phase::Won | Phase::Lost => {
                if self.pt > WON_FOR {
                    self.phase = Phase::Rest;
                    self.pt = 0.0;
                }
            }
            Phase::Rest => {
                if self.pt > REST_FOR {
                    self.new_round();
                }
            }
        }
    }

    fn new_round(&mut self) {
        self.phase = Phase::Siege;
        self.pt = 0.0;
        self.round = self.round.wrapping_add(1);
        self.nerve = NERVE;
        for (i, c) in self.calves.iter_mut().enumerate() {
            if c.state != CalfState::Inside {
                // a new day's herd: the calves are back among the cows
                let a = TAU * i as f64 / CALVES as f64;
                c.at = [0.6 * a.cos(), 0.6 * a.sin()];
                c.to = c.at;
                c.state = CalfState::Inside;
                c.fright = 0.0;
            }
        }
        self.pack.come_back(&mut self.rng);
        self.event(Kind::Round, [0.0, 12.0], N);
    }

    /// The pack's nerve, spent.
    pub fn spend(&mut self, cost: f64) {
        if self.phase == Phase::Siege {
            self.nerve -= cost;
        }
    }

    pub fn balk_cost() -> f64 {
        BALK_COST
    }

    pub fn hit_cost(played: bool) -> f64 {
        if played {
            HIT_COST
        } else {
            HERD_HIT_COST
        }
    }

    fn oxen_step(&mut self, dt: f64) {
        for k in 0..N {
            self.look(k, dt);
            self.turn_ox(k, dt);
            self.charge_step(k, dt);
            self.herd_charge(k, dt);
            let at = ox_at(k, &self.oxen[k]);
            let near = self.pack.w.iter().any(|w| dist(w.at, at) < 3.0);
            let loose = !self.on[0] && !near;
            let o = &mut self.oxen[k];
            o.hook = (o.hook - dt * 1.6).max(0.0);
            let grazing = matches!(self.phase, Phase::Rest) || !self.on[1] || loose;
            let g = if grazing && o.home() { 1.0 } else { 0.0 };
            o.graze += (g - o.graze) * (1.0 - (-dt * 2.0).exp());
        }
    }

    /// Where ox `k` would turn its horns: to a player's touch, or to the nearest wolf it can see.
    fn look(&mut self, k: usize, dt: f64) {
        let t = self.t;
        let out = slot_angle(k);
        if let Some((aim, until)) = self.steer[k].aim {
            if t < until {
                self.oxen[k].aim = out + turn(out, aim).clamp(-SWING, SWING);
                return;
            }
            self.steer[k].aim = None;
        }
        let o = &mut self.oxen[k];
        o.think -= dt;
        if o.think > 0.0 {
            return;
        }
        o.think = self.rng.range(0.35, 0.75);
        let at = ox_at(k, &self.oxen[k]);
        let mut aim = out;
        if self.on[1] && self.phase == Phase::Siege {
            if let Some(w) = self.pack.nearest_seen(at, out) {
                aim = out + turn(out, bearing(at, w)).clamp(-SWING, SWING);
            }
        } else if self.phase != Phase::Siege {
            aim = out + self.rng.range(-0.6, 0.6);
        }
        self.oxen[k].aim = aim;
    }

    fn turn_ox(&mut self, k: usize, dt: f64) {
        let fast = self.steer[k].aim.is_some();
        let o = &mut self.oxen[k];
        let rate = if fast { 6.0 } else { 1.7 };
        let d = turn(o.face, o.aim);
        o.face += d.clamp(-rate * dt, rate * dt);
        let out = slot_angle(k);
        o.face = out + turn(out, o.face).clamp(-SWING, SWING);
    }

    /// Sends ox `k` out at `to` (a point on the snow), if it is home and the point is in front of it.
    pub fn charge(&mut self, k: usize, to: [f64; 2]) -> bool {
        if k >= N || self.phase != Phase::Siege || !self.oxen[k].home() {
            return false;
        }
        let at = ox_at(k, &self.oxen[k]);
        let out = slot_angle(k);
        let b = bearing(at, to);
        if turn(out, b).abs() > SWING + 0.2 || dist(at, to) < 0.4 {
            return false;
        }
        // never off the front of the set toward the lens
        let mut reach = dist(at, to).clamp(1.2, REACH);
        if b.sin() < -0.05 {
            reach = reach.min(((at[1] - FRONT) / -b.sin()).max(1.2));
        }
        let o = &mut self.oxen[k];
        o.dir = b;
        o.face = b;
        o.aim = b;
        o.reach = reach;
        o.charge = Charge::Out;
        o.ct = 0.0;
        self.event(Kind::Charge, at, k);
        true
    }

    fn charge_step(&mut self, k: usize, dt: f64) {
        let come_back = self.on[2];
        let o = &mut self.oxen[k];
        o.ct += dt;
        match o.charge {
            Charge::Home => {}
            Charge::Out => {
                o.out = (o.out + 6.5 * dt).min(o.reach);
                o.face = o.dir;
                if o.out >= o.reach {
                    o.charge = if come_back {
                        Charge::Back
                    } else {
                        Charge::Linger
                    };
                    o.ct = 0.0;
                }
            }
            Charge::Linger => {
                // stays out, snorting, its place in the ring empty
                o.face = o.dir + 0.5 * (o.ct * 0.8).sin();
                if o.ct > 5.0 || come_back {
                    o.charge = Charge::Back;
                    o.ct = 0.0;
                }
            }
            Charge::Back => {
                o.out = (o.out - 2.8 * dt).max(0.0);
                if o.out <= 0.0 {
                    o.charge = Charge::Home;
                    o.ct = 0.0;
                }
            }
        }
        if matches!(o.charge, Charge::Out) {
            let at = ox_at(k, &self.oxen[k]);
            let played = self.played[k];
            if let Some(w) = self.pack.struck(at) {
                self.spend(World::hit_cost(played));
                self.pack.drive_off(w, at, &mut self.rng);
                self.event(Kind::Hit, at, k);
                let o = &mut self.oxen[k];
                o.reach = o.out;
            }
        }
    }

    /// A herd bull, now and then, charges a wolf that stands close in front of him.
    fn herd_charge(&mut self, k: usize, dt: f64) {
        if self.played[k] || self.phase != Phase::Siege || !self.oxen[k].home() {
            return;
        }
        if self.oxen.iter().any(|o| !o.home()) {
            return;
        }
        let at = ox_at(k, &self.oxen[k]);
        let face = self.oxen[k].face;
        if let Some(w) = self.pack.close_in_front(at, face, 3.6) {
            if self.rng.chance(0.07, dt) {
                self.charge(k, w);
            }
        }
    }

    /// Neighbours step along the ring toward a place left empty by a charge; a loose ring strays.
    fn cover_step(&mut self, dt: f64) {
        let mut want = [0.0f64; N];
        for k in 0..N {
            if !self.oxen[k].home() {
                want[(k + 1) % N] -= 1.0;
                want[(k + N - 1) % N] += 1.0;
            }
        }
        let loose = !self.on[0] && self.phase == Phase::Siege;
        for k in 0..N {
            let wander = if loose {
                let s = (self.t * 0.21 + k as f64 * 1.7).sin();
                let c = (self.t * 0.13 + k as f64 * 2.9).cos();
                [s * 1.1, 0.9 + c * 1.2]
            } else {
                [0.0, 0.0]
            };
            let o = &mut self.oxen[k];
            let w = if o.home() {
                want[k].clamp(-1.0, 1.0)
            } else {
                0.0
            };
            o.cover += (w - o.cover) * (1.0 - (-dt * 1.4).exp());
            let e = 1.0 - (-dt * 0.6).exp();
            o.stray[0] += (wander[0] - o.stray[0]) * e;
            o.stray[1] += (wander[1] - o.stray[1]) * e;
        }
    }

    /// Who stands in the way of a wolf come to the ring at `at`, and whether its horns face it: the ox whose
    /// place is nearest, if it is there; or a neighbour stepped over to cover it.
    pub fn defended(&self, at: [f64; 2]) -> (usize, bool) {
        let mut best = (0, f64::INFINITY);
        for k in 0..N {
            let d = dist(ox_at(k, &self.oxen[k]), at);
            if self.oxen[k].home() && d < best.1 {
                best = (k, d);
            }
        }
        let (k, d) = best;
        if d > 1.6 {
            return (k, false);
        }
        let o = &self.oxen[k];
        let face_ok = turn(o.face, bearing(ox_at(k, o), at)).abs() < 0.95;
        (k, face_ok && o.graze < 0.5)
    }

    fn calves_step(&mut self, dt: f64) {
        let phase = self.phase;
        let pt = self.pt;
        // a follower's calves go where the keeper's were going, and choose nothing of their own
        let own = !self.quiet;
        for i in 0..CALVES {
            let c = &mut self.calves[i];
            c.t -= dt;
            c.fright = (c.fright - dt * 0.8).max(0.0);
            match c.state {
                CalfState::Inside => {
                    if c.t <= 0.0 && own {
                        c.t = self.rng.range(1.5, 4.0);
                        let out = phase == Phase::Won && pt > 2.0 || phase == Phase::Rest;
                        let (r0, r1) = if out { (2.9, 4.0) } else { (0.2, 1.0) };
                        // the pack gone, they step out into the near snow, in front of the ring
                        let a = if out {
                            self.rng.range(-PI + 0.5, -0.5)
                        } else {
                            self.rng.range(0.0, TAU)
                        };
                        let r = self.rng.range(r0, r1);
                        // in the ring they keep to its far half, among the cows, where the camera sees
                        // them over the backs of the front
                        let back = if out { 0.0 } else { 0.6 };
                        c.to = [r * a.cos(), r * a.sin() * 0.7 + back];
                    }
                    step_to(c, 0.7, dt);
                }
                CalfState::Bolting => step_to(c, 6.0, dt),
                CalfState::Gone => {}
            }
            if c.state == CalfState::Bolting && (c.at[0].hypot(c.at[1]) > 15.0) {
                c.state = CalfState::Gone;
            }
        }
    }

    /// A wolf got in at `at`: the calf nearest bolts out away from it.
    pub fn bolt(&mut self, at: [f64; 2]) -> Option<usize> {
        let mut best = None;
        let mut bd = f64::INFINITY;
        for (i, c) in self.calves.iter().enumerate() {
            let d = dist(c.at, at);
            if c.state == CalfState::Inside && d < bd {
                bd = d;
                best = Some(i);
            }
        }
        let i = best?;
        // out through the gap the wolf found, veering off to one side of it, never back across the ring
        // and never toward the lens
        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let a = bearing([0.0, 0.0], at) + side * self.rng.range(0.7, 1.1);
        let a = a.sin().max(-0.25).atan2(a.cos());
        for c in self.calves.iter_mut() {
            c.fright = 1.0;
        }
        let c = &mut self.calves[i];
        c.state = CalfState::Bolting;
        c.to = [18.0 * a.cos(), 18.0 * a.sin()];
        Some(i)
    }

    /// A wolf stares at the place in the ring at `at`: the calf nearest it starts.
    pub fn startle(&mut self, at: [f64; 2]) {
        let near = self
            .calves
            .iter_mut()
            .filter(|c| c.state == CalfState::Inside)
            .min_by(|a, b| dist(a.at, at).total_cmp(&dist(b.at, at)));
        if let Some(c) = near {
            c.fright = 1.0;
            c.face = bearing(c.at, at);
        }
    }

    /// The wolf `w`, as the pack keeps it.
    pub fn wolf(&self, w: usize) -> &Wolf {
        &self.pack.w[w]
    }
}

fn step_to(c: &mut Calf, speed: f64, dt: f64) {
    let d = [c.to[0] - c.at[0], c.to[1] - c.at[1]];
    let l = d[0].hypot(d[1]);
    if l > 0.05 {
        let s = (speed * dt).min(l);
        c.at[0] += d[0] / l * s;
        c.at[1] += d[1] / l * s;
        let want = d[1].atan2(d[0]);
        c.face += turn(c.face, want).clamp(-3.0 * dt, 3.0 * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_holds_and_the_pack_gives_up() {
        let mut won = 0;
        for seed in 1..9 {
            let mut w = World::new(seed);
            for _ in 0..(200 * 60) {
                w.step(1.0 / 60.0);
                if w.phase == Phase::Won {
                    won += 1;
                    break;
                }
            }
        }
        assert!(won >= 6, "the ring alone held {won} of 8");
    }

    #[test]
    fn a_charge_goes_out_and_comes_back() {
        let mut w = World::new(3);
        let home = ox_at(0, &w.oxen[0]);
        assert!(w.charge(0, [home[0], home[1] - 3.0]));
        for _ in 0..240 {
            w.step(1.0 / 60.0);
        }
        assert!(w.oxen[0].home());
        assert!(dist(ox_at(0, &w.oxen[0]), home) < 0.2);
    }

    #[test]
    fn no_charge_behind() {
        let mut w = World::new(3);
        assert!(!w.charge(0, [0.0, 0.0]));
    }
}
