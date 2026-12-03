//! Who lives on the page: the lemmings in their runs under the snow, the stoats that hunt them there, the
//! snowy owl above, the long-tailed skuas in a lemming summer. Positions are in mosaic blocks: `x` across
//! (0..80), and under the snow `d`, blocks above the ground; in the sky `h`, blocks above the snow.

use crate::encode::W;

/// The runs: how many blocks above the ground the tunnel band can reach (the page's layout says how many
/// of them are under its snow, `Life::band`).
pub const BAND: usize = 64;
/// The most lemmings and stoats drawn.
pub const MOST: usize = 64;
const MOST_STOATS: usize = 4;

pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.max(1))
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

#[derive(Clone, Copy)]
pub struct Lemming {
    pub x: f32,
    pub d: f32,
    /// the block it is heading for
    tx: f32,
    td: f32,
    /// seconds left of a bolt (running from a finger, a stoat or an owl), and of a pause
    pub bolt: f32,
    rest: f32,
    /// a pup newly born (drawn smaller)
    pub young: f32,
}

#[derive(Clone, Copy)]
pub struct Stoat {
    pub x: f32,
    pub d: f32,
    tx: f32,
    td: f32,
    /// seconds of eating after a catch
    pub eating: f32,
    pub facing: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flight {
    Perched,
    Flying,
    /// stooping onto a point (x) through the snow
    Dropping,
    /// in the snow at the bottom of its plunge
    Down,
    Rising,
}

#[derive(Clone, Copy)]
pub struct Owl {
    pub x: f32,
    pub h: f32,
    pub state: Flight,
    pub aim: f32,
    pub timer: f32,
    /// it came only because a finger called it (it leaves after)
    pub called: bool,
    pub wing: f32,
}

#[derive(Clone, Copy)]
pub struct Skua {
    pub x: f32,
    pub h: f32,
    pub vx: f32,
    pub phase: f32,
}

/// A finger's hole pressed down through the snow: where, how deep it has gone (blocks below the surface),
/// and how long ago it was let go.
#[derive(Clone, Copy)]
pub struct Hole {
    pub x: f32,
    pub depth: f32,
    pub aim: f32,
    pub age: f32,
    pub held: bool,
}

/// What happened this step, for the sound.
#[derive(Default, Clone, Copy)]
pub struct Heard {
    pub squeaks: u32,
    pub catches: u32,
    pub hoots: u32,
    pub plunges: u32,
    pub calls: u32,
    pub born: u32,
    /// how many are running now
    pub running: f32,
    pub hunting: f32,
}

pub struct Life {
    pub tunnel: [[bool; W]; BAND],
    /// how many blocks of the band the page's snowpack holds, and how many are under the snow now
    pub band: usize,
    pub under: f32,
    pub nests: [f32; 5],
    pub lemmings: Vec<Lemming>,
    pub stoats: Vec<Stoat>,
    pub owls: Vec<Owl>,
    pub skuas: Vec<Skua>,
    pub holes: Vec<Hole>,
    /// how far the ice has run across the ground (0..1) in an iced winter
    pub ice: f32,
    pub heard: Heard,
    pub rng: Rng,
}

/// The rock the owl sits on (blocks across).
pub const ROCK: f32 = 15.0;

impl Life {
    pub fn new(seed: u32) -> Life {
        let mut rng = Rng::new(seed);
        let mut tunnel = [[false; W]; BAND];
        dig(&mut tunnel, &mut rng);
        Life {
            tunnel,
            band: 24,
            under: 24.0,
            nests: [9.0, 27.0, 44.0, 58.0, 71.0],
            lemmings: Vec::with_capacity(MOST),
            stoats: Vec::with_capacity(MOST_STOATS),
            owls: Vec::with_capacity(4),
            skuas: Vec::with_capacity(4),
            holes: Vec::with_capacity(8),
            ice: 0.0,
            heard: Heard::default(),
            rng,
        }
    }

    pub fn open(&self, x: f32, d: f32) -> bool {
        let (i, j) = (x.round() as i32, d.round() as i32);
        if i < 0
            || i >= W as i32
            || j < 0
            || j >= self.band.min(BAND) as i32
            || j as f32 >= self.under - 1.0
        {
            return false;
        }
        self.tunnel[j as usize][i as usize] && !self.iced_at(i as f32, j as f32)
    }

    /// Whether the ice has closed the run at (x, d): ice spreads from the left over the lowest blocks.
    pub fn iced_at(&self, x: f32, d: f32) -> bool {
        self.ice > 0.0 && d < 2.5 && x / W as f32 <= self.ice
    }

    /// A random open block of the runs near a nest (or anywhere, failing that).
    fn spot(&mut self, near: f32) -> (f32, f32) {
        for _ in 0..24 {
            let x = (near + self.rng.range(-6.0, 6.0))
                .clamp(0.0, W as f32 - 1.0)
                .round();
            let d = (self
                .rng
                .range(0.0, (self.band as f32).min(self.under) * 0.8))
            .round();
            if self.open(x, d) {
                return (x, d);
            }
        }
        for _ in 0..64 {
            let x = self.rng.range(0.0, W as f32 - 1.0).round();
            let d = self.rng.range(0.0, self.band as f32 - 1.0).round();
            if self.open(x, d) {
                return (x, d);
            }
        }
        (near.round(), 0.0)
    }

    /// Brings the lemmings and stoats towards `n` and `s` (a few a step, born at a nest, gone quietly).
    pub fn census(&mut self, n: usize, s: usize, snow: bool) {
        let n = n.min(MOST);
        if self.lemmings.len() < n {
            let k = self.rng.f() * self.nests.len() as f32;
            let nest = self.nests[(k as usize).min(self.nests.len() - 1)];
            let (x, d) = if snow { self.spot(nest) } else { (nest, 0.0) };
            self.lemmings.push(Lemming {
                x,
                d,
                tx: x,
                td: d,
                bolt: 0.0,
                rest: 0.5,
                young: 6.0,
            });
            self.heard.born += 1;
        } else if self.lemmings.len() > n {
            let i = (self.rng.f() * self.lemmings.len() as f32) as usize;
            self.lemmings.swap_remove(i.min(self.lemmings.len() - 1));
        }
        let s = s.min(MOST_STOATS);
        if self.stoats.len() < s {
            let side = if self.rng.f() < 0.5 { 2.0 } else { 77.0 };
            let (x, d) = if snow { self.spot(side) } else { (side, 0.0) };
            self.stoats.push(Stoat {
                x,
                d,
                tx: x,
                td: d,
                eating: 0.0,
                facing: 1.0,
            });
        } else if self.stoats.len() > s {
            self.stoats.pop();
        }
    }

    /// A finger presses at (x, d) under the snow: lemmings near it bolt.
    pub fn startle(&mut self, x: f32, d: f32, radius: f32) {
        for l in &mut self.lemmings {
            let far = (l.x - x).hypot((l.d - d) * 1.5);
            if far < radius && l.bolt <= 0.0 {
                l.bolt = 1.6;
                self.heard.squeaks += 1;
            }
        }
    }

    /// The next block for something at (x, d) heading roughly along `dir` (or towards `goal`).
    fn next_block(&mut self, x: f32, d: f32, goal: Option<(f32, f32)>, snow: bool) -> (f32, f32) {
        const STEPS: [(f32, f32); 8] = [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (1.0, -1.0),
            (-1.0, -1.0),
        ];
        let mut best = (x, d);
        let mut score = f32::INFINITY;
        for (dx, dd) in STEPS {
            let (nx, nd) = (x + dx, d + dd);
            let ok = if snow {
                self.open(nx, nd)
            } else {
                nd.abs() < 0.5 && (0.0..W as f32).contains(&nx)
            };
            if !ok {
                continue;
            }
            let s = match goal {
                Some((gx, gd)) => (nx - gx).hypot(nd - gd) + self.rng.f() * 0.6,
                None => self.rng.f() + if dd != 0.0 { 0.15 } else { 0.0 },
            };
            if s < score {
                score = s;
                best = (nx, nd);
            }
        }
        best
    }

    pub fn step(&mut self, dt: f32, snow: bool) {
        self.heard.running = 0.0;
        self.heard.hunting = 0.0;
        self.step_lemmings(dt, snow);
        self.step_stoats(dt, snow);
        for h in &mut self.holes {
            if h.held {
                h.depth += (h.aim - h.depth).clamp(-30.0 * dt, 30.0 * dt);
            } else {
                h.age += dt;
            }
        }
        self.holes.retain(|h| h.age < 9.0);
    }

    fn step_lemmings(&mut self, dt: f32, snow: bool) {
        let threats: Vec<(f32, f32)> = self.stoats.iter().map(|s| (s.x, s.d)).collect();
        for i in 0..self.lemmings.len() {
            let mut l = self.lemmings[i];
            l.young = (l.young - dt).max(0.0);
            l.bolt = (l.bolt - dt).max(0.0);
            // a stoat near: run
            if l.bolt <= 0.0 && threats.iter().any(|t| (t.0 - l.x).hypot(t.1 - l.d) < 7.0) {
                l.bolt = 1.2;
                self.heard.squeaks += 1;
            }
            let speed = if l.bolt > 0.0 { 14.0 } else { 3.0 };
            if l.bolt > 0.0 {
                self.heard.running += 1.0;
            }
            let (dx, dd) = (l.tx - l.x, l.td - l.d);
            let far = dx.hypot(dd);
            if far < 0.05 {
                l.rest -= dt;
                if l.rest <= 0.0 || l.bolt > 0.0 {
                    let away = threats
                        .iter()
                        .min_by(|a, b| (a.0 - l.x).abs().total_cmp(&(b.0 - l.x).abs()))
                        .map(|t| (l.x + (l.x - t.0).signum() * 20.0, l.d));
                    let goal = if l.bolt > 0.0 { away } else { None };
                    let (nx, nd) = self.next_block(l.x, l.d, goal, snow);
                    l.tx = nx;
                    l.td = nd;
                    l.rest = if l.bolt > 0.0 {
                        0.0
                    } else if self.rng.f() < 0.25 {
                        self.rng.range(0.4, 2.5)
                    } else {
                        0.05
                    };
                }
            } else {
                let k = (speed * dt / far).min(1.0);
                l.x += dx * k;
                l.d += dd * k;
            }
            self.lemmings[i] = l;
        }
    }

    fn step_stoats(&mut self, dt: f32, snow: bool) {
        for i in 0..self.stoats.len() {
            let mut s = self.stoats[i];
            if s.eating > 0.0 {
                s.eating -= dt;
                self.stoats[i] = s;
                continue;
            }
            self.heard.hunting += 1.0;
            let prey = self
                .lemmings
                .iter()
                .enumerate()
                .map(|(j, l)| (j, (l.x - s.x).hypot(l.d - s.d)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((j, far)) = prey {
                if far < 1.1 {
                    self.lemmings.swap_remove(j);
                    self.heard.catches += 1;
                    s.eating = 4.0;
                    self.stoats[i] = s;
                    continue;
                }
            }
            let goal = prey
                .filter(|p| p.1 < 30.0)
                .map(|p| (self.lemmings[p.0].x, self.lemmings[p.0].d));
            let (dx, dd) = (s.tx - s.x, s.td - s.d);
            let far = dx.hypot(dd);
            if far < 0.05 {
                let (nx, nd) = self.next_block(s.x, s.d, goal, snow);
                s.tx = nx;
                s.td = nd;
                if nx != s.x {
                    s.facing = (nx - s.x).signum();
                }
            } else {
                let speed = if goal.is_some() { 9.0 } else { 5.0 };
                let k = (speed * dt / far).min(1.0);
                s.x += dx * k;
                s.d += dd * k;
            }
            self.stoats[i] = s;
        }
    }
}

/// Digs the runs: the space at the ground the snow arches over (crossed above where the snow rests on the
/// ground), galleries through the loose crystals above it at several heights, and the shafts between them,
/// some climbing to the surface.
fn dig(t: &mut [[bool; W]; BAND], rng: &mut Rng) {
    let mut x = 0usize;
    while x < W {
        let run = 6 + (rng.f() * 14.0) as usize;
        for i in x..(x + run).min(W) {
            t[0][i] = true;
            t[1][i] = true;
            if rng.f() < 0.5 {
                t[2][i] = true;
            }
        }
        x += run + 1 + (rng.f() * 2.0) as usize;
    }
    for i in 0..W {
        if !t[0][i] {
            t[2][i] = true;
            t[3][i] = true;
        }
    }
    // galleries: each a wandering run at its own height, wider in its middle
    let mut level = 5.0f32;
    while level < BAND as f32 - 3.0 {
        let mut d = level;
        let x0 = rng.range(0.0, 30.0) as usize;
        let x1 = (x0 + 30 + (rng.f() * 50.0) as usize).min(W);
        for i in x0..x1 {
            d = (d + rng.range(-0.45, 0.45)).clamp(level - 2.0, level + 2.0);
            let k = d.round() as usize;
            t[k.min(BAND - 1)][i] = true;
            if rng.f() < 0.4 {
                t[(k + 1).min(BAND - 1)][i] = true;
            }
        }
        level += rng.range(8.0, 13.0);
    }
    // shafts: climbing runs that join the galleries (and the highest reach on up)
    for _ in 0..9 {
        let mut x = rng.range(2.0, W as f32 - 3.0) as i32;
        let lean = if rng.f() < 0.5 { 1 } else { -1 };
        for d in 1..BAND {
            t[d][x as usize] = true;
            if rng.f() < 0.45 {
                x = (x + lean).clamp(0, W as i32 - 1);
                t[d][x as usize] = true;
            }
            if d > 8 && rng.f() < 0.06 {
                break;
            }
        }
    }
}

impl Life {
    /// Puts back on its feet anything the season left where it cannot be: on the ground when the snow has
    /// gone, back in the runs when it has come.
    pub fn settle(&mut self, snow: bool) {
        for i in 0..self.lemmings.len() {
            let l = self.lemmings[i];
            if !snow && (l.d > 0.0 || l.td > 0.0) {
                self.lemmings[i] = Lemming {
                    d: 0.0,
                    td: 0.0,
                    tx: l.x.round(),
                    x: l.x.round(),
                    ..l
                };
            } else if snow && !self.open(l.tx, l.td) {
                let (x, d) = self.spot(l.x);
                self.lemmings[i] = Lemming {
                    x,
                    d,
                    tx: x,
                    td: d,
                    ..l
                };
            }
        }
        for i in 0..self.stoats.len() {
            let s = self.stoats[i];
            if !snow && (s.d > 0.0 || s.td > 0.0) {
                self.stoats[i] = Stoat {
                    d: 0.0,
                    td: 0.0,
                    tx: s.x.round(),
                    x: s.x.round(),
                    ..s
                };
            } else if snow && !self.open(s.tx, s.td) {
                let (x, d) = self.spot(s.x);
                self.stoats[i] = Stoat {
                    x,
                    d,
                    tx: x,
                    td: d,
                    ..s
                };
            }
        }
    }
}
