//! The pass: Tumakohua, the south pass of Fakarava atoll, in the hour before dawn at June's full moon, seen
//! from the side across the channel. Camouflage groupers (*Epinephelus polyphekadion*) hang in their
//! thousands over the reef; grey reef sharks (*Carcharhinus amblyrhynchos*) cruise through them.
//!
//! What it follows (SOURCES.md has each source):
//! - A band is many males after one female. Before it goes up, the groupers boom: a low pulse of about
//!   44 ms at about 103 Hz, alone or in a series of up to five, each a little higher (Jublier et al. 2020).
//!   Then the band shoots up "like fireworks", the pair's spawning lasts under a second, and the eggs and
//!   milt hang as a cloud (Ballesta, National Geographic 2018).
//! - Spawning falls on the outgoing tide, the water carrying the eggs out of the pass to sea (Jublier et
//!   al.); the current turns every six hours.
//! - The sharks hunt in packs; "a single shark is too clumsy to catch even a somnolent grouper", and most
//!   attacks fail: the groupers are too fast (Ballesta).
//!
//! Drawn, not measured: how high a band rises here (a few metres, made more for the phone), how often, how
//! many fish are shown (a few hundred of some 17,000), and the odds of a catch.

/// The rules, as the sheet's switches.
pub const RULES: [&str; 4] = [
    "Full moon",
    "Boom, then rise",
    "Hunt in packs",
    "Falling tide",
];
use crate::steer::{court, cruise, hover, rise};

pub const MOON: usize = 0;
pub const BOOM: usize = 1;
pub const PACKS: usize = 2;
pub const TIDE: usize = 3;

/// Half the width of the water the fish live in (m): what leaves one side comes in at the other.
pub const HALF: f64 = 11.0;
/// The surface above the reef's top (m): the pass is about 35 m deep at most.
pub const SURFACE: f64 = 22.0;
/// The outgoing tide's speed here (m/s, toward +x, the ocean).
const EBB: f64 = 0.5;
pub const GROUPERS: usize = 120;
pub const SHARKS: usize = 22;
const BANDS: usize = 8;
const CLOUDS: usize = 28;
const MAX_EVENTS: usize = 64;

/// What the sound hears.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a grouper's boom: which pulse of its series (0..5), how hard, where (-1..1 across)
    Boom { k: u8, vel: f32, pan: f32 },
    /// a band going up, over `secs`
    Rise { pan: f32, secs: f32 },
    /// the eggs and milt let go
    Burst { mass: f32, pan: f32 },
    /// a shark's rush
    Lunge { pan: f32 },
    /// a shark took one
    Catch { pan: f32 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Hover,
    /// in band `b`, gathering
    Court(u8),
    /// in band `b`, going up
    Rise(u8),
    /// back down after spawning, scattered: what the sharks go for
    Fall,
    Flee,
}

#[derive(Clone, Copy, Debug)]
pub struct Grouper {
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// how near the lamp it lies (0 on the film, 1 high): near fish are larger and softer
    pub z: f64,
    /// which way it faces, -1..1, eased
    pub face: f64,
    pub act: Act,
    pub timer: f64,
    /// length (m)
    pub len: f64,
    pub seed: u32,
    pub female: bool,
    /// its place in the crowd (m), wandering
    pub(crate) home: [f64; 2],
    pub tail: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Shark {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub z: f64,
    pub face: f64,
    pub len: f64,
    /// the tail's beat (radians)
    pub beat: f64,
    pub seed: u32,
    pub(crate) lane: f64,
    pub(crate) dir: f64,
    /// the grouper it is after, and until when
    target: Option<usize>,
    until: f64,
    /// 0..1, how hard it is rushing now
    pub rush: f64,
    rested: f64,
    /// a catch shaken in its jaws (s left)
    pub shake: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub p: [f64; 2],
    pub r: f64,
    pub mass: f64,
    pub age: f64,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Band {
    on: bool,
    female: usize,
    t: f64,
    booms: u8,
    next: f64,
    /// how far it goes up (m), and where it started
    up: f64,
    from: f64,
    rising: bool,
}

/// A small xorshift, so a run is the same every time.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.uniform() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.uniform()
    }
}

pub struct Pass {
    pub g: Vec<Grouper>,
    pub s: Vec<Shark>,
    pub clouds: Vec<Cloud>,
    pub school: crate::school::School,
    bands: [Band; BANDS],
    pub on: [bool; 4],
    pub events: Vec<Event>,
    /// the current (m/s along x) and a finger's push on it
    pub u: f64,
    pub push: f64,
    pub t: f64,
    next_band: f64,
    next_pack: f64,
    rng: Rng,
    /// a slow measure of the sharks' rushing, for the sound (0..1)
    pub hunting: f64,
}

fn wrap(x: f64) -> f64 {
    (x + HALF).rem_euclid(2.0 * HALF) - HALF
}

/// The shortest way from `a` to `b` across the wrap.
pub(crate) fn dx(a: f64, b: f64) -> f64 {
    wrap(b - a)
}

pub fn pan(x: f64) -> f32 {
    (x / 7.0).clamp(-1.0, 1.0) as f32
}

impl Pass {
    pub fn new(seed: u64) -> Pass {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let g = (0..GROUPERS)
            .map(|i| {
                // they hang in knots over the reef, not evenly: five here across the water
                let knot = (i % 5) as f64;
                let cx = -HALF + (knot + 0.5) * 2.0 * HALF / 5.0;
                let home = [
                    cx + rng.signed() * 1.6,
                    1.2 + 2.2 * knot.rem_euclid(3.0) + rng.signed().abs() * 2.2,
                ];
                Grouper {
                    p: home,
                    v: [0.0; 2],
                    z: rng.uniform(),
                    face: -1.0,
                    act: Act::Hover,
                    timer: 0.0,
                    len: rng.range(0.5, 0.72),
                    seed: i as u32 * 7919 + 13,
                    female: rng.uniform() < 0.3,
                    home,
                    tail: rng.range(0.0, std::f64::consts::TAU),
                }
            })
            .collect();
        let s = (0..SHARKS)
            .map(|i| {
                let lane = 0.6 + 7.5 * rng.uniform().powf(1.4);
                let dir = if rng.uniform() < 0.6 { -1.0 } else { 1.0 };
                Shark {
                    p: [rng.range(-HALF, HALF), lane],
                    v: [dir * 0.9, 0.0],
                    z: rng.uniform(),
                    face: dir,
                    len: rng.range(1.3, 1.75),
                    beat: rng.range(0.0, std::f64::consts::TAU),
                    seed: i as u32 * 104_729 + 7,
                    lane,
                    dir,
                    target: None,
                    until: 0.0,
                    rush: 0.0,
                    rested: 0.0,
                    shake: 0.0,
                }
            })
            .collect();
        let school = crate::school::School::new(&mut rng);
        Pass {
            g,
            school,
            s,
            clouds: Vec::with_capacity(CLOUDS),
            bands: [Band::default(); BANDS],
            on: [true; 4],
            events: Vec::with_capacity(MAX_EVENTS),
            u: EBB,
            push: 0.0,
            t: 0.0,
            next_band: 0.3,
            next_pack: 1.0,
            rng,
            hunting: 0.0,
        }
    }

    fn event(&mut self, e: Event) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(e);
        }
    }

    /// Runs the pass on by `dt` seconds, in steps of at most a sixtieth.
    pub fn run(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let n = (dt * 60.0).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.step(dt / n as f64);
        }
    }

    fn step(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        self.t += dt;
        let ebb = if self.on[TIDE] { EBB } else { 0.0 };
        self.push *= (-dt / 2.5).exp();
        let want = (ebb + self.push).clamp(-1.6, 1.6);
        self.u += (want - self.u) * (1.0 - (-dt / 1.2).exp());
        self.schedule(dt);
        self.bands_step(dt);
        self.groupers_step(dt);
        self.packs(dt);
        self.sharks_step(dt);
        self.clouds_step(dt);
        self.school.run(dt, self.t, &self.clouds);
    }

    /// Bands start on their own: under the full moon, one every couple of seconds somewhere in the pass.
    fn schedule(&mut self, dt: f64) {
        self.next_band -= dt;
        if self.next_band > 0.0 {
            return;
        }
        self.next_band = -1.9 * (1.0 - self.rng.uniform()).max(1e-6).ln() + 0.5;
        if !self.on[MOON] {
            // no spawning away from the full moon: now and then a lone grouper booms, and that is all
            if self.rng.uniform() < 0.35 {
                let i = (self.rng.uniform() * GROUPERS as f64) as usize % GROUPERS;
                let pan = pan(self.g[i].p[0]);
                self.event(Event::Boom {
                    k: 0,
                    vel: 0.45,
                    pan,
                });
            }
            return;
        }
        // most bands go up where the lamp is, in the middle of the strip
        let x = if self.rng.uniform() < 0.75 {
            self.rng.signed() * 3.5
        } else {
            self.rng.range(-HALF, HALF)
        };
        let y = self.rng.range(1.0, 5.0);
        if let Some(i) = self.nearest_hovering([x, y], 30.0, true) {
            self.start(i);
        }
    }

    fn nearest_hovering(&self, w: [f64; 2], reach: f64, female: bool) -> Option<usize> {
        let mut best = None;
        let mut bd = reach * reach;
        for (i, f) in self.g.iter().enumerate() {
            if f.act != Act::Hover || (female && !f.female) {
                continue;
            }
            let d = dx(w[0], f.p[0]).powi(2) + (f.p[1] - w[1]).powi(2);
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        best
    }

    /// A finger on the water at `w` (m): the grouper nearest starts a band (or, with booms off, goes up on
    /// its own; without the full moon it only booms).
    pub fn tap(&mut self, w: [f64; 2]) {
        let Some(i) = self
            .nearest_hovering(w, 4.0, true)
            .or_else(|| self.nearest_hovering(w, 4.0, false))
            .or_else(|| self.nearest_hovering(w, 40.0, false))
        else {
            return;
        };
        if !self.on[MOON] {
            let pan = pan(self.g[i].p[0]);
            self.event(Event::Boom {
                k: 0,
                vel: 0.8,
                pan,
            });
            self.g[i].v[1] += 0.6;
            return;
        }
        self.g[i].female = true;
        self.start(i);
        // the band a finger sets off spawns where the finger is: two booms, a short spurt up
        if let Some(b) = self.bands.iter().position(|b| b.on && b.female == i) {
            self.bands[b].booms = self.bands[b].booms.min(2);
            self.bands[b].up = (w[1] - self.g[i].p[1]).clamp(0.0, 2.0) + 1.0;
        }
    }

    /// Female `f` starts a band: the males nearest gather on her, booming, then all go up.
    fn start(&mut self, f: usize) {
        if !self.on[BOOM] {
            // nothing to set them off together: she goes up alone, a male or two after her at random
            self.lone(f);
            return;
        }
        let Some(b) = self.bands.iter().position(|b| !b.on) else {
            return;
        };
        let booms = 1 + (self.rng.uniform() * 4.99) as u8;
        self.bands[b] = Band {
            on: true,
            female: f,
            t: 0.0,
            booms,
            next: 0.05,
            up: self.rng.range(8.0, 13.0),
            from: self.g[f].p[1],
            rising: false,
        };
        self.g[f].act = Act::Court(b as u8);
        // her suitors: the dozen nearest males hovering
        let at = self.g[f].p;
        let want = 9 + (self.rng.uniform() * 6.0) as usize;
        for _ in 0..want {
            let Some(m) = self.nearest_male(at) else {
                break;
            };
            self.g[m].act = Act::Court(b as u8);
            self.g[m].timer = self.rng.uniform();
        }
    }

    fn nearest_male(&self, at: [f64; 2]) -> Option<usize> {
        let mut best = None;
        let mut bd = 9.0f64;
        for (i, m) in self.g.iter().enumerate() {
            if m.act == Act::Hover && !m.female {
                let d = dx(at[0], m.p[0]).powi(2) + (m.p[1] - at[1]).powi(2);
                if d < bd {
                    bd = d;
                    best = Some(i);
                }
            }
        }
        best
    }

    /// One grouper rising alone (the rule switched off): no boom, a smaller release, nobody with her.
    fn lone(&mut self, f: usize) {
        let g = &mut self.g[f];
        g.act = Act::Flee;
        g.timer = 1.1;
        g.v = [g.v[0], 3.0];
        let pan = pan(g.p[0]);
        self.event(Event::Rise { pan, secs: 1.0 });
    }

    fn bands_step(&mut self, dt: f64) {
        for b in 0..BANDS {
            if !self.bands[b].on {
                continue;
            }
            self.bands[b].t += dt;
            let band = self.bands[b];
            let f = band.female;
            if !band.rising {
                // the booms come before the rise, a third of a second apart, each a little higher
                let mut bd = band;
                bd.next -= dt;
                if bd.next <= 0.0 && bd.booms > 0 {
                    let k = band.booms;
                    bd.booms -= 1;
                    bd.next = self.rng.range(0.18, 0.45);
                    let pan = pan(self.g[f].p[0]);
                    self.event(Event::Boom {
                        k: 5 - k.min(5),
                        vel: 1.0,
                        pan,
                    });
                }
                if bd.booms == 0 && bd.t > 1.1 && bd.next < -0.12 {
                    bd.rising = true;
                    bd.t = 0.0;
                    bd.from = self.g[f].p[1];
                    let pan = pan(self.g[f].p[0]);
                    self.event(Event::Rise { pan, secs: 1.6 });
                    self.set_band(b, Act::Rise(b as u8));
                }
                self.bands[b] = bd;
            } else if self.g[f].p[1] > band.from + band.up || band.t > 4.0 {
                self.release(b);
            }
        }
    }

    fn set_band(&mut self, b: usize, act: Act) {
        for g in &mut self.g {
            if matches!(g.act, Act::Court(x) | Act::Rise(x) if x as usize == b) {
                g.act = act;
            }
        }
    }

    /// At the top: the pair spawns, the cloud hangs where they were, and they all turn back down.
    fn release(&mut self, b: usize) {
        let f = self.bands[b].female;
        let at = self.g[f].p;
        let mut n = 0.0;
        for g in &mut self.g {
            if matches!(g.act, Act::Court(x) | Act::Rise(x) if x as usize == b) {
                n += 1.0;
                g.act = Act::Fall;
                g.timer = 2.5;
                g.v[1] = -1.4;
            }
        }
        self.bands[b].on = false;
        // the fish near the release scatter from the burst (the fusiliers come straight back for it)
        for g in &mut self.g {
            let d = [dx(at[0], g.p[0]), g.p[1] - at[1]];
            let dist = d[0].hypot(d[1]);
            if g.act == Act::Hover && dist < 3.5 && dist > 1e-3 {
                let push = 3.0 * (1.0 - dist / 3.5);
                g.v = [g.v[0] + d[0] / dist * push, g.v[1] + d[1] / dist * push];
            }
        }
        self.school.scatter(at);
        let mass = 0.35 + 0.08 * n;
        self.cloud(at, mass);
        self.event(Event::Burst {
            mass: mass as f32,
            pan: pan(at[0]),
        });
        // the sharks see the fray: a pack makes for it soon
        self.next_pack = self.next_pack.min(0.4);
    }

    fn cloud(&mut self, at: [f64; 2], mass: f64) {
        if self.clouds.len() >= CLOUDS {
            self.clouds.remove(0);
        }
        let seed = (self.rng.uniform() * 1e9) as u32;
        self.clouds.push(Cloud {
            p: at,
            r: 0.4,
            mass,
            age: 0.0,
            seed,
        });
    }

    fn groupers_step(&mut self, dt: f64) {
        let u = self.u;
        let t = self.t;
        let mut lone_done = Vec::new();
        for i in 0..self.g.len() {
            let g = self.g[i];
            let (acc, face) = match g.act {
                Act::Hover => hover(&g, u, t),
                Act::Court(b) => {
                    let f = self.g[self.bands[b as usize].female];
                    court(&g, &f, i == self.bands[b as usize].female, t)
                }
                Act::Rise(b) => {
                    let f = self.g[self.bands[b as usize].female];
                    rise(&g, &f, i == self.bands[b as usize].female)
                }
                Act::Fall | Act::Flee => ([0.0, -0.4], g.face),
            };
            let g = &mut self.g[i];
            g.v[0] += acc[0] * dt;
            g.v[1] += acc[1] * dt;
            let drag = match g.act {
                Act::Rise(_) | Act::Flee => 0.6,
                _ => 1.6,
            };
            g.v[0] *= (-drag * dt).exp();
            g.v[1] *= (-drag * dt).exp();
            g.p[0] = wrap(g.p[0] + (g.v[0] + 0.15 * u) * dt);
            g.p[1] = (g.p[1] + g.v[1] * dt).clamp(0.25, SURFACE - 1.0);
            let speed = (g.v[0] * g.v[0] + g.v[1] * g.v[1]).sqrt();
            g.tail += dt * (3.0 + 9.0 * speed);
            g.face += (face - g.face) * (1.0 - (-dt * 3.0).exp());
            if matches!(g.act, Act::Fall | Act::Flee) {
                g.timer -= dt;
                if g.timer <= 0.0 {
                    if g.act == Act::Flee && g.v[1] > 1.0 {
                        lone_done.push(i);
                    }
                    g.act = Act::Hover;
                    g.home = [g.p[0], g.home[1]];
                }
            }
        }
        for i in lone_done {
            let at = self.g[i].p;
            self.cloud(at, 0.22);
            self.event(Event::Burst {
                mass: 0.2,
                pan: pan(at[0]),
            });
        }
    }

    /// The sharks pick who to go for: with packs, several at once on one grouper scattered from a band;
    /// without, each its own, and never quite fast enough.
    fn packs(&mut self, dt: f64) {
        self.next_pack -= dt;
        if self.next_pack > 0.0 {
            return;
        }
        self.next_pack = self.rng.range(0.9, 2.2);
        let Some(prey) = self.prey() else {
            return;
        };
        let at = self.g[prey].p;
        let want = if self.on[PACKS] {
            3 + (self.rng.uniform() * 5.0) as usize
        } else {
            1
        };
        let mut taken = 0;
        let reach = if self.on[PACKS] { 8.0 } else { 3.5 };
        for _ in 0..want {
            let mut best = None;
            let mut bd = reach * reach;
            for (j, s) in self.s.iter().enumerate() {
                if s.target.is_some() || s.rested > self.t {
                    continue;
                }
                let d = dx(at[0], s.p[0]).powi(2) + (s.p[1] - at[1]).powi(2);
                if d < bd {
                    bd = d;
                    best = Some(j);
                }
            }
            let Some(j) = best else { break };
            self.s[j].target = Some(prey);
            self.s[j].until = self.t + 2.6;
            taken += 1;
        }
        if taken > 0 {
            self.event(Event::Lunge { pan: pan(at[0]) });
        }
    }

    /// The likeliest prey: one coming back down from a band, else any grouper not deep in the crowd.
    fn prey(&mut self) -> Option<usize> {
        let start = (self.rng.uniform() * GROUPERS as f64) as usize;
        let n = self.g.len();
        (0..n)
            .map(|k| (start + k) % n)
            .find(|&i| self.g[i].act == Act::Fall)
            .or_else(|| {
                (0..n)
                    .map(|k| (start + k) % n)
                    .find(|&i| self.g[i].act == Act::Hover && self.g[i].p[1] > 3.0)
            })
    }

    fn sharks_step(&mut self, dt: f64) {
        let mut rushing = 0.0;
        for j in 0..self.s.len() {
            let target = self.s[j].target.filter(|_| self.t < self.s[j].until);
            let acc = match target {
                Some(i) => self.chase(j, i),
                None => {
                    self.s[j].target = None;
                    cruise(&self.s[j], self.t)
                }
            };
            // sharks keep a body's length apart, so a pack is sharks, not one mass
            let me = self.s[j].p;
            let mut away = [0.0, 0.0];
            for (k, o) in self.s.iter().enumerate() {
                let d = [dx(o.p[0], me[0]), me[1] - o.p[1]];
                let dist = d[0].hypot(d[1]);
                if k != j && dist < 1.8 && dist > 1e-3 {
                    let f = 2.5 * (1.8 - dist) / dist;
                    away = [away[0] + d[0] * f, away[1] + d[1] * f];
                }
            }
            let acc = [acc[0] + away[0], acc[1] + away[1]];
            let s = &mut self.s[j];
            s.v[0] += acc[0] * dt;
            s.v[1] += acc[1] * dt;
            let drag = if target.is_some() { 0.9 } else { 0.7 };
            s.v[0] *= (-drag * dt).exp();
            s.v[1] *= (-drag * dt).exp();
            s.p[0] = wrap(s.p[0] + s.v[0] * dt);
            s.p[1] = (s.p[1] + s.v[1] * dt).clamp(0.3, SURFACE - 2.0);
            let speed = s.v[0].hypot(s.v[1]);
            s.rush += ((speed / 3.0).min(1.0) - s.rush) * (1.0 - (-dt * 4.0).exp());
            s.beat += dt * (2.2 + 5.0 * s.rush);
            s.shake = (s.shake - dt).max(0.0);
            if s.v[0].abs() > 0.08 {
                s.face += (s.v[0].signum() - s.face) * (1.0 - (-dt * 2.5).exp());
            }
            rushing += s.rush;
        }
        let level = (rushing / SHARKS as f64 * 3.0).min(1.0);
        self.hunting += (level - self.hunting) * (1.0 - (-dt * 3.0).exp());
    }

    /// Shark `j` goes for grouper `i`: a rush, the grouper darts, and now and then a pack corners one.
    fn chase(&mut self, j: usize, i: usize) -> [f64; 2] {
        let s = self.s[j];
        let g = self.g[i];
        let d = [dx(s.p[0], g.p[0]), g.p[1] - s.p[1]];
        let dist = d[0].hypot(d[1]).max(1e-3);
        if dist < 1.6 && g.act != Act::Flee {
            // the grouper darts away, down toward the reef, faster than the shark
            let gg = &mut self.g[i];
            gg.act = Act::Flee;
            gg.timer = 0.9;
            gg.v = [-d[0] / dist * 4.5, -2.0 - d[1].abs()];
        }
        if dist < 0.55 {
            let near = self.s.iter().filter(|o| o.target == Some(i)).count();
            // alone a shark is too clumsy; a pack round it sometimes corners one
            let odds = if self.on[PACKS] && near >= 3 {
                0.05
            } else {
                0.0
            };
            if self.rng.uniform() < odds {
                self.caught(j, i);
            }
        }
        let k = 2.8 / dist;
        [d[0] * k - 0.2 * s.v[0], d[1] * k - 0.2 * s.v[1]]
    }

    fn caught(&mut self, j: usize, i: usize) {
        let at = self.g[i].p;
        self.event(Event::Catch { pan: pan(at[0]) });
        for s in &mut self.s {
            if s.target == Some(i) {
                s.target = None;
                s.rested = self.t + 3.0;
            }
        }
        self.s[j].shake = 1.2;
        // another grouper comes in from the lagoon's side, so the crowd stays the crowd
        let g = &mut self.g[i];
        g.p = [-HALF, g.home[1]];
        g.home[0] = -HALF;
        g.act = Act::Hover;
        g.v = [0.0; 2];
    }

    fn clouds_step(&mut self, dt: f64) {
        let u = self.u;
        for c in &mut self.clouds {
            c.age += dt;
            c.p[0] += u * dt;
            c.p[1] += 0.06 * dt;
            c.r += dt * 2.2 / (1.0 + 2.5 * c.age);
            c.mass *= (-dt / 4.5).exp();
        }
        self.clouds
            .retain(|c| c.age < 9.0 && c.p[0].abs() < HALF + 6.0 && c.mass > 0.03);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_go_up_and_spawn() {
        let mut p = Pass::new(1);
        for _ in 0..600 {
            p.run(1.0 / 60.0);
        }
        assert!(!p.clouds.is_empty(), "no cloud after ten seconds");
        assert!(p.g.iter().all(|g| g.p[0].is_finite() && g.p[1].is_finite()));
    }

    #[test]
    fn no_moon_no_spawn() {
        let mut p = Pass::new(2);
        p.on[MOON] = false;
        for _ in 0..600 {
            p.run(1.0 / 60.0);
        }
        assert!(p.clouds.is_empty());
    }
}
