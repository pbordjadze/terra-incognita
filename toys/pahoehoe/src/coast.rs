//! The coast: the sea along the foot of the screen, its black sand, the swell coming in, and what happens
//! where lava meets it. A toe that runs into the sea is quenched: it boils the water into a plume of steam
//! and acid haze (laze) that the trade wind carries off along the coast, and shatters into glassy fragments
//! that pile up as black sand and as the loose rubble a lava delta is built on. The delta grows out over the
//! water on that rubble, and every so often a slice of it slumps into the sea in a burst of steam (USGS HVO,
//! the Kamokuna ocean entry, 2016–17; `SOURCES.md`).

use crate::flow::{norm, temperature, Event, Toe, CLOCK};

/// Shore bins across the screen.
const BINS: usize = 48;
const MAX_STEAM: usize = 220;
const MAX_GRAINS: usize = 140;
/// The trade wind (from the east-northeast) carries the plume this way, points a second (the screen's
/// left is west, its foot the sea to the south).
pub const WIND: [f32; 2] = [-24.0, 4.0];
/// The swell's period, seconds.
const SWELL_S: f32 = 7.5;

#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub r: f32,
    pub a: f32,
    pub age: f32,
    pub life: f32,
}

/// A glassy fragment thrown out where lava meets the water: hot at first, then a grain of black sand.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
    pub r: f32,
}

pub struct Coast {
    pub w: f32,
    pub h: f32,
    /// the shore's line where the toy opened (y, points), a bin each
    pub shore0: Vec<f32>,
    /// the shore now: further out where the delta has grown
    pub shore: Vec<f32>,
    /// black sand piled along the shore, points wide
    pub sand: Vec<f32>,
    /// how long each bin has stood out past its first line
    built: Vec<f32>,
    pub steam: Vec<Puff>,
    pub grains: Vec<Grain>,
    /// splashes where the finger touched the sea: (at, age)
    pub rings: Vec<([f32; 2], f32)>,
    /// the swell's phase, 0..1 from far out to breaking
    pub swell: f32,
    seed: u32,
}

impl Coast {
    pub fn new(w: f32, h: f32, seed: u32) -> Coast {
        let mut c = Coast {
            w,
            h,
            shore0: vec![0.0; BINS],
            shore: vec![0.0; BINS],
            sand: vec![0.0; BINS],
            built: vec![0.0; BINS],
            steam: Vec::with_capacity(MAX_STEAM),
            grains: Vec::with_capacity(MAX_GRAINS),
            rings: Vec::new(),
            swell: 0.3,
            seed: seed | 1,
        };
        let base = h * 0.84;
        let (p1, p2) = (c.rand() * 6.0, c.rand() * 6.0);
        for i in 0..BINS {
            let u = i as f32 / (BINS - 1) as f32;
            let y = base + (u * 5.1 + p1).sin() * h * 0.018 + (u * 13.7 + p2).sin() * h * 0.007;
            c.shore0[i] = y;
            c.shore[i] = y;
            c.sand[i] = 5.0 + 6.0 * c.rand();
        }
        c
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn bins(&self) -> usize {
        BINS
    }
    pub fn bin_w(&self) -> f32 {
        self.w / (BINS - 1) as f32
    }
    fn bin(&self, x: f32) -> usize {
        ((x / self.bin_w()).round().max(0.0) as usize).min(BINS - 1)
    }
    /// The shore's y at `x`, between bins.
    pub fn shore_at(&self, x: f32) -> f32 {
        let f = (x / self.bin_w()).clamp(0.0, (BINS - 1) as f32);
        let i = (f as usize).min(BINS - 2);
        let u = f - i as f32;
        self.shore[i] * (1.0 - u) + self.shore[i + 1] * u
    }
    /// The shore at bin `i`, smoothed over its neighbours (the swell's line doesn't follow every notch).
    pub fn smooth_shore(&self, i: usize) -> f32 {
        let (a, b) = (i.saturating_sub(3), (i + 3).min(BINS - 1));
        let s: f32 = self.shore[a..=b].iter().sum();
        s / (b - a + 1) as f32
    }
    pub fn in_sea(&self, p: [f32; 2]) -> bool {
        p[1] > self.shore_at(p[0]) + 2.0
    }

    /// Steam from `p`: `amount` puffs' worth (0..), `size` their scale.
    pub fn puff(&mut self, p: [f32; 2], amount: f32, size: f32) {
        let n = (amount * 3.0).ceil() as usize;
        for _ in 0..n {
            if self.steam.len() >= MAX_STEAM {
                self.steam.remove(0);
            }
            let (a, b, c) = (self.rand(), self.rand(), self.rand());
            self.steam.push(Puff {
                p: [p[0] + (a - 0.5) * 8.0, p[1] + (b - 0.5) * 6.0],
                v: [(c - 0.5) * 12.0, -9.0 - 9.0 * a],
                r: (6.0 + 6.0 * b) * size,
                a: 0.16 + 0.18 * c,
                age: 0.0,
                life: 4.5 + 4.5 * a,
            });
        }
    }

    fn shatter(&mut self, p: [f32; 2], n: usize) {
        for _ in 0..n {
            if self.grains.len() >= MAX_GRAINS {
                self.grains.remove(0);
            }
            let (a, s, r) = (
                self.rand() * std::f32::consts::TAU,
                self.rand(),
                self.rand(),
            );
            let sp = 20.0 + 70.0 * s;
            self.grains.push(Grain {
                p,
                v: [a.cos() * sp, a.sin() * sp * 0.8],
                age: 0.0,
                r: 0.8 + 1.4 * r,
            });
        }
    }

    pub fn splash(&mut self, p: [f32; 2]) {
        if self.rings.len() >= 12 {
            self.rings.remove(0);
        }
        self.rings.push((p, 0.0));
    }

    /// A step: toes at the sea quench, steam and fragments fly, the delta grows, the swell comes in.
    pub fn step(&mut self, dt: f32, toes: &mut [Toe], sea: bool, t: f32, events: &mut Vec<Event>) {
        self.swell = (self.swell + dt / SWELL_S).fract();
        for r in self.rings.iter_mut() {
            r.1 += dt;
        }
        self.rings.retain(|r| r.1 < 1.6);
        for toe in toes.iter_mut() {
            let tip_sea = self.in_sea(toe.tip);
            if !tip_sea && !toe.in_sea {
                continue;
            }
            let heat =
                ((temperature(toe.ages(t, true)[2] * CLOCK) - 600.0) / 550.0).clamp(0.0, 1.0);
            if !sea {
                // no quench: it runs on into the water as on land, and the water takes no notice
                continue;
            }
            if tip_sea && !toe.in_sea {
                toe.in_sea = true;
                events.push(Event::Sizzle {
                    x: (toe.tip[0] / self.w).clamp(0.0, 1.0),
                    heat: 0.9,
                });
                // the first touch of the sea: a burst
                self.puff(toe.tip, 1.6, 1.3);
            }
            // the sea chills it many times faster than air, and it stops soon
            toe.chill += dt * 6.0;
            if toe.growing() && toe.chill > 3.0 {
                toe.stalled = Some(t);
            }
            if heat > 0.05 && toe.steamed < 14.0 {
                toe.steamed += dt;
                if self.rand() < dt * 5.0 * heat {
                    self.puff(toe.tip, 0.6 + heat, 1.0 + 0.5 * heat);
                }
                if self.rand() < dt * 6.0 * heat {
                    let n = 2 + (self.rand() * 4.0) as usize;
                    self.shatter(toe.tip, n);
                }
            }
            // the delta: rubble builds to sea level and the shore moves out over it
            let i = self.bin(toe.tip[0]);
            let reach = toe.tip[1] + toe.r * 0.6;
            for j in i.saturating_sub(2)..=(i + 2).min(BINS - 1) {
                let k = 1.0 / (1.0 + (j as f32 - i as f32).abs());
                let to = reach - (1.0 - k) * toe.r * 1.5;
                if to > self.shore[j] {
                    self.shore[j] += (to - self.shore[j]) * k * (dt * 2.0).min(1.0);
                }
            }
        }
        self.drift(dt);
    }

    fn drift(&mut self, dt: f32) {
        for p in self.steam.iter_mut() {
            p.age += dt;
            let k = (p.age / 1.0).min(1.0);
            p.p[0] += (p.v[0] * (1.0 - k) + WIND[0] * k) * dt;
            p.p[1] += (p.v[1] * (1.0 - k) + WIND[1] * k) * dt;
            p.v[1] *= 1.0 - dt * 0.5;
            p.r += dt * (2.5 + p.r * 0.1);
        }
        self.steam.retain(|p| p.age < p.life && p.p[0] > -80.0);
        let mut landed = Vec::new();
        for g in self.grains.iter_mut() {
            g.age += dt;
            g.p[0] += g.v[0] * dt;
            g.p[1] += g.v[1] * dt;
            g.v[0] *= 1.0 - dt * 3.0;
            g.v[1] *= 1.0 - dt * 3.0;
            if g.age > 0.9 {
                landed.push(g.p[0]);
            }
        }
        self.grains.retain(|g| g.age <= 0.9);
        for x in landed {
            let i = self.bin(x);
            self.sand[i] = (self.sand[i] + 0.4).min(26.0);
        }
        // the sea works the sand off again, slowly
        for s in self.sand.iter_mut() {
            *s = (*s - dt * 0.05).max(4.0);
        }
        for i in 0..BINS {
            if self.shore[i] > self.shore0[i] + 6.0 {
                self.built[i] += dt;
            } else {
                self.built[i] = 0.0;
            }
        }
    }

    /// A delta that has stood out a while slumps: a slice of it falls into the sea, toes and all, in a
    /// burst of steam and fragments.
    pub fn collapse_into(&mut self, toes: &mut Vec<Toe>, t: f32) -> Option<f32> {
        let (mut best, mut out) = (0, 0.0);
        for i in 0..BINS {
            let o = (self.shore[i] - self.shore0[i]) * self.built[i].min(30.0);
            if o > out {
                out = o;
                best = i;
            }
        }
        // well built out (tens of points for many seconds): a chance a second
        if out < 600.0 || self.rand() > (out - 600.0) / 30000.0 {
            return None;
        }
        let span = 2 + (self.rand() * 3.0) as usize;
        let (a, b) = (best.saturating_sub(span), (best + span).min(BINS - 1));
        let (x0, x1) = (a as f32 * self.bin_w(), b as f32 * self.bin_w());
        for i in a..=b {
            let back = self.shore0[i] + (self.shore[i] - self.shore0[i]) * 0.15;
            let mid = [i as f32 * self.bin_w(), (self.shore[i] + back) * 0.5];
            self.shore[i] = back;
            self.built[i] = 0.0;
            self.puff(mid, 1.6, 1.6);
            self.shatter(mid, 3);
        }
        toes.retain(|toe| {
            let gone = toe.tip[0] > x0 - 4.0 && toe.tip[0] < x1 + 4.0 && self.in_sea(toe.root);
            !gone
        });
        let _ = t;
        Some((x0 + x1) * 0.5)
    }

    /// The swell's line now: how far out from the shore it is (points) and how strong (0..1).
    pub fn swell_line(&self) -> (f32, f32) {
        let u = self.swell;
        let out = (1.0 - u) * self.h * 0.16;
        (out, (u * 3.0).min(1.0) * (1.0 - u).powf(0.5))
    }

    pub fn wind_dir(&self) -> [f32; 2] {
        norm(WIND)
    }
}
