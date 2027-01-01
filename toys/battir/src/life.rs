//! What lives in the valley besides the water, and what a finger sets going anywhere it touches: birds
//! out of the olives and swifts over the village, a covey of chukar partridges flushed off the dry
//! terraces, olives shaken down, a door opened and a lamp lit, smoke from a bread oven, a light in the
//! watchtower, black goats on the terraces, rings on the pool, the measuring stick read, and the train
//! along the valley floor, as the Jaffa–Jerusalem line has run below Battir since 1892 (SOURCES.md).
//! All in the slide's fractions (scene.rs).

use crate::scene;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Chirp(f32),
    Flush(f32),
    Rustle(f32),
    Olive(f32),
    Door(f32),
    Whistle,
    Bleat(f32),
    Plunk(f32),
    Stick,
    Call(f32),
}

pub struct Bird {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
    /// 0 a swift, 1 a chukar (round, low, whirring then gliding), 2 a sparrow out of a tree
    pub kind: u8,
    pub phase: f32,
}

pub struct Mote {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
    /// 0 an olive falling, 1 smoke, 2 a ring on water, 3 dust
    pub kind: u8,
}

pub struct Goat {
    pub p: [f32; 2],
    pub dir: f32,
    pub hop: f32,
    pub rest: f32,
    pub terrace: usize,
}

pub struct Train {
    pub x: f32,
    pub dir: f32,
    pub puff: f32,
}

pub struct Life {
    pub birds: Vec<Bird>,
    pub motes: Vec<Mote>,
    pub goats: Vec<Goat>,
    pub train: Option<Train>,
    pub next_train: f32,
    /// each olive's shaking (scene::olives order), each house's lamp and door
    pub shake: Vec<f32>,
    pub lamps: Vec<bool>,
    pub doors: Vec<f32>,
    pub tower_lamp: bool,
    pub tower_wave: f32,
    pub stick: f32,
    pub sounds: Vec<Sound>,
    olives: Vec<scene::Olive>,
    houses: Vec<scene::House>,
    rng: u32,
}

const MOST_BIRDS: usize = 60;
const MOST_MOTES: usize = 160;

fn pan(u: f32) -> f32 {
    (u * 2.0 - 1.0).clamp(-1.0, 1.0)
}

impl Life {
    pub fn new() -> Life {
        let olives = scene::olives();
        let houses = scene::houses();
        let mut l = Life {
            birds: Vec::with_capacity(MOST_BIRDS),
            motes: Vec::with_capacity(MOST_MOTES),
            goats: Vec::new(),
            train: None,
            next_train: 26.0,
            shake: vec![0.0; olives.len()],
            lamps: Vec::new(),
            doors: vec![0.0; houses.len()],
            tower_lamp: false,
            tower_wave: 0.0,
            stick: 0.0,
            sounds: Vec::new(),
            olives,
            houses,
            rng: 0x6a09_e667,
        };
        l.lamps = (0..l.houses.len()).map(|i| i % 3 != 1).collect();
        for (i, &(u, t)) in [(0.12, 4usize), (0.17, 4), (0.86, 6), (0.62, 5)]
            .iter()
            .enumerate()
        {
            let v = scene::riser(t as f32, u) + scene::wall(t as f32) + 0.03;
            l.goats.push(Goat {
                p: [u, v],
                dir: if i % 2 == 0 { 1.0 } else { -1.0 },
                hop: 0.0,
                rest: 1.0 + i as f32,
                terrace: t,
            });
        }
        l
    }

    pub fn olives(&self) -> &[scene::Olive] {
        &self.olives
    }

    pub fn houses(&self) -> &[scene::House] {
        &self.houses
    }

    fn rnd(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 16_777_216.0
    }

    fn bird(&mut self, p: [f32; 2], v: [f32; 2], kind: u8) {
        if self.birds.len() < MOST_BIRDS {
            let phase = self.rnd();
            self.birds.push(Bird {
                p,
                v,
                age: 0.0,
                kind,
                phase,
            });
        }
    }

    pub fn mote(&mut self, p: [f32; 2], v: [f32; 2], kind: u8) {
        if self.motes.len() < MOST_MOTES {
            self.motes.push(Mote {
                p,
                v,
                age: 0.0,
                kind,
            });
        }
    }

    /// The olive under q, if any (its index): within its crown.
    pub fn olive_at(&self, q: [f32; 2], aspect: f32) -> Option<usize> {
        let mut best = None;
        let mut near = f32::MAX;
        for (i, o) in self.olives.iter().enumerate() {
            let c = [o.at[0], o.at[1] - 0.022 * o.size];
            let d = (q[0] - c[0]).hypot((q[1] - c[1]) * aspect);
            if d < 0.05 * o.size && d < near {
                near = d;
                best = Some(i);
            }
        }
        best
    }

    /// The house under q, if any.
    pub fn house_at(&self, q: [f32; 2]) -> Option<usize> {
        self.houses
            .iter()
            .enumerate()
            .rev()
            .find(|(_, h)| {
                q[0] >= h.r[0] - 0.01
                    && q[0] <= h.r[2] + 0.01
                    && q[1] >= h.r[1] - 0.02
                    && q[1] <= h.r[3] + 0.01
            })
            .map(|(i, _)| i)
    }

    pub fn shake_olive(&mut self, i: usize) {
        let o = self.olives[i];
        self.shake[i] = 1.0;
        self.sounds.push(Sound::Rustle(pan(o.at[0])));
        let n = 3 + (self.rnd() * 4.0) as usize;
        for _ in 0..n {
            let p = [
                o.at[0] + (self.rnd() - 0.5) * 0.06 * o.size,
                o.at[1] - 0.03 * o.size * self.rnd(),
            ];
            self.mote(p, [0.0, 0.0], 0);
        }
        self.sounds.push(Sound::Olive(pan(o.at[0])));
        // the sparrows in it go
        if self.rnd() < 0.8 {
            let k = 2 + (self.rnd() * 3.0) as usize;
            for _ in 0..k {
                let v = [(self.rnd() - 0.5) * 0.5, -0.25 - 0.2 * self.rnd()];
                self.bird([o.at[0], o.at[1] - 0.03 * o.size], v, 2);
            }
            self.sounds.push(Sound::Chirp(pan(o.at[0])));
        }
    }

    /// A house touched: its door opens a while; at night its lamp goes on or off; by day its oven smokes.
    pub fn house(&mut self, i: usize, night: bool) {
        let h = self.houses[i];
        self.doors[i] = 2.5;
        self.sounds.push(Sound::Door(pan(h.r[0])));
        if night {
            self.lamps[i] = !self.lamps[i];
        } else {
            for j in 0..7 {
                let p = [h.r[2] - 0.01, h.r[1] - 0.004 * j as f32];
                let v = [0.01 + 0.012 * self.rnd(), -0.035 - 0.015 * self.rnd()];
                self.mote(p, v, 1);
            }
            // the doves on its roof go up at the door's bang, and circle off
            let n = 2 + (self.rnd() * 3.0) as usize;
            for _ in 0..n {
                let v = [(self.rnd() - 0.5) * 0.4, -0.2 - 0.15 * self.rnd()];
                self.bird([(h.r[0] + h.r[2]) * 0.5, h.r[1] - 0.005], v, 2);
            }
            self.sounds.push(Sound::Chirp(pan(h.r[0])));
        }
    }

    pub fn swifts(&mut self, q: [f32; 2]) {
        let n = 5 + (self.rnd() * 4.0) as usize;
        let dir = if q[0] < 0.5 { 1.0 } else { -1.0 };
        for _ in 0..n {
            let p = [
                q[0] + (self.rnd() - 0.5) * 0.08,
                q[1] + (self.rnd() - 0.5) * 0.04,
            ];
            let v = [dir * (0.35 + 0.25 * self.rnd()), (self.rnd() - 0.6) * 0.12];
            self.bird(p, v, 0);
        }
        self.sounds.push(Sound::Chirp(pan(q[0])));
    }

    /// A touch on the dry ground: a covey of chukars bursts up from it and glides off downhill.
    pub fn flush(&mut self, q: [f32; 2]) {
        let n = 4 + (self.rnd() * 4.0) as usize;
        let dir = if self.rnd() < 0.5 { 1.0 } else { -1.0 };
        for _ in 0..n {
            let p = [
                q[0] + (self.rnd() - 0.5) * 0.05,
                q[1] + (self.rnd() - 0.5) * 0.015,
            ];
            let v = [dir * (0.18 + 0.18 * self.rnd()), -0.16 - 0.1 * self.rnd()];
            self.bird(p, v, 1);
        }
        for _ in 0..3 {
            let v = [(self.rnd() - 0.5) * 0.03, -0.01];
            self.mote(q, v, 3);
        }
        self.sounds.push(Sound::Flush(pan(q[0])));
    }

    pub fn ring(&mut self, q: [f32; 2]) {
        self.mote(q, [0.0, 0.0], 2);
        self.sounds.push(Sound::Plunk(pan(q[0])));
    }

    pub fn read_stick(&mut self) {
        self.stick = 2.4;
        self.sounds.push(Sound::Stick);
    }

    pub fn tower(&mut self, night: bool) {
        self.tower_wave = 2.4;
        if night {
            self.tower_lamp = !self.tower_lamp;
        }
        self.sounds.push(Sound::Call(pan(scene::TOWER.0)));
    }

    /// The goat nearest q, if one is close, jumps and turns; else None.
    pub fn goat_at(&mut self, q: [f32; 2], aspect: f32) -> bool {
        let hit = self
            .goats
            .iter_mut()
            .find(|g| (g.p[0] - q[0]).hypot((g.p[1] - q[1]) * aspect) < 0.04);
        if let Some(g) = hit {
            g.hop = 1.0;
            g.dir = -g.dir;
            g.rest = 0.0;
            let p = pan(g.p[0]);
            self.sounds.push(Sound::Bleat(p));
            true
        } else {
            false
        }
    }

    /// The train, called: it comes now (or, if one is passing, whistles).
    pub fn call_train(&mut self) {
        if self.train.is_none() {
            let dir = if self.rnd() < 0.5 { 1.0 } else { -1.0 };
            self.train = Some(Train {
                x: if dir > 0.0 { -0.05 } else { 1.05 },
                dir,
                puff: 0.0,
            });
        }
        self.sounds.push(Sound::Whistle);
    }

    pub fn step(&mut self, dt: f32, wind: f32) {
        self.next_train -= dt;
        if self.next_train <= 0.0 {
            self.next_train = 55.0 + 30.0 * self.rnd();
            self.call_train();
        }
        self.trains(dt);
        self.fly(dt);
        self.drift(dt, wind);
        self.graze(dt);
        for s in &mut self.shake {
            *s = (*s - dt * 1.4).max(0.0);
        }
        for d in &mut self.doors {
            *d = (*d - dt).max(0.0);
        }
        self.tower_wave = (self.tower_wave - dt).max(0.0);
        self.stick = (self.stick - dt).max(0.0);
    }

    fn trains(&mut self, dt: f32) {
        let mut puffs = Vec::new();
        if let Some(t) = &mut self.train {
            t.x += t.dir * dt * 0.13;
            t.puff -= dt;
            if t.puff <= 0.0 {
                t.puff = 0.45;
                // the chimney, at the engine's front
                puffs.push([t.x, scene::RAIL - 0.032]);
            }
            if t.x < -0.8 || t.x > 1.8 {
                self.train = None;
            }
        }
        for p in puffs {
            let v = [0.004, -0.02 - 0.01 * self.rnd()];
            self.mote(p, v, 1);
        }
    }

    fn fly(&mut self, dt: f32) {
        for b in &mut self.birds {
            b.age += dt;
            match b.kind {
                // swifts: fast, sweeping, curving with their own swing
                0 => {
                    let turn = (b.age * 2.4 + b.phase * 6.0).sin() * 0.9;
                    let (s, c) = (turn * dt).sin_cos();
                    b.v = [b.v[0] * c - b.v[1] * s, b.v[0] * s + b.v[1] * c];
                }
                // chukars: a burst of whirring up, then a long glide down the slope
                1 => {
                    if b.age > 0.6 {
                        b.v[1] += dt * 0.3;
                        b.v[1] = b.v[1].min(0.12);
                    }
                }
                _ => {
                    b.v[1] += dt * 0.1;
                }
            }
            b.p[0] += b.v[0] * dt;
            b.p[1] += b.v[1] * dt;
        }
        self.birds.retain(|b| {
            b.age < 9.0 && b.p[0] > -0.2 && b.p[0] < 1.2 && b.p[1] > -0.1 && b.p[1] < 1.05
        });
    }

    fn drift(&mut self, dt: f32, wind: f32) {
        for m in &mut self.motes {
            m.age += dt;
            match m.kind {
                0 => {
                    m.v[1] += dt * 0.9;
                }
                1 => {
                    m.v[0] += dt * wind * 0.02;
                }
                _ => {}
            }
            m.p[0] += m.v[0] * dt;
            m.p[1] += m.v[1] * dt;
        }
        self.motes.retain(|m| match m.kind {
            0 => m.age < 0.5,
            1 => m.age < 4.0,
            2 => m.age < 1.6,
            _ => m.age < 1.0,
        });
    }

    fn graze(&mut self, dt: f32) {
        for i in 0..self.goats.len() {
            let r = self.rnd();
            let g = &mut self.goats[i];
            g.hop = (g.hop - dt * 2.5).max(0.0);
            g.rest -= dt;
            if g.rest < 0.0 {
                // a few steps along the terrace, then graze again
                g.p[0] += g.dir * dt * 0.012 * (1.0 + 4.0 * g.hop);
                if g.rest < -2.0 - 3.0 * r {
                    g.rest = 2.0 + 4.0 * r;
                    if r < 0.3 {
                        g.dir = -g.dir;
                    }
                }
            }
            if g.p[0] < 0.04 || g.p[0] > 0.96 {
                g.dir = if g.p[0] < 0.5 { 1.0 } else { -1.0 };
                g.p[0] = g.p[0].clamp(0.04, 0.96);
            }
            let t = g.terrace as f32;
            g.p[1] = scene::riser(t, g.p[0])
                + scene::wall(t)
                + 0.3 * (scene::riser(t + 1.0, g.p[0]) - scene::riser(t, g.p[0]));
        }
    }
}

impl Default for Life {
    fn default() -> Self {
        Life::new()
    }
}
