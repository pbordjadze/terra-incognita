//! The flock on the water (metres on the lake: `x` right, `z` away from the shore). Lesser flamingos do
//! two things here. Most wade and feed, heads down, sweeping their upside-down bills through the surface
//! for Arthrospira. Some gather into a group and march: necks stretched up, heads flagging from side to
//! side as they call, walking together in step "as if on a conveyor belt", the whole group crossing the
//! water, halting and turning about as one, now and then taking in a feeder or leaving one behind.
//!
//! The marchers keep loose staggered ranks (a place each, `slot`), a body and a half apart, so each one's
//! neck and stride can be followed; the ranks are laid along the shore, nearest first.
//!
//! The rules (each can be switched off, `RULES`):
//! - together: a marcher keeps its place in the ranks and walks the group's way; setting off after a halt,
//!   the front goes first and the rest follow as their neighbours go;
//! - in step: each marcher's stride is nudged toward its neighbours' (phase coupling, as Kuramoto's
//!   oscillators), so their legs swing as one; halted, they stand;
//! - flagging: heads flag in bouts that spread through the group, and each turn of a head is a call.
//!
//! A finger on the water is someone wading in: birds near it step aside and the group flows round it.

use std::f32::consts::{PI, TAU};

pub const RULES: [&str; 3] = ["Keep together", "Keep in step", "Flag heads as they call"];
pub const TOGETHER: usize = 0;
pub const STEP: usize = 1;
pub const FLAG: usize = 2;

/// The ranks, nearest first (birds in each; fives and fours, so each rank stands in the gaps of the next).
const RANKS: [usize; 4] = [5, 4, 5, 4];
const MARCHERS: usize = 18;
pub const BIRDS: usize = 64;
/// Places apart along the march and between ranks (m).
const ALONG: f32 = 0.85;
const ACROSS: f32 = 0.6;
/// A body's width apart (m), between a marcher and a feeder (m), the reach of a neighbour (m).
const SPACE: f32 = 0.42;
const APART: f32 = 0.75;
const NEAR: f32 = 1.9;
/// Marching pace (m/s) and steps a second.
const MARCH: f32 = 0.55;
const STRIDE_HZ: f32 = 1.9;
/// How far a wading finger pushes (m).
const WADE: f32 = 1.5;
/// How far beyond the near water the feeders keep (m), leaving the marchers the foreground.
const FEED_OFF: f32 = 1.2;
/// No place: a feeder's slot.
const NONE: u8 = u8::MAX;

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
    /// its place in the ranks (NONE feeding)
    slot: u8,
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
    fn mid(&self) -> f32 {
        (self.z0 + self.z1) * 0.5
    }
    /// How far across the group's middle walks before it halts and turns about (m).
    fn reach(&self, z: f32) -> f32 {
        (self.spread * z * 0.85).max(0.3)
    }
}

/// A place in the ranks: (along the march, across it: + further out), its rank, and who draws it there.
fn place(slot: usize) -> ([f32; 2], usize) {
    let mut s = slot;
    for (r, &n) in RANKS.iter().enumerate() {
        if s < n {
            let along = (s as f32 - (n as f32 - 1.0) * 0.5) * ALONG;
            // not a parade: each a little off its mark
            let h = (slot as u32).wrapping_mul(2_654_435_761);
            let jx = ((h >> 8) & 255) as f32 / 255.0 - 0.5;
            let jz = ((h >> 16) & 255) as f32 / 255.0 - 0.5;
            let across = (r as f32 - (RANKS.len() as f32 - 1.0) * 0.5) * ACROSS;
            return ([along + 0.18 * jx, across + 0.12 * jz], r);
        }
        s -= n;
    }
    ([0.0, 0.0], 0)
}

/// The nearest rank is drawn in pen (nothing stands in front of it); the rest in brush and wash, alternately.
fn manner(slot: usize) -> u8 {
    match place(slot).1 {
        0 => 2,
        r => ((slot + r) % 2) as u8,
    }
}

pub struct Flock {
    pub birds: Vec<Bird>,
    pub on: [bool; 3],
    /// the ranks' middle (m) and the group's heading
    anchor: [f32; 2],
    heading: f32,
    /// walking (else halted), how far under way (0..1, eased), time since setting off, to the next change
    walking: bool,
    pub going: f32,
    since: f32,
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
        let z = bounds.mid();
        // the group comes on from the left, walking right, a little out from the shore
        let anchor = [-bounds.reach(z) * 1.25, z];
        let heading = 0.06;
        let mut birds = Vec::with_capacity(BIRDS);
        for i in 0..BIRDS {
            let march = i < MARCHERS;
            let p = if march {
                let o = Self::offset(place(i).0, heading);
                [anchor[0] + o[0], anchor[1] + o[1]]
            } else {
                // feeders spread over the water beyond the group, a few to its sides
                let z = bounds.z1 + FEED_OFF + rng.unit().powf(1.3) * 8.0;
                [rng.signed() * bounds.spread * z * 1.05, z]
            };
            let v = if march {
                [MARCH * heading.cos(), MARCH * heading.sin()]
            } else {
                [0.0, 0.0]
            };
            birds.push(Bird {
                p,
                v,
                heading: if march { heading } else { rng.unit() * TAU },
                step: rng.unit() * 0.6,
                hz: STRIDE_HZ * (0.88 + 0.24 * rng.unit()),
                flag: if march { 0.8 } else { 0.0 },
                yaw: 0.0,
                flag_ph: rng.unit() * 0.8,
                mode: if march { Mode::March } else { Mode::Feed },
                slot: if march { i as u8 } else { NONE },
                up: if march { 1.0 } else { 0.0 },
                salute: 0.0,
                wander: rng.signed(),
                sweep: rng.unit() * TAU,
                kind: if march {
                    manner(i)
                } else {
                    (rng.unit() * 2.0) as u8 % 2
                },
                size: 0.9 + 0.2 * rng.unit(),
                seed: (rng.unit() * 1e6) as u32,
            });
        }
        Flock {
            birds,
            on: [true; 3],
            anchor,
            heading,
            walking: true,
            going: 1.0,
            since: 10.0,
            // the first crossing goes the whole way
            timer: 60.0,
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

    /// A place's offset from the ranks' middle (m) for a heading: the ranks lie along the shore whichever
    /// way the group walks, so turning about, everyone turns where they stand.
    fn offset(q: [f32; 2], heading: f32) -> [f32; 2] {
        let (s, c) = heading.sin_cos();
        let u = if c >= 0.0 { [c, s] } else { [-c, -s] };
        [q[0] * u[0] - q[1] * u[1], q[0] * u[1] + q[1] * u[0]]
    }

    fn target(&self, slot: u8) -> [f32; 2] {
        let o = Self::offset(place(slot as usize).0, self.heading);
        [self.anchor[0] + o[0], self.anchor[1] + o[1]]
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

    /// Sets off `right` or left, slanting back toward the middle distance.
    fn set_off(&mut self, right: bool) {
        let z = self.anchor[1];
        let toward = (self.bounds.mid() - z).signum();
        let slant = toward * (0.05 + 0.2 * self.rng.unit());
        self.heading = if right { slant } else { PI - slant };
        self.walking = true;
        self.since = 0.0;
        self.timer = 2.5 + self.rng.unit() * 3.0;
        self.bout = self.bout.max(0.8);
        self.bout_t = 2.5;
    }

    /// The group's own clock: it crosses the water, halts at the far side and turns about; now and then
    /// it halts on the way and sets off again; bouts of flagging come and go.
    fn lead(&mut self, dt: f32) {
        let dir = [self.heading.cos(), self.heading.sin()];
        let reach = self.bounds.reach(self.anchor[1]);
        let far = self.anchor[0] * dir[0].signum() > reach;
        self.timer -= dt;
        self.since += dt;
        if self.walking {
            if far || (self.timer <= 0.0 && self.rng.unit() < 0.4) {
                self.walking = false;
                self.timer = 1.0 + self.rng.unit() * 0.9;
            } else if self.timer <= 0.0 {
                self.set_off(dir[0] > 0.0);
            }
        } else if self.timer <= 0.0 {
            // from the far side, about; on the way, mostly on (and sometimes back)
            let about = far || self.rng.unit() < 0.25;
            self.set_off((dir[0] > 0.0) != about);
        }
        let aim = if self.walking { 1.0 } else { 0.0 };
        self.going += (aim - self.going) * (2.5 * dt).min(1.0);
        if self.on[TOGETHER] {
            let s = MARCH * self.going;
            self.anchor[0] += s * dir[0] * dt;
            self.anchor[1] += s * dir[1] * dt;
        } else if let Some(c) = self.centre() {
            // with no group to keep, the ranks are wherever the birds are
            self.anchor = c;
        }
        let m = self.bounds.mid();
        self.anchor[1] = self.anchor[1].clamp(m - 0.45, m + 0.45);
        let edge = self.bounds.reach(self.anchor[1]) * 1.3;
        self.anchor[0] = self.anchor[0].clamp(-edge, edge);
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
        self.mix(dt);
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

    /// Marchers and feeders trade places: one pushed far from its place, or now and then one at random,
    /// drops out to feed; a feeder near an empty place takes it. The nearest rank keeps its own.
    fn mix(&mut self, dt: f32) {
        self.marching = self.birds.iter().filter(|b| b.mode == Mode::March).count();
        if !self.on[TOGETHER] {
            return;
        }
        let r = self.rng.unit();
        let i = (self.rng.unit() * self.birds.len() as f32) as usize % self.birds.len();
        let b = self.birds[i];
        match b.mode {
            Mode::March => {
                let t = self.target(b.slot);
                let off = len([b.p[0] - t[0], b.p[1] - t[1]]);
                let pen = manner(b.slot as usize) == 2;
                if !pen && (off > 2.5 || r < 0.004 * dt * self.birds.len() as f32) {
                    let b = &mut self.birds[i];
                    b.mode = Mode::Feed;
                    b.slot = NONE;
                }
            }
            Mode::Feed if b.kind != 2 => {
                let taken = |s: usize| self.birds.iter().any(|o| o.slot as usize == s);
                let Some(s) = (0..MARCHERS).find(|&s| !taken(s) && manner(s) != 2) else {
                    return;
                };
                let t = self.target(s as u8);
                if len([b.p[0] - t[0], b.p[1] - t[1]]) < 3.5 && r < 0.5 {
                    let b = &mut self.birds[i];
                    b.mode = Mode::March;
                    b.slot = s as u8;
                    b.kind = manner(s);
                    b.flag = 0.6;
                }
            }
            Mode::Feed => {}
        }
    }

    fn forces(&self, acc: &mut [[f32; 2]], dstep: &mut [f32], dflag: &mut [f32]) {
        let together = self.on[TOGETHER];
        for (i, a) in self.birds.iter().enumerate() {
            let mut f = [0.0, 0.0];
            let mut k = 0.0;
            let mut ph = 0.0;
            let mut fl = 0.0;
            for (j, b) in self.birds.iter().enumerate() {
                let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
                let r = len(d);
                if i == j || r > NEAR || r < 1e-5 {
                    continue;
                }
                // marchers keep a body's width; feeders keep further off a marcher
                let room = if a.mode == b.mode { SPACE } else { APART };
                if r < room {
                    let push = (room - r) / r * 7.0;
                    f[0] -= d[0] * push;
                    f[1] -= d[1] * push;
                }
                if a.mode == Mode::March && b.mode == Mode::March {
                    ph += (b.step - a.step).sin();
                    fl += b.flag - a.flag;
                    k += 1.0;
                }
            }
            let shy = self.bounds.z1 + FEED_OFF - a.p[1];
            if a.mode == Mode::Feed && shy > 0.0 {
                f[1] += shy * 1.5;
            }
            if a.mode == Mode::March && together && a.slot != NONE {
                // to its place in the ranks
                let t = self.target(a.slot);
                f[0] += (t[0] - a.p[0]) * 2.2;
                f[1] += (t[1] - a.p[1]) * 2.2;
            }
            if k > 0.0 {
                dstep[i] = ph / k;
                dflag[i] = fl / k;
            }
            if let Some(w) = self.wader {
                let d = [a.p[0] - w[0], a.p[1] - w[1]];
                let r = len(d).max(0.05);
                if r < WADE {
                    let push = 10.0 * (WADE - r) / WADE / r;
                    f[0] += d[0] * push;
                    f[1] += d[1] * push;
                }
            }
            acc[i] = f;
        }
    }

    /// How far under way a marcher is: setting off, the front goes first and the rest follow.
    fn under_way(&self, b: &Bird) -> f32 {
        if !self.walking || b.slot == NONE {
            return self.going;
        }
        let q = place(b.slot as usize).0;
        let ahead = q[0] * self.heading.cos().signum() / (ALONG * 2.0);
        let lag = 0.45 * (1.0 - ahead.clamp(-1.0, 1.0));
        self.going * ((self.since - lag) / 0.35).clamp(0.0, 1.0)
    }

    /// What a bird wants to do on its own: a marcher the group's way, a feeder its slow wander.
    fn wish(&self, b: &Bird) -> [f32; 2] {
        match b.mode {
            Mode::March if self.on[TOGETHER] => {
                let s = MARCH * self.under_way(b);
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

    /// How fast a bird's stride turns over (a share of its pace): in step, a marcher walks when the group
    /// does and stands when it halts (finishing the stride it is in, so both feet are down).
    fn striding(&self, b: &Bird, walking: f32) -> f32 {
        match b.mode {
            Mode::March if self.on[STEP] => {
                // all stride together (the ones not yet off marking time), so the ripple of setting
                // off never puts anyone out of step
                let w = if self.on[TOGETHER] {
                    self.going
                } else {
                    walking
                };
                let mid_stride = b.step.rem_euclid(PI) > 0.2;
                if w < 0.25 && mid_stride {
                    0.6
                } else {
                    w
                }
            }
            Mode::March => walking.max(0.55),
            Mode::Feed => walking.min(1.0),
        }
    }

    fn integrate(&mut self, dt: f32, acc: &[[f32; 2]], dstep: &[f32], dflag: &[f32]) {
        let in_step = self.on[STEP];
        let flagging = self.on[FLAG];
        let bout = self.bout;
        let t = self.t;
        let mut calls = 0;
        for i in 0..self.birds.len() {
            let want = self.wish(&self.birds[i]);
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
            let b = self.birds[i];
            let moving = self.striding(&b, (s / MARCH).clamp(0.0, 1.3));
            let b = &mut self.birds[i];
            // the stride: its own pace, pulled toward its neighbours' when in step
            let pace = match b.mode {
                Mode::March if in_step => STRIDE_HZ,
                Mode::March => b.hz,
                Mode::Feed => 0.6 * b.hz,
            };
            let k = if in_step && moving > 0.0 { 5.0 } else { 0.0 };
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

    /// The marchers' order (how in step) and a step heard each time their mean stride crosses a footfall
    /// while the group walks.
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
        // two footfalls a stride (left and right); none heard standing
        let walking = self.going > 0.3 || !self.on[STEP] || !self.on[TOGETHER];
        if walking && (2.0 * mean).sin().signum() != (2.0 * self.last_mean).sin().signum() {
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
        assert!(f.marching > 14, "{}", f.marching);
        assert!(f.order > 0.8, "order {}", f.order);
        // it walks out to the view's sides before turning about, but no further, and keeps to the near water
        let c = f.centre().unwrap();
        let b = bounds();
        assert!(c[1] > b.z0 && c[1] < b.z1, "{c:?}");
        assert!(c[0].abs() < b.spread * c[1] * 1.5, "{c:?}");
    }

    #[test]
    fn the_group_crosses_and_turns_about() {
        let mut f = Flock::new(bounds(), 5);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let mut turns = 0;
        let mut right = f.heading.cos() > 0.0;
        for _ in 0..60 * 30 {
            f.step(1.0 / 60.0);
            lo = lo.min(f.anchor[0]);
            hi = hi.max(f.anchor[0]);
            if (f.heading.cos() > 0.0) != right {
                right = !right;
                turns += 1;
            }
        }
        assert!(hi - lo > 2.0, "{lo}..{hi}");
        assert!(turns >= 2, "{turns}");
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
