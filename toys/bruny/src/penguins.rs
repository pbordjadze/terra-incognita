//! The little penguins. Through the day they fish at sea; in the evening they gather in rafts beyond the
//! breakers, call, and wait. They leave the water only at last light, under the cover of darkness, and
//! cross the open beach in small groups, pausing, to their own burrows in the dunes. Disturbed by
//! torchlight, they stay at sea longer (Tasmania's penguin-watching guidelines: SOURCES.md). Before dawn
//! they walk back down to the sea.

use crate::birds::{Burrow, Env};
use crate::world::{self, Rng};

pub const MAX: usize = 48;
/// How many gathered at the water's edge make a group bold enough to cross.
const BOLD: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// beyond the breakers, waiting
    Swim,
    /// out of the water at the edge of the wash, waiting for the others
    Gather,
    /// walking up the beach to the dunes
    Cross,
    /// back to the water, hurrying
    Flee,
    /// before dawn, down the beach to the sea
    Down,
}

#[derive(Clone, Copy, Debug)]
pub struct Penguin {
    pub s: State,
    pub x: f64,
    pub d: f64,
    burrow: usize,
    pub t: f64,
    pub seed: f64,
    /// the waddle's phase (a step each half turn)
    pub step: f64,
    /// whether it walks this step (for the drawing's rock)
    pub walking: bool,
    /// time before it may try the beach again
    shy: f64,
    /// back in the water (its splash made)
    wet: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    /// a group stepping out of the water and up the beach, the step's height up it (0 water, 1 dune)
    Step { pan: f32, up: f32 },
    /// one home, calling in its burrow
    Bray { pan: f32 },
    /// startled: back to the water
    Alarm { pan: f32 },
    /// one calling from the water to the others
    Call { pan: f32 },
    /// one back into the sea
    Splash { pan: f32 },
}

pub struct Penguins {
    pub p: Vec<Penguin>,
    pub home: u32,
    pub ev: Vec<Ev>,
    rng: Rng,
    raft: f64,
    out: f64,
    gap: f64,
    call: f64,
    together: bool,
    /// the splashes of the ones running back into the sea: across, distance, when (s)
    pub splash: Vec<[f64; 3]>,
    /// where the penguins startled this moment are (across, distance)
    scared: Vec<[f64; 2]>,
    /// time before another startled call is heard: a group's fright is one call, not a pile of them
    alarm: f64,
}

impl Default for Penguins {
    fn default() -> Self {
        Self::new()
    }
}

impl Penguins {
    pub fn new() -> Penguins {
        Penguins {
            p: Vec::with_capacity(MAX),
            home: 0,
            ev: Vec::with_capacity(32),
            rng: Rng(0x009E_6C11),
            raft: 4.0,
            out: 0.0,
            gap: 0.0,
            call: 0.0,
            together: true,
            splash: Vec::with_capacity(16),
            scared: Vec::with_capacity(MAX),
            alarm: 0.0,
        }
    }

    fn one(&mut self, s: State, x: f64, d: f64, burrows: &[Burrow]) -> Penguin {
        // penguins nest nearer the dune's foot than the shearwaters (every third burrow)
        let n = burrows.len().div_ceil(3);
        let k = ((self.rng.f() * n as f64) as usize).min(n - 1) * 3;
        Penguin {
            s,
            x,
            d,
            burrow: k.min(burrows.len() - 1),
            t: 0.0,
            seed: self.rng.f() * 100.0,
            step: self.rng.f(),
            walking: false,
            shy: 0.0,
            wet: false,
        }
    }

    /// A raft comes in from the open sea and waits beyond the breakers.
    fn raft(&mut self, e: &Env, burrows: &[Burrow], n: usize, d: f64) {
        let d0 = d;
        let x0 = self.rng.range(-0.5, 0.5) * e.view.half_width(d0);
        for _ in 0..n {
            if self.p.len() >= MAX {
                break;
            }
            let x = x0 + self.rng.range(-1.6, 1.6);
            let d = d0 + self.rng.range(-1.2, 1.2);
            let q = self.one(State::Swim, x, d, burrows);
            self.p.push(q);
        }
    }

    /// The opening: a raft beyond the surf, and a few already out at the edge of the wash.
    pub fn open(&mut self, e: &Env, burrows: &[Burrow]) {
        self.p.clear();
        self.raft(e, burrows, 6, 38.0);
        let x0 = -0.25 * e.view.half_width(world::SHORE);
        for i in 0..4 {
            let w = world::SHORE - world::wash(e.t, x0) - 0.8;
            let jig = [0.0, 0.35, -0.2, 0.5][i];
            let mut q = self.one(State::Gather, x0 + i as f64 * 0.55 - 0.8, w - jig, burrows);
            q.t = 6.0;
            self.p.push(q);
        }
    }

    pub fn run(&mut self, e: &Env, burrows: &[Burrow], together: bool, dt: f64) {
        self.ev.clear();
        self.together = together;
        self.splash
            .retain(|s| (0.0..SPLASH).contains(&(e.t - s[2])));
        if dt <= 0.0 {
            return;
        }
        let tau = e.tau.rem_euclid(world::CYCLE);
        if world::evening(tau) && tau < 88.0 {
            self.raft -= dt;
            let swimming = self.p.iter().filter(|q| q.s == State::Swim).count();
            if self.raft <= 0.0 && swimming < 10 {
                self.raft = self.rng.range(9.0, 14.0);
                let n = 3 + (self.rng.f() * 5.0) as usize;
                let d = self.rng.range(40.0, 46.0);
                self.raft(e, burrows, n, d);
            }
        }
        let dark = e.light < 0.32 || !e.wait;
        let ready = self.ready(together);
        self.alarm = (self.alarm - dt).max(0.0);
        // the ones just startled: those near them on the beach take fright with them
        self.scared.clear();
        self.scared.extend(
            self.p
                .iter()
                .filter(|q| q.s == State::Flee && q.t < 1.2)
                .map(|q| [q.x, q.d]),
        );
        let mut stepped = [0.0f32; 2];
        let mut steps = 0;
        let mut i = 0;
        while i < self.p.len() {
            let mut q = self.p[i];
            q.t += dt;
            q.shy = (q.shy - dt).max(0.0);
            let keep = self.step(&mut q, e, burrows, dark && world::evening(tau), &ready, dt);
            if q.walking && matches!(q.s, State::Cross | State::Down | State::Flee) {
                let before = q.step;
                q.step += dt * if q.s == State::Flee { 4.5 } else { 2.6 };
                if q.step.floor() != before.floor() {
                    let (s, _) = e.view.px([q.x, q.d, 0.0]);
                    stepped[0] += (s[0] / e.view.w * 2.0 - 1.0) as f32;
                    stepped[1] += ((world::SHORE - q.d) / (world::SHORE - 4.0)) as f32;
                    steps += 1;
                }
            }
            if keep {
                self.p[i] = q;
                i += 1;
            } else {
                self.p.swap_remove(i);
            }
        }
        self.calling(e, dt);
        self.gap -= dt;
        if steps > 0 && self.gap <= 0.0 {
            // the pips of a group's steps, no faster than a walk's beat
            self.gap = 0.24;
            let n = steps as f32;
            self.ev.push(Ev::Step {
                pan: stepped[0] / n,
                up: (stepped[1] / n).clamp(0.0, 1.0),
            });
        }
        self.dawn(e, burrows, dt);
    }

    /// Which gathered penguins may set off now: all of them once enough stand together (or have waited
    /// long), or each at once if the rule is off.
    fn ready(&self, together: bool) -> Vec<bool> {
        let g: Vec<&Penguin> = self.p.iter().filter(|q| q.s == State::Gather).collect();
        self.p
            .iter()
            .map(|q| {
                if q.s != State::Gather {
                    return false;
                }
                if !together {
                    // each its own: off as soon as it has looked about, at its own moment
                    return q.t > 0.4 + 3.0 * (q.seed % 1.0);
                }
                let near = g.iter().filter(|o| (o.x - q.x).abs() < 4.0).count();
                near >= BOLD || q.t > 22.0
            })
            .collect()
    }

    fn step(
        &mut self,
        q: &mut Penguin,
        e: &Env,
        burrows: &[Burrow],
        dark: bool,
        ready: &[bool],
        dt: f64,
    ) -> bool {
        let edge = world::SHORE - world::wash(e.t, q.x);
        let p3 = [q.x, q.d, world::ground(q.d)];
        q.walking = false;
        self.fright(q, e, p3);
        match q.s {
            State::Swim => {
                // bobbing beyond the breakers, drifting
                q.x += 0.15 * (q.t * 0.3 + q.seed).sin() * dt;
                if dark && q.shy <= 0.0 && !e.lit([q.x, edge, 0.0], 1.4) {
                    q.d -= 1.3 * dt;
                    if q.d < edge - 0.6 {
                        q.s = State::Gather;
                        q.t = 0.0;
                    }
                } else if q.d < 35.0 {
                    q.d += 0.6 * dt;
                }
            }
            State::Gather => {
                // just above the wash; if it runs up to them they step back a little
                q.d = q.d.min(edge - 0.5);
                let idx = self.p.iter().position(|o| o.seed == q.seed);
                if idx.is_some_and(|k| ready.get(k) == Some(&true)) && dark {
                    q.s = State::Cross;
                    q.t = 0.0;
                }
            }
            State::Cross => return self.cross(q, e, burrows, p3, dt),
            State::Flee => {
                // it stops, turns about to face the sea, and waddles back down the beach as fast as it
                // can, into the water with a splash
                if q.t > TURN {
                    walk(q, [q.x + q.side() * 0.4, q.d + 2.0], 3.0, dt);
                }
                if q.d > edge && !q.wet {
                    q.wet = true;
                    if self.splash.len() < 16 {
                        self.splash.push([q.x, edge, e.t]);
                    }
                    let (s, _) = e.view.px([q.x, edge, 0.0]);
                    self.ev.push(Ev::Splash {
                        pan: ((s[0] / e.view.w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32,
                    });
                }
                if q.d > edge + 1.5 {
                    q.s = State::Swim;
                    q.shy = 9.0;
                    q.t = 0.0;
                }
            }
            State::Down => {
                walk(q, [q.x * 0.9, edge + 3.0], 0.8, dt);
                if q.d > edge + 2.0 {
                    return false;
                }
            }
        }
        true
    }

    /// In the light, or at its edge, a penguin on the beach takes fright; and a neighbour's fright is
    /// catching.
    fn fright(&mut self, q: &mut Penguin, e: &Env, p3: [f64; 3]) {
        let lit = e.lit(p3, 1.3);
        let caught = self
            .scared
            .iter()
            .any(|o| (o[0] - q.x).hypot(o[1] - q.d) < 2.2);
        if (lit || caught) && matches!(q.s, State::Gather | State::Cross) {
            if lit && self.alarm <= 0.0 {
                self.alarm = 0.6;
                let (s, _) = e.view.px(p3);
                self.ev.push(Ev::Alarm {
                    pan: (s[0] / e.view.w * 2.0 - 1.0) as f32,
                });
            }
            q.s = State::Flee;
            q.t = 0.0;
            q.wet = false;
        }
    }

    /// One step up the beach; false once it is home.
    fn cross(
        &mut self,
        q: &mut Penguin,
        e: &Env,
        burrows: &[Burrow],
        p3: [f64; 3],
        dt: f64,
    ) -> bool {
        let b = burrows[q.burrow];
        let to = [b.xf * e.view.half_width(b.d), b.d];
        let near = e.lit(p3, 1.7);
        // they cross in bursts, with short stops to look about
        let pause = (q.t * 0.8 + q.seed).sin() > 0.82;
        if !near && !pause {
            // a group keeps one pace; alone, each walks at its own
            let pace = if self.together {
                1.0
            } else {
                0.6 + 0.7 * ((q.seed * 7.3) % 1.0)
            };
            let speed = pace * if q.d > world::DUNE { 0.85 } else { 0.5 };
            walk(q, to, speed, dt);
        }
        if (q.d - to[1]).abs() + (q.x - to[0]).abs() < 0.3 {
            self.home += 1;
            self.ev.push(Ev::Bray { pan: b.xf as f32 });
            return false;
        }
        true
    }

    /// Before dawn those home walk back down to the sea.
    fn dawn(&mut self, e: &Env, burrows: &[Burrow], dt: f64) {
        let tau = e.tau.rem_euclid(world::CYCLE);
        if world::evening(tau) {
            // the evening's rafts not yet in stay at sea; nothing leaves
            return;
        }
        // any still out on the beach turn back to the sea
        for q in &mut self.p {
            if matches!(q.s, State::Gather | State::Cross) {
                q.s = State::Down;
            }
        }
        if self.home == 0 || self.p.len() >= MAX {
            return;
        }
        self.out += dt * 0.5;
        if self.out >= 1.0 {
            self.out = 0.0;
            let n = (1 + (self.rng.f() * 3.0) as u32).min(self.home);
            let k = ((self.rng.f() * burrows.len() as f64) as usize).min(burrows.len() - 1);
            let b = burrows[k];
            for j in 0..n {
                let x = b.xf * e.view.half_width(b.d) + j as f64 * 0.4;
                let q = self.one(State::Down, x, b.d, burrows);
                self.p.push(q);
            }
            self.home -= n;
        }
        // the sea penguins are off fishing by day
        self.p
            .retain(|q| !(q.s == State::Swim && tau > 120.0 && q.t > 4.0));
    }

    pub fn settle(&mut self, tau: f64) {
        self.p.clear();
        let t = tau.rem_euclid(world::CYCLE);
        self.home = if world::evening(t) && t > 35.0 {
            ((t - 35.0) * 0.4) as u32
        } else if !world::evening(t) {
            ((120.0 - t).max(0.0) * 0.6) as u32
        } else {
            0
        };
    }
}

/// How long a startled penguin takes to turn about before it runs (s).
pub const TURN: f64 = 0.5;
/// How long a splash hangs in the air (s).
pub const SPLASH: f64 = 0.8;

impl Penguin {
    /// Which way it slants when it runs back to the sea: -1 or 1, its own.
    pub fn side(&self) -> f64 {
        if self.seed.fract() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}

impl Penguins {
    /// The ones still in the water or at its edge calling to each other once the light goes.
    fn calling(&mut self, e: &Env, dt: f64) {
        if e.light > 0.45 {
            return;
        }
        let wet: Vec<&Penguin> = self
            .p
            .iter()
            .filter(|q| matches!(q.s, State::Swim | State::Gather))
            .collect();
        if wet.is_empty() {
            return;
        }
        self.call += (wet.len() as f64 * 0.05).min(0.5) * dt;
        if self.call >= 1.0 {
            self.call -= 1.0;
            let q = wet[((self.rng.f() * wet.len() as f64) as usize).min(wet.len() - 1)];
            let (s, _) = e.view.px([q.x, q.d, 0.0]);
            self.ev.push(Ev::Call {
                pan: ((s[0] / e.view.w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32,
            });
        }
    }
}

fn walk(q: &mut Penguin, to: [f64; 2], speed: f64, dt: f64) {
    let dx = to[0] - q.x;
    let dd = to[1] - q.d;
    let l = dx.hypot(dd);
    if l < 1e-6 {
        return;
    }
    let s = (speed * dt).min(l);
    q.x += dx / l * s;
    q.d += dd / l * s;
    q.walking = true;
}
