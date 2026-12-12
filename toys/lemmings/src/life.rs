//! Who lives on the page: the lemmings in their runs under the snow, the stoats that hunt them there, the
//! snowy owl above, the long-tailed skuas in a lemming summer. Positions are in mosaic blocks across (`x`,
//! 0..80); under the snow `d` counts storeys above the ground, a storey being one row of the page (three
//! blocks), so that a run is a row tall and what runs in it fills the row; in the sky `h` is blocks above
//! the snow.

use crate::encode::W;

/// Blocks in a storey of the runs (a row of the page).
pub const STOREY: f32 = 3.0;
/// The runs: how many storeys above the ground the tunnel band can reach (the page's layout says how many
/// of them are under its snow, `Life::band`).
pub const BAND: usize = 40;
/// The most lemmings and stoats drawn.
pub const MOST: usize = 24;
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
    /// where the fright came from (blocks across), which a bolting lemming runs away from
    pub flee: f32,
    rest: f32,
    /// a pup newly born (drawn smaller)
    pub young: f32,
    facing: f32,
}

impl Lemming {
    /// Which way it faces (1 right, -1 left).
    pub fn heading(&self) -> f32 {
        self.facing
    }
    /// Whether it is on its way somewhere.
    pub fn moving(&self) -> bool {
        (self.tx - self.x).abs() > 0.05 || (self.td - self.d).abs() > 0.05
    }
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
    /// a lemming in its talons, from its last plunge
    pub carrying: bool,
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
    /// how many storeys of the band the page's snowpack holds, and how many are under the snow now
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
    /// the lemmings the owls have taken this winter, and which winter that is
    pub taken: usize,
    pub taken_in: usize,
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
            taken: 0,
            taken_in: 0,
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
        self.ice > 0.0 && d < 0.8 && x / W as f32 <= self.ice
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
        let filling = self.lemmings.len() + 3 < n;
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
                flee: 0.0,
                rest: 0.5,
                young: if filling { 0.0 } else { 6.0 },
                facing: if self.rng.f() < 0.5 { 1.0 } else { -1.0 },
            });
            self.heard.born += !filling as u32;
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
            let far = (l.x - x).hypot((l.d - d) * STOREY * 1.5);
            if far < radius && l.bolt <= 0.0 {
                l.bolt = 2.0;
                l.flee = x;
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
                Some((gx, gd)) => (nx - gx).hypot((nd - gd) * STOREY) + self.rng.f() * 0.6,
                None => self.rng.f() + if dd != 0.0 { 0.6 } else { 0.0 },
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
        let places: Vec<(f32, f32)> = self.lemmings.iter().map(|l| (l.tx, l.td)).collect();
        for i in 0..self.lemmings.len() {
            let mut l = self.lemmings[i];
            l.young = (l.young - dt).max(0.0);
            l.bolt = (l.bolt - dt).max(0.0);
            // a stoat near: run
            let near = |t: &&(f32, f32)| (t.0 - l.x).hypot((t.1 - l.d) * STOREY) < 9.0;
            if let Some(t) = threats.iter().find(|t| l.bolt <= 0.0 && near(t)) {
                l.bolt = 1.2;
                l.flee = t.0;
                self.heard.squeaks += 1;
            }
            let speed = if l.bolt > 0.0 { 14.0 } else { 3.0 };
            if l.bolt > 0.0 {
                self.heard.running += 1.0;
            }
            let (dx, dd) = (l.tx - l.x, l.td - l.d);
            let far = dx.hypot(dd * STOREY);
            if far < 0.05 {
                l.rest -= dt;
                if l.rest <= 0.0 || l.bolt > 0.0 {
                    let away = (l.x + (l.x - l.flee).signum() * 20.0, l.d);
                    let goal = (l.bolt > 0.0).then_some(away);
                    let (mut nx, mut nd) = self.next_block(l.x, l.d, goal, snow);
                    // unhurried, a lemming keeps a body's length from the next
                    let crowded = places.iter().enumerate().any(|(j, p)| {
                        j != i
                            && (p.1 - nd).abs() < 0.5
                            && (p.0 - nx).abs() < 7.0
                            && (p.0 - nx).abs() < (p.0 - l.x).abs()
                    });
                    if goal.is_none() && crowded {
                        (nx, nd) = (l.x, l.d);
                    }
                    if nx != l.x {
                        l.facing = (nx - l.x).signum();
                    }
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
                .map(|(j, l)| (j, (l.x - s.x).hypot((l.d - s.d) * STOREY)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((j, far)) = prey {
                if far < 2.5 {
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
            let far = dx.hypot(dd * STOREY);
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

/// Digs the runs, in storeys: the space at the ground the snow arches over (closed where the snow rests on
/// the ground), galleries through the loose crystals above it every few storeys, and the shafts between
/// them, some climbing on to the surface.
fn dig(t: &mut [[bool; W]; BAND], rng: &mut Rng) {
    let mut x = 0usize;
    while x < W {
        let run = 10 + (rng.f() * 18.0) as usize;
        for c in t[0].iter_mut().skip(x).take(run) {
            *c = true;
        }
        x += run + 2 + (rng.f() * 3.0) as usize;
    }
    // where the snow rests on the ground, a run over the top of it
    for i in 0..W {
        if !t[0][i] {
            for k in i.saturating_sub(3)..(i + 4).min(W) {
                t[1][k] = true;
            }
        }
    }
    // galleries: each a run at its own height, stepping up or down a storey now and then
    let mut level = 3usize;
    while level < BAND - 1 {
        let x0 = rng.range(0.0, 50.0) as usize;
        let x1 = (x0 + 18 + (rng.f() * 40.0) as usize).min(W);
        let mut d = level;
        for c in x0..x1 {
            if rng.f() < 0.07 {
                d = if rng.f() < 0.5 { level } else { level + 1 };
            }
            t[d.min(BAND - 1)][c] = true;
        }
        level += 3 + (rng.f() * 2.0) as usize;
    }
    // shafts: two blocks wide, climbing aslant from the ground's space through the galleries
    for _ in 0..5 {
        let mut x = rng.range(2.0, W as f32 - 4.0) as i32;
        let lean = if rng.f() < 0.5 { 1 } else { -1 };
        let top = 2 + (rng.f() * BAND as f32) as usize;
        for row in t.iter_mut().take(top.min(BAND)).skip(1) {
            x = (x + lean * (1 + (rng.f() < 0.4) as i32)).clamp(0, W as i32 - 2);
            row[x as usize] = true;
            row[x as usize + 1] = true;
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
