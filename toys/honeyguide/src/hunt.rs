//! The hunt: the miombo along the trail, the bees' nest, the bird and the hunters, and the rules that move
//! them. One phone keeps it (the keeper: alone, or the lowest seat in a room); the others adopt what it
//! sends, so every phone shows the same nest, the same smoke, the same combs at the same moment.
//!
//! What is real (SOURCES.md): Yao honey-hunters in the Niassa Special Reserve call the greater honeyguide
//! with a trill and a grunt, "brrr-hm"; the bird answers with its own chatter, flies tree to tree ahead of
//! them to a bees' nest and waits while they subdue the bees with a flaming bundle of twigs and leaves
//! hoisted into the tree and chop the nest open; they take the honey and the bird eats the wax left behind.
//! The call doubled the chance of being guided, from 33% to 66% (Spottiswoode, Begg and Begg, Science
//! 2016). What is drawn: the distances (the set is a tabletop), the bird's patience, the rates here.

use serde::{Deserialize, Serialize};

/// A day's hunting, seconds; its last `DUSK` bring no new bird.
pub const DAY: f64 = 180.0;
pub const DUSK: f64 = 16.0;
/// Trees along the trail: the mean gap between them (metres).
pub const GAP: f64 = 6.4;
/// A hunter's pace (metres a second).
pub const WALK: f64 = 2.4;
/// How near the nest's tree a hunter must be to smoke it or chop (metres).
pub const REACH: f64 = 2.6;
/// Axe strokes to open the nest.
pub const CHOPS: u8 = 3;
/// How long the bird eats the wax, the moment the hunt is held (seconds).
pub const FEAST: f64 = 6.5;
/// How long the bees boil out at a cut made before they were calm (seconds).
pub const ANGRY: f64 = 2.6;
/// No place is further than this along the trail (metres): anything past it is junk.
pub const FAR: f64 = 200_000.0;

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "The call brings the bird",
    "The bird waits for its hunters",
    "Smoke calms the bees",
];
pub const CALL: usize = 0;
pub const WAITS: usize = 1;
pub const SMOKE: usize = 2;

pub fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// A number in 0..1 for tree `i` of the trail `seed`, the `k`th thing about it.
pub fn unit(seed: u32, i: i64, k: u32) -> f64 {
    let lo = i as u32;
    let hi = (i >> 32) as u32;
    mix(seed ^ mix(lo ^ mix(hi.wrapping_add(k.wrapping_mul(0x9e37_79b9))))) as f64 / u32::MAX as f64
}

/// A small random stream (keeper's dice).
#[derive(Clone, Copy, Debug)]
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f64 {
        self.0 = mix(self.0.wrapping_add(0x6d2b_79f5));
        self.0 as f64 / u32::MAX as f64
    }
}

/// One miombo tree: where it stands and its shape (metres).
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub i: i64,
    pub x: f64,
    /// where the trunk forks
    pub fork: f64,
    /// the crown's top and half its width
    pub top: f64,
    pub half: f64,
    /// how the trunk leans (metres over its height)
    pub lean: f64,
    pub seed: u32,
    /// the trail's own seed, which it was grown from
    pub seed_trail: u32,
}

pub fn tree_x(seed: u32, i: i64) -> f64 {
    i as f64 * GAP + (unit(seed, i, 1) - 0.5) * 2.2
}

pub fn tree(seed: u32, i: i64) -> Tree {
    let x = tree_x(seed, i);
    let fork = 3.4 + 1.6 * unit(seed, i, 2);
    Tree {
        i,
        x,
        fork,
        top: fork + 3.6 + 2.2 * unit(seed, i, 3),
        half: 2.6 + 1.6 * unit(seed, i, 4),
        lean: (unit(seed, i, 5) - 0.5) * 0.9,
        seed: mix(seed ^ (i as u32).wrapping_mul(0x2c1b_3c6d)),
        seed_trail: seed,
    }
}

/// The tree nearest `x`.
pub fn tree_at(seed: u32, x: f64) -> i64 {
    let x = x.clamp(-FAR, FAR);
    let c = (x / GAP).round() as i64;
    (c - 1..=c + 1)
        .min_by(|a, b| {
            let da = (tree_x(seed, *a) - x).abs();
            let db = (tree_x(seed, *b) - x).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(c)
}

/// Where the bird sits on tree `i`: on the crown's edge toward `side` (-1 left, 1 right).
pub fn perch(seed: u32, i: i64, side: f64) -> [f64; 2] {
    let t = tree(seed, i);
    let s = if side < 0.0 { -1.0 } else { 1.0 };
    let along = 1.02 + 0.12 * unit(seed, i, 7 + (s > 0.0) as u32);
    [
        t.x + t.lean + s * t.half * along,
        t.top - 1.5 - 0.6 * unit(seed, i, 9),
    ]
}

/// The bees' nest in tree `i`: a hole in the trunk (centre, metres).
pub fn hole(seed: u32, i: i64) -> [f64; 2] {
    let t = tree(seed, i);
    let y = 2.3 + 0.9 * unit(seed, i, 11);
    [t.x + t.lean * y / t.fork + 0.05, y]
}

/// Where the wax is laid for the bird: on a stub below the hole.
pub fn wax_at(seed: u32, i: i64) -> [f64; 2] {
    let h = hole(seed, i);
    [h[0] + 0.95, h[1] + 0.35]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Phase {
    /// No bird leading: the hunters call.
    #[default]
    Search,
    /// The bird leads, tree to tree.
    Guide,
    /// The nest is found: smoke it and cut it open.
    Found,
    /// Open: the honey taken, the bird at the wax.
    Feast,
}

impl Phase {
    pub fn code(self) -> u8 {
        self as u8
    }
    pub fn from_code(c: u8) -> Phase {
        match c {
            1 => Phase::Guide,
            2 => Phase::Found,
            3 => Phase::Feast,
            _ => Phase::Search,
        }
    }
}

/// A hunter, as their own phone says (the others extrapolate from it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hunter {
    pub x: f64,
    pub to: f64,
    /// calls made (each one "brrr-hm"), and whether one is being held now
    pub calls: u32,
    pub calling: bool,
    pub smoking: bool,
    /// axe strokes made
    pub chops: u32,
}

impl Hunter {
    pub fn at(x: f64) -> Hunter {
        Hunter {
            x,
            to: x,
            ..Default::default()
        }
    }

    pub fn step(&mut self, dt: f64) {
        let d = self.to - self.x;
        let s = WALK * dt;
        self.x = if d.abs() <= s {
            self.to
        } else {
            self.x + s * d.signum()
        };
    }

    pub fn walking(&self) -> bool {
        (self.to - self.x).abs() > 0.05
    }
}

/// The bird: on a perch, or in a flight from one place to another (times on the world's clock).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    pub tree: i64,
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub t0: f64,
    pub dur: f64,
    /// chatter bursts made, and whether one is held now
    pub chats: u32,
    pub chatting: bool,
    /// in the woods to be seen (false: flown off, or not yet come)
    pub here: bool,
}

impl Default for Bird {
    fn default() -> Bird {
        Bird {
            tree: 0,
            from: [-40.0, 14.0],
            to: [-40.0, 14.0],
            t0: -10.0,
            dur: 1.0,
            chats: 0,
            chatting: false,
            here: false,
        }
    }
}

impl Bird {
    /// Where it is at `clock`, and how far through its flight (1: perched).
    pub fn pos(&self, clock: f64) -> ([f64; 2], f64) {
        let u = ((clock - self.t0) / self.dur.max(0.05)).clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        let dx = self.to[0] - self.from[0];
        // a honeyguide's flight dips and bounds: a low arc, with a bound or two in it
        let arc = (dx.abs() * 0.12).min(2.0) * (std::f64::consts::PI * u).sin();
        let bound = 0.35 * (std::f64::consts::PI * 3.0 * u).sin().abs() * (1.0 - u);
        (
            [
                self.from[0] + dx * e,
                self.from[1] + (self.to[1] - self.from[1]) * e - arc + bound,
            ],
            u,
        )
    }

    pub fn flying(&self, clock: f64) -> bool {
        clock < self.t0 + self.dur
    }

    /// Takes off for `to` (the perch on `tree`) now.
    pub fn fly(&mut self, clock: f64, tree: i64, to: [f64; 2]) {
        let (at, _) = self.pos(clock);
        let d = ((to[0] - at[0]).powi(2) + (to[1] - at[1]).powi(2)).sqrt();
        self.from = at;
        self.to = to;
        self.t0 = clock;
        self.dur = (0.45 + d / 7.5).min(4.0);
        self.tree = tree;
    }

    pub fn facing(&self) -> f64 {
        if self.to[0] >= self.from[0] {
            1.0
        } else {
            -1.0
        }
    }
}

/// What everyone agrees on: the keeper's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    pub seed: u32,
    pub day: u32,
    /// seconds into the day, the shared clock
    pub clock: f64,
    pub phase: Phase,
    pub since: f64,
    pub nest: i64,
    pub smoke: f64,
    pub chops: u8,
    /// when the bees last boiled out (clock)
    pub angry: f64,
    /// combs taken today, and the best day
    pub combs: u8,
    pub best: u8,
    pub on: [bool; 3],
    /// the bird, while the reserve's own (a friend's bird is theirs to send)
    pub bird: Bird,
    /// how long the reserve's bird will go on leading without hearing a call (0..1)
    pub patience: f64,
}

impl World {
    pub fn new(seed: u32) -> World {
        World {
            seed,
            day: 0,
            clock: 0.0,
            phase: Phase::Search,
            since: 0.0,
            nest: 0,
            smoke: 0.0,
            chops: 0,
            angry: -100.0,
            combs: 0,
            best: 0,
            on: [true; 3],
            bird: Bird::default(),
            patience: 1.0,
        }
    }

    /// Seconds into today (the clock runs on through the days).
    pub fn hour(&self) -> f64 {
        self.clock.rem_euclid(DAY)
    }

    pub fn dusk(&self) -> bool {
        self.hour() > DAY - DUSK
    }

    /// Whether the bees are boiling out now.
    pub fn stinging(&self) -> bool {
        self.clock - self.angry < ANGRY && self.clock >= self.angry
    }

    pub fn calm(&self) -> bool {
        self.on[SMOKE] && self.smoke >= 0.55
    }

    pub fn set(&mut self, phase: Phase) {
        self.phase = phase;
        self.since = self.clock;
    }

    pub fn nest_x(&self) -> f64 {
        hole(self.seed, self.nest)[0]
    }

    /// Whether the nest is there to be seen: from when the bird has led toward it until it is cut open.
    pub fn nest_known(&self) -> bool {
        self.phase != Phase::Search
    }
}
