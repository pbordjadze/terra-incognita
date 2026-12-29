//! A go: one herd swum across Kvalsundet, from its first animal in the water to all of them over, or the
//! herd turned back. The boat leads (the finger drags it, or the herder in it steers straight for the
//! landing), the lead reindeer is roped behind it, the rest follow by the herd's rules (`herd.rs`) and the
//! tide carries them (`water.rs`). Then the board is wiped and the next go is chalked in, a little harder.

use crate::herd::{self, At, Deer, Heard, Pull, Rules};
use crate::water::{Water, BOAT, SOUND, SWIM, TIDE_MAX};

/// A small seeded generator (xorshift), so a go is the same go every time it is played from its seed.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// How a go ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// the herd landed together on the beach
    Across,
    /// too many were swept past the landing: they land down the coast and walk back
    Swept,
    /// the herd stood at the edge and turned back, milling on the shore
    Milled,
}

/// Where in a go we are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// the next go being chalked in (seconds in)
    Sketch(f64),
    Play,
    /// the go over, its ending shown (seconds in)
    Over(End, f64),
    /// the board wiped with the cloth (seconds in)
    Wipe(f64),
}

pub const SKETCH: f64 = 2.6;
pub const WIPE: f64 = 1.5;
/// How long an ending is shown.
pub const SHOW: f64 = 6.5;
/// A go that hasn't ended by then is over (s).
pub const LONGEST: f64 = 110.0;
/// The rope from the boat to the lead (m).
const ROPE: f64 = 14.0;
/// The go's clock: it begins with the current at this share of its run, and it builds to its full run
/// and past it by `TURN` seconds in (a tide's turning pressed into one go; invented, `SOURCES.md`).
pub const TURN_FROM: f64 = 0.6;
pub const TURN_TO: f64 = 1.2;
pub const TURN: f64 = 90.0;

/// How far the tide has turned `t` seconds into a go (0..1).
pub fn turned(t: f64) -> f64 {
    let u = (t / TURN).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A herd with no one gone in this long, with some still on land, turns back (s).
const STALL: f64 = 11.0;

/// What makes one go harder than another.
#[derive(Clone, Copy, Debug)]
pub struct Hard {
    pub herd: usize,
    /// the current in mid-channel against a reindeer's swimming
    pub tide: f64,
    pub nervous: f64,
    pub wind: f64,
    pub half: f64,
}

/// How hard go number `go` is, after `wins` herds across: a newcomer's first go is gentle.
pub fn hard(go: u32, wins: u32, rng: &mut Rng) -> Hard {
    let level = (f64::from(wins) + f64::from(go) * 0.35).min(9.0);
    let jitter = 1.0 + 0.15 * rng.signed();
    Hard {
        herd: (18.0 + 2.5 * level).round().min(38.0) as usize,
        tide: ((0.22 + 0.042 * level) * jitter).min(0.6),
        nervous: (0.1 + 0.08 * level).min(0.75),
        wind: if level >= 2.5 {
            (level - 2.0) * 0.35
        } else {
            0.0
        },
        half: (120.0 - 5.0 * level).max(80.0),
    }
}

pub struct Boat {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub face: f64,
    /// where it heads: the finger's place, or the herder's own course
    pub target: [f64; 2],
    /// the finger has it now, or had it this long ago (s)
    pub held: bool,
    pub since: f64,
    /// a finger has steered it this go
    pub steered: bool,
    /// which way along the sound its bow points as drawn side on (+1 or -1): it turns only when the
    /// boat is plainly going the other way
    pub bow: f64,
}

pub struct Sim {
    pub seed: u64,
    pub go: u32,
    pub wins: u32,
    pub hard: Hard,
    pub water: Water,
    pub herd: Vec<Deer>,
    pub boat: Boat,
    /// the two herders on the mainland, pressing the herd on
    pub herders: [[f64; 2]; 2],
    pub phase: Phase,
    /// seconds into the go's play, and since the last one went in
    pub t: f64,
    pub last_in: f64,
    pub bell: f64,
    /// the herd turned back
    pub turned: bool,
    /// where the herd has been going in
    pub gate: [f64; 2],
    /// where the first ones home came out on Kvaløya: those still swimming make for them
    pub landing: Option<[f64; 2]>,
    pub rules: Rules,
    pub tide_on: bool,
    pub heard: Heard,
    /// the clock (s), for the water's breathing
    pub clock: f64,
    rng: Rng,
}

impl Sim {
    pub fn new(seed: u64) -> Sim {
        let mut s = Sim {
            seed,
            go: 0,
            wins: 0,
            hard: hard(0, 0, &mut Rng::new(1)),
            water: Water {
                tide: 0.0,
                wind: 0.0,
                gust: 0.0,
                beach: 0.0,
                half: 60.0,
                near_ph: 0.0,
                far_ph: 0.0,
                runs: true,
                strength: TURN_FROM,
            },
            herd: Vec::with_capacity(64),
            boat: Boat {
                p: [0.0, 10.0],
                v: [0.0, 0.0],
                face: 0.0,
                target: [0.0, 10.0],
                held: false,
                since: 99.0,
                steered: false,
                bow: 1.0,
            },
            herders: [[0.0; 2]; 2],
            phase: Phase::Play,
            t: 0.0,
            last_in: 0.0,
            bell: 99.0,
            turned: false,
            gate: [0.0, -4.0],
            landing: None,
            rules: Rules {
                follow: true,
                together: true,
                balk: true,
            },
            tide_on: true,
            heard: Heard::default(),
            clock: 0.0,
            rng: Rng::new(seed),
        };
        s.begin(0, 0);
        s
    }

    /// Lays out go number `go` (after `wins` herds across): its water, the herd gathered on the shore,
    /// the lead already in the water behind the boat.
    pub fn begin(&mut self, go: u32, wins: u32) {
        self.go = go;
        self.wins = wins;
        let mut rng = Rng::new(self.seed ^ (u64::from(go) + 1).wrapping_mul(0xA24B_AED4_963E_E407));
        self.hard = hard(go, wins, &mut rng);
        let h = self.hard;
        let way = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        self.water = Water {
            tide: way * h.tide * SWIM.min(TIDE_MAX),
            wind: h.wind * if rng.unit() < 0.5 { -1.0 } else { 1.0 },
            gust: 0.5,
            // the landing lies down-current of the gathering place, a little, or up it
            beach: rng.signed() * 70.0,
            half: h.half,
            near_ph: rng.unit() * 6.3,
            far_ph: rng.unit() * 6.3,
            runs: self.tide_on,
            strength: TURN_FROM,
        };
        let start = rng.signed() * 50.0;
        self.herd.clear();
        let n = h.herd.max(2);
        for i in 0..n {
            // gathered on the shore in a loose crowd, the lead first at the water
            let a = rng.unit() * std::f64::consts::TAU;
            let r = 20.0 + 80.0 * rng.unit().sqrt();
            // close by the water, so the first of them are at the edge in the first seconds
            let p = [start + r * a.cos() * 1.5, -14.0 - r * a.sin().abs() * 0.5];
            let mut d = Deer::new(p, 0.85 + 0.3 * rng.unit());
            d.turn = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            // already pressed toward the water by the herders: some are nearly ready to go in
            d.will = 0.25 + 0.45 * rng.unit();
            // grazing on the shore, heads every way
            d.face = rng.unit() * std::f64::consts::TAU;
            d.spot = [
                self.water.beach + rng.signed() * h.half * 1.1,
                self.water.far(self.water.beach) + 30.0 + 60.0 * rng.unit(),
            ];
            if i == 0 {
                d.p = [start, 8.0];
                d.at = At::Water;
                d.size = 1.12;
            }
            self.herd.push(d);
        }
        self.boat = Boat {
            p: [start, 8.0 + ROPE],
            v: [0.0, 0.0],
            face: std::f64::consts::FRAC_PI_2,
            target: [start, 8.0 + ROPE],
            held: false,
            since: 99.0,
            steered: false,
            bow: -way,
        };
        self.herders = [[start - 55.0, -75.0], [start + 55.0, -75.0]];
        self.t = 0.0;
        self.last_in = 0.0;
        self.bell = 99.0;
        self.turned = false;
        self.gate = [start, self.water.near(start) + 6.0];
        self.landing = None;
        self.rng = rng;
    }

    /// The finger on the boat: it heads for `w` (the world point under the finger).
    pub fn steer(&mut self, w: [f64; 2], held: bool) {
        let x = w[0].clamp(-1500.0, 1500.0);
        let y = w[1].clamp(self.water.near(x) + 10.0, self.water.far(x) - 8.0);
        self.boat.target = [x, y];
        self.boat.held = held;
        self.boat.since = 0.0;
        self.boat.steered = true;
    }

    /// The bell rung from the boat: the herd looks to it.
    pub fn ring(&mut self) {
        if self.bell < 0.8 {
            return;
        }
        self.bell = 0.0;
        let b = self.boat.p;
        for d in &mut self.herd {
            if d.at == At::Water && (d.p[0] - b[0]).hypot(d.p[1] - b[1]) < 260.0 {
                d.circling = 0.0;
                d.heed = 4.0;
                d.face = (b[1] - d.p[1]).atan2(b[0] - d.p[0]);
            }
        }
    }

    /// Whether the go's outcome can no longer change: all in, and either too many already swept or too
    /// few still swimming to be.
    pub fn decided(&self) -> bool {
        if self.phase != Phase::Play || self.count(At::Land) > 0 {
            return false;
        }
        let n = self.herd.len();
        let swept = self.herd.iter().filter(|d| d.swept).count();
        swept * 4 > n || (swept + self.count(At::Water)) * 4 <= n
    }

    /// How much faster than the real clock the go runs now: once nothing a finger does can change it,
    /// the camera is cranked slower (as a 1913 camera could be) and the tail of the file hurries ashore.
    pub fn hurry(&self) -> f64 {
        if self.decided() {
            4.0
        } else if self.phase == Phase::Play
            && self.count(At::Land) == 0
            && self.herd[0].at != At::Water
        {
            // the lead ashore and the boat beached: only the bell is left to the finger
            3.0
        } else {
            1.0
        }
    }

    /// Whether the go is being played (not chalked, ended or wiped).
    pub fn playing(&self) -> bool {
        self.phase == Phase::Play
    }

    /// Runs the world for `dt` seconds (in steps of at most 1/60 s).
    pub fn run(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        let n = (dt * 60.0).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.step(dt / n as f64);
        }
    }

    fn step(&mut self, dt: f64) {
        self.clock += dt;
        self.water.runs = self.tide_on;
        match self.phase {
            Phase::Sketch(s) => {
                self.phase = if s + dt >= SKETCH {
                    Phase::Play
                } else {
                    Phase::Sketch(s + dt)
                };
                self.settle(dt);
            }
            Phase::Play => {
                self.play(dt);
                if let Some(end) = self.judge() {
                    if end == End::Across {
                        self.wins += 1;
                    }
                    self.phase = Phase::Over(end, 0.0);
                }
            }
            Phase::Over(end, s) => {
                self.play(dt);
                self.phase = if s + dt >= SHOW {
                    Phase::Wipe(0.0)
                } else {
                    Phase::Over(end, s + dt)
                };
            }
            Phase::Wipe(s) => {
                if s + dt >= WIPE {
                    let (go, wins) = (self.go.wrapping_add(1), self.wins);
                    self.begin(go, wins);
                    self.phase = Phase::Sketch(0.0);
                } else {
                    self.phase = Phase::Wipe(s + dt);
                }
            }
        }
    }

    /// While a go is chalked in, the herd only shifts about on the shore.
    fn settle(&mut self, dt: f64) {
        for d in &mut self.herd {
            d.gait += dt * 0.3;
        }
    }

    fn play(&mut self, dt: f64) {
        self.t += dt;
        self.water.strength = TURN_FROM + (TURN_TO - TURN_FROM) * turned(self.t);
        self.bell += dt;
        self.heard = Heard::default();
        self.run_boat(dt);
        self.run_herd(dt);
        self.run_herders(dt);
    }

    /// The boat goes for its target; the herder in it, left alone, makes for the landing at a herding pace.
    fn run_boat(&mut self, dt: f64) {
        // the herder's eye: hold back near the shore while most of the herd is still to come in
        let ashore = self.count(At::Land) as f64 / self.herd.len().max(1) as f64;
        let lead = self.herd[0].p;
        let followed = self
            .herd
            .iter()
            .skip(1)
            .any(|d| d.at == At::Water && (d.p[0] - lead[0]).hypot(d.p[1] - lead[1]) < 45.0);
        let pace = if self.turned {
            0.85 * SWIM
        } else if !followed && lead[1] < 90.0 {
            0.05 * SWIM
        } else {
            SWIM * (0.3 + 0.55 * (1.0 - ashore * 1.3).clamp(0.0, 1.0))
        };
        let b = &mut self.boat;
        b.since += dt;
        let landing = [self.water.beach, self.water.far(self.water.beach) - 26.0];
        if !b.held && (!b.steered || b.since > 7.0) && self.t > 2.5 {
            // the herder's own way: straight for the landing, no faster than the herd swims
            b.target = landing;
            let to = [landing[0] - b.p[0], landing[1] - b.p[1]];
            let d = to[0].hypot(to[1]);
            let s = pace.min(d);
            b.v = if d > 1.0 {
                [to[0] / d * s, to[1] / d * s]
            } else {
                [0.0, 0.0]
            };
        } else {
            let to = [b.target[0] - b.p[0], b.target[1] - b.p[1]];
            let d = to[0].hypot(to[1]);
            let s = (d * 1.6).min(BOAT);
            let want = if d > 0.5 {
                [to[0] / d * s, to[1] / d * s]
            } else {
                [0.0, 0.0]
            };
            let k = (dt * 4.0).min(1.0);
            b.v = [
                b.v[0] + (want[0] - b.v[0]) * k,
                b.v[1] + (want[1] - b.v[1]) * k,
            ];
        }
        let wind = self.water.wind_now(self.clock) * 0.3;
        b.p = [b.p[0] + (b.v[0] + wind) * dt, b.p[1] + b.v[1] * dt];
        let x = b.p[0];
        b.p[1] = b.p[1].clamp(self.water.near(x) + 6.0, self.water.far(x) - 6.0);
        if b.v[0].abs() > 2.5 {
            b.bow = b.v[0].signum();
        }
        if b.v[0].hypot(b.v[1]) > 1.0 {
            b.face = herd::steer(b.face, b.v[1].atan2(b.v[0]), 3.0 * dt);
        }
    }

    fn run_herd(&mut self, dt: f64) {
        let lead = self.herd[0].p;
        let mut pull = Pull {
            lead,
            boat: self.boat.p,
            bell: self.bell,
            nervous: self.hard.nervous,
            wet: 0.0,
        };
        let centre = self.land_centre();
        let boat_fast = self.boat.v[0].hypot(self.boat.v[1]) > 0.6 * BOAT;
        for i in 0..self.herd.len() {
            let want = herd::wanted(&self.herd, i, lead, self.gate, self.rules);
            let mut d = self.herd[i];
            d.gait += dt * (0.2 + d.speed * 0.16);
            match d.at {
                At::Land if self.turned => herd::mill(&mut d, centre, dt),
                At::Land => {
                    pull.wet = self
                        .herd
                        .iter()
                        .filter(|o| {
                            o.at == At::Water && (o.p[0] - d.p[0]).hypot(o.p[1] - d.p[1]) < 40.0
                        })
                        .count() as f64;
                    if herd::on_land(
                        &mut d,
                        want,
                        &self.water,
                        &pull,
                        &self.herders,
                        self.rules,
                        dt,
                    ) {
                        self.heard.splashes += 1;
                        self.last_in = self.t;
                        self.gate = [d.p[0], self.water.near(d.p[0]) + 6.0];
                    }
                }
                At::Water if i == 0 => self.lead_swims(&mut d, dt),
                At::Water => {
                    let want = self.swim_for(&mut d, want, dt);
                    let drift = self.drift(d.p);
                    if boat_fast && d.circling == 0.0 {
                        let r = (d.p[0] - self.boat.p[0]).hypot(d.p[1] - self.boat.p[1]);
                        if r < 16.0 + 26.0 * self.hard.nervous && self.rng.unit() < dt * 6.0 {
                            d.circling = 3.0 + 3.0 * self.hard.nervous;
                            self.heard.startled += 1;
                        }
                    }
                    let gap = (d.p[0] - lead[0]).hypot(d.p[1] - lead[1]);
                    let alone = !self.herd.iter().any(|o| {
                        o.at == At::Water
                            && o.p[1] > d.p[1]
                            && (o.p[0] - d.p[0]).hypot(o.p[1] - d.p[1]) < 45.0
                    });
                    let lost = if alone {
                        ((gap - 60.0) / 150.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let ahead = self
                        .herd
                        .iter()
                        .filter(|o| o.at == At::Water && o.p[1] > d.p[1] + 3.0)
                        .map(|o| (o.p[0] - d.p[0]).hypot(o.p[1] - d.p[1]))
                        .fold(f64::INFINITY, f64::min);
                    let hurry = ((ahead - 22.0) / 30.0).clamp(0.0, 1.0);
                    herd::swim(&mut d, want, lost, hurry, drift, dt);
                    self.land_if_ashore(&mut d);
                }
                At::Ashore => herd::walk_back(&mut d, &self.water, dt),
                At::Home => herd::graze(&mut d, dt),
            }
            self.herd[i] = d;
        }
        self.spread_fright(dt);
    }

    /// Where a swimmer makes for: the one ahead of it, or the bell, or those already standing on
    /// Kvaløya once it is near enough to see them.
    fn swim_for(&self, d: &mut Deer, want: [f64; 2], dt: f64) -> [f64; 2] {
        if !self.rules.follow {
            return [want[0], want[1] + 0.7];
        }
        if d.heed > 0.0 {
            d.heed = (d.heed - dt).max(0.0);
            let to = [self.boat.p[0] - d.p[0], self.boat.p[1] - d.p[1]];
            let l = to[0].hypot(to[1]).max(1e-6);
            return [to[0] / l, to[1] / l];
        }
        let Some(home) = self.landing else {
            return want;
        };
        let to = [home[0] - d.p[0], home[1] - d.p[1]];
        let l = to[0].hypot(to[1]).max(1e-6);
        // one carried well past them gives up the struggle and lands where it can, and one close
        // under the shore climbs straight out
        let past = (d.p[0] - home[0]) * self.water.tide.signum();
        let under = self.water.far(d.p[0]) - d.p[1];
        let k = (1.0 - (l - 120.0) / 260.0).clamp(0.0, 0.85)
            * (1.0 - (past - 70.0) / 110.0).clamp(0.0, 1.0)
            * (under / 30.0).clamp(0.0, 1.0);
        if under < 30.0 && k < 0.3 {
            return [want[0] * 0.3, want[1] * 0.3 + 0.8];
        }
        [
            want[0] * (1.0 - k) + to[0] / l * k,
            want[1] * (1.0 - k) + to[1] / l * k,
        ]
    }

    /// The lead, roped behind the boat: it swims after it, towed when the boat goes faster than it can.
    fn lead_swims(&mut self, d: &mut Deer, dt: f64) {
        let b = self.boat.p;
        let to = [b[0] - d.p[0], b[1] - d.p[1]];
        let dist = to[0].hypot(to[1]);
        let drift = self.drift(d.p);
        let s = if dist > 5.0 { SWIM } else { 0.0 };
        if dist > 1e-6 {
            d.face = herd::steer(d.face, to[1].atan2(to[0]), 3.0 * dt);
        }
        d.p = [
            d.p[0] + (d.face.cos() * s + drift[0]) * dt,
            d.p[1] + (d.face.sin() * s + drift[1]) * dt,
        ];
        let off = [d.p[0] - b[0], d.p[1] - b[1]];
        let l = off[0].hypot(off[1]);
        if l > ROPE {
            d.p = [b[0] + off[0] / l * ROPE, b[1] + off[1] / l * ROPE];
        }
        d.speed = s;
        // near the landing the herder lets it go, and it climbs out
        if (self.boat.p[1] > self.water.far(b[0]) - 40.0) || self.water.far(d.p[0]) - d.p[1] < 10.0
        {
            d.p[1] = d.p[1].max(self.water.far(d.p[0]) - 0.5);
            self.land_if_ashore(d);
        }
    }

    fn drift(&self, p: [f64; 2]) -> [f64; 2] {
        let c = self.water.current(p, self.clock);
        [c[0] + self.water.wind_now(self.clock) * 0.4, c[1]]
    }

    fn land_if_ashore(&mut self, d: &mut Deer) {
        let far = self.water.far(d.p[0]);
        if d.p[1] >= far - 1.0 {
            d.p[1] = far + 2.0;
            d.circling = 0.0;
            self.heard.landings += 1;
            if self.water.on_beach(d.p[0]) {
                d.at = At::Home;
                self.landing.get_or_insert(d.p);
            } else {
                d.at = At::Ashore;
                d.swept = true;
            }
        } else if d.p[1] < self.water.near(d.p[0]) - 2.0 {
            // carried back to the mainland's edge: it swims on from there
            d.p[1] = self.water.near(d.p[0]) + 1.0;
            d.face = std::f64::consts::FRAC_PI_2;
        }
    }

    /// A circling swimmer frightens those beside it, the more so in a nervous herd.
    fn spread_fright(&mut self, dt: f64) {
        let nervous = self.hard.nervous;
        for i in 1..self.herd.len() {
            if self.herd[i].at != At::Water || self.herd[i].circling > 0.0 {
                continue;
            }
            let p = self.herd[i].p;
            let near = self.herd.iter().skip(1).any(|o| {
                o.at == At::Water && o.circling > 1.0 && (o.p[0] - p[0]).hypot(o.p[1] - p[1]) < 14.0
            });
            if near && self.rng.unit() < dt * nervous * 0.8 {
                self.herd[i].circling = 2.5 + 2.0 * nervous;
                self.heard.startled += 1;
            }
        }
    }

    /// The herders walk behind the herd's rear, keeping their distance; when it has turned back they
    /// walk round it.
    fn run_herders(&mut self, dt: f64) {
        let mut rear = [0.0, 0.0];
        let mut lo = f64::INFINITY;
        let mut n = 0.0;
        for d in self.herd.iter().filter(|d| d.at == At::Land) {
            rear = [rear[0] + d.p[0], rear[1] + d.p[1]];
            lo = lo.min(d.p[1]);
            n += 1.0;
        }
        if n == 0.0 {
            return;
        }
        let mid = [rear[0] / n, rear[1] / n];
        for (k, h) in self.herders.iter_mut().enumerate() {
            let side = if k == 0 { -1.0 } else { 1.0 };
            let goal = if self.turned {
                [mid[0] + side * 70.0, mid[1] - 30.0]
            } else {
                [mid[0] + side * 34.0, (lo - 24.0).min(-12.0)]
            };
            let to = [goal[0] - h[0], goal[1] - h[1]];
            let d = to[0].hypot(to[1]);
            if d > 1.0 {
                let s = (d * 0.8).min(9.0);
                *h = [h[0] + to[0] / d * s * dt, h[1] + to[1] / d * s * dt];
            }
        }
    }

    fn land_centre(&self) -> [f64; 2] {
        let mut c = [0.0, -70.0];
        let mut n = 0.0;
        for d in self.herd.iter().filter(|d| d.at == At::Land) {
            c = [c[0] + d.p[0], c[1] + d.p[1]];
            n += 1.0;
        }
        if n > 0.0 {
            c = [c[0] / n, ((c[1] + 70.0) / n).min(-45.0)];
        }
        c
    }

    /// How many are where.
    pub fn count(&self, at: At) -> usize {
        self.herd.iter().filter(|d| d.at == at).count()
    }

    /// Whether the go has ended, and how.
    fn judge(&mut self) -> Option<End> {
        let land = self.count(At::Land);
        let swimming = self.count(At::Water);
        if !self.turned && land > 0 && self.t - self.last_in > STALL && self.t > 6.0 {
            // they stood at the edge with no one going in: the herd turns back up the shore
            self.turned = true;
        }
        if self.t > LONGEST {
            return Some(if land > 0 { End::Milled } else { End::Swept });
        }
        if swimming > 0 {
            return None;
        }
        if self.turned || land > 0 {
            return (self.turned).then_some(End::Milled);
        }
        let swept = self.herd.iter().filter(|d| d.swept).count();
        Some(if swept * 4 <= self.herd.len() {
            End::Across
        } else {
            End::Swept
        })
    }

    /// How far across the herd is (0..1), for the sound and the plans.
    pub fn across(&self) -> f64 {
        let n = self.herd.len().max(1) as f64;
        let mut s = 0.0;
        for d in &self.herd {
            s += match d.at {
                At::Land => 0.0,
                At::Water => (d.p[1] / SOUND).clamp(0.0, 1.0),
                At::Ashore | At::Home => 1.0,
            };
        }
        s / n
    }
}
