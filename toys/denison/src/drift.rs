//! The drift: snow the wind lifts off the slope and carries, done as Julius did smoke (Lambiek: "cotton
//! (simulating smoke)"), tufts of cotton wool laid on the board and moved on between exposures. A tuft is
//! lifted where the wind is strong enough to raise snow, runs with the wind at its speed, teased out long
//! when it is fast; when the wind drops below lifting it settles and is picked off the board. Against a
//! finger's dam the tufts pile up; over the bay they are the spume torn off the chop.

use crate::chalk::Board;
use crate::scene::{self, Ground, FALL};
use crate::wind::{Rng, Wind, CARRY, LIFTS};
use toy_kit::paint::Painter;

/// The most tufts on the board, and the most piled against a dam.
const MAX: usize = 220;
const MAX_POOLED: usize = 150;
/// The wind that lifts snow off the slope and the spume off the chop (m/s).
pub const LIFT: f64 = 7.0;
const SPUME: f64 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Fly,
    /// dropped out of the wind: fading as it settles
    Settle,
    /// piled against a finger's dam
    Pooled,
}

#[derive(Clone, Copy, Debug)]
pub struct Tuft {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub r: f64,
    pub seed: u64,
    /// 1 on the board, falling to 0 as it is picked off
    pub fade: f64,
    /// how long it has been up (s)
    pub age: f64,
    pub state: State,
    /// how teased out it is (1 a round tuft)
    pub long: f64,
}

pub struct Drift {
    pub t: Vec<Tuft>,
    rng: Rng,
    owed: f64,
    owed_pile: f64,
    clock: f64,
}

impl Default for Drift {
    fn default() -> Drift {
        Drift {
            t: Vec::with_capacity(MAX),
            rng: Rng::new(1913),
            owed: 0.0,
            owed_pile: 0.0,
            clock: 0.0,
        }
    }
}

/// The wind where a point is (m/s): full on the slope, weaker lifted over the skyline, dying out over the
/// bay away from the shore.
pub fn wind_at(w: &Wind, p: [f64; 2]) -> f64 {
    let u = w.at(scene::along(p));
    match scene::ground(p) {
        Ground::Ice => u,
        Ground::Sky => u * (0.6 - 0.12 * (p[1] - scene::skyline(p[0]))).max(0.15),
        Ground::Sea => u * (-(scene::shore(p[0]) - p[1]) / 7.0).exp(),
    }
}

impl Drift {
    pub fn pooled(&self) -> usize {
        self.t.iter().filter(|t| t.state == State::Pooled).count()
    }

    /// A man hitting the snow throws up a puff of it round him.
    pub fn puff(&mut self, at: [f64; 2]) {
        for _ in 0..14 {
            if self.t.len() >= MAX {
                self.t.remove(0);
            }
            let a = self.rng.unit() * std::f64::consts::TAU;
            let sp = 1.5 + 3.0 * self.rng.unit();
            let p = [
                at[0] + 0.5 * self.rng.signed(),
                at[1] + 0.15 * self.rng.signed(),
            ];
            self.t.push(Tuft {
                p,
                v: [a.cos() * sp, a.sin().abs() * sp],
                r: 0.12 + 0.18 * self.rng.unit(),
                seed: (self.rng.unit() * 1e9) as u64,
                fade: 1.0,
                age: 0.2,
                state: State::Settle,
                long: 1.0,
            });
        }
    }

    /// A tap lets a small gust go: a handful of cotton torn up where the finger was, to run down with it.
    pub fn gust(&mut self, at: [f64; 2]) {
        for _ in 0..22 {
            if self.t.len() >= MAX {
                self.t.remove(0);
            }
            let a = self.rng.signed() * 0.7;
            let s = self.rng.signed() * 0.25;
            let p = [
                at[0] + FALL[0] * s - FALL[1] * a,
                at[1] + FALL[1] * s + FALL[0] * a,
            ];
            if scene::ground(p) == Ground::Sea {
                continue;
            }
            self.t.push(Tuft {
                p,
                v: [FALL[0] * 4.0, FALL[1] * 4.0],
                r: 0.3 + 0.2 * self.rng.unit(),
                seed: (self.rng.unit() * 1e9) as u64,
                fade: 1.0,
                age: 0.1,
                state: State::Fly,
                long: 2.0,
            });
        }
    }

    /// Lifts new tufts where the wind can; `half` is the board's half size on this screen.
    fn lift(&mut self, w: &Wind, half: [f64; 2], dt: f64) {
        if !w.on[LIFTS] {
            return;
        }
        // (the slope above a finger's dam still blows: the lifting goes on wherever the wind is)
        let u = w.at(crate::wind::CAPE_S).max(w.at(-7.0));
        self.owed += dt * 120.0 * ((u - LIFT) / 14.0).clamp(0.0, 1.8);
        let mut tries = 0;
        while self.owed >= 1.0 && tries < 40 && self.t.len() < MAX {
            tries += 1;
            let p = [
                (self.rng.unit() * 2.0 - 1.0) * (half[0] + 1.5) - 0.8,
                (self.rng.unit() * 2.0 - 1.0) * (half[1] + 0.5),
            ];
            let here = wind_at(w, p);
            // the drift runs in streamers along the wind, not evenly
            let band = (scene::across(p) * 0.9 + self.clock * 0.25).sin();
            if self.rng.unit() > 0.3 + 0.7 * band * band {
                continue;
            }
            let ok = match scene::ground(p) {
                Ground::Ice => here > LIFT,
                Ground::Sea => here > SPUME && self.rng.unit() < 0.12,
                Ground::Sky => p[1] - scene::skyline(p[0]) < 1.6 && here > LIFT,
            };
            if !ok {
                continue;
            }
            self.owed -= 1.0;
            let sea = scene::ground(p) == Ground::Sea;
            self.t.push(Tuft {
                p,
                v: [0.0, 0.0],
                r: if sea { 0.07 } else { 0.1 } + 0.2 * self.rng.unit(),
                seed: (self.rng.unit() * 1e9) as u64,
                fade: 1.0,
                age: 0.0,
                state: State::Fly,
                long: 1.0,
            });
        }
        self.owed = self.owed.min(4.0);
    }

    /// Behind a finger's dam the cold air piles up: a bank of cotton growing back from it.
    fn pile(&mut self, w: &Wind, half: [f64; 2], dt: f64) {
        let Some(d) = w.dam else { return };
        if !w.on[LIFTS] || !w.on[crate::wind::SINKS] {
            return;
        }
        let depth = 0.25 + 1.6 * (d.held / 30.0).min(1.0);
        self.owed_pile += dt * 70.0;
        let mut tries = 0;
        while self.owed_pile >= 1.0
            && tries < 12
            && self.t.len() < MAX
            && self.pooled() < MAX_POOLED
        {
            tries += 1;
            let s = d.s - depth * self.rng.unit().powf(0.7);
            // gathered round the finger, thinning away from it along the dam
            let g = self.rng.signed() + self.rng.signed() + self.rng.signed();
            let a = d.a + g * (1.0 + 1.2 * (d.held / 30.0).min(1.0));
            let p = [FALL[0] * s - FALL[1] * a, FALL[1] * s + FALL[0] * a];
            if p[0].abs() > half[0] + 0.5
                || p[1].abs() > half[1] + 0.5
                || scene::ground(p) == Ground::Sea
            {
                continue;
            }
            self.owed_pile -= 1.0;
            self.t.push(Tuft {
                p,
                v: [0.0, 0.0],
                r: 0.18 + 0.22 * self.rng.unit(),
                seed: (self.rng.unit() * 1e9) as u64,
                fade: 1.0,
                age: 0.0,
                state: State::Pooled,
                long: 1.0,
            });
        }
        self.owed_pile = self.owed_pile.min(3.0);
    }

    pub fn run(&mut self, w: &Wind, half: [f64; 2], dt: f64) {
        self.clock += dt;
        self.lift(w, half, dt);
        self.pile(w, half, dt);
        let pooled = self.pooled();
        let clock = self.clock;
        let dam = w.dam;
        for t in self.t.iter_mut() {
            let u = wind_at(w, t.p);
            t.age += dt;
            step(
                t,
                u,
                w.on[LIFTS],
                dam.map(|d| (d.s, d.held)),
                pooled,
                clock,
                dt,
            );
        }
        let (hx, hy) = (half[0] + 2.0, half[1] + 2.0);
        self.t.retain(|t| {
            t.fade > 0.0 && t.p[0] < hx && t.p[1] > -hy && t.p[0] > -hx - 3.0 && t.p[1] < hy + 3.0
        });
    }

    /// Draws every tuft: cotton, teased out along its way.
    pub fn draw(&self, painter: &mut Painter, board: &Board) {
        for t in &self.t {
            tuft(painter, board, t);
        }
    }
}

/// One tuft's step in the wind `u` where it is.
fn step(
    t: &mut Tuft,
    u: f64,
    lifts: bool,
    dam: Option<(f64, f64)>,
    pooled: usize,
    clock: f64,
    dt: f64,
) {
    let s = scene::along(t.p);
    if let Some((ds, held)) = dam {
        if t.state == State::Fly && s > ds - 0.3 && s < ds + 0.1 {
            if pooled < MAX_POOLED {
                t.state = State::Pooled;
                // piled back from the dam, the deeper the more it holds
                let depth = (0.15 + 0.9 * hash(t.seed) * (held / 25.0).min(1.0)).max(0.1);
                let back = s - (ds - depth);
                t.p = [t.p[0] - FALL[0] * back, t.p[1] - FALL[1] * back];
            } else {
                t.state = State::Settle;
            }
        }
    } else if t.state == State::Pooled {
        t.state = State::Fly;
    }
    match t.state {
        State::Pooled => {
            t.v = [0.0, 0.0];
            t.long += (1.0 - t.long) * (dt * 4.0).min(1.0);
            return;
        }
        State::Fly if u < LIFT * 0.8 || !lifts => t.state = State::Settle,
        State::Settle if u > LIFT * 1.3 && lifts && t.fade > 0.3 => t.state = State::Fly,
        _ => {}
    }
    let h = hash(t.seed);
    let (tx, ty) = if t.state == State::Fly {
        let sp = u * CARRY * (0.8 + 0.35 * h);
        let sway = (clock * (1.5 + h) + h * 40.0).sin() * 0.14 * sp;
        let rise = if scene::ground(t.p) == Ground::Sky {
            0.12 * sp
        } else {
            0.0
        };
        (
            FALL[0] * sp - FALL[1] * sway,
            FALL[1] * sp + FALL[0] * sway + rise,
        )
    } else {
        (0.0, -0.05)
    };
    let k = (dt / 0.12).min(1.0);
    t.v = [t.v[0] + (tx - t.v[0]) * k, t.v[1] + (ty - t.v[1]) * k];
    t.p = [t.p[0] + t.v[0] * dt, t.p[1] + t.v[1] * dt];
    let target = 1.0 + (u * 0.1).min(3.0);
    t.long += (target - t.long) * (dt * 3.0).min(1.0);
    if t.state == State::Settle {
        t.fade -= dt / 1.3;
    } else if scene::ground(t.p) == Ground::Sea {
        // out over the bay the drift thins away into the spray
        t.fade -= dt / 1.6;
    }
}

fn hash(seed: u64) -> f64 {
    let mut r = Rng::new(seed ^ 0xC0770);
    r.unit()
}

/// Past this speed (world units a second) a tuft is moving too fast for the shutter, and blurs.
const FAST: f64 = 6.0;

/// A tuft of cotton wool on the board: a wisp pulled off the roll, its own shape every time (from its seed):
/// a few soft strands teased out along the wind from a loose, off-centre knot, thick where they part from it
/// and thinning to nothing, with a kink or two. Nothing sticks out sideways. It rolls a little each exposure
/// as it is moved on; only the fastest blur into a thin streak behind.
fn tuft(painter: &mut Painter, board: &Board, t: &Tuft) {
    let c = board.px(t.p);
    let grow = (t.age / 0.25).min(1.0);
    // farther up the slope is farther away: smaller
    let far = ((scene::skyline(t.p[0]) - t.p[1]) / 8.0).clamp(0.0, 1.0);
    let r = t.r * board.s * (0.45 + 0.55 * grow) * (0.7 + 0.3 * t.fade) * (0.55 + 0.6 * far);
    let a = t.fade.clamp(0.0, 1.0) as f32;
    let sp = (t.v[0] * t.v[0] + t.v[1] * t.v[1]).sqrt();
    let (dx, dy) = if sp > 0.05 {
        (t.v[0] / sp, -t.v[1] / sp)
    } else {
        (FALL[0], -FALL[1])
    };
    let mut rng = Rng::new(t.seed);
    let ppp = board.ppp;
    let white = |al: f64| [1.0, 1.0, 1.0, (al as f32) * a];
    // the wisp lies along its way, rocking a little as it is moved on (never spun round)
    let rock = rng.signed() * 0.35 + 0.25 * (t.age * (1.5 + rng.unit()) + 6.0 * rng.unit()).sin();
    let (cs, sn) = (rock.cos(), rock.sin());
    let (ax, ay) = (dx * cs - dy * sn, dx * sn + dy * cs);
    let (nx, ny) = (-ay, ax);
    let stretch = 1.0 + 0.35 * (t.long - 1.0);
    // `u` along the wisp (back is +, trailing), `v` across it, in tuft radii
    let place = |u: f64, v: f64| {
        [
            c[0] - ax * u * r + nx * v * r,
            c[1] - ay * u * r + ny * v * r,
        ]
    };
    // the body: soft, dim smudges strung out along the wisp, thickest a third of the way back, each a
    // little off the line, so no two tufts have the same outline
    let body = (1.1 + 0.9 * rng.unit()) * stretch;
    let lumps = 3 + (rng.unit() * 3.0) as usize;
    for i in 0..lumps {
        let f = (i as f64 + 0.5 * rng.unit()) / lumps as f64;
        let u0 = -0.35 + body * f;
        let thick = 1.0 - 1.6 * (f - 0.3).abs();
        let wide = r * (0.1 + 0.16 * thick.max(0.15) * (0.6 + 0.8 * rng.unit()));
        let half = r * (0.15 + 0.25 * rng.unit());
        let v0 = rng.signed() * 0.14;
        let p0 = place(u0 - half / r, v0);
        let p1 = place(u0 + half / r, v0 + rng.signed() * 0.08);
        painter.line(
            [p0[0] as f32, p0[1] as f32],
            [p1[0] as f32, p1[1] as f32],
            wide as f32,
            (wide * 0.9 + ppp) as f32,
            white((0.18 + 0.2 * rng.unit()) * thick.max(0.3)),
        );
    }
    // the fibres: hairlines running the wisp's length, bowed a little, ragged at both ends
    let strands = 4 + (rng.unit() * 4.0) as usize;
    for _ in 0..strands {
        let u0 = -0.5 + 0.5 * rng.unit();
        let len = body * (0.6 + 0.8 * rng.unit());
        let v0 = rng.signed() * 0.2;
        let fan = rng.signed() * 0.2;
        let bow = rng.signed() * 0.2;
        let al = 0.22 + 0.3 * rng.unit();
        let wide = (0.32 + 0.3 * rng.unit()) * ppp;
        let mut prev = place(u0, v0);
        let segs = 4;
        for k in 1..=segs {
            let f = k as f64 / segs as f64;
            let next = place(
                u0 + len * f,
                v0 + fan * f + bow * (f * std::f64::consts::PI).sin(),
            );
            painter.line(
                [prev[0] as f32, prev[1] as f32],
                [next[0] as f32, next[1] as f32],
                wide as f32,
                (0.7 * ppp) as f32,
                white(al * (1.0 - 0.5 * f)),
            );
            prev = next;
        }
    }
    // a thin blur behind only the fastest
    let k = ((sp - FAST) / FAST).clamp(0.0, 1.0);
    if k > 0.0 {
        let len = r * (1.5 + 2.0 * k);
        let p0 = place(0.3, 0.0);
        let p1 = [p0[0] - dx * len, p0[1] - dy * len];
        painter.line(
            [p0[0] as f32, p0[1] as f32],
            [p1[0] as f32, p1[1] as f32],
            (0.45 * ppp) as f32,
            0.7,
            white(0.3 * k),
        );
    }
}
