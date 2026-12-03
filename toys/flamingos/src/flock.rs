//! The flock on the water (metres on the lake: `x` right, `z` away from the shore). Lesser flamingos do
//! two things here. Most wade and feed, heads down, sweeping their upside-down bills through the surface
//! for Arthrospira. Some gather into a tight group and march: necks stretched up, heads flagging from side
//! to side as they call, walking together in step "as if on a conveyor belt", the whole group drifting,
//! stopping and turning as one, picking up feeders it passes and shedding a few at its edges.
//!
//! The rules (each can be switched off, `RULES`):
//! - together: a marcher steers toward its neighbours, matches their heading and keeps a body's width;
//!   the group's heading is carried by a few at its front and spreads back through the rest;
//! - in step: each marcher's stride is nudged toward its neighbours' (phase coupling, as Kuramoto's
//!   oscillators), so their legs swing as one;
//! - flagging: heads flag in bouts that spread through the group, and each turn of a head is a call.
//!
//! A finger on the water is someone wading in: birds near it step aside and the group flows round it.

use std::f32::consts::{PI, TAU};

pub const RULES: [&str; 3] = ["Keep together", "Keep in step", "Flag heads as they call"];
pub const TOGETHER: usize = 0;
pub const STEP: usize = 1;
pub const FLAG: usize = 2;

/// Birds: marching to begin with, and in all.
const MARCHERS: usize = 34;
pub const BIRDS: usize = 84;
/// The group's size it keeps near (it recruits below and sheds above).
const GROUP: usize = 40;
/// A body's width apart (m), the reach of a neighbour (m).
const SPACE: f32 = 0.46;
const NEAR: f32 = 1.9;
/// Marching pace (m/s) and steps a second.
const MARCH: f32 = 0.55;
const STRIDE_HZ: f32 = 1.9;
/// How far a wading finger pushes (m).
const WADE: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    March,
    Feed,
}

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub p: [f32; 2],
    pub v: [f32; 2],
    /// which way it faces (radians, 0 along +x)
    pub heading: f32,
    /// its stride's phase (radians) and its own pace
    pub step: f32,
    pub hz: f32,
    /// how far it is into its flagging (0..1) and its head's turn (radians, + toward the eye)
    pub flag: f32,
    pub yaw: f32,
    flag_ph: f32,
    pub mode: Mode,
    /// 0 head down feeding .. 1 neck up marching (eased)
    pub up: f32,
    /// a wing salute's time left (s)
    pub salute: f32,
    /// a feeder's wander, and its bill's sweep
    wander: f32,
    pub sweep: f32,
    /// what draws it (0 brush, 1 wash, 2 pen), its size and a seed
    pub kind: u8,
    pub size: f32,
    pub seed: u32,
}

/// A small seeded random source.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// Where the group may go: the near water, inside the view.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub z0: f32,
    pub z1: f32,
    /// half the view's width a metre away (the view widens with distance)
    pub spread: f32,
}

impl Bounds {
    pub fn inside(&self, p: [f32; 2], margin: f32) -> bool {
        p[1] > self.z0 + margin
            && p[1] < self.z1 - margin
            && p[0].abs() < self.spread * p[1] - margin
    }
    fn centre(&self) -> [f32; 2] {
        [0.0, (self.z0 + self.z1) * 0.5]
    }
}

pub struct Flock {
    pub birds: Vec<Bird>,
    pub on: [bool; 3],
    /// the group's heading, and its march (1 walking, 0 halted), the time to the next turn or halt
    heading: f32,
    pub going: f32,
    timer: f32,
    /// a flagging bout's strength (0..1) and time left
    bout: f32,
    bout_t: f32,
    pub bounds: Bounds,
    rng: Rng,
    /// the wading finger (m on the water), if any
    pub wader: Option<[f32; 2]>,
    /// what the sound hears since it last asked: calls (head turns), steps in time, startles
    pub calls: u32,
    pub stepped: u32,
    pub startled: u32,
    /// how in step the marchers are (0..1, Kuramoto's order) and how many march
    pub order: f32,
    pub marching: usize,
    last_mean: f32,
    t: f32,
    acc: Vec<[f32; 2]>,
    dstep: Vec<f32>,
    dflag: Vec<f32>,
}

fn wrap(a: f32) -> f32 {
    let a = (a + PI).rem_euclid(TAU) - PI;
    if a.is_finite() {
        a
    } else {
        0.0
    }
}

fn len(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

impl Flock {
    pub fn new(bounds: Bounds, seed: u64) -> Flock {
        let mut rng = Rng::new(seed);
        let c = bounds.centre();
        let heading = PI * 0.08;
        let mut birds = Vec::with_capacity(BIRDS);
        for i in 0..BIRDS {
            let march = i < MARCHERS;
            let p = if march {
                // a tight oval group, a little left of centre, walking right
                let a = rng.unit() * TAU;
                let r = rng.unit().sqrt();
                [
                    c[0] - 0.6 + 1.8 * r * a.cos(),
                    c[1] - 0.2 + 1.0 * r * a.sin(),
                ]
            } else {
                let z = bounds.z0 + 0.5 + rng.unit() * (bounds.z1 + 6.0 - bounds.z0);
                [rng.signed() * bounds.spread * z * 0.95, z]
            };
            birds.push(Bird {
                p,
                v: if march {
                    [MARCH * heading.cos(), MARCH * heading.sin()]
                } else {
                    [0.0, 0.0]
                },
                heading: if march { heading } else { rng.unit() * TAU },
                step: rng.unit() * 0.6,
                hz: STRIDE_HZ * (0.88 + 0.24 * rng.unit()),
                flag: if march { 0.8 } else { 0.0 },
                yaw: 0.0,
                flag_ph: rng.unit() * 0.8,
                mode: if march { Mode::March } else { Mode::Feed },
                up: if march { 1.0 } else { 0.0 },
                salute: 0.0,
                wander: rng.signed(),
                sweep: rng.unit() * TAU,
                kind: (rng.unit() * 3.0) as u8 % 3,
                size: 0.9 + 0.2 * rng.unit(),
                seed: (rng.unit() * 1e6) as u32,
            });
        }
        Flock {
            birds,
            on: [true; 3],
            heading,
            going: 1.0,
            timer: 6.0,
            bout: 1.0,
            bout_t: 3.5,
            bounds,
            rng,
            wader: None,
            calls: 0,
            stepped: 0,
            startled: 0,
            order: 1.0,
            marching: MARCHERS,
            last_mean: 0.0,
            t: 0.0,
            acc: Vec::with_capacity(BIRDS),
            dstep: Vec::with_capacity(BIRDS),
            dflag: Vec::with_capacity(BIRDS),
        }
    }

    /// The marchers' middle (m), or None with none marching.
    pub fn centre(&self) -> Option<[f32; 2]> {
        let mut c = [0.0, 0.0];
        let mut n = 0.0;
        for b in self.birds.iter().filter(|b| b.mode == Mode::March) {
            c[0] += b.p[0];
            c[1] += b.p[1];
            n += 1.0;
        }
        (n > 0.0).then(|| [c[0] / n, c[1] / n])
    }

    /// The group's own clock: walk, halt, turn as one; bouts of flagging.
    fn lead(&mut self, dt: f32) {
        self.timer -= dt;
        if self.timer <= 0.0 {
            if self.going > 0.5 && self.rng.unit() < 0.35 {
                // a halt, heads up, before setting off another way
                self.going = 0.0;
                self.timer = 1.0 + self.rng.unit() * 1.2;
            } else {
                self.going = 1.0;
                self.timer = 3.5 + self.rng.unit() * 4.0;
                // they set off mostly along the shore, turning about: across the view from the eye
                let back = if self.heading.cos() > 0.0 { PI } else { 0.0 };
                let keep = self.rng.unit() < 0.3;
                let base = if keep { PI - back } else { back };
                self.heading = wrap(base + self.rng.signed() * 0.55);
                self.bout = self.bout.max(0.8);
                self.bout_t = 2.5;
            }
        }
        // a group straying out of the near water turns back toward its middle
        if let Some(c) = self.centre() {
            if !self.bounds.inside(c, 1.6) {
                let m = self.bounds.centre();
                let home = (m[1] - c[1]).atan2(m[0] - c[0]);
                self.heading = wrap(self.heading + wrap(home - self.heading) * (1.6 * dt).min(1.0));
            }
        }
        self.bout_t -= dt;
        if self.bout_t <= 0.0 {
            // bouts come and go: a few seconds of flagging, a few of quiet marching
            if self.bout > 0.5 {
                self.bout = 0.15;
                self.bout_t = 1.5 + self.rng.unit() * 2.5;
            } else {
                self.bout = 1.0;
                self.bout_t = 2.5 + self.rng.unit() * 3.0;
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return;
        }
        self.t += dt;
        self.lead(dt);
        self.mix();
        let n = self.birds.len();
        let mut acc = std::mem::take(&mut self.acc);
        let mut dstep = std::mem::take(&mut self.dstep);
        let mut dflag = std::mem::take(&mut self.dflag);
        acc.clear();
        acc.resize(n, [0.0; 2]);
        dstep.clear();
        dstep.resize(n, 0.0);
        dflag.clear();
        dflag.resize(n, 0.0);
        self.forces(&mut acc, &mut dstep, &mut dflag);
        self.integrate(dt, &acc, &dstep, &dflag);
        (self.acc, self.dstep, self.dflag) = (acc, dstep, dflag);
        self.listen();
    }

    /// Marchers and feeders trade places: a group passing feeders takes them in, a crowded one sheds.
    fn mix(&mut self) {
        let count = self.birds.iter().filter(|b| b.mode == Mode::March).count();
        self.marching = count;
        let Some(c) = self.centre() else {
            return;
        };
        if !self.on[TOGETHER] {
            return;
        }
        let r = self.rng.unit();
        let i = (self.rng.unit() * self.birds.len() as f32) as usize % self.birds.len();
        let b = &mut self.birds[i];
        let d = len([b.p[0] - c[0], b.p[1] - c[1]]);
        match b.mode {
            Mode::Feed if count < GROUP && d < 2.6 && r < 0.5 => {
                b.mode = Mode::March;
                b.flag = 0.6;
            }
            Mode::March if count > GROUP - 8 && d > 2.2 && r < 0.03 => b.mode = Mode::Feed,
            _ => {}
        }
    }

    fn forces(&self, acc: &mut [[f32; 2]], dstep: &mut [f32], dflag: &mut [f32]) {
        let together = self.on[TOGETHER];
        let n = self.birds.len();
        for i in 0..n {
            let a = &self.birds[i];
            let mut sep = [0.0, 0.0];
            let mut coh = [0.0, 0.0];
            let mut ali = [0.0, 0.0];
            let mut k = 0.0;
            let mut ph = 0.0;
            let mut fl = 0.0;
            for (j, b) in self.birds.iter().enumerate() {
                if i == j {
                    continue;
                }
                let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
                let r = len(d);
                if r > NEAR || r < 1e-5 {
                    continue;
                }
                if r < SPACE {
                    let push = (SPACE - r) / r * 7.0;
                    sep[0] -= d[0] * push;
                    sep[1] -= d[1] * push;
                }
                if a.mode == Mode::March && b.mode == Mode::March {
                    coh[0] += d[0];
                    coh[1] += d[1];
                    ali[0] += b.v[0];
                    ali[1] += b.v[1];
                    ph += (b.step - a.step).sin();
                    fl += b.flag - a.flag;
                    k += 1.0;
                }
            }
            let mut f = sep;
            if a.mode == Mode::March && together && k > 0.0 {
                f[0] += coh[0] / k * 1.4 + (ali[0] / k - a.v[0]) * 1.8;
                f[1] += coh[1] / k * 1.4 + (ali[1] / k - a.v[1]) * 1.8;
                dflag[i] = fl / k;
            }
            if k > 0.0 {
                dstep[i] = ph / k;
            }
            if let Some(w) = self.wader {
                let d = [a.p[0] - w[0], a.p[1] - w[1]];
                let r = len(d).max(0.05);
                if r < WADE {
                    let push = 16.0 * (WADE - r) / WADE / r;
                    f[0] += d[0] * push;
                    f[1] += d[1] * push;
                }
            }
            acc[i] = f;
        }
    }

    /// What a bird wants to do on its own: a marcher the group's way (the front ones first), a feeder
    /// its slow wander.
    fn wish(&self, b: &Bird, front: f32) -> [f32; 2] {
        match b.mode {
            Mode::March if self.on[TOGETHER] => {
                // the front carries the new heading; the rest follow their neighbours (alignment)
                let lead = (0.5 + 1.2 * front).clamp(0.15, 1.0);
                let s = MARCH * self.going * lead;
                [s * self.heading.cos(), s * self.heading.sin()]
            }
            Mode::March => {
                let s = MARCH * 0.8;
                [s * b.wander.cos(), s * b.wander.sin()]
            }
            Mode::Feed => {
                let s = 0.12;
                [s * b.heading.cos(), s * b.heading.sin()]
            }
        }
    }

    fn integrate(&mut self, dt: f32, acc: &[[f32; 2]], dstep: &[f32], dflag: &[f32]) {
        let c = self.centre().unwrap_or(self.bounds.centre());
        let dir = [self.heading.cos(), self.heading.sin()];
        let in_step = self.on[STEP];
        let flagging = self.on[FLAG];
        let bout = self.bout;
        let going = self.going;
        let t = self.t;
        let mut calls = 0;
        for i in 0..self.birds.len() {
            let front = {
                let b = &self.birds[i];
                ((b.p[0] - c[0]) * dir[0] + (b.p[1] - c[1]) * dir[1]) / 1.5
            };
            let want = self.wish(&self.birds[i], front);
            let wander = self.rng.signed();
            let b = &mut self.birds[i];
            let relax = if b.mode == Mode::March { 2.2 } else { 1.2 };
            b.v[0] += ((want[0] - b.v[0]) * relax + acc[i][0]) * dt;
            b.v[1] += ((want[1] - b.v[1]) * relax + acc[i][1]) * dt;
            let s = len(b.v);
            if s > 1.6 {
                b.v = [b.v[0] / s * 1.6, b.v[1] / s * 1.6];
            }
            b.p[0] += b.v[0] * dt;
            b.p[1] += b.v[1] * dt;
            // keep to the water in view: nobody walks onto the shore or out of the picture for good
            b.p[1] = b.p[1].clamp(self.bounds.z0 - 0.3, self.bounds.z1 + 14.0);
            let edge = self.bounds.spread * b.p[1] + 1.5;
            b.p[0] = b.p[0].clamp(-edge, edge);
            if !b.p[0].is_finite() || !b.p[1].is_finite() {
                b.p = [0.0, self.bounds.z1];
                b.v = [0.0, 0.0];
            }
            // it faces the way it walks (a marcher turns quickly, a feeder idly)
            let s = len(b.v);
            if b.mode == Mode::Feed {
                b.wander = (b.wander + wander * dt * 2.0).clamp(-1.0, 1.0);
                b.heading = wrap(b.heading + b.wander * 0.5 * dt);
                b.sweep += dt * 2.6;
            } else if s > 0.08 {
                let to = b.v[1].atan2(b.v[0]);
                b.heading = wrap(b.heading + wrap(to - b.heading) * (5.0 * dt).min(1.0));
            }
            if b.mode == Mode::March && !self.on[TOGETHER] {
                b.wander = wrap(b.wander + wander * dt * 1.5);
            }
            // the stride: its own pace, pulled toward its neighbours' when in step
            let walking = (s / MARCH).clamp(0.0, 1.3);
            let pace = if b.mode == Mode::March {
                if in_step {
                    STRIDE_HZ
                } else {
                    b.hz
                }
            } else {
                0.6 * b.hz
            };
            let k = if in_step { 5.0 } else { 0.0 };
            // marchers step at the group's pace (marking time when it halts), whatever their own speed
            let moving = if b.mode == Mode::March {
                if in_step {
                    0.6 + 0.4 * going
                } else {
                    walking.max(0.55)
                }
            } else {
                walking.min(1.0)
            };
            b.step = (b.step + (TAU * pace * moving + k * dstep[i]) * dt).rem_euclid(TAU * 64.0);
            // flagging: bouts spread through the group; each turn of the head is a call
            let aim = if flagging && b.mode == Mode::March {
                bout
            } else {
                0.0
            };
            b.flag = (b.flag + ((aim - b.flag) * 1.2 + dflag[i] * 2.0) * dt).clamp(0.0, 1.0);
            let before = b.yaw;
            let rate = 2.1 + 0.3 * (b.seed % 7) as f32 / 7.0;
            b.yaw = b.flag * 1.25 * (TAU * (rate * t + b.flag_ph)).sin();
            if b.flag > 0.3 && before.signum() != b.yaw.signum() {
                calls += 1;
            }
            let up_aim = if b.mode == Mode::March { 1.0 } else { 0.0 };
            b.up += (up_aim - b.up) * (2.5 * dt).min(1.0);
            b.salute = (b.salute - dt).max(0.0);
        }
        self.calls += calls;
    }

    /// The marchers' order (how in step) and a step heard each time their mean stride crosses a footfall.
    fn listen(&mut self) {
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut n = 0.0;
        for b in self.birds.iter().filter(|b| b.mode == Mode::March) {
            sx += b.step.cos();
            sy += b.step.sin();
            n += 1.0;
        }
        if n < 1.0 {
            self.order = 0.0;
            return;
        }
        self.order = (sx * sx + sy * sy).sqrt() / n;
        let mean = sy.atan2(sx);
        // two footfalls a stride (left and right)
        if (2.0 * mean).sin().signum() != (2.0 * self.last_mean).sin().signum() {
            self.stepped += 1;
        }
        self.last_mean = mean;
    }

    /// A rule switched: without keeping together each marcher sets off its own way.
    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        if i == TOGETHER && !on {
            for b in &mut self.birds {
                b.wander = self.rng.unit() * TAU;
            }
        }
    }

    /// Someone wades in at `w` (m): the nearest birds startle, call and flash their wings.
    pub fn startle(&mut self, w: [f32; 2]) {
        let mut n = 0;
        for b in &mut self.birds {
            let d = len([b.p[0] - w[0], b.p[1] - w[1]]);
            if d < WADE * 1.2 {
                if b.salute <= 0.0 && n < 10 {
                    b.salute = 1.0 + 0.4 * ((b.seed % 5) as f32 / 5.0);
                    n += 1;
                }
                b.flag = 1.0;
            }
        }
        self.startled += n.max(1);
    }

    /// Wing salutes now and then in a flagging group.
    pub fn salutes(&mut self, dt: f32) {
        if !self.on[FLAG] {
            return;
        }
        let p = 0.35 * dt * self.bout;
        if self.rng.unit() < p {
            let i = (self.rng.unit() * self.birds.len() as f32) as usize % self.birds.len();
            let b = &mut self.birds[i];
            if b.mode == Mode::March && b.salute <= 0.0 {
                b.salute = 1.2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Bounds {
        Bounds {
            z0: 3.0,
            z1: 9.5,
            spread: 0.45,
        }
    }

    #[test]
    fn the_group_stays_together_and_in_step() {
        let mut f = Flock::new(bounds(), 3);
        for _ in 0..60 * 40 {
            f.step(1.0 / 60.0);
        }
        assert!(f.marching > 20, "{}", f.marching);
        assert!(f.order > 0.8, "order {}", f.order);
        let c = f.centre().unwrap();
        assert!(bounds().inside(c, 0.0), "{c:?}");
    }

    #[test]
    fn out_of_step_without_the_rule() {
        let mut f = Flock::new(bounds(), 4);
        f.on[STEP] = false;
        for _ in 0..60 * 20 {
            f.step(1.0 / 60.0);
        }
        assert!(f.order < 0.6, "order {}", f.order);
    }
}
