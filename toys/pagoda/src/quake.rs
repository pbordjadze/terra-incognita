//! The rounds. Left alone, Japan's great quakes come one after another as the pagoda has stood through
//! them (`HISTORY`), each as long as its magnitude gives it, and the scale beside the pagoda climbs to it.
//! A shake of the phone (or a rub, or a tap) takes over: the quake is yours. How hard you shake is how
//! hard the ground moves, and how long and hard you go on is how much your quake releases, which is its
//! magnitude: the energy a quake releases grows about thirty times with each step of magnitude, and a
//! great one runs for minutes. Stop, and your quake ends; its magnitude is stencilled big, then kept on
//! the scale as your mark beside the others'. Shake harder than any quake has, and the joints break and
//! the pagoda comes down round its pillar; the next player's is built again, storey by storey.

use crate::building::{Building, Knock, STOREYS};
use toy_kit::voice::Noise;

pub const RULES: [&str; 2] = ["The pillar stands free", "The joints give"];
/// Players' marks kept on the scale.
pub const MARKS: usize = 4;
/// Japan's great quakes since the pagoda was built (year, magnitude), in the order they come left alone:
/// the nearest to Nara first.
pub const HISTORY: [(u16, f32); 8] = [
    (1854, 7.25),
    (1707, 8.6),
    (1995, 6.9),
    (1361, 8.4),
    (1596, 7.5),
    (1944, 8.1),
    (1891, 8.0),
    (2011, 9.1),
];
/// The scale's ends.
pub const M_LOW: f32 = 5.0;
pub const M_HIGH: f32 = 9.5;
/// A shake's size (g) that the ground's motion follows (m/s² of the drawing a g of the hand).
const GROUND: f32 = 24.0;
/// Below this the hand is still (g).
const STILL: f32 = 0.3;
/// The quake ends when the hand has been still this long (s), or at the longest a round takes.
const QUIET: f32 = 1.4;
const LONGEST: f32 = 30.0;
/// How long the payoff shows (s), and how long the pagoda waits for a player before the next of Japan's.
const PAYOFF: f32 = 2.8;
const WAIT: f32 = 3.0;
/// The hardest shake the pagoda holds, with its pillar and joints (g): past every quake on the scale.
const HOLDS: f32 = 2.45;
/// How hard Japan's own quakes shake the drawing, left alone (g): long, not violent, well under `HOLDS`.
const HISTORIC: f32 = 1.5;
/// The joints' damage a second for each g past what they hold.
const BREAKING: f32 = 2.0;
/// How long the storeys take to come down (s).
pub const FALLING: f32 = 1.5;
/// The joints' strain (of what they hold) past which they show red and groan.
pub const WARN: f32 = 0.72;
/// The ground's shape's usual reach (its swings past this are clipped on the drum).
const SHAPE: f32 = 1.4;
/// Tiles on the eaves at the start (each roof's four corners and between).
pub const TILES: usize = 40;

/// A magnitude from the energy released (the hand's g² seconds): M 6.5 for a firm shake of six seconds,
/// two steps of magnitude for each hundred times the energy (`E ∝ 10^(1.5 M)` would be three: the hand's
/// is squashed so the scale's top is within an arm's reach).
pub fn magnitude(energy: f32) -> f32 {
    if energy <= 0.0 || !energy.is_finite() {
        return 3.0;
    }
    (6.5 + 2.0 * (energy / 6.0).log10()).clamp(3.0, M_HIGH)
}

/// The energy that makes a magnitude (for Japan's own quakes, played left alone).
pub fn energy_of(m: f32) -> f32 {
    6.0 * 10f32.powf((m - 6.5) / 2.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// One of Japan's quakes, left alone: which, its time so far
    History { quake: usize, t: f32 },
    /// A player's quake
    Playing { t: f32, quiet: f32 },
    /// The pagoda coming down
    Felled { t: f32 },
    /// The magnitude shown big, then kept
    Payoff { t: f32 },
    /// Built again, storey by storey
    Rebuild { t: f32 },
    /// Waiting for the next player
    Ready { t: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub m: f32,
    pub felled: bool,
    /// which player (its mon): 0..4
    pub who: u8,
}

/// A tile come loose off the eaves: where (m), its speed, whether it lies on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub spin: f32,
    pub down: bool,
}

/// What the sound hears of a step.
#[derive(Default, Clone, Debug)]
pub struct Heard {
    pub knocks: Vec<Knock>,
    pub tiles: u16,
    pub cracked: bool,
    pub notch: Option<usize>,
    pub felled: bool,
    pub payoff: bool,
    pub best: bool,
    pub set: u8,
    pub jolt: bool,
    /// the joints' strain has come near what they hold
    pub warned: bool,
}

pub struct Quake {
    pub b: Building,
    pub phase: Phase,
    pub on: [bool; 2],
    /// the ground: its sway (m), speed, acceleration now, and the shake's envelope (g)
    pub ground: f32,
    pub ground_v: f32,
    pub ag: f32,
    pub env: f32,
    /// the band-passed noise the ground's motion is made of
    bp: [f32; 2],
    noise: Noise,
    /// the round's energy (g² s) and magnitude so far
    pub energy: f32,
    pub m: f32,
    /// the joints' damage (1: down)
    pub damage: f32,
    /// the player's shake held over a second or so (g): what breaks the joints
    pub violence: f32,
    /// the ground's shake's shape now (about -1..1, the envelope out)
    pub shape: f32,
    pub tiles_left: usize,
    pub tiles: Vec<Tile>,
    pub marks: Vec<Mark>,
    pub rounds: u32,
    /// the record on the smoked drum: the ground's sway, sampled
    pub drum: Vec<f32>,
    drum_at: f32,
    /// how far the pagoda has come down (s since) and the side it went
    pub fell_side: f32,
    /// which historic notches the scale's needle has passed this round
    passed: u16,
    pub heard: Heard,
    /// a tap's jolt still to give the ground (m/s)
    jolt: f32,
    pub t: f64,
    next_quake: usize,
    pub hist_t: f32,
}

/// Samples on the drum (at 30 a second: eight seconds of record across the strip).
pub const DRUM: usize = 240;

impl Quake {
    pub fn new(seed: u32) -> Quake {
        Quake {
            b: Building::default(),
            phase: Phase::History { quake: 0, t: 0.0 },
            on: [true; 2],
            ground: 0.0,
            ground_v: 0.0,
            ag: 0.0,
            env: 0.0,
            bp: [0.0; 2],
            noise: Noise::new(seed.wrapping_mul(2654435761) | 1),
            energy: 0.0,
            m: 3.0,
            damage: 0.0,
            violence: 0.0,
            shape: 0.0,
            tiles_left: TILES,
            tiles: Vec::with_capacity(TILES),
            marks: Vec::with_capacity(MARKS),
            rounds: 0,
            drum: vec![0.0; DRUM],
            drum_at: 0.0,
            fell_side: 1.0,
            passed: 0,
            heard: Heard::default(),
            jolt: 0.0,
            t: 0.0,
            next_quake: 1,
            hist_t: 0.0,
        }
    }

    /// Whether a player's quake is going on.
    pub fn playing(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
    }

    /// Whether the pagoda is down (coming down, or lying there until it is built again).
    pub fn down(&self) -> bool {
        match self.phase {
            Phase::Felled { .. } => true,
            Phase::Payoff { .. } => self.damage >= 1.0,
            Phase::Rebuild { .. } => true,
            _ => false,
        }
    }

    /// The player whose quake this is (or would be next).
    pub fn who(&self) -> u8 {
        (self.rounds % MARKS as u32) as u8
    }

    /// The player whose quake has just ended (its payoff showing).
    pub fn who_was(&self) -> u8 {
        ((self.rounds + MARKS as u32 - 1) % MARKS as u32) as u8
    }

    /// The historic quake playing now, if one is.
    pub fn history(&self) -> Option<(u16, f32)> {
        match self.phase {
            Phase::History { quake, .. } => Some(HISTORY[quake % HISTORY.len()]),
            _ => None,
        }
    }

    /// A tap: the ground jolts once, and a round begins if none is going.
    pub fn tap(&mut self) {
        self.jolt = 0.9;
        self.heard.jolt = true;
        self.begin();
    }

    /// The best standing mark.
    pub fn best(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (i, k) in self.marks.iter().enumerate() {
            if !k.felled && best.is_none_or(|b| k.m > self.marks[b].m) {
                best = Some(i);
            }
        }
        best
    }

    /// A player's shake (or touch) starts their quake, if the pagoda is standing and none is going on.
    fn begin(&mut self) {
        let ready = match self.phase {
            Phase::History { .. } | Phase::Ready { .. } => true,
            Phase::Payoff { t } => t > 1.0 && self.damage < 1.0,
            _ => false,
        };
        if ready {
            if matches!(self.phase, Phase::Payoff { .. }) {
                self.keep();
            }
            self.phase = Phase::Playing { t: 0.0, quiet: 0.0 };
            // each player's pagoda whole: its joints sound, its tiles back on the eaves
            self.damage = 0.0;
            self.tiles.clear();
            self.tiles_left = TILES;
            self.energy = 0.0;
            self.m = 3.0;
            self.passed = 0;
        }
    }

    /// One step `h` (s), the hand shaking at `level` (g).
    pub fn step(&mut self, h: f32, level: f32) {
        let h = h.clamp(0.0, 0.05);
        self.t += h as f64;
        let level = if level.is_finite() {
            level.clamp(0.0, 4.0)
        } else {
            0.0
        };
        if level > STILL {
            self.begin();
        }
        let drive = self.advance(h, level);
        self.move_ground(h, drive);
        let weak = self.damage.min(1.0);
        if !self.down() {
            let (pillar, loose) = (self.on[0], self.on[1]);
            self.b.step(h, self.ag, pillar, loose, weak);
            self.heard.knocks.extend(self.b.knocks.iter().copied());
            self.strain(h, drive);
        } else {
            self.b.step(h, 0.0, self.on[0], true, 0.0);
        }
        self.move_tiles(h);
        self.record(h);
    }

    /// The phase's clock and what drives the ground now (g).
    fn advance(&mut self, h: f32, level: f32) -> f32 {
        match self.phase {
            Phase::History { quake, t } => self.historic(h, quake, t, level),
            Phase::Playing { t, quiet } => {
                let quiet = if level > STILL { 0.0 } else { quiet + h };
                let l = level.min(3.2);
                self.energy += l * l * h;
                self.m = magnitude(self.energy);
                self.notches();
                if quiet > QUIET || t > LONGEST {
                    self.end(false);
                } else {
                    self.phase = Phase::Playing { t: t + h, quiet };
                }
                level
            }
            Phase::Felled { t } => {
                if t > FALLING {
                    self.phase = Phase::Payoff { t: 0.0 };
                    self.heard.payoff = true;
                } else {
                    self.phase = Phase::Felled { t: t + h };
                }
                0.0
            }
            Phase::Payoff { t } => {
                if t > PAYOFF {
                    self.keep();
                    self.phase = if self.damage >= 1.0 {
                        Phase::Rebuild { t: 0.0 }
                    } else {
                        Phase::Ready { t: 0.0 }
                    };
                } else {
                    self.phase = Phase::Payoff { t: t + h };
                }
                0.0
            }
            Phase::Rebuild { t } => {
                let before = (t / REBUILD_STEP) as u32;
                let after = ((t + h) / REBUILD_STEP) as u32;
                if after > before && after <= STOREYS as u32 + 1 {
                    self.heard.set += 1;
                }
                if t > REBUILD_STEP * (STOREYS as f32 + 1.5) {
                    self.rebuilt();
                } else {
                    self.phase = Phase::Rebuild { t: t + h };
                }
                0.0
            }
            Phase::Ready { t } => {
                if t > WAIT {
                    self.next_history();
                } else {
                    self.phase = Phase::Ready { t: t + h };
                }
                0.0
            }
        }
    }

    /// One of Japan's quakes, left alone: shaken as firmly as it takes to release its magnitude's energy.
    fn historic(&mut self, h: f32, quake: usize, t: f32, _level: f32) -> f32 {
        let (_, m) = HISTORY[quake % HISTORY.len()];
        let l = HISTORIC;
        let len = energy_of(m) / (l * l);
        let drive = if t < len {
            // a quake grows, holds and dies away
            let a = (t / 1.2).min(1.0) * ((len - t) / 1.5).clamp(0.0, 1.0);
            l * (0.8 + 0.25 * (t * 1.3).sin()) * a.max(0.2)
        } else {
            0.0
        };
        self.hist_t = (t / len.max(0.1)).min(1.0);
        if t > len + 4.0 {
            self.next_history();
        } else {
            self.phase = Phase::History { quake, t: t + h };
        }
        drive
    }

    fn next_history(&mut self) {
        let q = self.next_quake % HISTORY.len();
        self.next_quake = (self.next_quake + 1) % HISTORY.len();
        self.phase = Phase::History { quake: q, t: 0.0 };
        self.hist_t = 0.0;
    }

    /// The scale's needle passing one of Japan's quakes.
    fn notches(&mut self) {
        for (i, &(_, m)) in HISTORY.iter().enumerate() {
            if self.m >= m && self.passed & (1 << i) == 0 {
                self.passed |= 1 << i;
                self.heard.notch = Some(i);
            }
        }
    }

    /// How near the joints are to what they hold (1: breaking), from how hard the ground has shaken for a
    /// second or so; 0 while the pagoda is down.
    pub fn danger(&self) -> f32 {
        if self.down() {
            return 0.0;
        }
        (self.violence / self.holds()).clamp(0.0, 1.3)
    }

    /// How hard a shake the pagoda holds (g, held over a second or so): with its pillar and loose joints,
    /// more than any quake; without the pillar its storeys sway unchecked, and rigid, the timber takes
    /// the strain, and either holds far less.
    pub fn holds(&self) -> f32 {
        match (self.on[0], self.on[1]) {
            (true, true) => HOLDS,
            (false, _) => 1.35,
            (true, false) => 1.45,
        }
    }

    /// The joints strained past what they hold: tiles slip from the eaves, then the joints break.
    fn strain(&mut self, h: f32, level: f32) {
        let was = self.danger();
        self.violence += (level - self.violence) * (1.0 - (-h / 1.2).exp());
        let over = self.violence - self.holds();
        if over > -0.45 && self.tiles_left > 0 && self.noise.uniform() < (over + 0.45) * h * 4.0 {
            self.loose_tile();
        }
        if self.playing() && was < 0.9 && self.danger() >= 0.9 {
            self.heard.warned = true;
        }
        // only a player's quake breaks them (Japan's own, left alone, never has)
        if over > 0.0 && self.playing() {
            let before = self.damage;
            self.damage += (over * BREAKING + 0.2) * h;
            if (before * 4.0).floor() < (self.damage * 4.0).floor() {
                self.heard.cracked = true;
            }
            if self.damage >= 1.0 {
                self.damage = 1.0;
                self.fell_side = self.b.x[STOREYS - 1].signum();
                self.end(true);
            }
        }
    }

    fn loose_tile(&mut self) {
        use crate::building::{FLOOR, ROOF};
        let i = (self.noise.uniform() * STOREYS as f32) as usize % STOREYS;
        let side = if self.noise.uniform() < 0.5 {
            -1.0
        } else {
            1.0
        };
        let x = side * ROOF[i] * (0.36 + 0.13 * self.noise.uniform()) + self.b.x[i] + self.ground;
        self.tiles.push(Tile {
            p: [x, FLOOR[i + 1] - 1.6],
            v: [side * (1.0 + self.noise.uniform() * 2.0), 1.5],
            spin: (self.noise.uniform() - 0.5) * 9.0,
            down: false,
        });
        self.tiles_left -= 1;
        self.heard.tiles += 1;
    }

    fn move_tiles(&mut self, h: f32) {
        for t in self.tiles.iter_mut() {
            if t.down {
                continue;
            }
            t.v[1] -= 9.8 * h;
            t.p[0] += t.v[0] * h;
            t.p[1] += t.v[1] * h;
            if t.p[1] < 0.0 {
                t.p[1] = 0.0;
                t.down = true;
            }
        }
    }

    /// The quake ends: the pagoda standing, or brought down.
    fn end(&mut self, felled: bool) {
        self.rounds += 1;
        if felled {
            self.phase = Phase::Felled { t: 0.0 };
            self.heard.felled = true;
        } else {
            self.phase = Phase::Payoff { t: 0.0 };
            self.heard.payoff = true;
            let best = self
                .marks
                .iter()
                .filter(|k| !k.felled)
                .all(|k| k.m < self.m);
            self.heard.best = best;
        }
    }

    /// The round's mark kept on the scale (once).
    fn keep(&mut self) {
        let who = self.who_was();
        if self.marks.iter().any(|k| k.who == who && k.m == self.m) {
            return;
        }
        self.marks.retain(|k| k.who != who);
        self.marks.push(Mark {
            m: self.m,
            felled: self.damage >= 1.0,
            who,
        });
    }

    fn rebuilt(&mut self) {
        self.damage = 0.0;
        self.b = Building::default();
        self.violence = 0.0;
        self.tiles.clear();
        self.tiles_left = TILES;
        self.phase = Phase::Ready { t: 0.0 };
    }

    /// The ground's motion: band-passed noise about 0.7 to 1.4 Hz at the shake's envelope.
    fn move_ground(&mut self, h: f32, drive: f32) {
        let k = if drive > self.env { 0.25 } else { 0.7 };
        self.env += (drive - self.env) * (1.0 - (-h / k).exp());
        // a resonator at 2.2 Hz rung by white noise (its gain makes the output's spread about one)
        let w = 2.0 * std::f32::consts::PI * 1.0;
        let z = 0.3;
        let n = self.noise.white() * (2.0 * z * w * w * w / h.max(1e-4)).sqrt() * 0.32;
        let [y, yv] = self.bp;
        let ya = n - 2.0 * z * w * yv - w * w * y;
        let yv = yv + ya * h;
        let y = y + yv * h;
        self.bp = if y.is_finite() && yv.is_finite() {
            [y, yv]
        } else {
            [0.0, 0.0]
        };
        let shake = self.bp[0] * w * w * 0.16;
        self.shape = shake.clamp(-3.0, 3.0);
        self.ag = shake.clamp(-3.0, 3.0) * self.env * GROUND;
        if self.jolt != 0.0 {
            // a tap's jolt: the ground lurches, and the storeys, left behind, sway the other way
            self.ground_v += self.jolt * 0.6;
            for v in self.b.v.iter_mut() {
                *v -= self.jolt * 0.6;
            }
            self.jolt = 0.0;
        }
        // the ground's own sway, drawn: pulled back home so it never wanders off
        let gw = 2.0 * std::f32::consts::PI * 0.9;
        self.ground_v += (self.ag - gw * gw * self.ground - 1.6 * gw * self.ground_v) * h;
        self.ground += self.ground_v * h;
        if !self.ground.is_finite() || self.ground.abs() > 5.0 {
            self.ground = 0.0;
            self.ground_v = 0.0;
        }
    }

    fn record(&mut self, h: f32) {
        self.drum_at += h * 30.0;
        // the pen draws the ground's swing at the joints' strain: the red lines are what they hold
        let pen = (1.8 * self.shape / SHAPE).tanh() * self.danger();
        while self.drum_at >= 1.0 {
            self.drum_at -= 1.0;
            self.drum.rotate_left(1);
            if let Some(last) = self.drum.last_mut() {
                *last = pen;
            }
        }
    }

    pub fn save(&self) -> String {
        let mut s = format!("{}", self.rounds);
        for k in &self.marks {
            s.push_str(&format!(" {:.2},{},{}", k.m, k.felled as u8, k.who));
        }
        s
    }

    pub fn restore(&mut self, saved: &str) {
        let mut it = saved.split_whitespace();
        let Some(rounds) = it.next().and_then(|r| r.parse::<u32>().ok()) else {
            return;
        };
        let mut marks = Vec::new();
        for k in it.take(MARKS) {
            let v: Vec<&str> = k.split(',').collect();
            if v.len() != 3 {
                continue;
            }
            let (Ok(m), Ok(f), Ok(w)) =
                (v[0].parse::<f32>(), v[1].parse::<u8>(), v[2].parse::<u8>())
            else {
                continue;
            };
            if m.is_finite() && !marks.iter().any(|x: &Mark| x.who == w % MARKS as u8) {
                marks.push(Mark {
                    m: m.clamp(3.0, M_HIGH),
                    felled: f == 1,
                    who: w % MARKS as u8,
                });
            }
        }
        self.rounds = rounds % 1_000_000;
        self.marks = marks;
    }
}

/// One storey set back up each this long (s), in a rebuild.
pub const REBUILD_STEP: f32 = 0.25;
