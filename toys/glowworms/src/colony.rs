//! The colony: Arachnocampa luminosa larvae on the grotto's ceiling, each in its silk nest with a curtain of
//! sticky threads (snares) hanging below it, beaded with droplets, and the midges that hatch from the stream and
//! fly up to the lights. The rules (SOURCES.md says which are measured and which are this toy's reading):
//!
//! - A hungrier larva glows brighter; one that has just eaten dims.
//! - A midge flies toward the brightest light it sees (the lights are a lure, like stars to a moth) and, if it
//!   meets a snare on the way, sticks; the larva hauls the thread up, prey and all, and eats.
//! - A disturbance (a noise, a vibration) makes larvae dim, the nearest most, and they relight slowly, each in
//!   its own time.
//!
//! Time is compressed: a real larva takes minutes to dim and up to an hour to relight; here seconds.

use crate::cave::{add, inside, len, mul, norm, sub, V3};

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = ["Hunger makes light", "Disturbance dims", "Snares"];
pub const HUNGER: usize = 0;
pub const DISTURB: usize = 1;
pub const SNARES: usize = 2;

/// A larva goes from fed to starving in about this long (s; days in life).
const HUNGRY_S: f32 = 80.0;
/// A larva's light follows its hunger with this time constant (s).
const GLOW_TAU: f32 = 1.4;
/// A disturbed larva darkens with this time constant (s; minutes in life)...
const DARKEN_TAU: f32 = 0.4;
/// ...and relights with this one, after a wait of its own (s).
const RELIGHT_TAU: f32 = 7.0;
/// A disturbance spreads over the ceiling at this pace (m/s; drawn, so it can be seen to spread).
const WAVE_SPEED: f32 = 3.2;
/// How far one is felt (m).
const WAVE_REACH: f32 = 11.0;
/// A caught midge is hauled up this fast (m/s).
const HAUL_SPEED: f32 = 0.028;
/// A shortened snare grows back this fast (m/s).
const REGROW: f32 = 0.006;
/// The most midges in the air at once.
pub const MIDGES: usize = 160;
/// The grid the larvae are filed in (m a cell) and its extent.
const GRID_M: f32 = 0.5;
const GRID_X0: f32 = -8.0;
const GRID_Z0: f32 = -9.0;
const GRID_W: usize = 32;
const GRID_H: usize = 86;

pub struct Rng(pub u32);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

pub struct Larva {
    /// where its light is on the rock
    pub p: V3,
    pub hunger: f32,
    /// its light now (0..1), hunger and disturbance together
    pub glow: f32,
    /// its light as hunger alone would set it
    lure: f32,
    /// how far a disturbance has dimmed it (1: not at all)
    pub dim: f32,
    dim_target: f32,
    relight_at: f32,
    /// its snares: `threads[first..first + count]`
    pub first: u32,
    pub count: u16,
    pub longest: f32,
}

pub struct Thread {
    pub larva: u32,
    /// its whole length and its length now (shorter while it is being hauled in), m
    pub full: f32,
    pub len: f32,
    /// where it hangs from, beside the larva (x, z offset, m)
    pub off: [f32; 2],
    /// its own sway, and how hard it is shaking (a struggling midge)
    pub phase: f32,
    pub shake: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Flying,
    /// stuck on a thread, `at` metres below its top; struggling until `free_s` runs out, then hauled
    Caught {
        thread: u32,
        at: f32,
        struggle: f32,
    },
}

pub struct Midge {
    pub p: V3,
    pub v: V3,
    target: u32,
    retarget: f32,
    pub age: f32,
    pub state: State,
}

struct Wave {
    at: V3,
    t0: f32,
    reached: f32,
    strength: f32,
}

/// What the colony did this step that can be heard.
#[derive(Default)]
pub struct Heard {
    /// larvae that began to darken
    pub dimmed: Vec<V3>,
    /// a midge stuck, a catch hauled home and eaten
    pub caught: Vec<V3>,
    pub eaten: Vec<V3>,
}

pub struct Colony {
    pub larvae: Vec<Larva>,
    pub threads: Vec<Thread>,
    pub midges: Vec<Midge>,
    waves: Vec<Wave>,
    grid: Vec<Vec<u32>>,
    pub on: [bool; 3],
    pub heard: Heard,
    rng: Rng,
}

fn cell_of(p: V3) -> Option<usize> {
    let gx = ((p[0] - GRID_X0) / GRID_M).floor();
    let gz = ((p[2] - GRID_Z0) / GRID_M).floor();
    if gx >= 0.0 && gz >= 0.0 && (gx as usize) < GRID_W && (gz as usize) < GRID_H {
        Some(gz as usize * GRID_W + gx as usize)
    } else {
        None
    }
}

impl Colony {
    /// A colony on the given places (`projector.rs` chooses them), its hunger varied, its snares hung.
    pub fn new(places: &[V3], seed: u32) -> Colony {
        let mut rng = Rng(seed | 1);
        let mut larvae = Vec::with_capacity(places.len());
        let mut threads = Vec::new();
        let mut grid = vec![Vec::new(); GRID_W * GRID_H];
        for (i, &p) in places.iter().enumerate() {
            // deeper in, where the air is stiller, the snares hang longer (SOURCES.md)
            let deep = ((p[2] + 2.0) / 22.0).clamp(0.0, 1.0);
            let count = 5 + (rng.unit() * 9.0) as u16;
            let first = threads.len() as u32;
            let mut longest = 0.0f32;
            for _ in 0..count {
                let full = rng.range(0.03, 0.10) + rng.unit().powi(2) * (0.12 + 0.26 * deep);
                longest = longest.max(full);
                threads.push(Thread {
                    larva: i as u32,
                    full,
                    len: full,
                    off: [rng.range(-0.035, 0.035), rng.range(-0.035, 0.035)],
                    phase: rng.range(0.0, std::f32::consts::TAU),
                    shake: 0.0,
                });
            }
            let hunger = rng.unit().powf(0.7);
            larvae.push(Larva {
                p,
                hunger,
                glow: 0.2 + 0.8 * hunger,
                lure: 0.2 + 0.8 * hunger,
                dim: 1.0,
                dim_target: 1.0,
                relight_at: 0.0,
                first,
                count,
                longest,
            });
            if let Some(c) = cell_of(p) {
                grid[c].push(i as u32);
            }
        }
        Colony {
            larvae,
            threads,
            midges: Vec::with_capacity(MIDGES),
            waves: Vec::new(),
            grid,
            on: [true; 3],
            heard: Heard::default(),
            rng,
        }
    }

    /// The light a larva would show, fed or hungry, if nothing disturbed it.
    fn lure(&self, l: &Larva) -> f32 {
        if self.on[HUNGER] {
            0.12 + 0.88 * l.hunger.powf(1.3)
        } else {
            0.55
        }
    }

    /// A noise or a knock at `at`, as hard as `strength` (0..1): it spreads over the ceiling and the larvae it
    /// reaches dim.
    pub fn disturb(&mut self, at: V3, strength: f32, t: f32) {
        if !self.on[DISTURB] || !at.iter().all(|v| v.is_finite()) {
            return;
        }
        if self.waves.len() >= 6 {
            self.waves.remove(0);
        }
        self.waves.push(Wave {
            at,
            t0: t,
            reached: 0.0,
            strength: strength.clamp(0.0, 1.0),
        });
    }

    /// A midge hatched from the water at `at`, flying off along `v`.
    pub fn hatch(&mut self, at: V3, v: V3) {
        if self.midges.len() >= MIDGES || !at.iter().chain(v.iter()).all(|x| x.is_finite()) {
            return;
        }
        let target = self.choose(at, u32::MAX);
        self.midges.push(Midge {
            p: [at[0], at[1].max(0.04), at[2]],
            v,
            target,
            retarget: 0.3 + self.rng.unit() * 0.4,
            age: 0.0,
            state: State::Flying,
        });
    }

    /// A midge already on larva `i`'s longest snare, most of the way down, struggling.
    pub fn caught_on(&mut self, i: usize) {
        let Some(l) = self.larvae.get(i) else { return };
        let (first, count) = (l.first as usize, l.count as usize);
        let Some(k) = (first..first + count)
            .max_by(|&a, &b| self.threads[a].full.total_cmp(&self.threads[b].full))
        else {
            return;
        };
        let th = &self.threads[k];
        let at = th.full * 0.8;
        let p = add(l.p, [th.off[0], -at, th.off[1]]);
        self.midges.push(Midge {
            p,
            v: [0.0; 3],
            target: i as u32,
            retarget: 1.0,
            age: 0.0,
            state: State::Caught {
                thread: k as u32,
                at,
                struggle: 1.2,
            },
        });
    }

    /// The brightest light a midge at `p` can see among a few it glances at (the larva it already flies to
    /// counts too).
    fn choose(&mut self, p: V3, current: u32) -> u32 {
        let mut best = (current, -1.0f32);
        if let Some(l) = self.larvae.get(current as usize) {
            let d = sub(l.p, p);
            best.1 = l.glow / (crate::cave::dot(d, d) + 0.3);
        }
        for _ in 0..18 {
            let q = add(
                p,
                [self.rng.range(-4.0, 4.0), 0.0, self.rng.range(-4.0, 4.0)],
            );
            let Some(c) = cell_of(q) else { continue };
            let n = self.grid[c].len();
            if n == 0 {
                continue;
            }
            let i = self.grid[c][((self.rng.unit() * n as f32) as usize).min(n - 1)];
            let l = &self.larvae[i as usize];
            let d = sub(l.p, p);
            let w = l.glow / (crate::cave::dot(d, d) + 0.3);
            if w > best.1 {
                best = (i, w);
            }
        }
        best.0
    }

    pub fn step(&mut self, dt: f32, t: f32) {
        self.heard.dimmed.clear();
        self.heard.caught.clear();
        self.heard.eaten.clear();
        self.spread(t);
        for i in 0..self.larvae.len() {
            let lure = self.lure(&self.larvae[i]);
            let l = &mut self.larvae[i];
            l.hunger = (l.hunger + dt / HUNGRY_S).min(1.0);
            if l.dim_target < 1.0 && t >= l.relight_at {
                l.dim_target = 1.0;
            }
            let tau = if l.dim_target < l.dim {
                DARKEN_TAU
            } else {
                RELIGHT_TAU
            };
            l.dim += (l.dim_target - l.dim) * (1.0 - (-dt / tau).exp());
            l.lure += (lure - l.lure) * (1.0 - (-dt / GLOW_TAU).exp());
            l.glow = l.lure * l.dim;
        }
        for th in &mut self.threads {
            th.shake *= (-dt * 2.5).exp();
            if th.len < th.full {
                th.len = (th.len + REGROW * dt).min(th.full);
            }
        }
        self.fly(dt);
    }

    /// The disturbances spread: each larva a front passes this step starts to darken.
    fn spread(&mut self, t: f32) {
        let mut waves = std::mem::take(&mut self.waves);
        for w in &mut waves {
            let r = ((t - w.t0) * WAVE_SPEED).min(WAVE_REACH);
            let (r0, r1) = (w.reached, r);
            if r1 <= r0 {
                continue;
            }
            for l in &mut self.larvae {
                let d = len(sub(l.p, w.at));
                if d < r0 || d >= r1 {
                    continue;
                }
                let s = w.strength * (-d / 8.0).exp();
                let target = 1.0 - s * 0.98;
                if target < l.dim_target - 0.05 {
                    l.dim_target = target;
                    let wait = 1.2 + self.rng.unit() * 5.0 + d * 0.25;
                    l.relight_at = t + wait;
                    if s > 0.3 && self.heard.dimmed.len() < 96 {
                        self.heard.dimmed.push(l.p);
                    }
                }
            }
            w.reached = r1;
        }
        waves.retain(|w| w.reached < WAVE_REACH);
        self.waves = waves;
    }

    /// The disturbances' fronts now: (centre, radius, strength), for the zoomer's rings.
    pub fn fronts(&self, t: f32) -> Vec<(V3, f32, f32)> {
        self.waves
            .iter()
            .map(|w| {
                let r = (t - w.t0) * WAVE_SPEED;
                (w.at, r, w.strength * (1.0 - r / WAVE_REACH).max(0.0))
            })
            .collect()
    }

    fn fly(&mut self, dt: f32) {
        let mut midges = std::mem::take(&mut self.midges);
        midges.retain_mut(|m| self.fly_one(m, dt));
        self.midges = midges;
    }

    /// One midge's step; false when it is gone (eaten, or tired out).
    fn fly_one(&mut self, m: &mut Midge, dt: f32) -> bool {
        m.age += dt;
        match m.state {
            State::Caught {
                thread,
                at,
                struggle,
            } => self.haul(m, thread, at, struggle, dt),
            State::Flying => {
                m.retarget -= dt;
                if m.retarget <= 0.0 {
                    m.target = self.choose(m.p, m.target);
                    m.retarget = 0.35 + self.rng.unit() * 0.5;
                }
                let Some(l) = self.larvae.get(m.target as usize) else {
                    return false;
                };
                // flutter up under the light
                let aim = add(l.p, [0.0, -0.06 - l.longest * 0.5, 0.0]);
                let to = sub(aim, m.p);
                let want = mul(norm(to), 0.75_f32.min(len(to) * 2.5 + 0.12));
                let k = 1.0 - (-dt * 2.2).exp();
                let j = [
                    self.rng.range(-1.0, 1.0),
                    self.rng.range(-1.0, 1.0),
                    self.rng.range(-1.0, 1.0),
                ];
                m.v = add(add(m.v, mul(sub(want, m.v), k)), mul(j, dt * 3.0));
                m.p = add(m.p, mul(m.v, dt));
                if m.p[1] < 0.04 {
                    m.p[1] = 0.04;
                    m.v[1] = m.v[1].abs();
                }
                if inside(m.p) > -0.02 {
                    m.v = mul(m.v, -0.5);
                    m.p = add(m.p, mul(m.v, dt * 2.0));
                }
                if self.on[SNARES] {
                    self.stick(m, dt);
                }
                m.age < 40.0 && m.p.iter().all(|v| v.is_finite())
            }
        }
    }

    /// A flying midge among the snares of the larvae near it may stick to one.
    fn stick(&mut self, m: &mut Midge, dt: f32) {
        let Some(c) = cell_of(m.p) else { return };
        for &i in &self.grid[c] {
            let l = &self.larvae[i as usize];
            let below = l.p[1] - m.p[1];
            if below < 0.0 || below > l.longest {
                continue;
            }
            for k in l.first..l.first + l.count as u32 {
                let th = &self.threads[k as usize];
                if below > th.len {
                    continue;
                }
                let dx = m.p[0] - (l.p[0] + th.off[0]);
                let dz = m.p[2] - (l.p[2] + th.off[1]);
                let d2 = dx * dx + dz * dz;
                if d2 < 0.025 * 0.025 || (d2 < 0.07 * 0.07 && self.rng.unit() < dt * 6.0) {
                    m.state = State::Caught {
                        thread: k,
                        at: below,
                        struggle: 1.5 + self.rng.unit() * 2.0,
                    };
                    m.v = [0.0; 3];
                    self.threads[k as usize].shake = 1.0;
                    self.heard.caught.push(m.p);
                    return;
                }
            }
        }
    }

    /// A caught midge struggles, then is hauled up its thread, the thread shortening under it; at the top the
    /// larva eats, and is fed.
    fn haul(&mut self, m: &mut Midge, thread: u32, at: f32, struggle: f32, dt: f32) -> bool {
        let Some(th) = self.threads.get_mut(thread as usize) else {
            return false;
        };
        let l = &mut self.larvae[th.larva as usize];
        if !self.on[SNARES] {
            // no snare to hold it: it drops free and flies off
            m.state = State::Flying;
            return true;
        }
        let (at, struggle) = if struggle > 0.0 {
            th.shake = th.shake.max(0.6);
            (at, struggle - dt)
        } else {
            (at - HAUL_SPEED * dt, 0.0)
        };
        th.len = th.len.min(at.max(0.0) + 0.004);
        m.p = add(l.p, [th.off[0], -at.max(0.0), th.off[1]]);
        if at <= 0.0 {
            l.hunger = (l.hunger - 0.8).max(0.0);
            self.heard.eaten.push(l.p);
            return false;
        }
        m.state = State::Caught {
            thread,
            at,
            struggle,
        };
        true
    }

    /// The colony's light, on average (0..1).
    pub fn all_light(&self) -> f32 {
        self.larvae.iter().map(|l| l.glow).sum::<f32>() / self.larvae.len().max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colony() -> Colony {
        let places: Vec<V3> = (0..400)
            .map(|i| {
                let a = i as f32 * 0.37;
                [a.sin() * 2.0, 3.0, 2.0 + (i % 40) as f32 * 0.2]
            })
            .collect();
        Colony::new(&places, 7)
    }

    #[test]
    fn hungry_glows_brighter_and_eating_dims() {
        let mut c = colony();
        c.larvae[0].hunger = 1.0;
        c.larvae[1].hunger = 0.0;
        for i in 0..60 {
            c.step(0.1, i as f32 * 0.1);
        }
        assert!(c.larvae[0].glow > c.larvae[1].glow + 0.3);
        c.on[HUNGER] = false;
        for i in 0..60 {
            c.step(0.1, 6.0 + i as f32 * 0.1);
        }
        assert!((c.larvae[0].glow - c.larvae[1].glow).abs() < 0.05);
    }

    #[test]
    fn a_noise_dims_then_they_relight() {
        let mut c = colony();
        let p = c.larvae[10].p;
        let before = c.larvae[10].glow;
        c.disturb(p, 1.0, 0.0);
        for i in 1..30 {
            c.step(0.1, i as f32 * 0.1);
        }
        assert!(c.larvae[10].glow < before * 0.4);
        for i in 30..600 {
            c.step(0.1, i as f32 * 0.1);
        }
        assert!(c.larvae[10].dim > 0.9);
    }

    #[test]
    fn caught_midges_are_hauled_and_eaten() {
        let mut c = colony();
        c.larvae[5].hunger = 1.0;
        c.caught_on(5);
        let mut eaten = false;
        for i in 0..400 {
            c.step(0.05, i as f32 * 0.05);
            eaten |= !c.heard.eaten.is_empty();
        }
        assert!(eaten);
        assert!(c.larvae[5].hunger < 0.6);
    }

    #[test]
    fn many_midges_and_huge_steps_stay_finite() {
        let mut c = colony();
        for i in 0..500 {
            c.hatch([0.0, 0.1, 2.0 + (i % 9) as f32], [0.0, 0.5, 0.0]);
        }
        assert!(c.midges.len() <= MIDGES);
        for i in 0..50 {
            c.step(if i % 7 == 0 { 0.1 } else { 0.016 }, i as f32);
        }
        for m in &c.midges {
            assert!(m.p.iter().all(|v| v.is_finite()));
        }
    }
}
